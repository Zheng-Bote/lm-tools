# Architekturdiagramme

> [English](README.md) | Deutsch

Index der Diagramme zu [arc42](../arc42_de.md). Die Quellen liegen bei den gerenderten SVGs.

Stand: 2026-12-25, Commit `1f12121`.

## Übersicht

| Nr. | Diagramm | Fokus | arc42-Abschnitt | SVG |
| :--- | :--- | :--- | :--- | :--- |
| 00 | `00-system-context` | Systemgrenze, Nutzer, lokale Dateien, Markdown-Vault, Hugging Face, GitHub, Websites, md-mcp, Ollama | [§3 Kontextabgrenzung](../arc42_de.md#3-kontextabgrenzung) | [00-system-context.svg](00-system-context.svg) |
| 00 | C4 System Context | Zweite Darstellung von 00 als Structurizr-Modell mit Legende | [§3 Kontextabgrenzung](../arc42_de.md#3-kontextabgrenzung) | [SystemContext.svg](structurizr/SystemContext.svg), [SystemContext-key.svg](structurizr/SystemContext-key.svg) |
| 01 | `01-crates-and-dependencies` | Zehn Crates, Abhängigkeiten, Laufzeitbibliotheken und md-mcp | [§5 Bausteinsicht](../arc42_de.md#5-bausteinsicht) | [01-crates-and-dependencies.svg](01-crates-and-dependencies.svg) |
| 02 | `02-text-task-flow` | Eingabe, Modellauswahl, Aufteilen, Generieren, JSON-Umschlag, Fehlerpfad | [§6 Laufzeitsicht](../arc42_de.md#6-laufzeitsicht) | [02-text-task-flow.svg](02-text-task-flow.svg) |
| 03 | `03-lm-web-fetch-and-address-protection` | HTTP-Weg und Chromium mit Prüf-Proxy, Extraktion, Fehler | [§6 Laufzeitsicht](../arc42_de.md#6-laufzeitsicht) | [03-lm-web-fetch-and-address-protection.svg](03-lm-web-fetch-and-address-protection.svg) |

Das kompakte Übersichts-SVG für die README liegt unter
[docs/diagrams/architecture.svg](../diagrams/architecture.svg) und wird getrennt von
diesen Diagrammen gepflegt.

## Quellen

Analysierte Dateien und zentrale Symbole:

- `Cargo.toml`, `crates/*/Cargo.toml`
- `crates/lm-core/src/{hardware,catalog,select,engine,chunk,language,contract}.rs`,
  `crates/lm-core/src/tasks/{mod,summarize,classify}.rs`, `models.toml`
- `crates/lm-cli/src/lib.rs` (`Options`, `Cli`, `main`, `read_text`, `load_engine`,
  `models`)
- `crates/lm-text/src/{main.rs,tasks/tag.rs,tasks/translate.rs}`
- `crates/lm-log/src/{main.rs,parse.rs,report.rs}`
- `crates/lm-db/src/{main.rs,database.rs,ask.rs}`
- `crates/lm-git/src/{main.rs,repo.rs,draft.rs}`
- `crates/lm-models/src/{main.rs,hub.rs}`
- `crates/lm-route/src/{main.rs,matrix.rs}`, `routes.toml`
- `crates/lm-web/src/{main.rs,address.rs,http.rs,browser.rs,proxy.rs,extract.rs,ask.rs}`
- `crates/lm-vault/src/{main.rs,mcp.rs,vault.rs,chapter.rs}`
- `docs/adr/0001-inference-llama-cpp-2.md`,
  `docs/adr/0002-json-contract.md`, `docs/contract/envelope.v1.schema.json`
- `.github/workflows/security.yml`, `.github/workflows/release-sbom.yml`, `deny.toml`

## Rendering

Voraussetzungen: `d2` (verwendet wurde v0.12.0 mit `--layout=tala`) und `structurizr`.
Alle D2-Quellen und das Structurizr-Exportskript werden von einem Skript aufgerufen:

```sh
./docs/architecture/render.sh
```

Das Skript rendert jedes `*.d2` mit `d2 --layout=tala` zur gleichnamigen SVG und ruft
danach `structurizr/render.sh` auf:

```sh
cd docs/architecture/structurizr
structurizr validate -w workspace.dsl
structurizr export -w workspace.dsl -f svg -o .
```

Die SVGs sind offline und enthalten keine externen Ressourcen außer den SVG-Namespaces.
