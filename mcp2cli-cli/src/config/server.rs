use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::path::Path;

use crate::config::paths;
use crate::types::ServerManifest;

/// Save server manifest to TOML config + JSON schema.
pub fn save_manifest(manifest: &ServerManifest) -> Result<()> {
    paths::ensure_dirs()?;

    // Save TOML config
    let config_path = paths::server_config_path(&manifest.name)?;
    let toml_str = toml::to_string_pretty(manifest)?;
    std::fs::write(&config_path, toml_str)
        .with_context(|| format!("Failed to write config: {}", config_path.display()))?;

    // Save JSON schema for reference
    let schema_path = paths::server_schema_path(&manifest.name)?;
    let json_str = serde_json::to_string_pretty(manifest)?;
    std::fs::write(&schema_path, json_str)
        .with_context(|| format!("Failed to write schema: {}", schema_path.display()))?;

    Ok(())
}

/// Load server manifest from TOML config.
pub fn load_manifest(name: &str) -> Result<ServerManifest> {
    let config_path = paths::server_config_path(name)?;
    load_manifest_from_path(&config_path)
}

fn load_manifest_from_path(path: &Path) -> Result<ServerManifest> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read config: {}", path.display()))?;
    let manifest: ServerManifest = toml::from_str(&content)?;
    Ok(manifest)
}

/// List all server names from the config directory.
pub fn list_servers() -> Result<Vec<ServerManifest>> {
    let servers_dir = paths::servers_dir()?;
    if !servers_dir.exists() {
        return Ok(vec![]);
    }

    let mut manifests = Vec::new();
    for entry in std::fs::read_dir(&servers_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "toml") {
            match load_manifest_from_path(&path) {
                Ok(m) => manifests.push(m),
                Err(e) => eprintln!("Warning: skipping {}: {e}", path.display()),
            }
        }
    }

    Ok(manifests)
}

/// Delete a server's config, schema, and generated script.
pub fn delete_server(name: &str) -> Result<()> {
    let config_path = paths::server_config_path(name)?;
    let schema_path = paths::server_schema_path(name)?;
    let script_path = paths::script_path(name)?;

    for path in [&config_path, &schema_path, &script_path] {
        if path.exists() {
            std::fs::remove_file(path)
                .with_context(|| format!("Failed to remove {}", path.display()))?;
        }
    }

    Ok(())
}

/// Parse a --source string into command parts.
pub fn parse_source(source: &str) -> Vec<String> {
    shell_words(source)
}

/// Simple shell-like word splitting (handles quotes).
fn shell_words(input: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut in_single_quote = false;
    let mut in_double_quote = false;
    let mut escape_next = false;

    for ch in input.chars() {
        if escape_next {
            current.push(ch);
            escape_next = false;
            continue;
        }

        match ch {
            '\\' if !in_single_quote => escape_next = true,
            '\'' if !in_double_quote => in_single_quote = !in_single_quote,
            '"' if !in_single_quote => in_double_quote = !in_double_quote,
            ' ' | '\t' if !in_single_quote && !in_double_quote => {
                if !current.is_empty() {
                    words.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(ch),
        }
    }
    if !current.is_empty() {
        words.push(current);
    }
    words
}

/// Build env map from --env KEY=VALUE pairs.
pub fn parse_env_pairs(pairs: &[String]) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for pair in pairs {
        if let Some((key, value)) = pair.split_once('=') {
            map.insert(key.to_string(), value.to_string());
        }
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_source() {
        assert_eq!(
            parse_source("npx -y @modelcontextprotocol/server-everything"),
            vec!["npx", "-y", "@modelcontextprotocol/server-everything"]
        );
    }

    #[test]
    fn test_parse_source_quotes() {
        assert_eq!(
            parse_source(r#"node "my server.js" --port 3000"#),
            vec!["node", "my server.js", "--port", "3000"]
        );
    }

    #[test]
    fn test_parse_env() {
        let pairs = vec!["API_KEY=abc123".to_string(), "PORT=3000".to_string()];
        let env = parse_env_pairs(&pairs);
        assert_eq!(env.get("API_KEY"), Some(&"abc123".to_string()));
        assert_eq!(env.get("PORT"), Some(&"3000".to_string()));
    }
}
