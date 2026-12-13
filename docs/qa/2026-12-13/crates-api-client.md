# Qodo review: crates/api-client

- Date: 2026-12-13
- Commit reviewed: `431f8130d2706bea1f0025a8f6d39d6481eb5ebe` (branch `main`)
- Scope: `crates/api-client`
- Mode: `--full --deep`
- Reviewed as a partial tree. Each finding below was checked against the full tree at the reviewed commit. The only consumer of the crate in the workspace is `crates/web-ui` (a `wasm32` browser build, `crates/web-ui/Cargo.toml:19`), so native-only code paths have no production caller at this commit.

## Findings

### Identity test tokens travel in cleartext

- Level: action_required · Security
- Location: `crates/api-client/src/identity.rs:192`
- Status: fixed (cc051e5)

Most of this is already guarded, and action_required overstates it. The only caller is the admin page (`crates/web-ui/src/pages/admin/identity.rs:654`), which uses the signed-in client. `post_json` runs `apply_headers`, and that refuses to send over a non-HTTPS, non-loopback base URL when the session has either a bearer token or a dev identity (`crates/api-client/src/client.rs:537-541`). So a signed-in admin cannot send the sample token in cleartext, and an anonymous client would only get a 401 from an admin endpoint. The CSAT and unsubscribe tokens (`crates/api-client/src/portal_extras.rs:263-298`) come from the mail link that already opened the page on that same origin, so this client exposes nothing new about them. One real gap remains. The crate has its own rule that a request carrying a credential in its body must not follow redirects, and it uses `post_json_without_redirect` for that (`client.rs:449-450`, used for the portal login and setup tokens). `test_identity_provider` uses plain `post_json` instead, so a 307/308 from the server would replay the sample token to the redirect target. This is low impact (the configured server would have to redirect), but the fix is cheap: route it through the no-redirect helper.

