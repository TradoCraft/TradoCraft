# Qodo review: .github (workflows and dependabot)

- Date: 2026-12-13
- Commit reviewed: `431f8130d2706bea1f0025a8f6d39d6481eb5ebe` (branch `main`)
- Scope: `.github` (CI, release, android-release, security, wiki, windows-demo workflows, dependabot)
- Mode: `--full --deep`
- Reviewed as a partial tree. Qodo saw only `.github`. Each finding below was checked against the full tree at the reviewed commit (`deploy/`, `scripts/`, `app/android/`, `docs/RELEASING.md`, the wiki pages). Repository settings were checked read-only with `gh` on 2026-12-13.

## Findings

### Patch subscribers can get failed builds

- Level: action_required · Reliability
- Location: `.github/workflows/release.yml:62-66`
- Status: open

Both image jobs push the `X.Y.Z` and the floating `X.Y` tag as soon as their own build finishes (`.github/workflows/release.yml:57-66`, `:90-97`). The packaged-release smoke test only runs later in the `release` job (`:140-179`). If the smoke test, the other image job or a Windows job fails, the `X.Y` tag already points at the untested image. A `workflow_dispatch` rerun of an older patch, which `docs/RELEASING.md:87` suggests for failed releases, also moves `X.Y` back to that older build. Users are told to rely on this tag: `docs/wiki/Upgrading-and-Verifying-Releases.md:11` says to pin `0.7` to get patch releases, and `docs/wiki/Install-with-Docker.md:53` says the same. The level is right. Fix: push only `X.Y.Z` (or push by digest) in the build jobs, and move `X.Y` in the `release` job after the smoke test, and only when this version is the newest patch of its minor.

### Release images can escape smoke testing

- Level: action_required · Reliability
- Location: `.github/workflows/release.yml:157-160`
- Status: open

The Compose asset is made by putting the version into `deploy/docker-compose.release.yml`, which names images by tag (`deploy/docker-compose.release.yml:35,70,99,125`, `.github/workflows/release.yml:162-163`). The build jobs' `steps.build.outputs.digest` is used only for cosign (`:69-73`, `:100-104`). `release.yml` has no `concurrency` group, so a second run for the same tag (the tag push and a manual dispatch, or a rerun) can push a new `X.Y.Z` while this run's smoke test pulls by tag. The images that were tested, the ones this run signed and the ones a later `docker compose pull` gets can then differ. The published `docker-compose.yml` also keeps that mutable tag. `docs/RELEASING.md:116-117` tells operators to pin the digest by hand. Severity is overstated: two concurrent runs for one tag are unlikely, and a rerun builds the same source. This should be remediation_recommended. Fix: pass the digests out as job outputs, write `image@sha256:...` into the Compose asset, and add a per-tag `concurrency` group.

### Invalid Android packages can pass

- Level: action_required · Correctness
- Location: `.github/workflows/android-release.yml:66`
- Status: open

The verify step does not set `shell:` (`.github/workflows/android-release.yml:15-18` sets only `working-directory`). GitHub then runs it with `bash -e {0}`, which has no `pipefail`, so `apksigner verify ... | tee certs.txt` (`:66`) exits with `tee`'s status. If `apksigner` rejects the APK, the step only fails when the output happens to contain `CN=Android Debug` (`:67-70`), and the upload at `:74-80` still runs. The finding is real, but its impact is smaller than stated. The Gradle config already refuses to build a release without the release key and has no debug-key fallback (`app/android/app/build.gradle.kts:65-68`, `:75-85`). The output is only a workflow artifact; it is not attached to the GitHub Release. Level should be remediation_recommended. Fix: add `set -o pipefail` or `shell: bash`.

### Releases never receive their software bill of materials

- Level: remediation_recommended · Correctness
- Location: `.github/workflows/security.yml:13-14`
- Status: open

