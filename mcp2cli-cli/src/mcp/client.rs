use anyhow::{Context, Result};
use rmcp::model::CallToolRequestParams;
use rmcp::service::ServiceExt;
use rmcp::transport::{ConfigureCommandExt, TokioChildProcess};
use serde_json::Map;
use tokio::process::Command;

use crate::mcp::schema::tools_from_list;
use crate::types::ToolSpec;

/// Spawn an MCP server, introspect its tools, and return ToolSpecs.
pub async fn introspect_server(
    source: &[String],
    env: &std::collections::BTreeMap<String, String>,
) -> Result<Vec<ToolSpec>> {
    let service = spawn_service(source, env)
        .await
        .context("Failed to connect to MCP server")?;

    let tools_result = service
        .list_tools(Default::default())
        .await
        .context("Failed to list tools from MCP server")?;

    let specs = tools_from_list(&tools_result.tools);

    service.cancel().await.ok();
    Ok(specs)
}

/// Spawn an MCP server, call a specific tool, and return the result.
pub async fn call_tool_on_server(
    source: &[String],
    env: &std::collections::BTreeMap<String, String>,
    tool_name: &str,
    arguments: Map<String, serde_json::Value>,
) -> Result<rmcp::model::CallToolResult> {
    let service = spawn_service(source, env)
        .await
        .context("Failed to connect to MCP server")?;

    let result = service
        .call_tool(CallToolRequestParams {
            name: tool_name.to_string().into(),
            arguments: Some(arguments),
            meta: None,
            task: None,
        })
        .await
        .context("Tool call failed")?;

    service.cancel().await.ok();
    Ok(result)
}

async fn spawn_service(
    source: &[String],
    env: &std::collections::BTreeMap<String, String>,
) -> Result<rmcp::service::RunningService<rmcp::RoleClient, ()>> {
    if source.is_empty() {
        anyhow::bail!("Empty source command");
    }

    let cmd_name = &source[0];
    let cmd_args: Vec<&str> = source[1..].iter().map(|s| s.as_str()).collect();
    let env = env.clone();

    let service = ()
        .serve(TokioChildProcess::new(Command::new(cmd_name).configure(
            move |cmd| {
                for arg in &cmd_args {
                    cmd.arg(arg);
                }
                for (k, v) in &env {
                    cmd.env(k, v);
                }
            },
        ))?)
        .await?;

    Ok(service)
}
