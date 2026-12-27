//! Prüft das fertige Programm. Die Referenz-SVGs in `fixtures/` stammen von der
//! Python-Version aus agent-kit und dürfen nicht mit diesem Programm neu erzeugt werden.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PLAN: &str = "# title: Testplan\n2026-01-05 | 1w | Planung | focal\n";

fn run(args: &[&str], input: &str) -> std::io::Result<Output> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_diagram-gen"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        // Bei falschen Optionen endet das Programm, ohne die Eingabe zu lesen.
        let _ = stdin.write_all(input.as_bytes());
    }
    child.wait_with_output()
}

#[test]
fn svgs_sind_byteidentisch_mit_der_python_version() -> TestResult {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut compared = 0;
    for entry in fs::read_dir(fixtures)? {
        let input = entry?.path();
        if input
            .extension()
            .is_some_and(|extension| extension == "svg")
        {
            continue;
        }
        let output = run(&["--stdin", "--stdout"], &fs::read_to_string(&input)?)?;
        let expected = fs::read_to_string(input.with_extension("svg"))?;
        assert_eq!(output.status.code(), Some(0), "{}", input.display());
        assert_eq!(
            String::from_utf8(output.stdout)?,
            expected,
            "{}",
            input.display()
        );
        compared += 1;
    }
    assert_eq!(compared, 5);
    Ok(())
}

#[test]
fn schreibt_prueft_und_meldet_abweichungen() -> TestResult {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("docs/plan.svg");
    let out = path.to_str().ok_or("Pfad ist kein UTF-8")?;
    let write = ["--stdin", "--type", "gantt", "--out", out, "--json"];
    let check = [&write[..], &["--check"]].concat();
    let json = |status: &str| {
        format!("{{\n  \"file\": \"{out}\",\n  \"type\": \"gantt\",\n{status}\n}}\n")
    };

    let missing = run(&check, PLAN)?;
    assert_eq!(missing.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(missing.stdout)?,
        json("  \"status\": \"drift\",\n  \"reason\": \"missing\"")
    );
    assert!(!path.exists());

    let written = run(&write, PLAN)?;
    assert_eq!(written.status.code(), Some(0));
    let bytes = fs::metadata(&path)?.len();
    assert_eq!(
        String::from_utf8(written.stdout)?,
        json(&format!("  \"status\": \"written\",\n  \"bytes\": {bytes}"))
    );

    // Von Git umgewandelte Zeilenenden sind keine Abweichung.
    fs::write(&path, fs::read_to_string(&path)?.replace('\n', "\r\n"))?;
    let ok = run(&check, PLAN)?;
    assert_eq!(ok.status.code(), Some(0));
    assert_eq!(String::from_utf8(ok.stdout)?, json("  \"status\": \"ok\""));

    let drift = run(&check, &format!("{PLAN}2026-01-13 | 2d | Nachlauf\n"))?;
    assert_eq!(drift.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(drift.stdout)?,
        json("  \"status\": \"drift\",\n  \"reason\": \"outdated\"")
    );

    let leftovers = fs::read_dir(dir.path().join("docs"))?.count();
    assert_eq!(leftovers, 1);
    Ok(())
}

#[test]
fn zeilenumbruch_im_text_ist_keine_abweichung() -> TestResult {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("plan.svg");
    let out = path.to_str().ok_or("Pfad ist kein UTF-8")?;
    let input =
        r#"{"type":"gantt","tasks":[{"start":"2026-01-01","duration":"1d","text":"a\r\nb\rc"}]}"#;
    assert_eq!(run(&["--stdin", "-o", out], input)?.status.code(), Some(0));
    let check = ["--stdin", "-o", out, "--check"];
    assert_eq!(run(&check, input)?.status.code(), Some(0));

    fs::write(&path, b"\xff")?;
    assert_eq!(run(&check, input)?.status.code(), Some(1));
    Ok(())
}

#[test]
fn ungueltige_eingaben_enden_mit_2_und_schreiben_nichts() -> TestResult {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("bad.svg");
    let out = path.to_str().ok_or("Pfad ist kein UTF-8")?;
    for (input, message) in [
        ("", "input is empty"),
        ("2026-01-01 | 1d | X\n", "diagram type is missing"),
        ("# type: gantt\n", "non-empty list 'tasks'"),
        ("# type: gantt\n2026-13-01 | 2w | X\n", "invalid ISO date"),
        ("# type: gantt\n2026-01-01 | 2y | X\n", "invalid duration"),
        (
            "# type: gantt\n2026-01-01 | 9999999d | X\n",
            "after the year",
        ),
        (
            "# type: gantt\n2026-01-01 | 1d | X | milestone\n",
            "must have the duration 0d",
        ),
        ("\n\n# type: gantt\n2026-01-01 | 1d\n", "line 4: expected"),
        (
            "# type: gantt\n2026-01-01 | 1d | X | urgent\n",
            "unknown flag 'urgent'",
        ),
        (
            "# type: swimlane\n# lanes: A\nB | s1 | X\n",
            "unknown lane 'B'",
        ),
        (
            "# type: swimlane\nA | s1 | X\nA | s1 | Y\n",
            "duplicate step id",
        ),
        (
            "# type: swimlane\nA | s1 | X | -> s9\n",
            "unknown target 's9'",
        ),
        ("# type: swimlane\nA | s1 | X | -> s1\n", "cycle"),
        (
            "# type: swimlane\nA | s1 | X | -> s2\nA | s2 | Y | -> s1\n",
            "cycle",
        ),
        ("{\"type\": \"gantt\",", "invalid JSON"),
        (
            "# type: gantt\n2026-01-01 | 1d | a\u{1}b\n",
            "U+0001 is not allowed",
        ),
        (
            "# type: gantt\n2026-01-01 | 1d | a\u{ffff}b\n",
            "U+FFFF is not allowed",
        ),
        ("{\"type\": \"gantt\", \"tasks\": [1]}", "must be an object"),
    ] {
        let output = run(&["--stdin", "--out", out], input)?;
        let stderr = String::from_utf8(output.stderr)?;
        assert_eq!(output.status.code(), Some(2), "{input}");
        assert!(stderr.contains(message), "{input}: {stderr}");
        assert!(output.stdout.is_empty());
        assert!(!path.exists());
    }
    Ok(())
}

#[test]
fn falsche_optionen_enden_mit_2() -> TestResult {
    for args in [
        &["--stdin"][..],
        &["--stdout"],
        &["--stdin", "--input", "x", "--stdout"],
        &["--stdin", "--stdout", "--out", "x.svg"],
        &["--stdin", "--stdout", "--check"],
        &["--stdin", "--type", "gantt", "--out", "plan.png"],
        &["--input", "does-not-exist.txt", "--stdout"],
    ] {
        let output = run(args, PLAN)?;
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
    }
    assert!(!Path::new("plan.png").exists());
    Ok(())
}

#[test]
fn option_today_hat_vorrang() -> TestResult {
    let input = format!("# today: 2026-01-06\n{PLAN}");
    let args = ["--stdin", "--type", "gantt", "--stdout", "--today"];
    let overridden = run(&[&args[..], &["2026-01-08"]].concat(), &input)?;
    let svg = String::from_utf8(overridden.stdout)?;
    assert!(svg.contains(">2026-01-08</text>") && !svg.contains(">2026-01-06</text>"));

    let removed = run(&[&args[..], &[""]].concat(), &input)?;
    assert!(!String::from_utf8(removed.stdout)?.contains("Today"));
    Ok(())
}