Confirmed against the live repository. The `sbom` job attaches `tradocraft.cdx.json` only on `release: published` (`.github/workflows/security.yml:13-14`, `:87-90`, `:118-123`). Version releases are created by `gh release create` with `secrets.GITHUB_TOKEN` (`.github/workflows/release.yml:196-201`), and events caused by that token do not start other workflows. The v0.7.0 release has no `tradocraft.cdx.json` among its assets. The only Security runs triggered by `release` are for the hand-made tutorial-video releases (for example the `video-tutorial-part-8-manufacturing` run on 2026-12-09), so the SBOM gets attached to those video releases instead. ADR 0069 (`docs/adr/0069-dependency-vulnerability-scanning-and-disclosure.md:48`) promises an SBOM on every release. Fix: write the SBOM in `release.yml` and upload it with the other assets (and include it in `SHA256SUMS`), or call the SBOM job as a reusable workflow. Also skip non-version releases.

### Releases can ship without scan results

- Level: remediation_recommended · Security
- Location: `.github/workflows/release.yml:43`
- Status: open

`release.yml` runs on any `v*` tag or a manual dispatch (`.github/workflows/release.yml:3-12`), and no job depends on the vulnerability, secret or licence checks. Those checks run on pull requests, pushes to `main` and a weekly schedule, and skip `release` events (`.github/workflows/security.yml:6-15`, `:37`, `:53`, `:72`). The intended order (merge through a PR, CI green on `main`, then tag; `docs/RELEASING.md:72-79`) means the tagged commit is normally scanned already. Nothing enforces that order, though. The `main` ruleset is disabled and `main` has no branch protection (checked with `gh api`), and no tag ruleset exists. Fix: call `security.yml` (vulnerabilities, secrets, licences) as a required job before the publishing jobs in `release.yml`.

### Android key access lacks a ref gate

- Level: remediation_recommended · Security
- Location: `.github/workflows/android-release.yml:14-15`
- Status: open

The job checks out whatever ref triggered it (`.github/workflows/android-release.yml:20`). That can be any `v*` tag, or any branch through `workflow_dispatch` (`:5-8`). The job then decodes the keystore and builds with the repository secrets (`:47-62`). The only environments are `copilot` and `github-pages`, so no protected signing environment exists, and no tag ruleset limits who can push `v*`. Only people with write access can reach these paths, since fork PRs get no secrets and `pull_request` is not a trigger. Such a person could, however, run a modified build on an unreviewed branch with the production signing key. `app/android/SIGNING.md:46` already mentions environment secrets. Fix: move the four secrets into an `android-release` environment limited to `v*` tags (optionally with a required reviewer), and reject non-tag refs in the job.

### Build jobs inherit publishing access

- Level: remediation_recommended · Security
- Location: `.github/workflows/release.yml:14-17`
- Status: open

`contents: write`, `packages: write` and `id-token: write` are set for the whole workflow (`.github/workflows/release.yml:14-17`). `release-info` (`:20-40`) and `windows-app` (`:106-131`) need none of them. `windows-app` runs a third-party action (`subosito/flutter-action@v2`) and `flutter pub get` / `flutter build`, which execute dependency code, while holding a token that can push GHCR packages and an OIDC identity that cosign would accept as the release workflow. The called `windows-demo.yml` already limits itself to `contents: read` (`.github/workflows/windows-demo.yml:25-26`). Fix: set `permissions: contents: read` at the top and grant `packages: write` + `id-token: write` only to the two image jobs, and `contents: write` + `id-token: write` only to `release`.

### Release tooling can change unreviewed

- Level: remediation_recommended · Security
- Location: `.github/workflows/release.yml:49-50`
- Status: open

`security.yml` pins every action to a commit SHA (`.github/workflows/security.yml:41`, `:113`). `release.yml`, `android-release.yml`, `wiki.yml`, `ci.yml` and `windows-demo.yml` use mutable tags instead: `docker/*@v4/@v7`, `sigstore/cosign-installer@v3`, `subosito/flutter-action@v2`, `actions/setup-java@v6`, `dtolnay/rust-toolchain@stable`, `Swatinem/rust-cache@v2` (`.github/workflows/release.yml:49-57`, `:116`, `:186`; `.github/workflows/android-release.yml:37-41`; `.github/workflows/windows-demo.yml:35-36`). In the release and Android jobs, a moved or compromised tag runs with package write, OIDC signing identity or the decoded Android keystore. Dependabot's `github-actions` ecosystem (`.github/dependabot.yml`) keeps SHA pins up to date, so pinning costs little. Pinning matters most for the third-party actions in jobs that hold secrets. The permissions part of this finding is the same issue as "Build jobs inherit publishing access" above.

