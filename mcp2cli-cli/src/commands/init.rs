use anyhow::{Context, Result};
use colored::Colorize;

use crate::config::{paths, server};
use crate::generate::shell;
use crate::mcp::client;
use crate::types::ServerManifest;

pub async fn run(source: &str, name: Option<&str>, env_pairs: &[String]) -> Result<()> {
    let source_parts = server::parse_source(source);
    let env = server::parse_env_pairs(env_pairs);

    // Derive name from source if not provided
    let name = match name {
        Some(n) => n.to_string(),
        None => derive_name(&source_parts),
    };

    // Check if already exists
    let config_path = paths::server_config_path(&name)?;
    if config_path.exists() {
        anyhow::bail!(
            "Server '{}' already exists. Use 'mcp2cli update {}' to refresh, or 'mcp2cli remove {}' first.",
            name, name, name
        );
    }

    eprintln!("{} Connecting to MCP server...", "→".blue());

    let tools = client::introspect_server(&source_parts, &env)
        .await
        .context("Failed to introspect MCP server")?;

    eprintln!(
        "{} Found {} tool{}",
        "✓".green(),
        tools.len(),
        if tools.len() == 1 { "" } else { "s" }
    );

    for tool in &tools {
        let desc = tool
            .description
            .as_deref()
            .unwrap_or("")
            .lines()
            .next()
            .unwrap_or("");
        eprintln!("  {} {}", tool.cli_name.bold(), desc.dimmed());
    }

    let manifest = ServerManifest {
        name: name.clone(),
        source: source_parts,
        env,
        tools: tools.clone(),
        generated_at: chrono::Utc::now().to_rfc3339(),
        mcp2cli_version: env!("CARGO_PKG_VERSION").to_string(),
    };

    server::save_manifest(&manifest)?;
    shell::write_script(&name, &tools)?;

    let script_path = paths::script_path(&name)?;
    eprintln!(
        "{} Generated CLI: {}",
        "✓".green(),
        script_path.display().to_string().bold()
    );
    eprintln!("\n  Run '{} --help' to get started.", name.bold());

    Ok(())
}

fn derive_name(source: &[String]) -> String {
    // Try to find a meaningful name from the source command
    for part in source.iter().rev() {
        // Skip flags and common prefixes
        if part.starts_with('-') || part == "-y" {
            continue;
        }
        // For npx/uvx packages like @scope/server-name, use server-name
        if let Some(name) = part.strip_prefix('@') {
            if let Some((_scope, pkg)) = name.split_once('/') {
                return sanitize_name(pkg);
            }
        }
        // For paths, use the filename
        if part.contains('/') || part.contains('.') {
            if let Some(filename) = part.rsplit('/').next() {
                let name = filename
                    .strip_suffix(".js")
                    .unwrap_or(filename.strip_suffix(".py").unwrap_or(filename));
                return sanitize_name(name);
            }
        }
        // Skip common launcher commands
        if matches!(
            part.as_str(),
            "npx" | "uvx" | "node" | "python" | "python3" | "cargo" | "run"
        ) {
            continue;
        }
        return sanitize_name(part);
    }
    "mcp-server".to_string()
}

fn sanitize_name(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string()
}
