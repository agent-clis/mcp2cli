use anyhow::Result;
use colored::Colorize;

use crate::config::server;

pub fn run(json_mode: bool) -> Result<()> {
    let manifests = server::list_servers()?;

    if manifests.is_empty() {
        if json_mode {
            println!("[]");
        } else {
            eprintln!("No servers configured. Run 'mcp2cli init --source \"...\"' to add one.");
        }
        return Ok(());
    }

    if json_mode {
        let items: Vec<serde_json::Value> = manifests
            .iter()
            .map(|m| {
                serde_json::json!({
                    "name": m.name,
                    "source": m.source.join(" "),
                    "tools": m.tools.len(),
                    "generated_at": m.generated_at,
                })
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&items)?);
        return Ok(());
    }

    println!(
        "  {:<20} {:<8} {}",
        "NAME".bold(),
        "TOOLS".bold(),
        "SOURCE".bold()
    );

    for m in &manifests {
        println!(
            "  {:<20} {:<8} {}",
            m.name,
            m.tools.len(),
            m.source.join(" ").dimmed()
        );
    }

    Ok(())
}
