# 0115 — Machine sign-in: service accounts and access keys

**Status:** Accepted and implemented (extends [ADR 0004](0004-authentication.md); the open part
of item 3 of [ADR 0112](0112-supplier-catalogues.md) and item 1 of
[ADR 0114](0114-integrator-packs.md))

**Context.** Staff sign in through an identity provider (ADR 0004, 0053, 0055): a person, a
browser, often a second factor. A tool has none of these: the script that loads an integrator's
pack (ADR 0114), a nightly price import, a configurator that pushes quotations (ADR 0033, which
already has the role `integration` and assumed a service account). Until now such a tool had to
borrow the token of a person, which expires within the hour, ties the tool to somebody's
employment and writes that person's name in the audit trail. Client-credential tokens of the
identity provider would solve it for one provider and need set-up at every other; the
installation should be able to give a tool access by itself.

**Decision.**

1. **A service account is a user that is not a person.** It is a row in `core.users` with
   `is_service`, a name, and a membership with roles in exactly one company, so everything that
   records who did something (audit trail, `created_by`) works unchanged and shows the name of
   the account. It has no real e-mail address (`service-<id>@service.invalid`) and is never
   resolved by the identity provider sign-in, the development header, or the first-sign-in
   binding by e-mail. It is not listed among the members of the company and cannot be picked as
   an assignee or technician.

2. **An access key signs a service account in.** It is called an access key, not an API
   token: it is a password for a program and has nothing to do with the tokens of a language
   model. A key is `tcs_` followed by 64 hexadecimal
   characters (256 random bits), sent as `Authorization: Bearer tcs_…`. Only its SHA-256 is
   stored, with the last four characters to tell keys apart; the key itself is in the answer
   that creates it and nowhere afterwards. The prefix tells it apart from a token of the
   identity provider, so both work side by side in every mode that has staff sign-in
   (`AUTH_MODE=oidc` and `dev`; not the portal server).

3. **A key belongs to one company.** The request acts in the company the account belongs to.
   An `X-Company-Id` naming another company is refused (403).

4. **Keys end.** Every key has an expiry of 1 to 366 days (90 when not given). A key can
   be revoked at once, and a deactivated account signs in with none of its keys. An account can
   have up to five valid keys, so a key is replaced without downtime: create the next one,
   switch the tool over, revoke the old one. `last_used_at` (to the minute) shows whether a key
   is still in use. Unknown, revoked and expired keys answer 401; a deactivated account 403.
   An event stream (`/events/records`) opened with a key checks the key again before each
   event and ends once the key is revoked or has expired. A clone of the database revokes
   every key it copies (ADR 0048).

5. **Roles as for a person, minus the keys to the house.** An administrator gives the account
   any of the existing roles. Two are made for machines: `integration` (ADR 0033) pushes in
   configured quotations, and `deployer` brings an installation's configuration in. The deployer
   has `imports.admin`, `products.read`, `products.write`, `prices.write`,
   `configurator.design`, `configurator.use` and `purchasing.read`: enough to load a pack
   (ADR 0114), to import the product catalogue, and to install a configurator that reads
   purchase prices (ADR 0112), and nothing of customers, documents, stock or the
   administration. `prices.write` came with price zones and their markups in packs; it also
   lets the account change price lists, which is the same kind of master data. The history of
   imports shows a run only to those who may read its entity, so the deployer sees the runs of
   the product catalogue and not, say, of customers. Whatever the
   roles, `admin` included, a request signed in with an access key never has `users.admin` or
   `identity.admin`: a machine cannot create users, service accounts or keys, change roles, or
   change who may sign in. A leaked key therefore cannot be turned into a lasting one. The
   module switches of the company apply as for everyone.

6. **Administration.** `users.admin` manages service accounts:
   `GET`/`POST /admin/service-accounts`, `PUT /admin/service-accounts/{id}` (name, roles,
   active), `POST /admin/service-accounts/{id}/keys` and
   `DELETE /admin/service-accounts/{id}/keys/{key_id}`. Creating, changing, issuing and
   revoking are audit events on the account. The Flutter app and the web UI both have the
   section *Service accounts* under Administration.

**Consequences.**

- The MFA policy for roles (`OIDC_MFA_ROLES`, ADR 0004) does not apply to a key: a machine has
  no second factor. Giving a service account a role is the administrator's decision to let a
  secret alone act with that role; the expiry, the revocation and point 5 bound the damage.
- A key is a bearer secret. It belongs in the secret store of the tool, not in a repository,
  and must only travel over TLS.
- Keys that are not used are not noticed by anyone but `last_used_at`; there is no reminder
  before a key expires.

**Not decided here.**

1. Narrower permissions for one key than the roles of its account (scopes), and more roles made
   for typical tools (a nightly supplier price import, for example, needs purchasing rights the
   deployer does not have).
2. A reminder before a key expires, and a limit on the source address of a key.
3. Client-credential tokens of an identity provider as a second way for a machine to sign in.
