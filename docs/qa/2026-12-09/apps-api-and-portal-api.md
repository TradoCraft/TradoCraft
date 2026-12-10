# Qodo review: apps/api + apps/portal-api

- Date: 2026-12-09
- Commit reviewed: `143f5ad12deb0f51aa6af1febc02879bb5e5b6e4` (branch `feat/supplier-calendar-screen`)
- Scope: `apps/api`, `apps/portal-api` (113 files, ~2.9 MB)
- Mode: `--full`, auto depth
- Note: `apps/api/tests/common/keys/*.pem` are skipped by the CLI as secrets.

## Findings

### API tests fail to compile

- Level: action_required · Reliability
- Location: `apps/api/tests/common/idp.rs:15-17`
- Status: dismissed (review artifact: the test keys were excluded from the submission, they exist in the repo)

The shared identity-provider fixture uses `include_str!` to load three RSA keys that are missing from the new test tree, and `identity.rs` separately embeds the first key. Rust resolves these files at compile time, so test targets that import `common` fail to build even if their tests never use the identity provider.

### Restarts skip failed extra seed files

- Level: remediation_recommended · Reliability
- Location: `apps/api/src/main.rs:96-97`
- Status: open

`seed_if_empty` commits the development company before calling `seed_configurators`, and `main` calls `load_extra_seed` only on the launch that creates the company, with the loader committing each file separately. If configurator loading or an extra seed file fails, startup exits with the company and any earlier successful files already committed, so the next launch skips the missing configurator or the failed file and all files after it, even after the error is corrected.

### Portal limiter memory has no cap

- Level: remediation_recommended · Reliability
- Location: `apps/portal-api/src/limit.rs:67-70`
- Status: open

`Limiter::check` inserts a bucket for every new client key, while `State::prune` only removes idle buckets and never caps the map. When many distinct client keys are active in the same minute, both limiter maps can grow past the pruning threshold, and their scans run while holding locks needed by other requests.

### Concurrent requests get extra quota

- Level: remediation_recommended · Correctness
- Location: `apps/portal-api/src/limit.rs:73-75`
- Status: open

`Limiter::check` overwrites `bucket.seen` even when the supplied timestamp is older than the timestamp already recorded. If requests sharing a bucket acquire the lock out of timestamp order, the older request moves the refill clock backward and the next request can credit time that was already counted.

### Portal downloads can outlast deadlines

- Level: remediation_recommended · Reliability
- Location: `apps/portal-api/src/lib.rs:159-160`
- Status: open

`protect` applies the timeout only until `next.run(request)` returns a response, not while that response's body is sent. When the portal serves a static file under `/app`, the body can keep streaming after the configured deadline because it is polled outside that timeout.

### Portal stops drop active requests

- Level: remediation_recommended · Reliability
- Location: `apps/portal-api/src/main.rs:135-137`
- Status: open

The portal server's graceful-shutdown future listens only for Ctrl+C, unlike the staff server, which delegates to the shared shutdown helper. On Unix, stopping the portal with SIGTERM terminates the process without giving Axum a chance to drain in-flight requests.

### Missing portal routes pass the test

- Level: informational · Correctness
- Location: `apps/portal-api/tests/surface.rs:178-182`
- Status: open

`no_staff_route_exists_on_the_portal_server` counts customer operations from the bundled contract and only rejects `405 Method Not Allowed` for those operations. If a customer route is removed altogether, its `404 Not Found` response satisfies the assertion and the contract-based count stays unchanged.

### Product tests miss unrelated results

- Level: informational · Correctness
- Location: `apps/api/tests/e2e_products.rs:74-77`
- Status: open

The related-products test flattens both endpoints of every compatible rule and only checks for the counterpart's product code. If the endpoint returns the entire compatibility catalog for either product, the seeded pair still satisfies both assertions without proving that the returned rules are scoped to the requested product.