### New generated files can go uncommitted

- Level: remediation_recommended · Correctness
- Location: `.github/workflows/ci.yml:90`
- Status: open

`git diff --exit-code lib/api/generated` (`.github/workflows/ci.yml:90`) only compares tracked files. The generated client is committed (1435 tracked files under `app/lib/api/generated`, output directory set in `app/swagger_parser.yaml:5`). A generator run that only adds a new file (for example a new model for a new schema) passes this check, and `flutter analyze` / `flutter test` then run against the freshly generated file, so they pass too. A clean checkout would not compile. Fix: also fail on untracked files, for example `git add -N lib/api/generated && git diff --exit-code` or a check that `git status --porcelain lib/api/generated` is empty.

### Older edits can overwrite the wiki

- Level: remediation_recommended · Reliability
- Location: `.github/workflows/wiki.yml:29-33`
- Status: open

`publish` is serialized by the `wiki-publish` group (`.github/workflows/wiki.yml:29-31`), but each run checks out its own event commit (`:33`) and mirrors it with `rsync --delete` (`:45`). The order is set by which run's `check` job finishes first, not by commit order. If two `docs/wiki/**` pushes land close together, the older run can publish last and leave the wiki one commit behind until the next wiki push or manual dispatch. It does no lasting harm, and a rerun of the workflow fixes it, so informational would fit better. Fix: check out `main` (`ref: main`) in `publish` rather than the event SHA, or skip the push when the checked-out SHA is not the tip of `main`.

### One release can mix source revisions

- Level: remediation_recommended · Correctness
- Location: `.github/workflows/release.yml:22-26`
- Status: open

`release-info` outputs only the tag name and version (`.github/workflows/release.yml:22-37`). Each later job checks out `refs/tags/<tag>` again on its own (`:46-48`, `:79-81`, `:113-115`, `:137`, `:146-148`), and `--verify-tag` (`:201`) only checks that the tag exists. If the tag is moved during a run, the images, Windows packages and Compose asset could come from different commits. `docs/RELEASING.md:87-88` forbids moving a published tag, but no tag ruleset enforces it. This only happens if someone moves the tag on purpose while the run is going, so informational fits better. Fix: output the commit SHA from `release-info` and check out that SHA everywhere.

### Wiki failures give the wrong remedy

- Level: informational · Observability
- Location: `.github/workflows/wiki.yml:41-43`
- Status: open

The clone sends stderr to `/dev/null` (`.github/workflows/wiki.yml:41`), and every failure is reported as "the wiki repository does not exist yet" (`:42`). An auth failure, a network error or a GitHub outage leads the operator to create a wiki page that already exists. Fix: keep stderr (with the token masked, which Actions does automatically for `github.token`) and print the hint only as a possible cause.

## Dismissed

### Android releases can omit the bundle

- Level: remediation_recommended · Reliability
- Location: `.github/workflows/android-release.yml:77-80`
- Status: dismissed (a missing bundle already fails the build step)

It is true that `if-no-files-found: error` applies to the whole multi-path input (`.github/workflows/android-release.yml:74-80`). But the bundle is built in the same step as the APK under `bash -e` (`:55-62`), so a failed `flutter build appbundle` stops the job before the upload. The output path is Flutter's fixed default. The bundle could only go missing while the APK exists if a reviewed change added flavors or renamed the output without updating the path.

### Main branch CI runs cancel each other

- Level: informational · Reliability
- Location: `.github/workflows/ci.yml:15-17`
- Status: dismissed (intended and documented at ci.yml:14)

The behavior is intended: `.github/workflows/ci.yml:14` says "A newer push to the same branch or pull request cancels the run it supersedes". The comment at `:4-5` is about the trigger (push to `main` instead of every branch), not about each commit getting a run that completes. Every commit on `main` has already passed CI in its pull request, and the newest commit on `main` always finishes its run, which is the "CI is green on `main`" check that `docs/RELEASING.md:72` asks for before tagging.
