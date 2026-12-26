# ADR 0002: Einheitlicher JSON-Contract

> [English](0002-json-contract.md) | Deutsch

Status: angenommen, 2026-12-25

## Kontext

Skripte und Agenten sollen die Ausgaben aller Werkzeuge gleich auswerten können.

## Entscheidung

Jeder Aufruf mit `--json` schreibt genau ein JSON-Objekt auf stdout, auch bei
Fehlern und falschen Parametern. Der Umschlag steht in `lm-core::contract` und als
Schema in [`envelope.v1.schema.json`](../contract/envelope.v1.schema.json).

- Ausnahme: `--help` und `--version` geben immer Klartext aus.
- Alle Felder sind immer vorhanden, nicht Zutreffendes ist `null`.
- `data` enthält das Ergebnis und ist je Befehl ein Objekt, nie ein nackter Wert.
- `error.code` ist maschinenlesbar und stabil, `error.message` ist für Menschen.
- `contract` steigt nur bei inkompatiblen Änderungen. Neue Felder in `data` sind
  kompatibel, Nutzer müssen unbekannte Felder dort ignorieren.

| `error.code` | Exit-Code | Bedeutung |
|---|---|---|
| `internal` | 1 | unerwarteter Fehler |
| `usage` | 2 | falsche Parameter |
| `input` | 3 | Eingabe fehlt, ist leer oder nicht lesbar |
| `model` | 4 | kein passendes Modell oder nicht ladbar |
| `generation` | 5 | Fehler bei der Texterzeugung |
| `external` | 6 | ein Programm (`git`, `gh`) oder ein Dienst im Netz ist gescheitert |

Die Exit-Codes gelten auch ohne `--json`.

## Folgen

Neue Werkzeuge definieren kein eigenes Außenformat, sondern nur ihr `data`.
