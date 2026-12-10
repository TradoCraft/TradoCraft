# QA reviews

Whole-folder code reviews run with the Qodo CLI. One file per scope per run,
stored under `docs/qa/<date>/`, with a summary row in `INDEX.md`.

## How a run is done

Qodo reviews diffs, so a folder is reviewed by presenting it as all-new
files against an empty base commit. This is done locally in a scratch git
worktree; nothing is pushed to any remote.

1. `git worktree add --detach <scratch> <commit>`; in it, create an empty base
   commit on an orphan branch.
2. Check the scope's files out of the reviewed commit, stage explicit paths
   only (never `git add -A`).
3. `qodo review --full --base <empty-commit> <scope>/`.
4. Triage the findings, record them in `docs/qa/<date>/<scope>.md`, add a row
   to `INDEX.md`.

## Rules

- Record the reviewed commit SHA in every report.
- No secrets, customer data or private import material in reports.
- Status per finding: `open`, `fixed (<sha>)`, `dismissed (<reason>)`, `deferred`.
