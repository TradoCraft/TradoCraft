# QA reviews

Whole-folder code reviews run with the Qodo CLI. One file per scope per run,
stored under `docs/qa/<date>/`, with a summary row in `INDEX.md`.

## How a run is done

Qodo reviews diffs, so a folder is reviewed by presenting it as all-new
files against an empty base commit. Qodo clones the comparison base from
the repository remote. Only the empty base needs a remote ref. Prepare the
reviewed changes in a local scratch worktree.

1. Reuse an empty base already available on the repository remote, such as
   `refs/heads/qa/empty-base`. If one must be created, use a scratch worktree
   and make an empty commit on an orphan branch before checking out any
   reviewed files. With authorization to publish the base, run
   `git push origin HEAD:refs/heads/qa/empty-base` from that orphan branch.
   Stop the full-folder run if there is no remote empty base and publishing
   one is unavailable.
2. Verify the base SHA with `git ls-remote origin refs/heads/qa/empty-base` and
   fetch it with `git fetch origin refs/heads/qa/empty-base:refs/remotes/origin/qa/empty-base`.
   Confirm that `git ls-tree <empty-commit>` has no output. Create a detached
   scratch worktree at that SHA with `git worktree add --detach <scratch> <empty-commit>`.
   Check only the scope's files out of the reviewed commit and stage those
   explicit paths (never `git add -A`).
3. `qodo review --full --base <empty-commit> <scope>/`.
4. Triage the findings, record them in `docs/qa/<date>/<scope>.md`, add a row
   to `INDEX.md`.

## Rules

- Record the reviewed commit SHA in every report.
- No secrets, customer data or private import material in reports.
- Status per finding is `open`, `fixed (<sha>)`, `dismissed (<reason>)`, `deferred`,
  or `needs-check`.
- Use `needs-check` when a scoped review reports a missing workspace manifest,
  test fixture, or workspace migration directory or scanner input, as in the
  [core review](2026-12-09/crates-core.md). Check the full tree at the reviewed
  commit and then update the status with the result.
