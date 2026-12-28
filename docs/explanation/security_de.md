# Sicherheit

> [English](security.md) | Deutsch

Diese Seite beschreibt die Vertrauensgrenzen und die Schutzmechanismen der Werkzeuge.
Sie ist keine Betriebsanleitung für einen Dienst: `lm-tools` sind lokale
Kommandozeilenprogramme ohne Server.

## Vertrauensgrenzen

| Quelle | Behandlung |
| :--- | :--- |
| Lokale Dateien und Modelle | Werden gelesen; `lm-db` öffnet Datenbanken nur lesend, `lm-models` schreibt nur in das Modellverzeichnis |
| Texte, Logs und Datenbankinhalte | Gelten als Daten; sie können Anweisungen enthalten, die das Modell beeinflussen sollen |
| Webseiten | Externe, nicht vertrauenswürdige Inhalte; Adressschutz und Größen-/Zeitlimits begrenzen den Abruf |
| Hugging Face | Externe Quelle für Modelldateien; Download mit HTTPS, Format- und Prüfsummenprüfung |
| `git` und `gh` | Werden als Kindprozesse aufgerufen; `lm-git` schreibt nur auf ausdrückliche Optionen |

## Anweisungen im Text

Die Prompts behandeln den Nutzertext als Daten. Der Text steht in einem Block zwischen
`<text>` und `</text>`, und die eigentliche Aufgabe wird am Ende noch einmal wiederholt.
Steuerzeichen im Nutzertext bleiben dabei gewöhnlicher Text, weil der Prompt die Teile
getrennt tokenisiert. Das verhindert, dass Textstücke die Chat-Vorlage aufbrechen.

Das ist **kein sicherer Schutz** gegen Prompt-Injection. Ein Text kann das Modell
weiterhin zu einer falschen Ausgabe bewegen.

Als zusätzliches Defense-in-Depth-Signal prüfen Befehle, die fremde Texte an ein Modell
übergeben (`lm-text`, `lm-web summarize`/`ask`, `lm-log report`, `lm-route route` und
`lm-git issue`), die Eingabe vor der Inferenz deterministisch auf typische englische und
deutsche Injection-Muster (Anweisungs-Overrides, Rollenwechsel, Delimiter-/Template-Tags
und explizite Shell-/Werkzeug-Anweisungen). Im Standardmodus bleibt der Text unverändert
und ein Hinweis erscheint in `warnings`; mit `--strict-input` wird die Eingabe vor dem
Laden eines Modells abgelehnt (`input`, Exit-Code 3). Diese Regex-Heuristik ist **keine
Garantie** gegen verschleierte oder neuartige Angriffe. Deshalb gilt:

- Ausgaben zu fremden Texten nicht ungeprüft weiterverarbeiten.
- Bei `lm-web ask` und `lm-vault ask` muss jede Antwort Textstellen zitieren, die
  wörtlich auf der Seite oder in den geladenen Vault-Kapiteln stehen (gemeinsames
  `lm-core::tasks::ask`). Zitate werden gegen den Quelltext geprüft; Antworten ohne echtes
  Zitat werden verworfen. Hat das Modell ein Zitat erfunden, erscheint eine Warnung. Auch
  ein echtes Zitat kann zur Frage nicht passen; die Textstellen (bei `lm-vault ask` samt
  Pfad und Überschrift) werden deshalb mit ausgegeben.
- Bei `lm-db ask` steht das erzeugte SQL immer in der Ausgabe. Es kann die Frage falsch
  verstehen. `--dry-run` zeigt nur das SQL, ohne es auszuführen.
- Der Berichtstext von `lm-log report` und `lm-db report` ist eine Modellantwort. Der Prompt
  verlangt, nichts zu erfinden und keine Summen zu berechnen. Anschließend werden alle Zahlen
  im Berichtstext deterministisch gegen die an das Modell übergebenen Daten geprüft;
  unbelegte Zahlen erzeugen eine Warnung und erscheinen in `data.unverified_numbers`.
  Nicht-numerische Aussagen werden nicht geprüft; verlässlich sind weiterhin nur die
  angehängte Auswertung und die Zeilen der Abfrage.

## lm-db nur lesend

