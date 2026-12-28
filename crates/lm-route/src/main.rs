//! `lm-route`: ordnet einen Prompt lokal einem Agenten zu. Es empfiehlt nur und führt nichts aus.

mod matrix;

use clap::{Args, Parser, Subcommand};
use lm_cli::{
    ErrorCode, Failure, InputGuard, InputLanguage, Options, Output, Report, Tool, check_input,
    load_engine, read_text,
};
use lm_core::tasks::classify;
use matrix::Route;
use serde_json::json;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

/// Assign prompts to an agent locally
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    #[command(flatten)]
    options: Options,
}

#[derive(Args)]
struct MatrixArgs {
    /// Custom routing matrix (TOML)
    #[arg(long, env = "LM_ROUTES", value_name = "FILE")]
    matrix: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Command {
    /// Name the right agent for a prompt
    Route {
        /// File with the prompt, reads stdin if omitted
        file: Option<PathBuf>,
        #[command(flatten)]
        input: InputLanguage,
        #[command(flatten)]
        guard: InputGuard,
        #[command(flatten)]
        matrix: MatrixArgs,
    },
    /// Show the routing matrix, without a model
    Matrix {
        #[command(flatten)]
        matrix: MatrixArgs,
    },
    /// Show hardware, models found, and the selection
    Models,
}

fn main() -> ExitCode {
    lm_cli::main::<Cli>()
}

impl lm_cli::Cli for Cli {
    const TOOL: Tool = Tool {
        name: env!("CARGO_PKG_NAME"),
        version: env!("CARGO_PKG_VERSION"),
    };

    fn options(&self) -> &Options {
        &self.options
    }

    fn command(&self) -> &'static str {
        match self.command {
            Command::Route { .. } => "route",
            Command::Matrix { .. } => "matrix",
            Command::Models => "models",
        }
    }

    fn run(&self, report: &mut Report) -> Result<Output, Failure> {
        match &self.command {
            Command::Models => lm_cli::models(&self.options),
            Command::Matrix { matrix } => {
                let routes = load(matrix)?;
                let mut text = String::new();
                for route in &routes {
                    let _ = writeln!(
                        text,
                        "{:<14} {:<10} {}",
                        route.name, route.agent, route.description
                    );
                }
                Ok(Output {
                    text,
                    data: json!({ "routes": routes }),
                })
            }
            Command::Route {
                file,
                input,
                guard,
                matrix,
            } => {
                let routes = load(matrix)?;
                let (prompt, language) = read_text(file.as_deref(), input, report)?;
                check_input(&prompt, guard, report)?;
                let engine = load_engine(&self.options, report)?;
                let name = classify::run(&engine, &prompt, language, &matrix::categories(&routes))?;
                let agent = routes
                    .iter()
                    .find(|route| route.name == name)
                    .map(|route| route.agent.clone())
                    .ok_or_else(|| Failure::new(ErrorCode::Internal, "route is missing"))?;
                Ok(Output {
                    text: format!("{agent} ({name})"),
                    data: json!({ "route": name, "agent": agent }),
                })
            }
        }
    }
}

fn load(args: &MatrixArgs) -> Result<Vec<Route>, Failure> {
    let Some(path) = &args.matrix else {
        return matrix::parse(matrix::DEFAULT).map_err(|e| Failure::new(ErrorCode::Internal, e));
    };
    let error = |e: String| Failure::new(ErrorCode::Input, format!("{}: {e}", path.display()));
    let text = std::fs::read_to_string(path).map_err(|e| error(e.to_string()))?;
    matrix::parse(&text).map_err(error)
}
