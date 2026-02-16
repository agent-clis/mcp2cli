use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolSpec {
    /// Original MCP tool name (e.g. "get_weather")
    pub name: String,
    /// CLI subcommand name in kebab-case (e.g. "get-weather")
    pub cli_name: String,
    pub description: Option<String>,
    pub flags: Vec<FlagSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlagSpec {
    /// Original JSON property name
    pub name: String,
    /// CLI flag name with -- prefix (e.g. "--location")
    pub flag_name: String,
    pub description: Option<String>,
    pub flag_type: FlagType,
    pub required: bool,
    pub default: Option<String>,
    pub enum_values: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum FlagType {
    String,
    Integer,
    Number,
    Boolean,
    Array,
    Object,
}

impl std::fmt::Display for FlagType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FlagType::String => write!(f, "string"),
            FlagType::Integer => write!(f, "integer"),
            FlagType::Number => write!(f, "number"),
            FlagType::Boolean => write!(f, "boolean"),
            FlagType::Array => write!(f, "json array"),
            FlagType::Object => write!(f, "json object"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerManifest {
    pub name: String,
    pub source: Vec<String>,
    pub env: BTreeMap<String, String>,
    pub tools: Vec<ToolSpec>,
    pub generated_at: String,
    pub mcp2cli_version: String,
}

/// Convert a string to kebab-case CLI name
pub fn to_kebab_case(s: &str) -> String {
    let mut result = String::new();
    for (i, ch) in s.chars().enumerate() {
        if ch == '_' || ch == ' ' {
            result.push('-');
        } else if ch.is_uppercase() && i > 0 {
            result.push('-');
            result.push(ch.to_lowercase().next().unwrap());
        } else {
            result.push(ch.to_lowercase().next().unwrap());
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kebab_case() {
        assert_eq!(to_kebab_case("get_weather"), "get-weather");
        assert_eq!(to_kebab_case("getWeather"), "get-weather");
        assert_eq!(to_kebab_case("simple"), "simple");
    }
}
