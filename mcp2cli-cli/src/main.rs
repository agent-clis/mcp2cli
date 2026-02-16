mod commands;
mod config;
mod error;
mod generate;
mod mcp;
mod output;
mod types;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "mcp2cli", version, about = "Convert any MCP server into a CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Connect to an MCP server and generate a CLI from its tools
    Init {
        /// MCP server launch command (e.g. "npx -y @modelcontextprotocol/server-everything")
        #[arg(long)]
        source: String,

        /// Name for the generated CLI (derived from source if omitted)
        #[arg(long)]
        name: Option<String>,

        /// Environment variables to pass to the server (KEY=VALUE)
        #[arg(long = "env", value_name = "KEY=VALUE")]
        env: Vec<String>,
    },

    /// Re-introspect a server and regenerate its CLI
    Update {
        /// Name of the server to update
        name: String,
    },

    /// List all configured MCP servers
    List {
        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Remove a server and its generated CLI
    Remove {
        /// Name of the server to remove
        name: String,
    },

    /// Execute a tool on an MCP server (used internally by generated scripts)
    #[command(hide = true, disable_help_flag = true)]
    Exec {
        /// Server name
        server: String,

        /// Tool subcommand name (kebab-case)
        tool: String,

        /// Output as JSON
        #[arg(long)]
        json: bool,

        /// Remaining args passed to the tool
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Init { source, name, env } => {
            commands::init::run(&source, name.as_deref(), &env).await
        }
        Commands::Update { name } => commands::update::run(&name).await,
        Commands::List { json } => commands::list::run(json),
        Commands::Remove { name } => commands::remove::run(&name),
        Commands::Exec {
            server,
            tool,
            json,
            args,
        } => commands::exec::run(&server, &tool, &args, json).await,
    };

    if let Err(e) = result {
        eprintln!("Error: {e:#}");
        std::process::exit(1);
    }
}
