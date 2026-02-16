use anyhow::{Context, Result};
use std::path::PathBuf;

/// ~/.config/mcp2cli/
pub fn config_dir() -> Result<PathBuf> {
    let base = dirs::config_dir().context("Cannot determine config directory")?;
    Ok(base.join("mcp2cli"))
}

/// ~/.config/mcp2cli/servers/
pub fn servers_dir() -> Result<PathBuf> {
    Ok(config_dir()?.join("servers"))
}

/// ~/.config/mcp2cli/servers/<name>.toml
pub fn server_config_path(name: &str) -> Result<PathBuf> {
    Ok(servers_dir()?.join(format!("{name}.toml")))
}

/// ~/.config/mcp2cli/schemas/<name>.json
pub fn server_schema_path(name: &str) -> Result<PathBuf> {
    Ok(config_dir()?.join("schemas").join(format!("{name}.json")))
}

/// ~/.local/bin/
pub fn bin_dir() -> Result<PathBuf> {
    let home = dirs::home_dir().context("Cannot determine home directory")?;
    Ok(home.join(".local").join("bin"))
}

/// ~/.local/bin/<name>
pub fn script_path(name: &str) -> Result<PathBuf> {
    Ok(bin_dir()?.join(name))
}

/// Ensure all required directories exist.
pub fn ensure_dirs() -> Result<()> {
    let dirs = [servers_dir()?, config_dir()?.join("schemas"), bin_dir()?];
    for dir in &dirs {
        std::fs::create_dir_all(dir)
            .with_context(|| format!("Failed to create directory: {}", dir.display()))?;
    }
    Ok(())
}
