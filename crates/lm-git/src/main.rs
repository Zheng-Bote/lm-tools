//! `lm-git`: Änderungen beschreiben, Issues und Pull Requests verwalten.
//!
//! Auf GitHub schreibt das Werkzeug nur mit `--create`, `--update` oder `push`.

mod draft;
mod repo;

use clap::{Args, Parser, Subcommand};
use draft::{Draft, Kind};
use lm_cli::{
    ErrorCode, Failure, LanguageArg, Options, Output, Report, Tool, load_engine, read_text,
};
use lm_core::tasks::summarize;
use repo::{Range, check_branch_name, current_branch, default_branch, gh, git};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::ExitCode;

/// Änderungen beschreiben, Issues und Pull Requests mit git und gh verwalten
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    #[command(flatten)]
    options: Options,
}

#[derive(Args)]
struct Publish {
    /// Entwurf auf GitHub anlegen
    #[arg(long, conflicts_with = "update")]
    create: bool,
    /// Titel und Text dieser Nummer auf GitHub ersetzen
    #[arg(long, value_name = "NUMMER")]
    update: Option<u64>,
}

#[derive(Subcommand)]
enum Command {
    /// Änderungen zusammenfassen, ohne Angabe alle nicht committeten
    Diff {
        /// Nur vorgemerkte Änderungen
        #[arg(long, conflicts_with = "base")]
        staged: bool,
        /// Commits seit der Abzweigung von diesem Branch oder Commit
        #[arg(long)]
        base: Option<String>,
        /// Sprache der Zusammenfassung
        #[arg(long, default_value_t = LanguageArg::De)]
        to: LanguageArg,
    },
    /// Commit-Nachricht für die vorgemerkten Änderungen entwerfen
    CommitMessage {
        /// Sprache der Nachricht
        #[arg(long, default_value_t = LanguageArg::De)]
        to: LanguageArg,
    },
    /// Pull Request für den aktuellen Branch entwerfen
    Pr {
        #[command(flatten)]
        publish: Publish,
        /// Zielbranch, ohne Angabe der Hauptbranch
        #[arg(long)]
        base: Option<String>,
        /// Als Entwurf (Draft) anlegen
        #[arg(long, requires = "create")]
        draft: bool,
        /// Sprache des Textes
        #[arg(long, default_value_t = LanguageArg::De)]
        to: LanguageArg,
    },
    /// Issue aus Notizen entwerfen
    Issue {
        /// Datei mit Notizen, ohne Angabe wird stdin gelesen
        file: Option<PathBuf>,
        #[command(flatten)]
        publish: Publish,
        /// Sprache des Textes
        #[arg(long, default_value_t = LanguageArg::De)]
        to: LanguageArg,
    },
    /// Branch anlegen und auschecken, ohne Modell
    BranchCreate { name: String },
    /// Lokalen, bereits zusammengeführten Branch löschen, ohne Modell
    BranchDelete { name: String },
    /// Aktuellen Branch nach origin pushen, ohne Modell
    Push {
        /// Auch den Hauptbranch pushen
        #[arg(long)]
        allow_default: bool,
    },
    /// Neue Commits holen, nur als Fast-Forward, ohne Modell
    Pull,
    /// Hardware, gefundene Modelle und Auswahl anzeigen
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
            Command::Diff { .. } => "diff",
            Command::CommitMessage { .. } => "commit-message",
            Command::Pr { .. } => "pr",
            Command::Issue { .. } => "issue",
            Command::BranchCreate { .. } => "branch-create",
            Command::BranchDelete { .. } => "branch-delete",
            Command::Push { .. } => "push",
            Command::Pull => "pull",
            Command::Models => "models",
        }
    }

    fn run(&self, report: &mut Report) -> Result<Output, Failure> {
        match &self.command {
            Command::Models => lm_cli::models(&self.options),
            Command::Diff { staged, base, to } => {
                let range = match base {
                    Some(base) => Range::since(base)?,
                    None if *staged => Range::Staged,
                    None => Range::WorkingTree,
                };
                let diff = repo::diff(&range)?;
                let engine = load_engine(&self.options, report)?;
                let summary = summarize::run(&engine, &diff.text, (*to).into())?;
                Ok(Output {
                    data: json!({ "summary": summary, "files": diff.files }),
                    text: summary,
                })
            }
            Command::CommitMessage { to } => {
                let diff = repo::diff(&Range::Staged)?;
                let engine = load_engine(&self.options, report)?;
                let draft = draft::write(&engine, Kind::CommitMessage, &diff.text, (*to).into())?;
                Ok(output(&draft, None))
            }
            Command::Pr {
                publish,
                base,
                draft,
                to,
            } => self.pull_request(publish, base.as_deref(), *draft, *to, report),
            Command::Issue { file, publish, to } => {
                let (notes, _) = read_text(file.as_deref(), &self.options, report)?;
                let engine = load_engine(&self.options, report)?;
                let draft = draft::write(&engine, Kind::Issue, &notes, (*to).into())?;
                let url = send("issue", publish, &draft, &[])?;
                Ok(output(&draft, url))
            }
            Command::BranchCreate { name } => {
                check_branch_name(name)?;
                git(&["switch", "--create", name])?;
                Ok(done(format!("{name} angelegt"), json!({ "branch": name })))
            }
            Command::BranchDelete { name } => {
                check_branch_name(name)?;
                // Ohne erkennbaren Hauptbranch schützt `--delete`: Es löscht nur Zusammengeführtes.
                if default_branch().is_ok_and(|default| default == *name) {
                    return Err(Failure::new(
                        ErrorCode::Usage,
                        "der Hauptbranch wird nicht gelöscht",
                    ));
                }
                git(&["branch", "--delete", name])?;
                Ok(done(format!("{name} gelöscht"), json!({ "branch": name })))
            }
            Command::Push { allow_default } => {
                let branch = current_branch()?;
                // Unbekannter Hauptbranch: lieber nachfragen als versehentlich pushen.
                if !allow_default && default_branch()? == branch {
                    return Err(Failure::new(
                        ErrorCode::Usage,
                        format!("{branch} ist der Hauptbranch, dafür --allow-default angeben"),
                    ));
                }
                git(&["push", "--set-upstream", "origin", &branch])?;
                Ok(done(
                    format!("{branch} nach origin gepusht"),
                    json!({ "branch": branch, "commit": git(&["rev-parse", "HEAD"])? }),
                ))
            }
            Command::Pull => {
                let before = git(&["rev-parse", "HEAD"])?;
                git(&["pull", "--ff-only"])?;
                let after = git(&["rev-parse", "HEAD"])?;
                let text = if before == after {
                    "bereits aktuell".to_owned()
                } else {
                    format!("aktualisiert auf {after}")
                };
                Ok(done(text, json!({ "before": before, "after": after })))
            }
        }
    }
}

