use crate::types::{FlagType, ToolSpec};

/// Render --help output for a specific tool.
pub fn render_tool_help(server_name: &str, tool: &ToolSpec) -> String {
    let mut out = String::new();

    if let Some(desc) = &tool.description {
        out.push_str(desc);
        out.push_str("\n\n");
    }

    out.push_str(&format!(
        "Usage: {} {} [flags]\n\n",
        server_name, tool.cli_name
    ));

    if tool.flags.is_empty() {
        out.push_str("This command takes no flags.\n");
        return out;
    }

    out.push_str("Flags:\n");

    let max_flag_len = tool
        .flags
        .iter()
        .map(|f| format_flag_sig(f).len())
        .max()
        .unwrap_or(20);

    for flag in &tool.flags {
        let sig = format_flag_sig(flag);
        let padding = max_flag_len + 4 - sig.len();
        out.push_str(&format!("  {}{}", sig, " ".repeat(padding)));

        let mut parts = Vec::new();
        if let Some(desc) = &flag.description {
            parts.push(desc.clone());
        }
        if flag.required {
            parts.push("(required)".to_string());
        }
        if let Some(default) = &flag.default {
            parts.push(format!("[default: {default}]"));
        }
        if let Some(values) = &flag.enum_values {
            parts.push(format!("[values: {}]", values.join(", ")));
        }

        out.push_str(&parts.join(" "));
        out.push('\n');
    }

    out
}

fn format_flag_sig(flag: &crate::types::FlagSpec) -> String {
    let type_hint = match &flag.flag_type {
        FlagType::Boolean => return flag.flag_name.clone(),
        FlagType::String => "<string>",
        FlagType::Integer => "<int>",
        FlagType::Number => "<num>",
        FlagType::Array => "<json>",
        FlagType::Object => "<json>",
    };
    format!("{} {}", flag.flag_name, type_hint)
}
