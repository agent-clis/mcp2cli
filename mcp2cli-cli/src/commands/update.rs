use anyhow::{Context, Result};
use colored::Colorize;

use crate::config::server;
use crate::generate::shell;
use crate::mcp::client;

pub async fn run(name: &str) -> Result<()> {
    let mut manifest =
        server::load_manifest(name).with_context(|| format!("Server '{}' not found", name))?;

    eprintln!("{} Re-introspecting {}...", "→".blue(), name.bold());

    let new_tools = client::introspect_server(&manifest.source, &manifest.env)
        .await
        .context("Failed to re-introspect MCP server")?;

    let old_count = manifest.tools.len();
    let new_count = new_tools.len();

    // Diff — collect owned strings to avoid borrow conflict
    let old_names: std::collections::HashSet<String> =
        manifest.tools.iter().map(|t| t.name.clone()).collect();
    let new_names: std::collections::HashSet<String> =
        new_tools.iter().map(|t| t.name.clone()).collect();

    let added: Vec<&String> = new_names.difference(&old_names).collect();
    let removed: Vec<&String> = old_names.difference(&new_names).collect();

    manifest.tools = new_tools.clone();
    manifest.generated_at = chrono::Utc::now().to_rfc3339();
    manifest.mcp2cli_version = env!("CARGO_PKG_VERSION").to_string();

    server::save_manifest(&manifest)?;
    shell::write_script(name, &new_tools)?;

    eprintln!(
        "{} Updated {} ({} → {} tools)",
        "✓".green(),
        name.bold(),
        old_count,
        new_count
    );

    if !added.is_empty() {
        eprintln!(
            "  {} Added: {}",
            "+".green(),
            added
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    if !removed.is_empty() {
        eprintln!(
            "  {} Removed: {}",
            "-".red(),
            removed
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }

    Ok(())
}
