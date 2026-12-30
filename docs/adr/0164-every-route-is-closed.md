# 0164 — Every route is closed unless it is listed as open

**Status:** Accepted (implemented)

**Context.** Each handler asks for the right it needs (`user.require(...)`). That keeps the right next to the
code it protects, and some rights depend on the record or on the input. But a new handler can forget it, and
nothing noticed: it compiles, it works, and it is open to every colleague.

**Decision.** The checks stay in the handlers. The test `apps/api/tests/route_permissions.rs` calls **every**
operation of the API and expects a refusal:

| Who calls | Expected answer |
|---|---|
| nobody (not signed in) | 401 |
| a colleague without any role | 403 "missing permission ...", or 401 on the portal's routes |
| a colleague with the role `viewer` (every `*.read` right, nothing else), for everything but a GET | the same |

- Any other answer, also 404 or 422, counts as open: the handler went on before it asked for a right. So a
  handler asks for the right **first**, before it looks at the input or reads a record. When the right
  depends on the record, it first asks for one of the possible rights with `require_any`.
- What is open on purpose is in `route_permission_exceptions.txt`, one line per operation with the reason. A
  line that is no longer needed fails the test too.
- The operations come from the OpenAPI document, which the router is built from, so a new route is covered by
  itself. The path, query and body are made up from the schemas. Routes added beside the document are found in the
  sources and have to be named in the test.

**Alternatives.** Reading the sources for a missing `require` does not follow helpers and cannot see the order of the
checks. A right per route in a layer around the router cannot express rights that depend on the record,
and would put them in two places.

**Consequences.**

- The first run found no route that gave or changed data without its right. Ten handlers (repairs, field jobs,
  planning proposals) looked at the input or the record first and now ask first.
- Not proven: that a handler asks for the *right* right, that a list leaves out what a user may not see,
  or that a right which is asked later, for a part of the input, is asked at all. Those need their own tests.
- A handler whose right depends on a stored record needs that record in the test's data.
