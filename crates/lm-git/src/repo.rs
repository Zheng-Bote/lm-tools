//! Aufrufe von `git` und `gh`.

use lm_cli::{ErrorCode, Failure};
use std::io::Write as _;
use std::process::{Command, Stdio};

/// Erzeugte Dateien, die eine Beschreibung nur verwässern.
const EXCLUDED: [&str; 4] = [
    ":(exclude,glob)**/*.lock",
    ":(exclude,glob)**/package-lock.json",
    ":(exclude,glob)**/pnpm-lock.yaml",
    ":(exclude,glob)**/*.min.js",
];

fn external(message: impl std::fmt::Display) -> Failure {
    Failure::new(ErrorCode::External, message)
}

fn run(program: &str, args: &[&str], input: Option<&str>) -> Result<String, Failure> {
    let failed = |e: std::io::Error| external(format!("{program}: {e}"));
    let mut child = Command::new(program)
        .args(args)
        // Niemals auf eine Eingabe warten, die niemand sieht.
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GH_PROMPT_DISABLED", "1")
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(failed)?;
    if let (Some(input), Some(mut stdin)) = (input, child.stdin.take()) {
        // Beendet sich das Programm vorher, sagt sein Exit-Code mehr als dieser Fehler.
        let _ = stdin.write_all(input.as_bytes());
    }
    let output = child.wait_with_output().map_err(failed)?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout)
            .trim_end()
            .to_owned())
    } else {
        let command = args.first().copied().unwrap_or_default();
        let message = String::from_utf8_lossy(&output.stderr);
        Err(external(format!("{program} {command}: {}", message.trim())))
    }
}

pub fn git(args: &[&str]) -> Result<String, Failure> {
    run("git", args, None)
}

pub fn gh(args: &[&str], input: &str) -> Result<String, Failure> {
    run("gh", args, Some(input))
}

/// Was verglichen wird.
pub enum Range {
    /// Vorgemerkte Änderungen.
    Staged,
    /// Alle nicht committeten Änderungen an versionierten Dateien.
    WorkingTree,
    /// Commits seit der Abzweigung von diesem Commit.
    Since(String),
}

impl Range {
    /// `base` wird aufgelöst, damit es nicht als Option von git gelten kann.
    pub fn since(base: &str) -> Result<Self, Failure> {
        let commit = format!("{base}^{{commit}}");
        git(&[
            "rev-parse",
            "--verify",
            "--quiet",
            "--end-of-options",
            &commit,
        ])
        .map(Self::Since)
        .map_err(|_| Failure::new(ErrorCode::Input, format!("{base:?} ist kein Commit")))
    }

    fn argument(&self) -> String {
        match self {
            Self::Staged => "--cached".to_owned(),
            Self::WorkingTree => "HEAD".to_owned(),
            Self::Since(commit) => format!("{commit}...HEAD"),
        }
    }
}

pub struct Diff {
    pub text: String,
    /// Alle geänderten Dateien, auch die nicht im Text enthaltenen.
    pub files: Vec<String>,
}

pub fn diff(range: &Range) -> Result<Diff, Failure> {
    let argument = range.argument();
    let base = ["diff", "--no-color", "--no-ext-diff", "--no-textconv"];
    let names = git(&[&base[..], &["--name-only", &argument, "--"]].concat())?;
    let files: Vec<String> = names.lines().map(str::to_owned).collect();
    if files.is_empty() {
        return Err(Failure::new(ErrorCode::Input, "keine Änderungen vorhanden"));
    }
    let text = git(&[&base[..], &[&argument, "--", ":/"], &EXCLUDED[..]].concat())?;
    Ok(Diff {
        // Sind nur ausgeschlossene Dateien betroffen, genügen ihre Namen.
        text: if text.is_empty() { names } else { text },
        files,
    })
}

/// Der ausgecheckte Branch.
pub fn current_branch() -> Result<String, Failure> {
    git(&["symbolic-ref", "--quiet", "--short", "HEAD"])
        .map_err(|_| Failure::new(ErrorCode::Input, "kein Branch ausgecheckt"))
}

/// Name des Hauptbranches, ohne `origin/`.
pub fn default_branch() -> Result<String, Failure> {
    if let Ok(head) = git(&[
        "symbolic-ref",
        "--quiet",
        "--short",
        "refs/remotes/origin/HEAD",
    ]) {
        return Ok(head.strip_prefix("origin/").unwrap_or(&head).to_owned());
    }
    ["main", "master"]
        .into_iter()
        .find(|name| {
            [
                format!("refs/heads/{name}"),
                format!("refs/remotes/origin/{name}"),
            ]
            .iter()
            .any(|r| git(&["show-ref", "--verify", "--quiet", r]).is_ok())
        })
        .map(str::to_owned)
        .ok_or_else(|| {
            Failure::new(
                ErrorCode::Input,
                "Hauptbranch nicht gefunden, mit `git remote set-head origin --auto` festlegen",
            )
        })
}

/// Prüft den Namen, bevor er als Argument an git geht.
pub fn check_branch_name(name: &str) -> Result<(), Failure> {
    if name.starts_with('-') || git(&["check-ref-format", "--branch", name]).is_err() {
        return Err(Failure::new(
            ErrorCode::Usage,
            format!("{name:?} ist kein gültiger Branchname"),
        ));
    }
    Ok(())
}
