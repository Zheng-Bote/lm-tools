//! `lm-git`: Änderungen beschreiben, Issues und Pull Requests verwalten.
//!
//! Auf GitHub schreibt das Werkzeug nur mit `--create`, `--update` oder `push`.

mod draft;
mod repo;

use clap::{Args, Parser, Subcommand};
use draft::{Draft, Kind};
use lm_cli::{
    ErrorCode, Failure, InputGuard, InputLanguage, LanguageArg, Options, Output, Report, Tool,
    check_input, load_engine, read_text,
};
use lm_core::tasks::summarize;
use repo::{Range, check_branch_name, current_branch, default_branch, gh, git};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::ExitCode;

/// Describe changes and manage issues and pull requests with git and gh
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
    /// Create the draft on GitHub
    #[arg(long, conflicts_with = "update")]
    create: bool,
    /// Replace title and body of this number on GitHub
    #[arg(long, value_name = "NUMBER")]
    update: Option<u64>,
}

#[derive(Subcommand)]
enum Command {
    /// Summarize changes, by default all uncommitted ones
    Diff {
        /// Only staged changes
        #[arg(long, conflicts_with = "base")]
        staged: bool,
        /// Commits since branching off from this branch or commit
        #[arg(long)]
        base: Option<String>,
        /// Language of the summary
        #[arg(long, default_value_t = LanguageArg::De)]
        to: LanguageArg,
    },
    /// Draft a commit message for the staged changes
    CommitMessage {
        /// Language of the message
        #[arg(long, default_value_t = LanguageArg::De)]
        to: LanguageArg,
    },
    /// Draft a pull request for the current branch
    Pr {
        #[command(flatten)]
        publish: Publish,
        /// Target branch, by default the main branch
        #[arg(long)]
        base: Option<String>,
        /// Create as a draft
        #[arg(long, requires = "create")]
        draft: bool,
        /// Language of the text
        #[arg(long, default_value_t = LanguageArg::De)]
        to: LanguageArg,
    },
    /// Draft an issue from notes
    Issue {
        /// File with notes, reads stdin if omitted
        file: Option<PathBuf>,
        #[command(flatten)]
        input: InputLanguage,
        #[command(flatten)]
        guard: InputGuard,
        #[command(flatten)]
        publish: Publish,
        /// Language of the text
        #[arg(long, default_value_t = LanguageArg::De)]
        to: LanguageArg,
    },
    /// Create and check out a branch, without a model
    BranchCreate { name: String },
    /// Delete a local branch that is already merged, without a model
    BranchDelete { name: String },
    /// Push the current branch to origin, without a model
    Push {
        /// Also push the main branch
        #[arg(long)]
        allow_default: bool,
    },
    /// Pull new commits, fast-forward only, without a model
    Pull,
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
            Command::Issue {
                file,
                input,
                guard,
                publish,
                to,
            } => {
                let (notes, _) = read_text(file.as_deref(), input, report)?;
                check_input(&notes, guard, report)?;
                let engine = load_engine(&self.options, report)?;
                let draft = draft::write(&engine, Kind::Issue, &notes, (*to).into())?;
                let url = send("issue", publish, &draft, &[])?;
                Ok(output(&draft, url))
            }
            Command::BranchCreate { name } => {
                check_branch_name(name)?;
                git(&["switch", "--create", name])?;
                Ok(done(format!("{name} created"), json!({ "branch": name })))
            }
            Command::BranchDelete { name } => {
                check_branch_name(name)?;
                // Ohne erkennbaren Hauptbranch schützt `--delete`: Es löscht nur Zusammengeführtes.
                if default_branch().is_ok_and(|default| default == *name) {
                    return Err(Failure::new(
                        ErrorCode::Usage,
                        "the main branch is not deleted",
                    ));
                }
                git(&["branch", "--delete", name])?;
                Ok(done(format!("{name} deleted"), json!({ "branch": name })))
            }
            Command::Push { allow_default } => {
                let branch = current_branch()?;
                // Unbekannter Hauptbranch: lieber nachfragen als versehentlich pushen.
                if !allow_default && default_branch()? == branch {
                    return Err(Failure::new(
                        ErrorCode::Usage,
                        format!("{branch} is the main branch, use --allow-default to push it"),
                    ));
                }
                git(&["push", "--set-upstream", "origin", &branch])?;
                Ok(done(
                    format!("{branch} pushed to origin"),
                    json!({ "branch": branch, "commit": git(&["rev-parse", "HEAD"])? }),
                ))
            }
            Command::Pull => {
                let before = git(&["rev-parse", "HEAD"])?;
                git(&["pull", "--ff-only"])?;
                let after = git(&["rev-parse", "HEAD"])?;
                let text = if before == after {
                    "already up to date".to_owned()
                } else {
                    format!("updated to {after}")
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
                    format!("{head} is itself the target branch"),
                ));
            }
            let pushed = git(&["rev-parse", "--verify", "--quiet", "@{upstream}"]).ok();
            if pushed != Some(git(&["rev-parse", "HEAD"])?) {
                return Err(Failure::new(
                    ErrorCode::Input,
                    "the branch is not fully pushed, run lm-git push first",
                ));
            }
        }
        let range = Range::since(&format!("origin/{base}")).or_else(|_| Range::since(&base))?;
        let Range::Since(commit) = &range else {
            return Err(Failure::new(ErrorCode::Internal, "no base to compare with"));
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
