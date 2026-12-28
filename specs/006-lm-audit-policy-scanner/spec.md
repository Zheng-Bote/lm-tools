# Spec 006: Zweistufiger lokaler Policy- & Compliance-Scanner (`lm-audit`)

## Ziel & Motivation

In *30 Agents Every AI Engineer Must Build* (Kap. 9, `PolicyEngine` + `ComplianceScanner` + `RemediationGenerator` in `chapter09/compliance_engine.py`) wird Compliance als zweistufige Architektur umgesetzt:
1. **Phase 1 (deterministisch, schnell, ohne Modell):** Deklarative Regeln (TOML statt schwerem OPA/Rego) prüfen Code oder Diffs auf bekannte Verstöße (z. B. PII in Logs, schwache Krypto, unverschlüsselte Endpunkte, hartcodierte Secrets).
2. **Phase 2 (optional, lokales GGUF-LLM):** Semantische Prüfung für kontextuelle Verstöße (z. B. unvollständige Anonymisierung, Datenabfluss über Serialisierung) sowie konkrete Korrekturvorschläge – **100 % offline**, sodass kein sensibler Quellcode die Maschine verlässt.

Abgrenzung zu bestehenden CI-Scannern (`trivy`, `cargo-audit`, `cargo-deny`): Diese prüfen CVEs, Lizenzen und Standard-Secrets. `lm-audit` ergänzt sie um **projekt- und domänenspezifische, konfigurierbare TOML-Policies plus lokale semantische Bewertung** (z. B. vor einem Commit oder aufgerufen durch ZeroClaw).

## Nutzer-Szenarien

- **Entwickler (Pre-Commit / CI lokal):** Führt `lm-audit scan --policy policies.toml src/` ohne Modell aus und bekommt in Millisekunden deterministische Treffer mit Datei, Zeile, Schweregrad und Korrekturhinweis.
- **Security-/Compliance-Review (offline):** Führt `lm-audit review --policy policies.toml --diff` (oder Datei/stdin) mit lokalem Modell aus, um zusätzlich semantische Verstöße und konkrete Patch-Vorschläge zu erhalten.

## Anforderungen (Acceptance Criteria)

- **R1 (Deklaratives TOML-Policy-Format):** WHEN a user provides a TOML policy file (`--policy <FILE>` oder `LM_POLICIES`, alternativ eingebaute Standard-Policies), THE SYSTEM SHALL parse `[[rule]]` entries containing `id`, `severity` (`critical|high|medium|low`), `description`, `patterns` (Regex-Liste), optional `mitigations` (Regex-Liste, die Treffer als entschärft markiert), optional `reference` (z. B. `PCI-DSS 3.4`, `OWASP A02`) und optional `hint`.
- **R2 (Policy-Validierung):** WHEN a user runs `lm-audit rules` (oder ein fehlerhaftes Policy-File übergibt), THE SYSTEM SHALL validate all fields and regexes (linear-time `regex`, Limits gegen überdimensionierte Dateien) and fail with `ErrorCode::Input` (exit code `3`) on invalid rules or duplicate IDs.
- **R3 (Phase 1 — Deterministischer Scan ohne Modell):** WHEN a user runs `lm-audit scan [PATH...]` (oder `--stdin`), THE SYSTEM SHALL evaluate all rules line by line without loading a GGUF model, skipping binary files and respecting size limits, and return structured findings (`rule_id`, `severity`, `file`, `line`, `excerpt`, `hint`, `reference`).
- **R4 (Phase 2 — Lokale semantische Prüfung & Remediation):** WHEN a user runs `lm-audit review [FILE]` (oder `scan --semantic`), THE SYSTEM SHALL run Phase 1 first and then pass the file/diff + active policy summaries to the local GGUF model (via JSON-Schema-Grammar) to identify semantic violations and remediation hints.
- **R5 (Stabile Exit-Codes gemäß ADR 0002 & Severity-Summary):** WHEN findings are detected (unabhängig vom Schweregrad), THE SYSTEM SHALL emit `status: "ok"` with exit code `0` (sofern kein Usage-/Input-/Model-/Generation-Fehler auftritt), include a deterministic `data.summary` (`total`, `by_severity: { critical, high, medium, low }`), and support optional `--min-severity <critical|high|medium|low>` zur Filterung der angezeigten Findings. Auswertung als Gate erfolgt über `data.summary` (z. B. `jq`). [ADR 0002](../../docs/adr/0002-json-contract.md) bleibt unverändert.
- **R6 (Sicherheit & Read-Only):** THE SYSTEM SHALL never modify scanned files automatically, never execute scanned code, treat all scanned source code strictly as data between `<text>` and `</text>`, and never follow symlinks outside the given root without explicit opt-in (oder Symlinks standardmäßig überspringen).
- **R7 (JSON-Contract):** All subcommands SHALL conform to `lm-tools/v1` (`data.findings`, `data.semantic_findings`, `data.summary`).

