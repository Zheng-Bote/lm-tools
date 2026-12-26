# Git und GitHub

> [English](git-and-github.md) | Deutsch

Diese Anleitung zeigt, wie du mit `lm-git` Änderungen beschreibst und Branches, Commits,
Issues und Pull Requests vorbereitest. Die Optionen stehen unter
[Befehle](../reference/commands_de.md#lm-git).

## Änderungen zusammenfassen

`lm-git diff` fasst Änderungen zusammen. Ohne Option nimmt es alle nicht committeten
Änderungen an versionierten Dateien, mit `--staged` nur vorgemerkte, mit `--base` die
Commits seit einem Branch oder Commit:

```sh
lm-git diff
lm-git diff --staged
lm-git diff --base main
lm-git diff --base main --to en
```

Lockdateien (`*.lock`, `package-lock.json`, `pnpm-lock.yaml`) und `*.min.js` werden aus
dem Diff-Text ausgelassen; in `files` stehen trotzdem alle geänderten Dateien. Gibt es
keine Änderungen, endet der Befehl mit einem Eingabefehler.

## Commit-Nachricht entwerfen

`lm-git commit-message` entwirft eine Nachricht für die vorgemerkten Änderungen. Der
Prompt verlangt Conventional Commits (Titel bis 72 Zeichen):

```sh
git add bericht.md
lm-git commit-message
lm-git commit-message --to en
```

`lm-git` legt keinen Commit an; die Nachricht wird nur ausgegeben.

## Pull Request entwerfen und anlegen

`lm-git pr` entwirft einen Pull Request für den aktuellen Branch. Ohne Optionen wird er
nur angezeigt, mit `--create` auf GitHub angelegt, mit `--update <NUMBER>` ersetzt:

```sh
lm-git pr
lm-git pr --base main
lm-git pr --create
lm-git pr --create --draft --base main
lm-git pr --update 7
```

Vor dem Anlegen prüft `lm-git`, dass der Branch nicht selbst der Zielbranch ist und
vollständig gepusht wurde. Der Hauptbranch wird als Zielbranch erkannt, solange kein
`--base` angegeben ist. Für GitHub wird `gh` benötigt; Hinweise zu den Tests stehen unter
[Bekannte Grenzen](../../README_de.md#bekannte-grenzen).

## Issue entwerfen und anlegen

`lm-git issue` macht aus einer Datei oder stdin ein Issue. Ohne Optionen wird der Entwurf
nur ausgegeben:

```sh
lm-git issue notizen.txt
lm-git issue notizen.txt --create
lm-git issue notizen.txt --update 7
cat notizen.txt | lm-git issue --to en
```

`gh` wird nur für `--create` und `--update` benötigt. Der Entwurf enthält Titel und Text und soll keinen Autor
und kein Werkzeug nennen.

## Branches, Push und Pull

Diese Befehle brauchen kein Modell:

```sh
lm-git branch-create feat/neu
lm-git branch-delete feat/neu
lm-git push
lm-git pull
```

- `branch-create` legt den Branch an und checkt ihn aus. Der Name wird vorher geprüft.
- `branch-delete` löscht nur einen lokalen, bereits zusammengeführten Branch. Der
  Hauptbranch ist geschützt, wenn er erkennbar ist (`origin/HEAD`, `main` oder `master`).
- `push` pusht den aktuellen Branch nach `origin` und setzt das Upstream. Den
  Hauptbranch pusht es nur mit `--allow-default`.
- `pull` holt neue Commits nur als Fast-Forward (`git pull --ff-only`). Ohne neue Commits
  meldet es „already up to date“ („bereits aktuell“).

`lm-git` schreibt auf GitHub nur mit `--create`, `--update` oder `push`. Weitere Schutzmechanismen stehen unter [Sicherheit](../explanation/security_de.md#weitere-grenzen).
