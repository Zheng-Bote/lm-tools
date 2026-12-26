# ADR 0003: Vault-Suche über den MCP-Server md-mcp

> [English](0003-vault-search-via-md-mcp.md) | Deutsch

Status: angenommen, 2026-12-26

## Kontext

`lm-vault` soll Markdown-Vaults durchsuchen und die Kapitel der Treffer ausgeben.
Index, Volltextsuche und hybride Suche gibt es schon im Projekt
[md_indexer-searcher](https://github.com/Zheng-Bote/md_indexer-searcher). Dessen Server
`md-mcp` bietet sie über das Model Context Protocol (MCP) an. Damit hängt ein Werkzeug
erstmals von der Schnittstelle eines anderen Projekts ab.

## Entscheidung

- `lm-vault` startet `md-mcp` je Aufruf als Kindprozess, mit Argumentliste und ohne
  Shell, und spricht mit ihm JSON-RPC 2.0 über stdio.
- Genutzt werden nur `vault_search`, `vault_retrieve` und `vault_document`.
- Der MCP-Client ist selbst geschrieben und steht allein in `lm-vault/src/mcp.rs`.
- Das Kapitel zu einem Treffer bestimmt `lm-vault` selbst aus Überschrift und
  Textausschnitt.

## Gründe

- Suche und Rangfolge bleiben an einer Stelle; `lm-vault` kennt das Schema der
  Indexdatenbank nicht.
- `md-mcp` öffnet den Index nur lesend und entfernt erkannte Geheimnisse aus den Texten.
- Über stdio ist kein laufender Dienst und kein offener Port nötig.
- Der Client braucht nur Handshake und Werkzeugaufruf. Dafür lohnt sich keine weitere
  Abhängigkeit.
- `vault_search` nennt kein Kapitel, und Überschriften kommen in Büchern mehrfach vor.
  Der Name allein genügt deshalb nicht.

## Verworfene Alternativen

- **Indexdatenbank direkt lesen:** bindet `lm-vault` an ein internes Schema und umgeht
  das Entfernen von Geheimnissen.
- **REST-API `md-api`:** braucht einen laufenden Dienst.
- **MCP-Bibliothek:** eine weitere Abhängigkeit für zwei Methoden.

## Folgen

- `md-mcp` muss installiert und der Vault mit `md-indexer` indexiert sein; `retrieve`
  braucht zusätzlich Ollama.
- Der Client meldet die Protokollversion `2025-06-18`, prüft die Antwort des Servers
  darauf aber nicht. Ändern sich Werkzeuge oder Felder, endet der Aufruf mit `external`
  oder liefert unvollständige Treffer; dann ist `lm-vault` anzupassen.
- Die Tests laufen gegen einen nachgebauten Server. Änderungen am echten `md-mcp`
  bemerken sie nicht.
- Jeder Aufruf startet den Server neu. Das Laden der Vektoren für `retrieve` kann bei
  großen Vaults mehrere Sekunden dauern.
