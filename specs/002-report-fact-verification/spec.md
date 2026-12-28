# Spec 002: Deterministische Zahlen- & Fakten-Verifikation für Reports

## Ziel & Motivation

In [docs/explanation/security.md](../../docs/explanation/security.md) ist offen dokumentiert:

> *„The report text from `lm-log report` and `lm-db report` is a model response. The prompt requires not inventing anything and not calculating totals, but this is not verified.“*

Kleine lokale Modelle (z. B. 8B-GGUF) neigen dazu, Zahlen aus Tabellen oder Log-Gruppen zu runden, falsch zu addieren oder aus dem Training zu halluzinieren. Analog zur bewährten deterministischen Zitatprüfung in `lm-web ask` soll ein leichtgewichtiger, modellfreier Verifikationsschritt in `lm-core` alle im Report genannten numerischen Werte gegen die real berechneten Quelldaten prüfen und Abweichungen transparent als Warnung im `lm-tools/v1`-Envelope melden.

## Nutzer-Szenarien

- **Ops / Entwickler (`lm-log report`):** Erhält sofort eine Warnung auf `stderr` (bzw. in `warnings` bei `--json`), falls das Modell z. B. „42 errors“ schreibt, obwohl in den übergebenen Log-Gruppen nur `17` und `3` vorkommen.
- **Analyst (`lm-db report`):** Erkennt unmittelbar, wenn der Textbericht Zahlen nennt, die in keiner der an das Modell übergebenen Ergebniszeilen vorkommen.
- **Agent-Runtime:** Kann anhand von `warnings` und strukturierten Metadaten (`data.verification`) entscheiden, ob ein Report ungeprüft weiterverwendet oder verworfen wird.

## Anforderungen (Acceptance Criteria)

- **R1 (Zahlen-Extraktion & Normalisierung):** WHEN a model generates a report text, THE SYSTEM SHALL deterministically extract numeric tokens (integers, decimals with `.` or `,`, thousands separators, percentages) from the report text and normalize them to canonical numeric strings.
- **R2 (Quellen-Whitelist):** WHEN verifying a report, THE SYSTEM SHALL build the allowed number set strictly from the exact data passed to the model in the prompt:
  - Für `lm-log report`: `count`, `first_line` und Zahlen aus `example` der an das Modell übergebenen Gruppen (`groups_used`) – ausdrücklich **ohne** abgeleitete Gesamtsummen aus `Stats`, damit nicht-erlaubte Summenbildungen erkannt werden.
  - Für `lm-db report`: alle numerischen Werte sowie Zahlen aus Textzellen der an das Modell übergebenen Zeilen (`rows_used`) und Spaltennamen.
- **R3 (Abweichungen melden, Ausgabe erhalten):** WHEN the report contains one or more numbers not present in the allowed source set, THE SYSTEM SHALL:
  - eine englische Warnung zu `report.warnings` hinzufügen, die die nicht belegten Zahlen benennt (z. B. `report mentions numbers not found in the input data: 42, 99.5`),
  - den Report weiterhin ausgeben (kein harter Abbruch im Standardmodus, da harmlose Aufzählungen wie „1.“ oder „two“/„3 categories“ auftreten können).
- **R4 (Ausschluss von Aufzählungs-/Satznummern):** WHEN the report uses ordinal list markers (`1.`, `2)`, `#1`) or timestamps/versions already present in source examples, THE SYSTEM SHALL avoid false-positive warnings for structural list indices (`1.`, `2.`, … am Zeilenanfang).
- **R5 (Additives JSON-Feld):** WHEN `--json` is set on `lm-log report` or `lm-db report`, THE SYSTEM SHALL include `unverified_numbers: [<string>, ...]` (leer, wenn alle Zahlen belegt sind) im `data`-Objekt, ohne bestehende Felder zu verändern.
- **R6 (Kein zusätzliches Modell, keine neue Dependency):** THE SYSTEM SHALL perform verification purely deterministically in Rust using existing workspace crates (`regex`).

## Nicht-Ziele

- Keine semantische NLI-/Faktencheck-Pipeline (kein zweiter LLM-Aufruf, kein Embedding-Modell).
- Keine automatische Umformulierung oder Zensur des generierten Reports.
- Keine Verifikation von Zahlwörtern („drei“, „five“) in v1.

## Geklärte Entscheidungen

- **Lokalisierte Zahlenformate (R1):** Normalisierung berücksichtigt `--to de|en` (DE: `.` als Tausendertrennzeichen, `,` als Dezimalpunkt; EN: `,` als Tausendertrennzeichen, `.` als Dezimalpunkt).
- **Erlaubte Zahlenmenge (R2):** Strikt nur Werte, die im Prompt an das Modell übergeben wurden (keine globalen `Stats`-Summen).

## Technischer Plan (Kompakt)

- **Gemeinsames Modul:** `crates/lm-core/src/verify.rs` (neu, exportiert in `crates/lm-core/src/lib.rs`).
  - `pub struct NumberCheck { pub unverified: Vec<String> }`
  - `pub fn check_numbers(report: &str, sources: &[&str], language: Language) -> NumberCheck`
  - Normalisierung: Entfernt Tausendertrennzeichen gemäß `language`, normalisiert Dezimaltrennzeichen auf `.`, strippt überflüssige Nachkomma-Nullen (`12.0` ↔ `12`), ignoriert reine Listenpräfixe (`^\s*\d+[.)]\s`).
- **Integration `lm-log`:** In `crates/lm-log/src/report.rs` wird der exakt an das Modell gesendete `input` (oder die zugehörigen Gruppenfelder) an `lm_core::verify::check_numbers` übergeben; Ergebnis in `Report { ..., unverified_numbers }`; `crates/lm-log/src/main.rs` fügt bei nicht-leerer Liste eine Warnung hinzu und schreibt `data["unverified_numbers"]`.
- **Integration `lm-db`:** Analog in `crates/lm-db/src/ask.rs` (`Report { ..., unverified_numbers }`) und `crates/lm-db/src/main.rs`.
- **Risiken:** False Positives bei gerundeten Werten (z. B. `3.14` statt `3.14159`) – bewusst akzeptiert bzw. durch klare Warnformulierung („not found verbatim in the input data“) eingeordnet.

## Constitution- & Guardrail-Check

- [x] Schichten: `lm-log` / `lm-db` → `lm-cli` → `lm-core`
- [x] Keine neue Dependency (`regex` in `lm-core` prüfen/übernehmen – bereits Workspace-Dependency!)
- [x] Kein `unsafe`, kein `.unwrap()` im Produktivcode
- [x] `lm-tools/v1`-Contract additiv eingehalten
- [x] Aktualisierung von `docs/explanation/security.md` & `_de.md` eingeplant
