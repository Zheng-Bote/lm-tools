# Texte bearbeiten

> [English](process-text.md) | Deutsch

Diese Anleitung zeigt, wie du mit `lm-text` Texte zusammenfasst, übersetzt,
verschlagwortest, kategorisierst und strukturierte Daten daraus extrahierst. Die Optionen
stehen unter [Befehle](../reference/commands_de.md#lm-text).

## Zusammenfassen

`lm-text summarize` fasst einen Text in seiner Sprache in drei bis fünf Sätzen zusammen:

```sh
lm-text summarize bericht.txt
cat bericht.txt | lm-text summarize
lm-text summarize bericht.txt --lang de
```

Ohne Datei liest der Befehl `stdin`. Lange Texte werden aufgeteilt und in mehreren
Runden verdichtet, damit der Kontext des Modells ausreicht.

## Übersetzen

`lm-text translate` übersetzt zwischen Deutsch und Englisch. Ohne `--to` wird in die
jeweils andere Sprache übersetzt:

```sh
lm-text translate brief.md
lm-text translate brief.md --to en
lm-text translate brief.md --lang de --to en
```

Ist der Text bereits in der Zielsprache, bricht der Befehl mit einem Eingabefehler ab.
Dann `--lang` für die Ausgangssprache angeben. Leerraum zwischen den Stücken bleibt
erhalten.

## Schlagwörter vergeben

`lm-text tag` vergibt höchstens `--max` Schlagwörter (Standard 5, erlaubt 1 bis 5):

```sh
lm-text tag artikel.txt
lm-text tag artikel.txt --max 3
cat artikel.txt | lm-text tag --max 3
```

Rauten am Anfang, leere und doppelte Schlagwörter entfernt der Befehl.

## Kategorisieren

`lm-text categorize` ordnet den Text genau einer vorgegebenen Kategorie zu. Die
Kategorien werden mit Komma getrennt und müssen mindestens zwei verschiedene sein:

```sh
lm-text categorize mail.txt --categories Rechnung,Termin,Werbung
lm-text categorize mail.txt --categories Rechnung,Termin,Werbung --lang de
```

## Strukturierte Daten extrahieren

`lm-text extract` extrahiert Felder passend zu einer JSON-Schema-Datei (höchstens 64 KiB,
JSON-Objekt ohne externe `$ref`-Verweise). Ohne `--json` gibt der Befehl formatiertes JSON
aus, mit `--json` steht das Ergebnis unter `data.extracted`:

```sh
lm-text extract rechnung.txt --schema /pfad/zu/schema.json
cat rechnung.txt | lm-text extract --schema /pfad/zu/schema.json --json
```

Texte, die nicht in das verbleibende Kontextfenster passen, brechen mit einem
Erzeugungsfehler ab, statt stillschweigend gekürzt zu werden.

## Prompt einem Agenten zuordnen

`lm-route` ordnet einen Prompt einer Kategorie aus einer Matrix und damit einem Agenten
zu. Es empfiehlt nur und führt nichts aus:

```sh
echo "Schreib ein Backup-Skript" | lm-route route
lm-route route --matrix /pfad/zu/routes.toml
lm-route matrix
```

Die eingebaute Matrix und das Format eigener Matrixdateien stehen unter
[lm-route](../reference/commands_de.md#lm-route).

## Ausgabe in Skripten

Mit `--json` liefern alle Befehle denselben Umschlag; Beispiele mit `jq` stehen unter
[In Skripten nutzen](use-in-scripts_de.md). Die Ausgabeformate stehen im
[JSON-Contract](../reference/json-contract_de.md).