impl Cli {
    fn pull_request(
        &self,
        publish: &Publish,
        base: Option<&str>,
        as_draft: bool,
        to: LanguageArg,
        report: &mut Report,
    ) -> Result<Output, Failure> {
        let base = match base {
            Some(base) => base.strip_prefix("origin/").unwrap_or(base).to_owned(),
            None => default_branch()?,
        };
        check_branch_name(&base)?;
        let head = current_branch()?;
        if publish.create {
            // Vor der Texterzeugung prüfen, sonst wartet man umsonst.
            if head == base {
                return Err(Failure::new(
                    ErrorCode::Input,
                    format!("{head} ist selbst der Zielbranch"),
                ));
            }
            let pushed = git(&["rev-parse", "--verify", "--quiet", "@{upstream}"]).ok();
            if pushed != Some(git(&["rev-parse", "HEAD"])?) {
                return Err(Failure::new(
                    ErrorCode::Input,
                    "der Branch ist nicht vollständig gepusht, zuerst lm-git push ausführen",
                ));
            }
        }
        let range = Range::since(&format!("origin/{base}")).or_else(|_| Range::since(&base))?;
        let Range::Since(commit) = &range else {
            return Err(Failure::new(ErrorCode::Internal, "Vergleichsbasis fehlt"));
        };
        let commits = git(&["log", "--format=- %s", &format!("{commit}..HEAD"), "--"])?;
        let source = format!("Commits:\n{commits}\n\nDiff:\n{}", repo::diff(&range)?.text);

        let engine = load_engine(&self.options, report)?;
        let draft = draft::write(&engine, Kind::PullRequest, &source, to.into())?;
        let mut extra = Vec::new();
        if publish.create {
            extra.extend(["--base", &base, "--head", &head]);
            if as_draft {
                extra.push("--draft");
            }
        }
        let url = send("pr", publish, &draft, &extra)?;
        Ok(output(&draft, url))
    }
}

/// Überträgt den Entwurf nach GitHub, falls verlangt, und liefert die Adresse.
fn send(
    kind: &str,
    publish: &Publish,
    draft: &Draft,
    extra: &[&str],
) -> Result<Option<String>, Failure> {
    let number = publish.update.map(|n| n.to_string());
    let mut args = match (&number, publish.create) {
        (Some(number), _) => vec![kind, "edit", number],
        (None, true) => vec![kind, "create"],
        (None, false) => return Ok(None),
    };
    args.extend(["--title", &draft.title, "--body-file", "-"]);
    args.extend(extra);
    gh(&args, &draft.body).map(Some)
}

fn output(draft: &Draft, url: Option<String>) -> Output {
    let mut text = draft.title.clone();
    if !draft.body.is_empty() {
        text.push_str("\n\n");
        text.push_str(&draft.body);
    }
    if let Some(url) = &url {
        text.push_str("\n\n");
        text.push_str(url);
    }
    let mut data = json!(draft);
    data["url"] = json!(url);
    Output { text, data }
}

fn done(text: String, data: Value) -> Output {
    Output { text, data }
}
