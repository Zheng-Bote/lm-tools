# Git and GitHub

English | [Deutsch](git-and-github_de.md)

This guide shows how to use `lm-git` to describe changes and prepare branches,
commits, issues, and pull requests. The options are under
[Commands](../reference/commands.md#lm-git).

## Summarize Changes

`lm-git diff` summarizes changes. Without an option, it takes all uncommitted
changes to tracked files; with `--staged`, only staged changes; with `--base`, the
commits since a branch or commit:

```sh
lm-git diff
lm-git diff --staged
lm-git diff --base main
lm-git diff --base main --to en
```

Lockfiles (`*.lock`, `package-lock.json`, `pnpm-lock.yaml`) and `*.min.js` are omitted from
the diff text; `files` still lists all changed files. If there are
no changes, the command ends with an input error.

## Draft a Commit Message

`lm-git commit-message` drafts a message for the staged changes. The
prompt requires Conventional Commits (title up to 72 characters):

```sh
git add bericht.md
lm-git commit-message
lm-git commit-message --to en
```

`lm-git` does not create a commit; the message is only printed.

## Draft and Create a Pull Request

`lm-git pr` drafts a pull request for the current branch. Without options, it is
only displayed; with `--create`, it is created on GitHub; with `--update <NUMMER>`, it is replaced:

```sh
lm-git pr
lm-git pr --base main
lm-git pr --create
lm-git pr --create --draft --base main
lm-git pr --update 7
```

Before creating, `lm-git` checks that the branch is not itself the target branch and
has been fully pushed. The main branch is detected as the target branch as long as
no `--base` is specified. GitHub requires `gh`; notes on tests are under
[Known Limitations](../../README.md#known-limitations).

## Draft and Create an Issue

`lm-git issue` creates an issue from a file or stdin. Without options, the draft is
only printed:

```sh
lm-git issue notizen.txt
lm-git issue notizen.txt --create
lm-git issue notizen.txt --update 7
cat notizen.txt | lm-git issue --to en
```

`gh` is needed only for `--create` and `--update`. The draft contains title and body and should not name an author
or a tool.

## Branches, Push, and Pull

These commands do not need a model:

```sh
lm-git branch-create feat/neu
lm-git branch-delete feat/neu
lm-git push
lm-git pull
```

- `branch-create` creates the branch and checks it out. The name is checked beforehand.
- `branch-delete` deletes only a local branch that has already been merged. The
  main branch is protected if it is recognizable (`origin/HEAD`, `main`, or `master`).
- `push` pushes the current branch to `origin` and sets the upstream. It pushes the
  main branch only with `--allow-default`.
- `pull` fetches new commits only as a fast-forward (`git pull --ff-only`). Without new commits,
  it reports „bereits aktuell“ (already up to date).

`lm-git` writes on GitHub only with `--create`, `--update`, or `push`. Further protection mechanisms are under [Security](../explanation/security.md#further-limits).
