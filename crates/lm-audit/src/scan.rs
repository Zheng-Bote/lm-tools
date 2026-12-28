//! Phase 1: Deterministischer, lesender Zeilenscanner mit sicherem `std::fs`-Traversal.

use crate::policy::{Rule, Severity};
use serde::Serialize;
use std::fs::{self, File};
use std::io::Read as _;
use std::path::{Path, PathBuf};

/// Maximale Dateigröße für den Scan (2 MiB).
pub const MAX_FILE_BYTES: usize = 2 * 1024 * 1024;
const MAX_DEPTH: usize = 32;
const BINARY_PROBE_BYTES: usize = 8 * 1024;
const MAX_EXCERPT_CHARS: usize = 200;
const SKIP_DIRS: &[&str] = &[".git", "target", "node_modules", ".sbom"];

#[derive(Debug, Clone, Serialize)]
pub struct Finding {
    pub rule_id: String,
    pub severity: Severity,
    pub file: String,
    pub line: usize,
    pub excerpt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
}

#[derive(Debug, Default, Clone, Serialize)]
pub struct BySeverity {
    pub critical: usize,
    pub high: usize,
    pub medium: usize,
    pub low: usize,
}

#[derive(Debug, Default, Clone, Serialize)]
pub struct Summary {
    pub files_scanned: usize,
    pub total: usize,
    pub by_severity: BySeverity,
}

impl Summary {
    pub fn from_findings(files_scanned: usize, findings: &[Finding]) -> Self {
        let mut by_severity = BySeverity::default();
        for finding in findings {
            match finding.severity {
                Severity::Critical => by_severity.critical += 1,
                Severity::High => by_severity.high += 1,
                Severity::Medium => by_severity.medium += 1,
                Severity::Low => by_severity.low += 1,
            }
        }
        Self {
            files_scanned,
            total: findings.len(),
            by_severity,
        }
    }
}

#[derive(Debug, Default)]
pub struct ScanReport {
    pub findings: Vec<Finding>,
    pub files_scanned: usize,
    pub warnings: Vec<String>,
}

/// Durchsucht einen einzelnen Text (z. B. von `stdin`) zeilenweise gegen alle Regeln.
pub fn scan_text(label: &str, text: &str, rules: &[Rule], min_severity: Severity) -> ScanReport {
    let mut findings = Vec::new();
    scan_lines(label, text, rules, min_severity, &mut findings);
    sort_findings(&mut findings);
    ScanReport {
        findings,
        files_scanned: 1,
        warnings: Vec::new(),
    }
}

/// Durchsucht Dateien und Verzeichnisse rekursiv ohne Symlinks zu folgen.
pub fn scan_paths(
    paths: &[PathBuf],
    rules: &[Rule],
    min_severity: Severity,
) -> Result<ScanReport, String> {
    let mut report = ScanReport::default();
    for path in paths {
        let meta = fs::symlink_metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
        if meta.file_type().is_symlink() {
            report
                .warnings
                .push(format!("{}: symlink skipped", path.display()));
            continue;
        }
        if meta.is_file() {
            scan_file(path, rules, min_severity, &mut report)?;
        } else if meta.is_dir() {
            walk_dir(path, 0, rules, min_severity, &mut report)?;
        }
    }
    sort_findings(&mut report.findings);
    Ok(report)
}

fn walk_dir(
    dir: &Path,
    depth: usize,
    rules: &[Rule],
    min_severity: Severity,
    report: &mut ScanReport,
) -> Result<(), String> {
    if depth >= MAX_DEPTH {
        report.warnings.push(format!(
            "{}: maximum directory depth ({MAX_DEPTH}) reached, skipped",
            dir.display()
        ));
        return Ok(());
    }
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .into_iter()
        .map(|entry| entry.path())
        .collect();
    entries.sort();

    for path in entries {
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            let skip = path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|name| SKIP_DIRS.contains(&name));
            if !skip {
                walk_dir(&path, depth + 1, rules, min_severity, report)?;
            }
        } else if meta.is_file() {
            scan_file(&path, rules, min_severity, report)?;
        }
    }
    Ok(())
}

