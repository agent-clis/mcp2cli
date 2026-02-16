# mcp2cli

Converts any MCP server into a CLI. Connects to an MCP server, introspects its tool catalog, and generates a complete CLI where:

- Each tool becomes a subcommand
- Each parameter becomes a flag
- JSON Schema types map to argument types
- Descriptions become help text

Makes MCP servers testable from the terminal, composable in shell scripts, usable in CI pipelines, and debuggable without an agent framework.
