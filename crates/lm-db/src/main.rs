//! `lm-db`: SQLite-Datenbanken lesend untersuchen.

mod ask;
mod database;

use clap::{Parser, Subcommand};
use database::{DbError, Info, Rows};
use lm_cli::{ErrorCode, Failure, LanguageArg, Options, Output, Report, Tool, load_engine};
use serde_json::{Value, json};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Inspect and query SQLite databases read-only
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    #[command(flatten)]
    options: Options,
}

#[derive(Subcommand)]
enum Command {
    /// Show type, size, tables, columns, and indexes, without a model
    Info {
        database: PathBuf,
        /// Compute read-only column statistics (non-null, nulls, distinct, min/max/avg)
        #[arg(long)]
        stats: bool,
        /// Limit column statistics to a single table
        #[arg(long, requires = "stats", value_name = "NAME")]
        table: Option<String>,
    },
    /// Run a SELECT query, without a model
    Query {
        database: PathBuf,
        sql: String,
        /// Maximum number of rows
        #[arg(long, default_value_t = 100)]
        limit: usize,
    },
    /// Translate a question into SQL and run it
    Ask {
        database: PathBuf,
        question: String,
        /// Maximum number of rows
        #[arg(long, default_value_t = 100)]
        limit: usize,
        /// Only show the SQL, do not run it
        #[arg(long)]
        dry_run: bool,
    },
    /// Run a SELECT query and describe the result
    Report {
        database: PathBuf,
        sql: String,
        /// Maximum number of rows
        #[arg(long, default_value_t = 100)]
        limit: usize,
        /// Language of the report
        #[arg(long, default_value_t = LanguageArg::De)]
        to: LanguageArg,
    },
    /// Show hardware, models found, and the selection
    Models,
}

fn main() -> ExitCode {
    lm_cli::main::<Cli>()
}

impl From<DbError> for Failure {
    fn from(error: DbError) -> Self {
        let code = match error {
            DbError::Timeout => ErrorCode::Internal,
            DbError::Sqlite(_)
            | DbError::Io(_)
            | DbError::NotReadOnly
            | DbError::UnknownTable(_) => ErrorCode::Input,
        };
        Self::new(code, format!("database: {error}"))
    }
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
            Command::Info { .. } => "info",
            Command::Query { .. } => "query",
            Command::Ask { .. } => "ask",
            Command::Report { .. } => "report",
            Command::Models => "models",
        }
    }

    fn run(&self, report: &mut Report) -> Result<Output, Failure> {
        match &self.command {
            Command::Models => lm_cli::models(&self.options),
            Command::Info {
                database,
                stats,
                table,
            } => {
                let info = if *stats {
                    database::info_with_stats(database, table.as_deref())?
                } else {
                    database::info(database)?
                };
                Ok(Output {
                    text: render_info(&info),
                    data: json!(info),
                })
            }
            Command::Query {
                database,
                sql,
                limit,
            } => {
                let rows = query(database, sql, *limit, report)?;
                Ok(Output {
                    text: render_rows(&rows),
                    data: data(sql, &rows),
                })
            }
            Command::Ask {
                database,
                question,
                limit,
                dry_run,
            } => self.ask(database, question, *limit, *dry_run, report),
            Command::Report {
                database,
                sql,
                limit,
                to,
            } => {
                let rows = query(database, sql, *limit, report)?;
                let engine = load_engine(&self.options, report)?;
                let result = ask::report(&engine, sql, &rows, (*to).into())?;
                if result.rows_used < rows.rows.len() {
                    report.warnings.push(format!(
                        "the report covers only the first {} of {} rows",
                        result.rows_used,
                        rows.rows.len()
                    ));
                }
                if let Some(warning) = lm_core::verify::warning(&result.unverified_numbers) {
                    report.warnings.push(warning);
                }
                let mut data = data(sql, &rows);
                data["report"] = json!(result.text);
                data["unverified_numbers"] = json!(result.unverified_numbers);
                Ok(Output {
                    text: result.text,
                    data,
                })
            }
        }
    }
}