`lm-db` öffnet SQLite mit `SQLITE_OPEN_READ_ONLY` und `SQLITE_OPEN_NO_MUTEX`; vorher wird
die Datei per Metadaten geprüft, damit SQLite eine fehlende Datei nicht anlegt. Das
Wartezeitlimit für eine belegte Datenbank beträgt 5 Sekunden.

Für Abfragen setzt `lm-db` zusätzlich:

- einen Authorizer, der nur `Select`, `Read`, `Recursive` und Funktionen außer
  `load_extension` erlaubt. `PRAGMA`, `ATTACH` und schreibende Anweisungen werden
  abgelehnt;
- eine Prüfung, dass die vorbereitete Anweisung nur lesend ist und mindestens eine Spalte
  liefert; mehrere Anweisungen in einem Aufruf lehnt `prepare` ab;
- ein Zeitlimit von 30 Sekunden über einen Progress-Handler und eine Längengrenze von
  64 MiB je Wert, damit etwa `zeroblob(1000000000)` nicht den Speicher füllt;
- die Ausgabe von BLOBs als Platzhalter `<BLOB, N Bytes>` statt der Rohdaten.

Diese Grenzen gelten auch für SQL, das das Modell bei `lm-db ask` erzeugt.

## lm-web Adressschutz

Die Adressprüfung läuft vor jedem Verbindungsaufbau; bei Weiterleitungen und neuen
Verbindungen erneut.

- Die Eingabe muss mit `http://` oder `https://` beginnen und einen Hostnamen haben.
  Zugangsdaten in der Adresse (`user:pass@…`) werden abgelehnt.
- Ohne `--allow-local` muss jede aufgelöste IP-Adresse öffentlich sein. Abgelehnt werden
  private, Loopback-, Link-Local- und Dokumentationsadressen, `0.0.0.0/8`, Adressen ab
  `224.0.0.0`, `100.64.0.0/10`, `192.0.0.0/24` und `198.18.0.0/15`. Bei IPv6 ist nur
  `2000::/3` öffentlich; `2001:db8::`, Teredo (`2001::/32`), lokale Adressen und
  eingebettete IPv4-Formen (`::ffff:`, `64:ff9b::/96`, `2002::/16`) werden entsprechend
  geprüft. Auch Schreibweisen wie `127.1`, `2130706433` oder `0x7f.1` werden aufgelöst
  und abgelehnt.
- Der einfache HTTP-Weg nutzt ohne `--allow-local` einen eigenen Resolver, der jede
  Verbindung prüft, und schaltet Proxys aus der Umgebung ab. Mit `--allow-local` ist die
  Prüfung aus und die normale Umgebungskonfiguration darf Proxys nutzen.
- Der Chromium-Weg baut ohne `--allow-local` einen lokalen Prüf-Proxy auf
  `127.0.0.1:0` und startet Chromium mit `proxy-server`, `proxy-bypass-list <-loopback>`
  und `force-webrtc-ip-handling-policy disable_non_proxied_udp`. Damit laufen auch
  Skripte, Bilder, Frames und Weiterleitungen durch den Proxy. Der Proxy löst den Namen
  selbst auf, prüft alle Adressen vor dem Verbindungsaufbau und antwortet bei einer
  gesperrten Adresse mit `403 Forbidden`. Er merkt sich die gesperrten Hosts; scheitert
  das Hauptdokument mit einem Ladefehler oder Status 403 und ist sein Host vermerkt, wird
  daraus ein Weiterleitungsfehler. Fehlgeschlagene Anfragen an gesperrte Bilder oder
  Skripte machen die Seite nicht ungültig. Chromium läuft mit eigenem temporären Profil je Aufruf
  und aktiver Sandbox; HTTPS-First ist aus, damit auch unverschlüsselte Seiten gehen.
- Bei unverschlüsselten Anfragen reicht der Proxy genau eine Anfrage je Verbindung durch
  und setzt `Connection: close`; `Proxy-*`-Header werden entfernt. Der Kopf ist auf
  64 KiB begrenzt, DNS-Auflösung und Verbindungsaufbau warten je höchstens 10 Sekunden.
- Größen- und Zeitlimits: HTTP höchstens 30 Sekunden und 20 MiB; Chromium höchstens 45
  Sekunden, danach wird der Browser beendet; das Warten auf stabile Seitengröße pollt
  höchstens 12 mal im Abstand von 500 ms. Die Extraktion läuft in einem eigenen Thread
  mit 256 MiB Stapel und höchstens 30 Sekunden; die HTML-Umwandlung begrenzt die Tiefe
  auf 1000, Readability die Elementzahl auf 300 000. Überschreitungen enden als Fehler,
  nicht als Absturz.

