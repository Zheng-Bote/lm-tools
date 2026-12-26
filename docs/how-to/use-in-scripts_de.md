# In Skripten nutzen

> [English](use-in-scripts.md) | Deutsch

Alle Werkzeuge liefern mit `--json` denselben Umschlag auf stdout, auch bei Fehlern.
Dieser Umschlag, alle `data`-Felder und die Fehlercodes stehen im
[JSON-Contract](../reference/json-contract_de.md). Diese Anleitung zeigt den Umgang in
Shell-Skripten mit `jq`.

## Ein einzelnes Feld auslesen

```sh
lm-text summarize --json bericht.txt | jq -r '.data.summary'
lm-web fetch --json https://example.com/artikel | jq -r '.data.markdown'
lm-log stats --json app.log | jq '.data.groups_total'
lm-db query --json shop.db "SELECT name FROM kunden" | jq -r '.data.rows[][0]'
```

`jq -r` gibt Zeichenketten ohne Anführungszeichen aus. Unbekannte Felder in `data` sind
verträglich; der Contract steigt nur bei inkompatiblen Änderungen. `--help` und
`--version` sind immer Klartext und folgen nicht dem JSON-Umschlag.

## Fehler und Exit-Codes auswerten

Die Exit-Codes gelten mit und ohne `--json`: `internal` 1, `usage` 2, `input` 3,
`model` 4, `generation` 5, `external` 6 (Tabelle:
[Fehlercodes und Exit-Codes](../reference/json-contract_de.md#fehlercodes-und-exit-codes)).
Mit `--json` steht bei einem Fehler `status: "error"`, `data: null` und ein Objekt in
`error` mit `code` und `message`.

```sh
lm-text summarize --json /gibt/es/nicht
```

Das liefert `error.code` = `"input"` und Exit-Code 3. Ein Skript kann den Exit-Code
prüfen oder den Status mit `jq` auswerten:

```sh
lm-text summarize --json bericht.txt | jq -e '.status == "ok"'
lm-log stats --json app.log | jq -r '.warnings[]'
```

Bei falschen Parametern mit `--json` ist `command` `null`, `error.code` ist `usage` und
der Exit-Code 2. Mit `--json` stehen Hinweise nur im Feld `warnings`.

## Hinweise und Metadaten

```sh
lm-models list --json | jq '.data.hardware'
lm-web fetch --json https://example.com/artikel | jq '.meta'
```

`meta` enthält den verwendeten Modelldateinamen (oder `null`), die erkannte Sprache und
die Dauer in Millisekunden. Ein geschlossenes Rohr wie `| head` ist kein Fehler.

Siehe auch [Befehle](../reference/commands_de.md) und
[Texte bearbeiten](process-text_de.md).
