# 0111 — Revoking a staff token on sign-out

**Status:** Accepted (follows up [ADR 0004](0004-authentication.md))

**Context.** Staff sign in with an OpenID Connect access token from the identity provider. The API
checks it by signature, issuer, audience and expiry (ADR 0055) and then looks the person and the
membership up, so deactivating either refuses the token at once. Signing out, however, only made
the app and the web UI forget the token: a copy left on a shared computer, in a browser's storage
or in a log kept working until it expired, which is up to the provider's token lifetime (an hour
for Entra ID and Keycloak by default, longer where configured).

Options considered:
* *The provider's revocation endpoint (RFC 7009).* Ends the refresh token at the provider, but
  most providers do not revoke issued JWT access tokens, and the API never asks the provider about
  a token it can check itself. The apps do not hold a refresh token yet either.
* *Short-lived tokens only.* A provider setting the API cannot enforce, and it still leaves a
  window.
* *Introspection on every request.* A round-trip to the provider per request, and not every
  provider offers it.
* *A list of revoked tokens in the database.* One indexed lookup per request; no change at the
  provider.

**Decision.**
1. `DELETE /api/v1/me/session` revokes the bearer token it is called with. The API stores a
   SHA-256 hash of the token's signed part, header and payload (`core.revoked_tokens`), with the
   person and the token's `exp` (rounded up, and at most 9999-12-31, which a later `exp` is kept
   until), and records `sign_out` in the audit trail. The
   token itself is never stored. The signature is left out of the hash because one token can be
   sent with more than one valid signature encoding (an ECDSA signature and its mirror image both
   verify); each of them is the same token and must be refused.
   Signing out needs only a token that verifies and is not revoked yet: no company, role or MFA
   check, so a membership switched off in the company the client names cannot stop it.
2. Every request with a verified token checks that list and answers 401 for a revoked token.
3. Entries are kept until a day after the token would have expired anyway; each sign-out removes
   older ones, so the table stays as small as the number of recent sign-outs.
4. The app and the web UI call the endpoint before they forget the token, and wait for it a few
   seconds at most (5 in the app, 3 in the web UI, where a request still running when the tab
   closes can be cancelled). Without an answer in that time, or when the server cannot be
   reached, they sign out locally all the same; the token then lives until it expires, as
   before. A session the user switched to while waiting is left alone.
5. Only the token used is revoked: other devices of the same person stay signed in. With
   development sign-in (`AUTH_MODE=dev`) there is no token and the call does nothing.

**Consequences.** One primary-key lookup is added to every staff request. A stolen token can be
ended by signing out with it; ending every token of a person, for a lost device whose token is not
at hand, is done by signing out everywhere ([ADR 0117](0117-staff-sign-out-everywhere.md)).
Deactivating a membership refuses the token in that company only: it still works in another
company of the person, and in that company again once the membership is reactivated.
