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

/// SQLite-Datenbanken lesend untersuchen und abfragen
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
    /// Typ, Größe, Tabellen, Spalten und Indizes anzeigen, ohne Modell
    Info { database: PathBuf },
    /// SELECT-Abfrage ausführen, ohne Modell
    Query {
        database: PathBuf,
        sql: String,
        /// Höchstzahl der Zeilen
        #[arg(long, default_value_t = 100)]
        limit: usize,
    },
    /// Frage in Alltagssprache in SQL übersetzen und ausführen
    Ask {
        database: PathBuf,
        question: String,
        /// Höchstzahl der Zeilen
        #[arg(long, default_value_t = 100)]
        limit: usize,
        /// SQL nur anzeigen, nicht ausführen
        #[arg(long)]
        dry_run: bool,
    },
    /// SELECT-Abfrage ausführen und das Ergebnis beschreiben
    Report {
        database: PathBuf,
        sql: String,
        /// Höchstzahl der Zeilen
        #[arg(long, default_value_t = 100)]
        limit: usize,
        /// Sprache des Berichts
        #[arg(long, default_value_t = LanguageArg::De)]
        to: LanguageArg,
    },
    /// Hardware, gefundene Modelle und Auswahl anzeigen
    Models,
}

fn main() -> ExitCode {
    lm_cli::main::<Cli>()
}

impl From<DbError> for Failure {
    fn from(error: DbError) -> Self {
        let code = match error {
            DbError::Timeout => ErrorCode::Internal,
            DbError::Sqlite(_) | DbError::Io(_) | DbError::NotReadOnly => ErrorCode::Input,
        };
        Self::new(code, format!("Datenbank: {error}"))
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
            Command::Info { database } => {
                let info = database::info(database)?;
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
                        "der Bericht berücksichtigt nur die ersten {} von {} Zeilen",
                        result.rows_used,
                        rows.rows.len()
                    ));
                }
                let mut data = data(sql, &rows);
                data["report"] = json!(result.text);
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
                "die Datenbank enthält keine Tabellen",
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
                        format!("das Modell fand keine gültige Abfrage: {error}\n{sql}"),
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
            .push(format!("nur die ersten {limit} Zeilen, mehr mit --limit"));
    }
}

fn data(sql: &str, rows: &Rows) -> Value {
    let mut data = json!(rows);
    data["sql"] = json!(sql);
    data
}

fn render_info(info: &Info) -> String {
    let mut text = format!(
        "SQLite (Bibliothek {}), {} KiB, {}, Journal {}, user_version {}\n",
        info.library_version,
        info.size_bytes / 1024,
        info.encoding,
        info.journal_mode,
        info.user_version
    );
    for table in &info.tables {
        let _ = writeln!(text, "\n{} ({} Zeilen)", table.name, table.rows);
        for column in &table.columns {
            let key = if column.primary_key {
                " (Primärschlüssel)"
            } else {
                ""
            };
            let _ = writeln!(text, "  {} {}{key}", column.name, column.r#type);
        }
    }
    for (label, names) in [("Views", &info.views), ("Indizes", &info.indexes)] {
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