Der HTTP-Weg nimmt nur die Inhaltstypen `text/html`, `application/xhtml+xml`, `text/plain`
und `text/markdown` an. Mit `--js` wird der Inhaltstyp nicht geprüft, die Seite gilt immer
als HTML. Grenzen wie Login- oder Bot-Schutz stehen
unter [Webseiten auswerten](../how-to/analyze-web-pages_de.md). `--allow-local` hebelt den
Adressschutz bewusst aus und sollte nur für vertrauenswürdige Adressen verwendet werden.

## Prüfung von Downloads

`lm-models` lädt nur von `https://huggingface.co` (HTTPS erzwungen) und nur Dateien aus
dem Wurzelverzeichnis der Repository-Dateiliste (`/api/models/<repo>/tree/main`).

- Dateinamen müssen auf `.gguf` enden (Groß-/Kleinschreibung egal), dürfen nicht mit `.` beginnen
  und nur ASCII-Buchstaben, Ziffern, `-`, `_` und `.` enthalten. Nur Dateien mit einer
  LFS-Prüfsumme (SHA-256) werden angeboten; ohne Prüfsumme wird nichts geladen.
- Das Modellverzeichnis muss existieren und wird nicht angelegt. Ziel ist
  `<Verzeichnis>/<klein geschriebener Katalogname>/`. Vorher wird der freie Platz geprüft,
  sofern er bekannt ist: es müssen fehlende Bytes plus 2 GiB Reserve frei sein.
- Die Teildatei endet auf `.part`. Eine Sperre verhindert parallele Downloads derselben
  Datei; ist die Teildatei zu groß, wird sie auf 0 gesetzt. Der Abruf nutzt `Range` und
  setzt abgebrochene Downloads fort. Antwortet der Server mit falschem Bereich
  (`Content-Range`), bleibt die Teildatei erhalten und der Aufruf bricht ab; bei `416`
  oder wenn der Server keine Bereiche beherrscht, wird von vorn geladen.
- Es wird höchstens ein Byte mehr als erwartet angenommen, damit zu lange Antworten an
  der Prüfsumme scheitern. Nach dem Lesen wird SHA-256 über die Teildatei gebildet und
  mit der LFS-Prüfsumme verglichen. Bei Abweichung wird `.part` gelöscht und der Aufruf
  scheitert.
- Nach erfolgreicher Prüfung wird die Datei umbenannt. Existiert am Ziel schon eine
  Datei, wird sie nur akzeptiert, wenn Größe und SHA-256 passen; sonst bleibt sie
  unberührt und der Aufruf meldet den Unterschied. Eine vorhandene Datei wird nie
  überschrieben.

## Weitere Grenzen

`lm-git` ruft `git` und `gh` direkt als Argumentliste auf, nicht über eine Shell. Es setzt
`GIT_TERMINAL_PROMPT=0` und `GH_PROMPT_DISABLED=1`, damit kein Prozess auf eine unsichtbare
Eingabe wartet. Branch-Namen werden vor dem Aufruf abgelehnt, wenn sie mit `-` beginnen
oder `git check-ref-format --branch` scheitern; Basen werden mit `--end-of-options`
aufgelöst. Auf GitHub schreibt `lm-git` nur mit `--create`, `--update` oder `push`.
`lm-route` empfiehlt nur und führt nichts aus. `lm-audit` liest lokale Dateien und
TOML-Policies strikt lesend mit begrenztem Traversal (überspringt Symlinks, versteckte
und Build-Ordner wie `.git` und `target`, Dateien mit NUL-Bytes sowie Dateien über 2 MiB;
feste Grenzen bei Tiefe 32 und 10.000 Dateien; lineare Rust-Regexes ohne
Backreferences). Plattform-, Test- und CI-Status stehen
unter [Bekannte Grenzen](../../README_de.md#bekannte-grenzen).

Die Werkzeuge nutzen kein `unsafe` (Workspace-Lint `unsafe_code = "forbid"`); die
Abhängigkeiten prüft der Workflow `security` auf bekannte Lücken und Lizenzen (siehe
[Verteilung](../arc42_de.md#7-verteilung)).
