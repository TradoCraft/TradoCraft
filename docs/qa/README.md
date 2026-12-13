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
2. Verify the selected remote base with `git ls-remote origin <base-ref>` and
   fetch it with `git fetch origin <base-ref>:refs/remotes/origin/<base-branch>`.
   Confirm that `git ls-tree <empty-commit>` has no output. Create the scratch
   worktree and make it the current directory:

   ```sh
   git worktree add --detach <scratch> <empty-commit>
   cd <scratch>
   ```

3. From inside the scratch worktree, check out only the scope's files from the
   reviewed commit and stage those explicit paths (never `git add -A`):

   ```sh
   git restore --source <reviewed-commit> --worktree -- <scope>
   git add -- <explicit-scope-paths>
   ```

4. Still inside the scratch worktree, run
   `qodo review --full --base <empty-commit> <scope>/`.

   If the review fails with `MT-REPO-NO-CREDENTIAL` (`repo_not_connected`),
   Qodo has no access to `TradoCraft/TradoCraft`. Do not retry the same
   command. Until the repository is connected again, review against the
   fork, which shares the object network and so already has the empty base
   commit:

   ```sh
   qodo review --full --deep --repo PolyglotOpenstreetmap/TradoCraft \
     --base <empty-commit> <scope>/
   ```

   Check first that the fork's `main` matches the reviewed commit
   (`gh api repos/PolyglotOpenstreetmap/TradoCraft/branches/main --jq .commit.sha`)
   and that the empty commit resolves there
   (`gh api repos/PolyglotOpenstreetmap/TradoCraft/commits/<empty-commit>`).
   Nothing needs to be pushed to the fork. For several scopes at once, add
   `--async --json` and collect each result with `qodo review status <id>`.
5. In the original checkout, triage the findings, record them in
   `docs/qa/<date>/<scope>.md`, and add a row to `INDEX.md`.

## Rules

- Record the reviewed commit SHA in every report.
- No secrets, customer data or private import material in reports.
- Status per finding is `open`, `fixed (<sha>)`, `dismissed (<reason>)`, `deferred`,
  or `needs-check`.
- Use `needs-check` when a scoped review reports a missing workspace manifest,
  test fixture, or workspace migration directory or scanner input, as in the
  [core review](2026-12-09/crates-core.md). Check the full tree at the reviewed
  commit and then update the status with the result.
