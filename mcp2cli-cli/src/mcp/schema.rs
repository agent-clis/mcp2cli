use crate::types::{to_kebab_case, FlagSpec, FlagType, ToolSpec};
use rmcp::model::Tool;
use serde_json::Value;

/// Convert a list of MCP Tool definitions into ToolSpecs.
pub fn tools_from_list(tools: &[Tool]) -> Vec<ToolSpec> {
    tools.iter().map(tool_to_spec).collect()
}

fn tool_to_spec(tool: &Tool) -> ToolSpec {
    let name = tool.name.to_string();
    let cli_name = to_kebab_case(&name);
    let description = tool.description.as_ref().map(|d| d.to_string());

    let flags = extract_flags(&tool.input_schema);

    ToolSpec {
        name,
        cli_name,
        description,
        flags,
    }
}

fn extract_flags(schema: &serde_json::Map<String, Value>) -> Vec<FlagSpec> {
    let properties = match schema.get("properties") {
        Some(Value::Object(props)) => props,
        _ => return vec![],
    };

    let required_fields: Vec<String> = match schema.get("required") {
        Some(Value::Array(arr)) => arr
            .iter()
            .filter_map(|v| v.as_str().map(String::from))
            .collect(),
        _ => vec![],
    };

    properties
        .iter()
        .map(|(name, prop_schema)| {
            let flag_name = format!("--{}", to_kebab_case(name));
            let description = prop_schema
                .get("description")
                .and_then(|v| v.as_str())
                .map(String::from);

            let flag_type = match prop_schema.get("type").and_then(|v| v.as_str()) {
                Some("string") => FlagType::String,
                Some("integer") => FlagType::Integer,
                Some("number") => FlagType::Number,
                Some("boolean") => FlagType::Boolean,
                Some("array") => FlagType::Array,
                Some("object") => FlagType::Object,
                _ => FlagType::String,
            };

            let default = prop_schema.get("default").map(|v| match v {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            });

            let enum_values = prop_schema.get("enum").and_then(|v| {
                v.as_array().map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect()
                })
            });

            let required = required_fields.contains(name);

            FlagSpec {
                name: name.clone(),
                flag_name,
                description,
                flag_type,
                required,
                default,
                enum_values,
            }
        })
        .collect()
}
