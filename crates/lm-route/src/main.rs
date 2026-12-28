//! `lm-route`: ordnet einen Prompt lokal einem Agenten zu. Es empfiehlt nur und führt nichts aus.

mod matrix;

use clap::{Args, Parser, Subcommand};
use lm_cli::{
    ErrorCode, Failure, InputGuard, InputLanguage, Options, Output, Report, Tool, check_input,
    load_engine, read_text,
};
use lm_core::tasks::classify::{self, Confidence};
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
        /// Include confidence and a brief English explanation
        #[arg(long)]
        explain: bool,
        /// Ignore optional regex fast-path rules and always invoke the model
        #[arg(long)]
        no_fast_path: bool,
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
                    if !route.patterns.is_empty() {
                        let _ = writeln!(text, "  patterns: {}", route.patterns.join(", "));
                    }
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
                explain,
                no_fast_path,
            } => {
                let routes = load(matrix)?;
                let (prompt, language) = read_text(file.as_deref(), input, report)?;
                check_input(&prompt, guard, report)?;
                if !*no_fast_path && let Some(matched) = matrix::match_fast_path(&routes, &prompt) {
                    let reason = format!("matched rule pattern {:?}", matched.pattern);
                    return Ok(route_output(
                        &matched.route.name,
                        &matched.route.agent,
                        "rule",
                        explain.then_some((Confidence::High, reason)),
                    ));
                }
                let engine = load_engine(&self.options, report)?;
                let categories = matrix::categories(&routes);
                let (name, explanation) = if *explain {
                    let result = classify::run_explained(&engine, &prompt, language, &categories)?;
                    (result.category, Some((result.confidence, result.reason)))
                } else {
                    (
                        classify::run(&engine, &prompt, language, &categories)?,
                        None,
                    )
                };
                let agent = routes
                    .iter()
                    .find(|route| route.name == name)
                    .map(|route| route.agent.clone())
                    .ok_or_else(|| Failure::new(ErrorCode::Internal, "route is missing"))?;
                Ok(route_output(&name, &agent, "model", explanation))
            }
        }
    }
}

fn route_output(
    name: &str,
    agent: &str,
    source: &'static str,
    explanation: Option<(Confidence, String)>,
) -> Output {
    match explanation {
        Some((confidence, reason)) => Output {
            text: format!(
                "{agent} ({name}, {}, {source})\n{reason}",
                confidence.as_str()
            ),
            data: json!({
                "route": name,
                "agent": agent,
                "source": source,
                "confidence": confidence,
                "reason": reason,
            }),
        },
        None => Output {
            text: format!("{agent} ({name})"),
            data: json!({ "route": name, "agent": agent, "source": source }),
        },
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
