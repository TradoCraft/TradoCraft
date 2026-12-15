# 0004 — OIDC authentication, roles per company in the ERP

**Status:** Accepted

**Decision.**
* Production: OpenID Connect. The API verifies bearer tokens against the issuer's JWKS
  (`AUTH_MODE=oidc`, `OIDC_ISSUER`, `OIDC_AUDIENCE`). If the company uses Microsoft 365, Entra ID
  is the identity provider — no Keycloak to operate for 20–50 users.
* The identity provider proves *who* someone is; the ERP decides *what* they may do. Users are
  provisioned in `core.users`; on first login the token subject is bound to the user by e-mail.
* Roles per company map to permissions in code (`core::auth::role_grants`), checked in handlers.
* `AUTH_MODE=dev` trusts an `X-Dev-User` header for local development only.
* Signing out revokes the token used on the API as well, so a copy left behind stops working
  ([ADR 0111](0111-staff-token-revocation.md)).

**Multi-factor authentication (D9).** The identity provider enrols and verifies factors,
issues and invalidates recovery codes, and handles administrator resets and their audit records.
TradoCraft does not store factor secrets or recovery codes. Deployments can require MFA
for selected staff roles via `OIDC_MFA_ROLES`. The API checks the roles in the requested
company and the signed authentication claims on every request. With no role policy configured,
the identity provider alone decides when MFA is required. See the
[staff MFA setup](../runbooks/identity-provider-setup.md#staff-multi-factor-authentication).
The customer portal has separate authentication.

**Next.** Field-level restrictions (e.g. purchase prices and margins hidden from sales).