Resolution: `test_identity_provider` now goes through `post_json_authenticated_without_redirect` (the no-redirect path with the session's headers; `redirect: error` on wasm) and refuses a non-blank sample token over plain HTTP to a remote host, also for an anonymous client. Test: `identity_sample_token_is_not_sent_over_remote_http`.

### Debug output prints raw credentials

- Level: remediation_recommended · Security
- Location: `crates/api-client/src/portal.rs:223-226`
- Status: fixed (cc051e5)

`Auth` has a hand-written redacting `Debug` (`crates/api-client/src/auth.rs:32-38`), but the other types that carry tokens use derived `Debug`, so `{:?}` prints the token. These are `SessionInput` (`portal.rs:184`), `PortalSession` with the portal bearer token (`portal.rs:224`), `BootstrapRequest` (`setup.rs:46`), `IdentityProviderTest` (`identity.rs:75`), `MassUpdateInput` and `BundleReplyPreview` (`helpdesk_admin.rs:556`, `:589`). No code in `crates/web-ui/src` debug-formats these values today (searched for `{:?}` and `dbg!`), so nothing leaks now. This is hardening that matches the existing `Auth` treatment, and severity is low.

Resolution: `SessionInput`, `PortalSession`, `BootstrapRequest` and `IdentityProviderTest` have hand-written `Debug` that prints `[redacted]` for the token. `MassUpdateInput.preview_tokens` and `BundleReplyPreview.token` are left as they are: they are SHA-256 digests of the reviewed reply (`crates/helpdesk/src/links.rs`), not credentials. Test: `debug_output_redacts_credentials`.

### Blank sign-ins can replace a session

- Level: remediation_recommended · Correctness
- Location: `crates/api-client/src/auth.rs:287-289`
- Status: fixed (cc051e5)

`sign_in` does not reject blank credentials, and `apply_headers` then drops the header (`client.rs:537`, `:541`). The server can still accept that header-less `/me` call: in dev mode the extractor falls back to the configured default user (`DEV_DEFAULT_USER`, `crates/core/src/auth.rs:950-952`, `apps/api/src/main.rs:145`). The login page passes the typed value straight through (`crates/web-ui/src/pages/login.rs:118-119`), so an empty dev e-mail "succeeds" as the default user while the stored session reports `is_signed_in() == false`. This happens in dev mode only and the impact is small. A blank-credential check in `sign_in` fixes it.

Resolution: `sign_in` refuses a blank e-mail or token with `InvalidConfig` before the `/me` probe, so the session is unchanged. Test: `blank_credentials_do_not_sign_in`.

### Language codes go into URLs unescaped

- Level: remediation_recommended · Correctness
- Location: `crates/api-client/src/favorites.rs:162`
- Status: fixed (cc051e5)

Confirmed. `update_favorite_item_remark` (`favorites.rs:162`), `upload_kb_document_draft` (`kb_admin.rs:132`) and `download_kb_document_revision_pdf` (`kb_admin.rs:161`) interpolate `language` raw. The translations module already uses `encode_segment` for the same kind of value (`translations.rs:62-63`). In `crates/web-ui/src/pages/favorites.rs:200` and `:339` the language is a free-text input, so a typo containing `/`, `?` or `#` sends the request to a different path. The caller is an authenticated staff user who can only reach endpoints they already have rights to, so this is a correctness problem, not a privilege problem.

Resolution: `update_favorite_item_remark`, `upload_kb_document_draft` and `download_kb_document_revision_pdf` percent-encode the language with `encode_segment`.

### Login calls ignore the caller's HTTP client settings

- Level: remediation_recommended · Reliability
- Location: `crates/api-client/src/client.rs:459-462`
- Status: fixed (cc051e5)

Confirmed for native builds. The native `post_json_without_redirect` builds a fresh default `reqwest::Client` (`client.rs:459-461`). So the portal session exchange (`portal.rs:432`) and setup-token bootstrap (`setup.rs:106`) ignore whatever was passed to `with_http_client`, including the proxy, roots and timeouts. No caller has this problem today: `crates/web-ui` is wasm-only and never calls `with_http_client`, and the wasm variant uses browser `fetch` with `redirect: error` (`client.rs:488`). It is a latent library defect for any future native consumer. Severity is low until one exists.

Resolution: On native builds a caller can pass a client without redirects through `Client::with_no_redirect_http_client`; the credential-in-body requests use it (and `with_session` keeps it). Without one they still build a default client without redirects, and `with_http_client` documents this. A redirect policy cannot be set per request in `reqwest`, so the caller's own client cannot be reused for these requests.

### Dot segments in path values reach other endpoints

- Level: informational · Security
- Location: `crates/api-client/src/customer_details.rs:306`
- Status: fixed (cc051e5)

Confirmed. `encode_segment` passes `.` unchanged (`customer_details.rs:306`), so a value of `..` is normalised away when `reqwest` parses the URL. Percent-encoding the dots would not help either, because the WHATWG URL parser also treats `%2e%2e` as a dot segment. The fix is to reject `.` and `..` outright. The values that matter come from outside the code: the CSAT and unsubscribe tokens taken from a link (`crates/web-ui/src/pages/portal_extras.rs:640`, `:750`). These calls are unauthenticated (`client.rs:419`), so a crafted link can only make the browser call another public endpoint on the same server without credentials. Informational is the right level.

Resolution: `Client::url` rejects a path with a `.` or `..` segment, also percent-encoded (`%2e`), before the query, so no interpolated value can change the endpoint. Test: `dot_segments_in_a_path_are_rejected`.

### Redirects disclose development identity

- Level: remediation_recommended · Security
- Location: `crates/api-client/src/client.rs:39`
- Status: dismissed (dev identity is not a credential off a loopback dev server; bearer is stripped)

`reqwest`'s default redirect policy strips `Authorization` on a cross-host redirect, so the production credential is covered. What can still follow a redirect is `X-Dev-User` (an e-mail address) and `X-Company-Id` (a UUID). Neither grants anything to a third party. Dev auth only listens on loopback unless an operator acknowledges it explicitly (`crates/core/src/auth.rs:121-134`), and `apply_headers` already refuses to send the dev identity to a non-HTTPS remote host (`client.rs:537-538`). The redirect would also have to come from the configured server itself. The only real consumer is the browser build, where `fetch`, not this policy, handles redirects.

### Public reads fail with saved credentials

- Level: remediation_recommended · Correctness
- Location: `crates/api-client/src/auth.rs:268-269`
- Status: dismissed (no reachable session has credentials on an insecure remote URL; public callers use anonymous clients)

A session with non-blank credentials and an insecure remote base URL cannot be set up through the crate. `sign_in` probes `/me` with the candidate session, and `apply_headers` rejects it before anything is stored (`auth.rs:287-295`, `client.rs:537-541`). The web UI's public reads also use anonymous clients, never the signed-in session. These are the environment banner (`Client::new`, `crates/web-ui/src/components/banners.rs:74`), the public knowledge base (`Session::anonymous`, `crates/web-ui/src/pages/kb.rs:14-15`) and the portal pages (`crates/web-ui/src/components/portal_shell.rs:34-38`). `auth_providers` has no caller in `crates/web-ui`.
