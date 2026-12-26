# Webseiten auswerten

> [English](analyze-web-pages.md) | Deutsch

Diese Anleitung zeigt, wie du mit `lm-web` Webseiten als Markdown lädst, zusammenfasst
und befragst. Die Optionen stehen unter [Befehle](../reference/commands_de.md#lm-web), die
Schutzmechanismen unter [lm-web Adressschutz](../explanation/security_de.md#lm-web-adressschutz).

## Seite als Markdown laden

`lm-web fetch` braucht kein Modell. Es lädt den Hauptinhalt und gibt ihn als Markdown
aus; in der Textausgabe steht bei erkannter Überschrift ein `# Titel` davor:

```sh
lm-web fetch https://example.com/artikel
lm-web fetch https://example.com/artikel --json
```

Erkennt die Extraktion keinen Artikel, wird die ganze Seite samt Menüs genommen und ein
Hinweis ausgegeben. Nur `http://` und `https://` sind erlaubt. Seiten mit Login oder
Bot-Schutz gehen nicht.

## Seiten mit JavaScript laden

Braucht eine Seite JavaScript, lade sie mit Chromium über `--js`. Chrome oder Chromium
muss installiert sein:

```sh
lm-web fetch https://example.com/app --js
lm-web summarize https://example.com/app --js --to de
```

Der Chromium-Weg nutzt ein temporäres Profil und, ohne `--allow-local`, einen Prüf-Proxy, der
auch Skripte,
Bilder und Weiterleitungen prüft. Chromium wird nach dem Aufruf beendet.

## Lokale oder private Adressen

Lokale und private Adressen sind ohne `--allow-local` gesperrt, auch bei Weiterleitungen
und bei allem, was eine Seite mit `--js` nachlädt. Proxys aus der Umgebung nutzt `lm-web`
deshalb nur mit `--allow-local`:

```sh
lm-web fetch http://127.0.0.1:8000/ --allow-local
lm-web fetch http://127.0.0.1:8000/ --js --allow-local
```

`--allow-local` hebt den Adressschutz auf; verwende es nur für vertrauenswürdige
Adressen.

## Seite zusammenfassen

`lm-web summarize` fasst den extrahierten Seitentext mit dem lokalen Modell zusammen:

```sh
lm-web summarize https://example.com/artikel
lm-web summarize https://example.com/artikel --to de
lm-web summarize https://example.com/artikel --to en
```

Die Sprache der Zusammenfassung steuert `--to` (Standard `de`).

## Eine Frage an die Seite stellen

`lm-web ask` beantwortet eine Frage nur aus dem Inhalt der Seite. Die Antwort muss
Textstellen zitieren, die wörtlich auf der Seite stehen; die Textstellen werden
mit ausgegeben:

```sh
lm-web ask https://example.com/preise "Was kostet das?"
lm-web ask https://example.com/preise "Was kostet das?" --to en
```

Enthält die Seite nichts dazu, lautet die Textausgabe „The page says nothing about this.“
(„Die Seite enthält dazu nichts.“)
und `answer` ist im JSON `null`. Antworten ohne wörtliches Zitat werden
verworfen; hat das Modell eines erfunden, erscheint eine Warnung. Auch ein echtes Zitat kann an der Frage vorbeigehen;
prüfe die ausgegebenen Textstellen. Bei langen Seiten dauert `ask` etwa eine halbe
Minute.

Siehe auch [Sicherheit](../explanation/security_de.md) und
[JSON-Contract](../reference/json-contract_de.md).
