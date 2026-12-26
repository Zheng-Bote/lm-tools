# Logs und Datenbanken auswerten

> [English](analyze-logs-and-databases.md) | Deutsch

Diese Anleitung zeigt, wie du Logdateien mit `lm-log` und SQLite-Datenbanken mit `lm-db`
auswertest. Die Optionen stehen unter [Befehle](../reference/commands_de.md#lm-log) und
[Befehle](../reference/commands_de.md#lm-db).

## Logs zählen und gruppieren

`lm-log stats` braucht kein Modell. Es zählt Zeilen und Einträge, erkennt Schweregrade und
fasst gleichartige Meldungen zusammen (Zeitstempel, Zahlen, IDs, IPs und Hex-Werte werden
als Platzhalter behandelt):

```sh
lm-log stats app.log
lm-log stats app.log --top 5
cat app.log | lm-log stats
```

Ungültige UTF-8-Zeichen werden ersetzt und als Warnung gemeldet. Enthält die Datei keine
Logeinträge, endet der Befehl mit einem Eingabefehler.

## Bericht über Logs erzeugen

`lm-log report` nimmt die Auswertung und lässt das Modell einen Bericht schreiben. Es
berücksichtigt zuerst Warnungen und Schwereres; gibt es keine, alle Gruppen. Passt nur ein
Teil der Gruppen in den Kontext, erscheint eine Warnung; passt gar keine, ein Fehler:

```sh
lm-log report app.log
lm-log report app.log --to en
lm-log report app.log --top 5
```

Der Text enthält den Bericht und darunter die Auswertung. Verlässlich sind die
Zahlen der Auswertung; der Bericht darüber ist eine Modellantwort und wird nicht geprüft.

## Datenbank ansehen und abfragen

`lm-db info` und `lm-db query` brauchen kein Modell. `lm-db` öffnet nur lesend und lässt
nur `SELECT` zu; Einzelheiten stehen unter [lm-db nur lesend](../explanation/security_de.md#lm-db-nur-lesend):

```sh
lm-db info shop.db
lm-db query shop.db "SELECT * FROM kunden"
lm-db query shop.db "SELECT * FROM kunden" --limit 20
```

`info` zeigt Typ, Bibliotheksversion, Größe, Kodierung, Journal-Modus, `user_version`,
Tabellen mit Zeilen und Spalten sowie Views und Indizes. `query` liefert Spalten und
Zeilen; gibt es mehr Zeilen als `--limit` (Standard 100), steht ein Hinweis in den
Warnungen. BLOBs erscheinen als Platzhalter `<BLOB, N Bytes>`.

## In Alltagssprache fragen

`lm-db ask` übersetzt eine Frage in SQL und führt es aus. Das erzeugte SQL steht immer in
der Ausgabe; es kann die Frage falsch verstehen:

```sh
lm-db ask shop.db "Wie viele Kunden wohnen in Berlin?" --dry-run
lm-db ask shop.db "Wie viele Kunden wohnen in Berlin?"
```

Mit `--dry-run` wird nur das SQL gezeigt. Ist das SQL fehlerhaft, versucht der Befehl
einmal eine Korrektur mit der Fehlermeldung. Bei Zeitüberschreitung oder Lesefehlern bricht
er sofort ab. Unterstützt wird SQLite; zu PostgreSQL siehe
[Bekannte Grenzen](../../README_de.md#bekannte-grenzen).

## Abfrageergebnis beschreiben

`lm-db report` führt eine `SELECT`-Abfrage aus und lässt das Ergebnis beschreiben. Passt
nur ein Teil der Zeilen in den Kontext, erscheint eine Warnung; passt gar keine, ein Fehler:

```sh
lm-db report shop.db "SELECT ort, count(*) FROM kunden GROUP BY ort"
lm-db report shop.db "SELECT * FROM kunden" --to en --limit 50
```

Siehe auch [JSON-Contract](../reference/json-contract_de.md) und
[In Skripten nutzen](use-in-scripts_de.md).
