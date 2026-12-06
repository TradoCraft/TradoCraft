# Sign-in and MFA

**Purpose.** Connect the customer's identity provider so staff sign in with real accounts, and enforce multi-factor authentication (MFA) for the roles that need it.

Technical background: [ADR 0055](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0055-configurable-identity-providers.md) (verification on the server), [ADR 0053](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0053-interactive-sign-in.md) (sign-in in the app). Full provider checklists: [identity-provider-setup.md](https://github.com/TradoCraft/TradoCraft/blob/main/docs/runbooks/identity-provider-setup.md). Manual test plan: [oidc-signin-manual-tests.md](https://github.com/TradoCraft/TradoCraft/blob/main/docs/runbooks/oidc-signin-manual-tests.md).

## How much is verified

- **Keycloak: verified** with a spike (Keycloak 26.4.7): authorization code with PKCE, refresh with rotation, revocation and logout.
- **Microsoft Entra ID: from Microsoft documentation only.** No tenant was available. Test it with a throwaway tenant (section 5 of the manual-tests runbook) before relying on it, and expect corrections.
- Other OpenID Connect providers: use the generic Keycloak checklist; not separately tested.

## Prerequisites

- `AUTH_MODE=oidc` on the API ([[Configuration-Reference]]). `AUTH_MODE=dev` has no real sign-in.
- The company exists and its first administrator was created with an e-mail address that exists at the identity provider ([[First-Run-and-Bootstrap]]).
- The API's issuer URL is https and public. Plain http and internal addresses are only for development (`ALLOW_INSECURE_IDP_URLS=true`, refused unless `AUTH_MODE=dev` or a loopback `BIND_ADDR`).

## Concepts

- The app is a **public client**: no client secret is created or stored anywhere.
- Identity providers are configured **in the app**: Administration > Identity providers (permission `identity.admin`, API `/api/v1/admin/identity-providers`). Use the **Test** button on a real token.
- `OIDC_ISSUER` and `OIDC_AUDIENCE` (optional `OIDC_CLIENT_ID`, `OIDC_SCOPES`, default `openid profile email`) define only a read-only emergency **fallback** provider. Set both or neither. With neither and no database provider, every request answers 401 (the bootstrap token still works).
- Providers can only be added by an administrator of the **primary company** (the first company created).
- A provider stores users as `<issuer>|<sub>`. A user is linked to an identity on first sign-in by e-mail, according to the provider's e-mail rule.

## Steps

1. Choose the provider. Make sure each user has a **verified** e-mail address there: the default policy `require_verified_claim` refuses the first sign-in of a user whose provider does not mark the e-mail as verified. Other rules exist: `subject_only` ("only existing subjects"), `trust_provider_email` (only for a single-tenant directory the company fully controls, together with `allowed_email_domains`).
2. Register the application at the provider with the checklist below.
3. Sign in once as the first administrator (through the fallback variables, or a provider already added) and add the provider under Administration > Identity providers.
4. Press **Test** with a real token. Check that the token is accepted, `aud` matches, and the e-mail resolves to a TradoCraft user.
5. Sign in as a second user to check linking.
6. Set the MFA policy (below) and restart the API.
7. When a database provider works, remove the fallback if you used one (see "Moving off the fallback").

### Checklist: Keycloak and other generic OpenID Connect providers

1. Client type OpenID Connect, client id `tradocraft-app` (any stable id).
2. **Client authentication Off** (public client), **Standard flow** On, direct access grants Off, implicit flow Off.
3. **PKCE method `S256`.**
4. Valid redirect URIs: `http://127.0.0.1/*` (desktop loopback; any port; `http://localhost:<port>` is rejected), the Android scheme `com.tradocraft.app:/oauth2redirect`, later the web `auth.html` URL. Valid post logout redirect URIs: `http://127.0.0.1/*`. Web origins: `+`.
5. Audience mapper (only when sending the access token): client scope `<client>-dedicated`, mapper type **Audience**, included client audience = the client id, **Add to access token** on.
6. Refresh tokens: the optional client scope `offline_access` must exist on the client, and users need the realm role `offline_access` (a realm import does not grant it, new realms do). Turn on revoke refresh token (rotation).
7. Users: `emailVerified` true.
8. In TradoCraft choose the preset "Keycloak" (or generic): issuer `https://<host>/realms/<realm>` (no trailing slash), client id `tradocraft-app`, audience = the client id, scopes `openid profile email offline_access`, token to send `id_token` (default) or `access_token` with the mapper, e-mail claim `email`, verification claim `email_verified`, policy `require_verified_claim`.
9. **Test** with a real token.

### Checklist: Microsoft Entra ID (documentation only, not verified)

1. App registration, single tenant, name `tradocraft`, no redirect URI yet. Note the Application (client) ID and Directory (tenant) ID. Never delete and re-create the registration: the user `sub` is per application and every user would look new.
2. Authentication: add platform **Mobile and desktop applications** with the redirect `com.tradocraft.app:/oauth2redirect`. Add `http://127.0.0.1/callback` of type `InstalledClient` through the manifest (`replyUrlsWithType`); use `127.0.0.1`, not `localhost`. Set **Allow public client flows** = Yes. For the web later: platform **Single-page application** with the `auth.html` URL (not "Web").
3. Expose an API: Application ID URI `api://<client-id>`; scope `access_as_user` (admins and users); add the same client id under authorized client applications.
4. Manifest: `"requestedAccessTokenVersion": 2`. Without it the token is a v1 token with another issuer and audience, and the API rejects it.
5. API permissions: Microsoft Graph delegated `openid`, `profile`, `email`, `offline_access`, plus your API's `access_as_user`. **Grant admin consent** and check every row says "Granted".
6. Token configuration: optional claims `email` and `xms_edov` (e-mail domain owner verified) on the ID token (and access token if you send it).
7. In TradoCraft choose the preset "Microsoft Entra ID": issuer `https://login.microsoftonline.com/<tenant-id>/v2.0` (the tenant GUID, never `common`), client id = the Application ID, audience = the API's client id (same GUID; read the real `aud` from the Test button), scopes `openid profile email offline_access api://<client-id>/access_as_user`, token to send `access_token`, e-mail claim `email` (or `preferred_username`), verification claim `xms_edov`.
8. **Test**: `iss` ends with `/v2.0`, `aud` equals the audience, the e-mail resolves to a user.

Caution: Entra does not return `xms_edov` for every user (no verified domain, guests, some tenants), and then the first sign-in is refused. Pick one: (a) add the optional claim and check a real token carries it; (b) link the subject by hand (below) with the `subject_only` rule; (c) `trust_provider_email` only for a single-tenant directory the company controls, with `allowed_email_domains`.

## Linking users

- First sign-in binds the identity to the user with the same e-mail, if the provider's e-mail rule allows it.
- To link by hand: "Link identity" on the users page, or `PUT /api/v1/admin/users/{id}/oidc-subject` with body `{"issuer": "<issuer>", "subject": "<sub>"}`. An empty subject clears the link; the user is then bound by e-mail at the next sign-in.

## Moving off the fallback

Users who signed in through `OIDC_ISSUER` have a bare `sub`; database providers need `<issuer>|<sub>` and never accept a bare one. A database provider and the fallback cannot share an issuer (409). Supported order, with an administrator who can sign in through a **different** provider: remove `OIDC_ISSUER` and `OIDC_AUDIENCE` and restart; add and test the database provider; set or clear each affected user's subject. Moving to a provider with a different issuer has no conflict: add it first, fix the users, remove the fallback last. If the issuer is the installation's only provider, this order cannot be completed through the product. Read the full procedure, including the SQL recovery, in the [runbook](https://github.com/TradoCraft/TradoCraft/blob/main/docs/runbooks/identity-provider-setup.md#migrating-existing-users-from-the-oidc_issuer-fallback-to-a-database-provider) before you start.

## Staff MFA

1. Configure factor enrolment (for example authenticator-app TOTP), recovery codes and administrator resets **at the identity provider**. Test its recovery procedure with a test administrator before enforcing MFA for production roles.
2. Set on the API:

   ```bash
   OIDC_MFA_ROLES=admin,sales_manager     # or * for all staff; blank leaves it to the provider
   # OIDC_MFA_ACR=<exact acr value>      # optional
   ```

   Role names must be known staff roles, or the API refuses to start. By default a covered role's token must carry `mfa` in its signed `amr` array. If the provider uses an authentication context, set `OIDC_MFA_ACR` to the exact value it issues **only after** MFA; it requires `OIDC_MFA_ROLES`, and then `acr` or `acrs` must contain it even if `amr` says `mfa`. Configure each enabled issuer with the same semantics. For Entra, check the claims of the token actually sent: the ID token and access token can differ.
3. If the MCP service is deployed, give it the same `OIDC_MFA_ROLES` and `OIDC_MFA_ACR`.
4. Restart the API (and MCP service).

Role requirements apply to the company selected by the request. `AUTH_MODE=dev` and customer portal sign-in are outside this policy.

## Verify

- A password-only token for a covered role gets HTTP 403; a token with the MFA evidence succeeds; switching company checks the roles of the new membership.
- A rejected user can sign out and sign in again after satisfying the provider's MFA.
- The access token lifetime does not matter to the app (it refreshes when a token expires within 120 s); disabling a user at the provider signs the app out at the next refresh (`invalid_grant`).

## Common problems

- **First sign-in refused:** the e-mail is not verified at the provider (see the e-mail rule above).
- **Entra: API rejects the token:** `requestedAccessTokenVersion` is not 2 (`iss` is `https://sts.windows.net/...`), or the audience does not equal the real `aud`.
- **Entra: `AADSTS50011`:** the redirect uses `localhost`; use `127.0.0.1`. **`AADSTS65001`:** admin consent or the pre-authorisation is missing.
- **Keycloak: `not_allowed: Offline tokens not allowed`:** the user lacks the realm role `offline_access`.
- **Every request 401:** no database provider and neither `OIDC_ISSUER` nor `OIDC_AUDIENCE` set.
- **The app waits after a rejected redirect:** the provider shows its own error page; check the redirect URIs.
- **A user who signed in via the fallback cannot sign in through a database provider:** qualify or clear the subject (above).

More: [[Troubleshooting]].