impl Cli {
    fn ask(
        &self,
        database: &Path,
        question: &str,
        limit: usize,
        dry_run: bool,
        report: &mut Report,
    ) -> Result<Output, Failure> {
        let schema = database::schema(database)?;
        if schema.is_empty() {
            return Err(Failure::new(
                ErrorCode::Input,
                "the database contains no tables",
            ));
        }
        let engine = load_engine(&self.options, report)?;
        let mut sql = ask::to_sql(&engine, &schema, question, None)?;
        if dry_run {
            return Ok(Output {
                data: json!({ "sql": sql }),
                text: sql,
            });
        }
        let rows = match database::query(database, &sql, limit) {
            Ok(rows) => rows,
            // Daran ändert eine neue Abfrage nichts.
            Err(error @ (DbError::Timeout | DbError::Io(_))) => return Err(error.into()),
            Err(error) => {
                let message = error.to_string();
                sql = ask::to_sql(&engine, &schema, question, Some((&sql, &message)))?;
                database::query(database, &sql, limit).map_err(|error| {
                    if matches!(error, DbError::Timeout | DbError::Io(_)) {
                        return error.into();
                    }
                    Failure::new(
                        ErrorCode::Generation,
                        format!("the model found no valid query: {error}\n{sql}"),
                    )
                })?
            }
        };
        warn_if_truncated(&rows, limit, report);
        Ok(Output {
            text: format!("{sql}\n\n{}", render_rows(&rows)),
            data: data(&sql, &rows),
        })
    }
}

fn query(path: &Path, sql: &str, limit: usize, report: &mut Report) -> Result<Rows, Failure> {
    let rows = database::query(path, sql, limit)?;
    warn_if_truncated(&rows, limit, report);
    Ok(rows)
}

fn warn_if_truncated(rows: &Rows, limit: usize, report: &mut Report) {
    if rows.truncated {
        report
            .warnings
            .push(format!("only the first {limit} rows, use --limit for more"));
    }
}

fn data(sql: &str, rows: &Rows) -> Value {
    let mut data = json!(rows);
    data["sql"] = json!(sql);
    data
}

fn render_info(info: &Info) -> String {
    let mut text = format!(
        "SQLite (library {}), {} KiB, {}, journal {}, user_version {}\n",
        info.library_version,
        info.size_bytes / 1024,
        info.encoding,
        info.journal_mode,
        info.user_version
    );
    for table in &info.tables {
        let _ = writeln!(text, "\n{} ({} rows)", table.name, table.rows);
        for column in &table.columns {
            let key = if column.primary_key {
                " (primary key)"
            } else {
                ""
            };
            let _ = writeln!(text, "  {} {}{key}", column.name, column.r#type);
            if let Some(stats) = &column.stats {
                let mut line = format!(
                    "    non_null={}, nulls={}, distinct={}",
                    stats.non_null, stats.nulls, stats.distinct
                );
                if let (Some(min), Some(max), Some(avg)) = (stats.min, stats.max, stats.avg) {
                    let _ = write!(line, ", min={min}, max={max}, avg={avg:.2}");
                }
                let _ = writeln!(text, "{line}");
            }
        }
    }
    for (label, names) in [("Views", &info.views), ("Indexes", &info.indexes)] {
        if !names.is_empty() {
            let _ = writeln!(text, "\n{label}: {}", names.join(", "));
        }
    }
    text
}

/// Tabelle mit ausgerichteten Spalten.
fn render_rows(rows: &Rows) -> String {
    let cell = |value: &Value| match value {
        Value::Null => "NULL".to_owned(),
        Value::String(text) => text.replace(['\n', '\r', '\t'], " "),
        other => other.to_string(),
    };
    let mut lines = vec![rows.columns.clone()];
    lines.extend(rows.rows.iter().map(|row| row.iter().map(cell).collect()));
    let widths: Vec<usize> = (0..rows.columns.len())
        .map(|i| {
            lines
                .iter()
                .map(|l| l[i].chars().count())
                .max()
                .unwrap_or(0)
        })
        .collect();
    let mut text = String::new();
    for (number, line) in lines.iter().enumerate() {
        let cells: Vec<String> = line
            .iter()
            .zip(&widths)
            .map(|(value, &width)| format!("{value:<width$}"))
            .collect();
        let _ = writeln!(text, "{}", cells.join("  ").trim_end());
        if number == 0 {
            let rule: Vec<String> = widths.iter().map(|&width| "-".repeat(width)).collect();
            let _ = writeln!(text, "{}", rule.join("  "));
        }
    }
    text
}
