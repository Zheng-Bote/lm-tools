# lm-tools — Adaptions-Specs & Tasks (Waves 3A & 3B)

Diese Sammlung enthält die Spezifikationen (`spec.md`) und umsetzungsfertigen Aufgabenlisten (`tasks.md`) für die ausgewählten Muster aus *30 Agents Every AI Engineer Must Build*, idiomatisch angepasst an die Architektur und Leitplanken von `lm-tools` ([docs/arc42.md](../docs/arc42.md), [docs/explanation/security.md](../docs/explanation/security.md)).

## Übergreifende Leitplanken

Alle Specs und Tasks halten die bestehenden Projektregeln ein:

- **Schichten:** `lm-<tool>` → `lm-cli` → `lm-core`, keine Abhängigkeiten zwischen Werkzeug-Crates.
- **Sicherheit:** `unsafe_code = "forbid"`, kein `.unwrap()`/`.expect()`/`panic!` im Produktivcode, kein Shell-Aufruf für Kindprozesse, keine stillen Gate-Ausnahmen.
- **JSON-Contract:** Einheitlicher `lm-tools/v1`-Umschlag ([ADR 0002](../docs/adr/0002-json-contract.md)); neue Datenfelder sind rein additiv.
- **Sprachen:** CLI-Ausgaben, Hilfe, Fehlermeldungen, Warnungen, Bezeichner und Prompts auf Englisch; Codekommentare auf Deutsch; generierter Fließtext folgt `--to`. Dokumentation in `docs/` immer gemeinsam auf Englisch (`<name>.md`) und Deutsch (`<name>_de.md`).
- **Abhängigkeiten & ADRs:** Neue Third-Party-Crates oder Abweichungen von akzeptierten ADRs erfordern vor der Implementierung eine menschliche Entscheidung bzw. eine neue/aktualisierte ADR.
- **Workflow:** Jedes Feature wird über ein GitHub Issue, einen Feature-Branch (`<type>/<slug>`) und einen Pull Request mit grünem `dev-gate --pr` umgesetzt.

## Übersicht & Reihenfolge

### Wave 3A — Bestehende Werkzeuge stärken

| # | Slug | Ziel | Betroffene Crates | Abhängigkeiten | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | [001-lm-text-extract](001-lm-text-extract/spec.md) ([Tasks](001-lm-text-extract/tasks.md)) | Schema-gestützte Feldextraktion (`lm-text extract --schema`) | `lm-core`, `lm-text` | keine | Geklärt |
| 2 | [002-report-fact-verification](002-report-fact-verification/spec.md) ([Tasks](002-report-fact-verification/tasks.md)) | Deterministische Zahlen-/Fakten-Prüfung für Reports | `lm-core`, `lm-log`, `lm-db` | keine | Geklärt |
| 3 | [003-prompt-injection-guard](003-prompt-injection-guard/spec.md) ([Tasks](003-prompt-injection-guard/tasks.md)) | Prompt-Injection-Heuristik als Warn-Layer & `--strict-input` | `lm-core`, `lm-cli`, `lm-text`, `lm-web`, `lm-log`, `lm-route`, `lm-git` | keine | Geklärt |
| 4 | [004-lm-route-explain-fastpath](004-lm-route-explain-fastpath/spec.md) ([Tasks](004-lm-route-explain-fastpath/tasks.md)) | Erklärbares Routing (`--explain`) & deterministischer Fast-Path | `lm-core`, `lm-route` | keine | Geklärt |
| 5 | [005-log-db-stats-anomalies](005-log-db-stats-anomalies/spec.md) ([Tasks](005-log-db-stats-anomalies/tasks.md)) | Zeitfenster-Anomalien in `lm-log stats` & Spalten-Stats in `lm-db info` | `lm-log`, `lm-db` | optional vor `002` | Geklärt |

### Wave 3B — Erweiterungen & Qualitätssicherung

| # | Slug | Ziel | Betroffene Crates | Abhängigkeiten / Vorbedingungen | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 6 | [006-lm-audit-policy-scanner](006-lm-audit-policy-scanner/spec.md) ([Tasks](006-lm-audit-policy-scanner/tasks.md)) | Zweistufiger lokaler Policy-/Compliance-Scanner (`crates/lm-audit`) | neu `lm-audit`, `lm-core` | [ADR 0005](../docs/adr/0005-lm-audit-policy-scanner.md) (`proposed`) vor Umsetzung freigeben | Geklärt (ADR vorgeschlagen) |
| 7 | [007-lm-vault-ask](007-lm-vault-ask/spec.md) ([Tasks](007-lm-vault-ask/tasks.md)) | Quellen-geerdete Synthese über Vault-Kapitel mit Zitatprüfung | `lm-core`, `lm-vault` | [ADR 0006](../docs/adr/0006-lm-vault-local-synthesis.md) (`proposed`, erweitert [ADR 0003](../docs/adr/0003-vault-search-via-md-mcp.md)) vor Umsetzung freigeben | Geklärt (ADR vorgeschlagen) |
| 8 | [008-prompt-eval-regression](008-prompt-eval-regression/spec.md) ([Tasks](008-prompt-eval-regression/tasks.md)) | Strukturierte Prompt-Evaluierung & Golden-Dataset-Regressionstests | `lm-cli` (Tests) | profitiert von `001`–`004` | Geklärt |

## Empfohlene Umsetzungsreihenfolge

1. **Parallel startbar (Wave 3A):** `001` (`lm-text extract`), `003` (`prompt-injection-guard`), `004` (`lm-route --explain`), `005` (`log/db stats`).
2. **Direkt danach (Wave 3A):** `002` (`report-fact-verification`) – prüft Reports gegen die (ggf. durch `005` erweiterten) Kennzahlen.
3. **Nach menschlicher Freigabe der offenen Klärungen (Wave 3B):** `006` (`lm-audit`), `007` (`lm-vault ask`), abschließend `008` (`prompt-eval-regression`) über alle neuen und bestehenden Prompts.
