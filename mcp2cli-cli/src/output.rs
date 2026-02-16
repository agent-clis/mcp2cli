use rmcp::model::CallToolResult;

/// Format a CallToolResult for terminal output.
pub fn format_result(result: &CallToolResult, json_mode: bool) -> String {
    if json_mode {
        return format_result_json(result);
    }
    format_result_text(result)
}

fn format_result_text(result: &CallToolResult) -> String {
    let mut output = String::new();

    for content in &result.content {
        if let Some(text) = content.raw.as_text() {
            if !output.is_empty() {
                output.push('\n');
            }
            output.push_str(&text.text);
        }
    }

    if result.is_error == Some(true) && output.is_empty() {
        output = "Tool returned an error with no message".to_string();
    }

    output
}

fn format_result_json(result: &CallToolResult) -> String {
    // If there's structured content, use that
    if let Some(structured) = &result.structured_content {
        return serde_json::to_string_pretty(structured).unwrap_or_default();
    }

    // Otherwise build a JSON object from the content
    let texts: Vec<String> = result
        .content
        .iter()
        .filter_map(|c| c.raw.as_text().map(|t| t.text.clone()))
        .collect();

    let obj = serde_json::json!({
        "content": texts,
        "is_error": result.is_error.unwrap_or(false),
    });

    serde_json::to_string_pretty(&obj).unwrap_or_default()
}
