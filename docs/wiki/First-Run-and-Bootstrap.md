# First run and bootstrap

**Purpose.** Turn an empty database into a working company with its first administrator.

## How it works

On an empty database the app offers **Set up a new company** on the sign-in screen (and in the add-environment dialog). The wizard asks for:

- the company: name, legal name, VAT number, country, currency, language;
- the first administrator: e-mail and display name;
- the bootstrap token, when the server requires one;
- a review step, then it creates everything.

It creates the company, the administrator (role `admin`), numbering sequences, a warehouse `MAIN` with its locations, the price zones Z1 to Z5, and a starting set of site baseline types and attributes. Units of measure come with the migrations. There is no demo catalogue ([ADR 0047](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0047-company-bootstrap.md)).

It works **once**, only while no company exists. Two simultaneous calls give one success and one 409. A company name that already exists is refused with 409.

## Prerequisites

- The API is running against an empty database with `SEED_DEV_DATA` not `true` (with the demo seed there is already a company).
- Real sign-in: `AUTH_MODE=oidc` and `BOOTSTRAP_TOKEN` set.

## Steps with real sign-in (`AUTH_MODE=oidc`)

1. Generate a long random token and set it in the API's environment, then start the API:

   ```bash
   openssl rand -hex 24      # the value for BOOTSTRAP_TOKEN
   ```

   Without the token the setup endpoint answers 404.
2. Set `OIDC_ISSUER` and `OIDC_AUDIENCE` (optionally `OIDC_CLIENT_ID`, `OIDC_SCOPES`) so the administrator can sign in afterwards. They define a read-only fallback provider; you add the real providers in the app ([[Sign-in-and-MFA]]). The API can start without them if the database already has providers; with neither, every request answers 401 and the bootstrap still works with the token.
3. In the app, point it at the server, choose **Set up a new company** and fill in the wizard, including the token. Use the administrator's real e-mail address.
4. The administrator signs in through the identity provider with **that same e-mail address**. The first sign-in binds the identity to the account, and only when the provider marks the e-mail as verified (`email_verified` must be true). Make sure the account with that e-mail belongs to the intended person.
5. Remove `BOOTSTRAP_TOKEN` from the environment and restart the API.

## Steps in dev mode (`AUTH_MODE=dev`)

The token is optional (enforced when set). The administrator's e-mail becomes the dev user and the app signs in as that user immediately. For evaluation only.

## Without the app

```bash
curl -X POST localhost:8080/api/v1/setup/bootstrap -H 'content-type: application/json' \
  -d '{"name": "Acme", "country_code": "BE", "currency": "EUR",
       "default_language": "en", "admin_email": "me@acme.example",
       "admin_display_name": "Me", "token": "..."}'
```

`GET /api/v1/setup/status` returns `needs_setup`, `token_required` and `auth_mode`; it needs no sign-in.

## Verify

- The request answers 201 and the wizard says the company exists.
- The administrator signs in and sees the company. The audit trail records `company` / `bootstrapped`.
- A second attempt now fails (the endpoint only works while no company exists).

## Dev sign-in versus real sign-in

| | `AUTH_MODE=dev` | `AUTH_MODE=oidc` |
|---|---|---|
| Sign-in | the client names a user in the `X-Dev-User` header; no password | token from an identity provider |
| Allowed where | loopback; other addresses only with `ALLOW_INSECURE_DEV_AUTH=true` | anywhere |
| Demo data | `SEED_DEV_DATA=true` allowed | refused (the API stops at start-up) |
| Bootstrap token | optional | required, else 404 |

The code defaults `AUTH_MODE` to `oidc` when the variable is unset; `.env.example` sets `dev` for development.

## Common problems

- **404 on setup:** `AUTH_MODE` is not `dev` and `BOOTSTRAP_TOKEN` is not set.
- **The app does not offer to set up a company:** `needs_setup` is false. Either a company exists already, or setting up is switched off (see 404).
- **403:** the token is missing or wrong.
- **409:** a company already exists, the name is taken, or the administrator's e-mail belongs to a deactivated user.
- **The administrator cannot sign in afterwards:** the e-mail differs from the identity provider's, or the provider does not mark it as verified. See [[Sign-in-and-MFA]].
- **"The setup token is not sent over an unencrypted connection to another computer":** use an `https://` address. The app sends the token over plain http only to the same computer.
- **429:** too many attempts. The API allows 10 a minute per address (`API_AUTH_RATE_PER_MINUTE`, [[Configuration-Reference]]). Behind a proxy, set `API_TRUSTED_PROXIES`, or everybody counts as one address.
- Send the token only over TLS, also without the app: it is in the request body.

Next: [[Sign-in-and-MFA]], [[Users-Roles-and-Modules]].
