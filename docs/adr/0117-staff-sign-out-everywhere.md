# 0117 — Signing staff out everywhere

**Status:** Accepted (follows up [ADR 0111](0111-staff-token-revocation.md))

**Context.** Since ADR 0111, signing out ends the one token it is called with. A person who lost a
laptop or phone, or who signed in on a computer they no longer have at hand, could not end that
token. An administrator could deactivate the membership, but that only refuses the token in that
company, not in another company the person belongs to, and the token works there again once the
membership is reactivated. Customers of the portal can already sign out everywhere
(`DELETE /portal/sessions`), because the portal keeps its own sessions. Staff tokens come from the identity provider, and the API
does not keep a list of the tokens it has seen.

Options considered:
* *Record every token on first use and revoke them all.* A write on the first request of every
  token, and a table that grows with every sign-in.
* *Ask the identity provider to end the person's sessions.* Not every provider offers it, the API
  would need administrative rights at the provider, and issued access tokens stay valid anyway.
* *A time per person; tokens issued before it are refused.* One column, and the token's issue time
  (`iat`) is in every token the supported providers issue.

**Decision.**
1. `DELETE /api/v1/me/sessions` sets `core.users.tokens_valid_after` to the database's current time
   (never earlier than a time already set) and records `sign_out_everywhere` in the audit trail,
   under the person's default company. Like signing out (ADR 0111), it needs only a token that
   verifies and is not ended yet: no company, role or MFA check.
2. Every staff request with a verified token refuses it with 401 when its `iat` is at or before
   that time. A token without a readable `iat` is refused once the time is set: it cannot show
   that it is newer. The check shares one query with the revoked-token lookup of ADR 0111, so it
   adds no round-trip.
3. A token issued in the same second as the sign-out is refused too, because `iat` is usually in
   whole seconds; so is a new token whose `iat` lags behind the database clock. Signing in again a
   moment later gives one that works. The other way round, when the identity provider's clock runs
   ahead of the database's, a token issued in that margin just before the sign-out has an `iat`
   after the time set and keeps working until it expires; the margin is the clock difference,
   usually a few seconds at most. The time set is also when the sign-out's transaction began
   (`now()`), so a token issued while that transaction runs, a few milliseconds, keeps working too
   if a second boundary falls inside it: it was issued during the sign-out, not before it.
4. Entries of `core.revoked_tokens` for that person are kept until their tokens expire, as before:
   when a token was revoked says nothing about when it was issued, and a token whose `iat` is ahead
   of the database clock would otherwise work again.
5. An open live-event stream of a staff token checks the token before each event and ends once it
   is signed out, by itself or everywhere.
6. The app (profile menu) and the web UI (top bar) offer **Sign out everywhere** when signed in
   with a token, after a confirmation. This device is only signed out once the server has answered;
   when it cannot be reached, the person stays signed in and is told, so they do not believe their
   other devices are signed out. With development sign-in there are no tokens and nothing to end.

**Consequences.** The person is signed out on every device at once and signs in again where they
want to go on working. The session at the identity provider is not ended: a browser or app still
signed in there can get a new token without a password, so for a lost device the person, or an
administrator, also ends the sessions at the provider (Entra ID: revoke sessions; Keycloak: sign
out all sessions). An administrator can still deactivate the membership, which refuses the
person's tokens in that company only; an administrator action to sign another person out everywhere is not part of this, since a person
can belong to more than one company.
