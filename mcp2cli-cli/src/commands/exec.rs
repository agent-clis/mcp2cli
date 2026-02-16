use anyhow::{bail, Context, Result};
use serde_json::{Map, Value};

use crate::config::server;
use crate::generate::help;
use crate::mcp::client;
use crate::output;
use crate::types::{FlagType, ToolSpec};

pub async fn run(
    server_name: &str,
    tool_cli_name: &str,
    args: &[String],
    json_mode: bool,
) -> Result<()> {
    let manifest = server::load_manifest(server_name).with_context(|| {
        format!(
            "Server '{}' not found. Run 'mcp2cli list' to see available servers.",
            server_name
        )
    })?;

    let tool = manifest
        .tools
        .iter()
        .find(|t| t.cli_name == tool_cli_name)
        .with_context(|| {
            format!(
                "Tool '{}' not found on server '{}'. Available tools: {}",
                tool_cli_name,
                server_name,
                manifest
                    .tools
                    .iter()
                    .map(|t| t.cli_name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;

    // Check for --help
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{}", help::render_tool_help(server_name, tool));
        return Ok(());
    }

    let arguments = parse_tool_args(tool, args)?;

    let result =
        client::call_tool_on_server(&manifest.source, &manifest.env, &tool.name, arguments).await?;

    let is_error = result.is_error == Some(true);
    let output = output::format_result(&result, json_mode);
    print!("{output}");

    if is_error {
        std::process::exit(1);
    }

    Ok(())
}

fn parse_tool_args(tool: &ToolSpec, args: &[String]) -> Result<Map<String, Value>> {
    let mut result = Map::new();
    let mut i = 0;

    while i < args.len() {
        let arg = &args[i];

        if !arg.starts_with("--") {
            bail!(
                "Unexpected argument: '{}'. Flags must start with '--'.",
                arg
            );
        }

        let flag_name = arg.as_str();

        // Find the matching flag spec
        let flag = tool
            .flags
            .iter()
            .find(|f| f.flag_name == flag_name)
            .with_context(|| {
                let available: Vec<&str> =
                    tool.flags.iter().map(|f| f.flag_name.as_str()).collect();
                format!(
                    "Unknown flag '{}' for command '{}'. Available flags: {}",
                    flag_name,
                    tool.cli_name,
                    available.join(", ")
                )
            })?;

        match flag.flag_type {
            FlagType::Boolean => {
                result.insert(flag.name.clone(), Value::Bool(true));
                i += 1;
            }
            FlagType::String => {
                i += 1;
                let value = get_next_arg(args, i, flag_name)?;
                result.insert(flag.name.clone(), Value::String(value.clone()));
                i += 1;
            }
            FlagType::Integer => {
                i += 1;
                let value = get_next_arg(args, i, flag_name)?;
                let n: i64 = value.parse().with_context(|| {
                    format!("Flag '{}' expects an integer, got '{}'", flag_name, value)
                })?;
                result.insert(flag.name.clone(), Value::Number(n.into()));
                i += 1;
            }
            FlagType::Number => {
                i += 1;
                let value = get_next_arg(args, i, flag_name)?;
                let n: f64 = value.parse().with_context(|| {
                    format!("Flag '{}' expects a number, got '{}'", flag_name, value)
                })?;
                let num =
                    serde_json::Number::from_f64(n).context("Invalid floating point number")?;
                result.insert(flag.name.clone(), Value::Number(num));
                i += 1;
            }
            FlagType::Array | FlagType::Object => {
                i += 1;
                let value = get_next_arg(args, i, flag_name)?;
                let parsed: Value = serde_json::from_str(value).with_context(|| {
                    format!("Flag '{}' expects valid JSON, got '{}'", flag_name, value)
                })?;
                result.insert(flag.name.clone(), parsed);
                i += 1;
            }
        }
    }

    // Apply defaults for missing flags
    for flag in &tool.flags {
        if !result.contains_key(&flag.name) {
            if let Some(default) = &flag.default {
                let value = match flag.flag_type {
                    FlagType::Boolean => Value::Bool(default == "true"),
                    FlagType::Integer => {
                        if let Ok(n) = default.parse::<i64>() {
                            Value::Number(n.into())
                        } else {
                            Value::String(default.clone())
                        }
                    }
                    FlagType::Number => {
                        if let Ok(n) = default.parse::<f64>() {
                            if let Some(num) = serde_json::Number::from_f64(n) {
                                Value::Number(num)
                            } else {
                                Value::String(default.clone())
                            }
                        } else {
                            Value::String(default.clone())
                        }
                    }
                    FlagType::Array | FlagType::Object => {
                        serde_json::from_str(default).unwrap_or(Value::String(default.clone()))
                    }
                    FlagType::String => Value::String(default.clone()),
                };
                result.insert(flag.name.clone(), value);
            } else if flag.required {
                bail!(
                    "Missing required flag '{}' for command '{}'",
                    flag.flag_name,
                    tool.cli_name
                );
            }
        }
    }

    Ok(result)
}

fn get_next_arg<'a>(args: &'a [String], i: usize, flag_name: &str) -> Result<&'a String> {
    args.get(i)
        .with_context(|| format!("Flag '{}' requires a value", flag_name))
}
