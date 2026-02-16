use anyhow::Result;
use colored::Colorize;

use crate::config::server;

pub fn run(name: &str) -> Result<()> {
    // Check it exists first
    let _manifest = server::load_manifest(name)?;

    server::delete_server(name)?;

    eprintln!(
        "{} Removed server '{}' and its generated CLI.",
        "✓".green(),
        name.bold()
    );

    Ok(())
}