fn scan_file(
    path: &Path,
    rules: &[Rule],
    min_severity: Severity,
    report: &mut ScanReport,
) -> Result<(), String> {
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut bytes = Vec::new();
    file.take(
        u64::try_from(MAX_FILE_BYTES)
            .unwrap_or(u64::MAX)
            .saturating_add(1),
    )
    .read_to_end(&mut bytes)
    .map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.len() > MAX_FILE_BYTES {
        report.warnings.push(format!(
            "{}: exceeds {} bytes, skipped",
            path.display(),
            MAX_FILE_BYTES
        ));
        return Ok(());
    }
    let probe = &bytes[..bytes.len().min(BINARY_PROBE_BYTES)];
    if probe.contains(&0) {
        return Ok(());
    }
    let text = String::from_utf8_lossy(&bytes);
    let label = path.display().to_string();
    scan_lines(&label, &text, rules, min_severity, &mut report.findings);
    report.files_scanned += 1;
    Ok(())
}

fn scan_lines(
    label: &str,
    text: &str,
    rules: &[Rule],
    min_severity: Severity,
    findings: &mut Vec<Finding>,
) {
    let active: Vec<&Rule> = rules
        .iter()
        .filter(|rule| rule.severity.meets(min_severity))
        .collect();
    for (idx, line) in text.lines().enumerate() {
        for rule in &active {
            if rule.matches_line(line) {
                let excerpt: String = line.trim().chars().take(MAX_EXCERPT_CHARS).collect();
                findings.push(Finding {
                    rule_id: rule.id.clone(),
                    severity: rule.severity,
                    file: label.to_owned(),
                    line: idx + 1,
                    excerpt,
                    reference: rule.reference.clone(),
                    hint: rule.hint.clone(),
                });
            }
        }
    }
}

fn sort_findings(findings: &mut [Finding]) {
    findings.sort_by(|a, b| {
        a.severity
            .cmp(&b.severity)
            .then_with(|| a.file.cmp(&b.file))
            .then_with(|| a.line.cmp(&b.line))
            .then_with(|| a.rule_id.cmp(&b.rule_id))
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::policy;

    #[test]
    fn scans_directories_skips_binaries_oversized_and_mitigated_lines() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        fs::create_dir(&src).unwrap();
        fs::write(
            src.join("app.py"),
            "digest = hashlib.md5(pw)\n\
             safe = hashlib.sha256(pw) # replaces md5\n\
             url = 'http://api.internal/pay'\n\
             local = 'http://localhost:8080'\n\
             logger.info(f'card_number={card_number}')\n",
        )
        .unwrap();
        fs::write(src.join("bin.dat"), b"\x00\x01md5\x00").unwrap();
        fs::write(src.join("huge.txt"), vec![b'a'; MAX_FILE_BYTES + 10]).unwrap();
        let target_dir = dir.path().join("target");
        fs::create_dir(&target_dir).unwrap();
        fs::write(target_dir.join("ignored.py"), "hashlib.md5(x)\n").unwrap();

        let rules = policy::parse(policy::DEFAULT).unwrap();
        let report = scan_paths(&[dir.path().to_path_buf()], &rules, Severity::Low).unwrap();
        assert_eq!(report.files_scanned, 1);
        assert_eq!(report.warnings.len(), 1);
        let ids: Vec<&str> = report.findings.iter().map(|f| f.rule_id.as_str()).collect();
        assert_eq!(
            ids,
            vec!["SEC-WEAK-HASH", "SEC-SENSITIVE-LOG", "SEC-INSECURE-HTTP"]
        );

        // `--min-severity high` blendet `medium` aus.
        let high_only = scan_paths(&[dir.path().to_path_buf()], &rules, Severity::High).unwrap();
        assert_eq!(high_only.findings.len(), 2);
    }
}
