use thiserror::Error;

#[derive(Error, Debug)]
#[allow(dead_code)]
pub enum Mcp2CliError {
    #[error("MCP server failed to start: {0}")]
    ServerStart(String),

    #[error("MCP introspection failed: {0}")]
    Introspection(String),

    #[error("Tool call failed: {0}")]
    ToolCall(String),

    #[error("Server '{0}' not found")]
    ServerNotFound(String),

    #[error("Tool '{0}' not found on server '{1}'")]
    ToolNotFound(String, String),

    #[error("Missing required flag: {0}")]
    MissingFlag(String),

    #[error("Invalid flag value for '{flag}': {message}")]
    InvalidFlag { flag: String, message: String },

    #[error("Config error: {0}")]
    Config(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("TOML serialization error: {0}")]
    TomlSer(#[from] toml::ser::Error),

    #[error("TOML deserialization error: {0}")]
    TomlDe(#[from] toml::de::Error),
}