## Nicht-Ziele

- Kein Ersatz für `trivy`, `osv-scanner`, `cargo-audit` oder `cargo-deny`.
- Kein automatisches In-Place-Patching von Dateien (`--fix` ist bewusst außer Scope für v1).
- Keine Sprache-spezifischen AST-/Compiler-Parser (z. B. kein `syn`/`tree-sitter` in v1; Regex + semantisches LLM).

## Geklärte Entscheidungen

- **Architekturform:** Eigenes zehntes Workspace-Crate `crates/lm-audit` ([ADR 0005](../../docs/adr/0005-lm-audit-policy-scanner.md), Status `proposed`, vor Code-Start menschlich freigeben).
- **Verzeichnis-Traversal:** Eigenes zyklen- und tiefenbegrenztes `std::fs::read_dir`-Traversal ohne neue Third-Party-Dependency (Symlinks werden standardmäßig übersprungen).
- **Exit-Code-Semantik (R5):** Strikt kompatibel zu [ADR 0002](../../docs/adr/0002-json-contract.md): Findings liefern `status: "ok"` und Exit-Code `0`; maschinelle Gate-Entscheidungen nutzen `data.summary` (z. B. via `jq`). Filterung über optionales `--min-severity`.

## Technischer Plan (Kompakt)

- **Crate-Struktur (`crates/lm-audit`):**
  - `crates/lm-audit/src/policy.rs`: TOML-Parser, `Rule`, `Severity`, Regex-Kompilierung, eingebaute konservative `default_policies.toml` (Secrets/Weak-Crypto/Insecure-Transport/PII-in-Logs).
  - `crates/lm-audit/src/scan.rs`: Deterministischer Zeilenscanner mit `mitigations`-Check, Dateigrößen-Limit (z. B. 2 MiB/Datei), Binärdatei-Erkennung (NUL-Byte-Check).
  - `crates/lm-audit/src/review.rs`: Lokaler LLM-Task über `lm_core::engine::Generator` mit JSON-Schema-Grammar (`semantic_findings: [{ rule_id, severity, description, suggestion }]`) + verlustfreies Chunking für größere Dateien.
  - `crates/lm-audit/src/main.rs`: `lm_cli::Cli` mit `rules`, `scan`, `review`, `models`.
- **Keine neuen Abhängigkeiten** im Basis-Design (`clap`, `lm-cli`, `lm-core`, `regex`, `serde`, `serde_json`, `toml` sind alle im Workspace).

## Constitution- & Guardrail-Check

- [x] Schichten: `lm-audit` → `lm-cli` → `lm-core`, keine Querabhängigkeit zu anderen Tools
- [x] Keine neue Third-Party-Dependency (bei `std::fs`-Traversal)
- [ ] **Vor Implementierung:** [ADR 0005](../../docs/adr/0005-lm-audit-policy-scanner.md) (DE + EN) menschlich auf `accepted`/`angenommen` setzen
- [x] Kein `unsafe`, kein `.unwrap()`, rein lesender Zugriff
