//! Every route is closed unless it is listed as open (ADR 0164).
//!
//! Permission checks are made by the handlers, one by one, so a new handler can forget one. This
//! test calls **every** operation of the API as three people:
//!
//! 1. **Nobody**: without signing in the answer is 401.
//! 2. **A colleague without any right**: a member of the company with no role gets 403 "missing
//!    permission ...".
//! 3. **A colleague who may only read**: a member with the role `viewer`, which has every `*.read`
//!    right and nothing else, gets the same 403 from every operation that is not a GET.
//!
//! What is meant to be different is in `route_permission_exceptions.txt`, with the reason. The
//! test fails for an operation that behaves differently and is not listed, and for a line that is
//! no longer needed.
//!
//! The operations come from the OpenAPI document, which the router itself is built from, so a new
//! route is covered without touching this test. The path, the query and the body are made up from
//! the document's schemas: the handler has to be reached, not to succeed. Routes that are added
//! next to the document are found in the sources and have to be named in [`UNDOCUMENTED`].
//!
//! What it does not prove: that the right which is asked is the *correct* one, or that a handler
//! which shows less to who has fewer rights hides the right things.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{json, Map, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

mod common;

const NO_RIGHTS: &str = "no-rights@example.com";
const READER: &str = "reader@example.com";

/// The id in every path, query and body.
const ID: &str = "00000000-0000-7000-8000-000000000001";

/// Values a schema calls a text while the handler knows a fixed set, and picks the right by it:
/// start of the path, parameter, value.
const VALUES: &[(&str, &str, &str)] = &[
    ("/api/v1/chatter/", "kind", "quotation"),
    ("/api/v1/events/records", "entity_type", "customer"),
    ("/api/v1/external-refs", "entity", "products"),
    ("/api/v1/me/editor-drafts/", "kind", "ticket_note"),
    ("/api/v1/suppliers/", "valid_from", "2031-03-03"),
    ("/api/v1/translations/", "domain", "documents"),
    ("/api/v1/translations/", "language", "en"),
];

/// Routes that are not in the OpenAPI document: file, path as it is written there, and per method
/// the operation to call. A method alone is not called: it holds no data of a company.
const UNDOCUMENTED: &[(&str, &str, &[&str])] = &[
    ("apps/api/src/lib.rs", "/api-docs/openapi.json", &["GET"]),
    ("apps/api/src/lib.rs", "/app", &["GET"]),
    ("apps/api/src/lib.rs", "/health", &["GET"]),
    (
        "crates/imports/src/scripts.rs",
        "/imports/scripts",
        &["GET /api/v1/imports/scripts"],
    ),
    (
        "crates/imports/src/scripts.rs",
        "/imports/scripts/{id}/preview",
        &["POST /api/v1/imports/scripts/{id}/preview"],
    ),
];

/// One operation with everything needed to call it.
struct Operation {
    /// `METHOD /path/{as}/documented`
    name: String,
    method: String,
    uri: String,
    content_type: Option<String>,
    body: Vec<u8>,
}

/// What a schema accepts, as small as possible.
fn sample(doc: &Value, schema: &Value) -> Value {
    if let Some(r) = schema["$ref"].as_str() {
        return sample(doc, doc.pointer(&r[1..]).expect("schema exists"));
    }
    if let Some(first) = schema["enum"].as_array().and_then(|e| e.first()) {
        return first.clone();
    }
    if let Some(all) = schema["allOf"].as_array() {
        let mut merged = Map::new();
        for part in all {
            match sample(doc, part) {
                Value::Object(o) => merged.extend(o),
                other => return other,
            }
        }
        return Value::Object(merged);
    }
    for key in ["oneOf", "anyOf"] {
        if let Some(options) = schema[key].as_array() {
            let mut out = options
                .iter()
                .find(|o| o["type"] != "null")
                .map_or(Value::Null, |o| sample(doc, o));
            // Fields next to the choice, for example of a flattened enum.
            if let (Value::Object(out), Value::Object(own)) = (&mut out, object(doc, schema)) {
                out.extend(own);
            }
            return out;
        }
    }
    let kind = match &schema["type"] {
        Value::Array(kinds) => kinds.iter().find(|k| *k != "null").and_then(Value::as_str),
        kind => kind.as_str(),
    };
    match kind {
        Some("string") => json!(match schema["format"].as_str() {
            Some("uuid") => ID,
            Some("date") => "2031-03-03",
            Some("date-time") => "2031-03-03T10:00:00Z",
            // Also a decimal number, which the document does not tell apart from a text.
            _ => "1",
        }),
        Some("integer" | "number") => schema.get("minimum").cloned().unwrap_or(json!(1)),
        Some("boolean") => json!(false),
        Some("array") => json!([]),
        Some("null") => Value::Null,
        _ => object(doc, schema),
    }
}

/// The required fields of an object.
fn object(doc: &Value, schema: &Value) -> Value {
    let required = schema["required"].as_array().cloned().unwrap_or_default();
    required
        .iter()
        .filter_map(Value::as_str)
        .map(|name| (name.to_string(), sample(doc, &schema["properties"][name])))
        .collect::<Map<_, _>>()
        .into()
}

fn text(v: Value) -> String {
    match v {
        Value::String(s) => s,
        other => other.to_string(),
    }
}

/// Every operation of the document.
fn documented() -> Vec<Operation> {
    let doc = serde_json::to_value(tradocraft_api::openapi()).unwrap();
    let mut out = Vec::new();
    for (path, item) in doc["paths"].as_object().unwrap() {
        for (method, op) in item.as_object().unwrap() {
            let mut uri = path.clone();
            let mut query = Vec::new();
            for p in op["parameters"].as_array().into_iter().flatten() {
                let name = p["name"].as_str().unwrap();
                let fixed = VALUES
                    .iter()
                    .find(|(start, param, _)| path.starts_with(start) && *param == name);
                let value =
                    fixed.map_or_else(|| text(sample(&doc, &p["schema"])), |v| v.2.to_string());
                if p["in"] == "path" {
                    uri = uri.replace(&format!("{{{name}}}"), &value);
                } else if p["in"] == "query" && p["required"] == true {
                    query.push(format!("{name}={value}"));
                }
            }
            assert!(
                !uri.contains('{'),
                "{method} {path}: undocumented path parameter"
            );
            if !query.is_empty() {
                uri = format!("{uri}?{}", query.join("&"));
            }
            let content = op["requestBody"]["content"].as_object();
            let (content_type, body) = match content.and_then(|c| c.iter().next()) {
                Some((t, c)) if t == "application/json" => (
                    Some(t.clone()),
                    sample(&doc, &c["schema"]).to_string().into_bytes(),
                ),
                Some((t, _)) => (Some(t.clone()), b"1".to_vec()),
                None => (None, Vec::new()),
            };
            let method = method.to_uppercase();
            out.push(Operation {
                name: format!("{method} {path}"),
                method,
                uri,
                content_type,
                body,
            });
        }
    }
    out
}

fn operations() -> Vec<Operation> {
    let mut all = documented();
    for name in UNDOCUMENTED.iter().flat_map(|(_, _, ops)| *ops) {
        let Some((method, path)) = name.split_once(' ') else {
            continue;
        };
        all.push(Operation {
            name: name.to_string(),
            method: method.into(),
            uri: path.replace("{id}", ID),
            content_type: Some("application/json".into()),
            body: b"{}".to_vec(),
        });
    }
    all
}

async fn member(db: &PgPool, email: &str, roles: &[&str]) {
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, $2, $2)")
        .bind(id)
        .bind(email)
        .execute(db)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO core.user_companies (user_id, company_id, roles, is_default)
         SELECT $1, id, $2, true FROM core.companies ORDER BY id LIMIT 1",
    )
    .bind(id)
    .bind(roles)
    .execute(db)
    .await
    .unwrap();
}

/// Records whose own kind says which right is needed: without them the answer is 404 before any
/// right is asked.
async fn records(db: &PgPool) {
    for sql in [
        "INSERT INTO chatter.messages (id, company_id, record_kind, record_id, kind)
         SELECT $1, id, 'quotation', $1, 'system' FROM core.companies ORDER BY id LIMIT 1",
        "INSERT INTO chatter.activities (id, company_id, record_kind, record_id, kind, summary,
                                         assignee_id, due_date, created_by)
         SELECT $1, uc.company_id, 'quotation', $1, 'todo', 'Call', uc.user_id, '2031-03-03', uc.user_id
         FROM core.user_companies uc ORDER BY uc.company_id LIMIT 1",
        "INSERT INTO core.external_refs (id, company_id, entity, record_id, source, external_id)
         SELECT $1, id, 'products', $1, 'old', '1' FROM core.companies ORDER BY id LIMIT 1",
    ] {
        let done = sqlx::query(sql)
            .bind(ID.parse::<Uuid>().unwrap())
            .execute(db)
            .await
            .unwrap();
        assert_eq!(done.rows_affected(), 1);
    }
}

/// The API without its limits per client address, and the two colleagues.
async fn api(db: PgPool) -> axum::Router {
    let state = common::seeded_state(db).await;
    member(&state.db, NO_RIGHTS, &[]).await;
    member(&state.db, READER, &["viewer"]).await;
    records(&state.db).await;
    tradocraft_api::app_with_guard(
        state,
        Default::default(),
        Default::default(),
        &tradocraft_core::cors::CorsConfig::Any,
        Default::default(),
        Default::default(),
        tradocraft_api::ApiGuardConfig {
            public_per_minute: 0,
            auth_per_minute: 0,
            ..Default::default()
        },
    )
}

/// Status and message of the answer. The body of a success is not read: a live stream never ends.
async fn call(app: &axum::Router, op: &Operation, user: Option<&str>) -> (StatusCode, String) {
    let mut req = Request::builder().method(op.method.as_str()).uri(&op.uri);
    if let Some(user) = user {
        req = req.header("x-dev-user", user);
    }
    if let Some(t) = &op.content_type {
        req = req.header("content-type", t);
    }
    let res = app
        .clone()
        .oneshot(req.body(Body::from(op.body.clone())).unwrap())
        .await
        .unwrap();
    let status = res.status();
    if status.is_success() {
        return (status, String::new());
    }
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body = String::from_utf8_lossy(&bytes).into_owned();
    let message = serde_json::from_str::<Value>(&body)
        .ok()
        .and_then(|v| v["message"].as_str().map(str::to_string));
    (status, message.unwrap_or(body))
}

// ---- The exceptions ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rule {
    /// Answers without signing in.
    Public,
    /// Answers a colleague without any right.
    Everyone,
    /// Not a GET, and answers a colleague who may only read.
    Read,
}

impl Rule {
    fn word(self) -> &'static str {
        match self {
            Rule::Public => "public",
            Rule::Everyone => "everyone",
            Rule::Read => "read",
        }
    }
}

type Exceptions = BTreeSet<(Rule, String)>;

/// Lines of `rule | METHOD /path | reason`.
fn parse_exceptions(list: &str) -> Exceptions {
    let mut out = Exceptions::new();
    for (n, line) in list.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.splitn(3, '|').map(str::trim).collect();
        let rule = [Rule::Public, Rule::Everyone, Rule::Read]
            .into_iter()
            .find(|r| r.word() == parts[0]);
        let (Some(rule), true) = (rule, parts.len() == 3 && parts[2].len() > 5) else {
            panic!(
                "line {}: expected `rule | METHOD /path | reason`: {line}",
                n + 1
            );
        };
        assert!(
            out.insert((rule, parts[1].to_string())),
            "line {}: listed twice: {line}",
            n + 1
        );
    }
    out
}

/// What the answers say about an operation, with what to show when it is not listed. An operation
/// that is open to more people is only named once.
fn finding(
    nobody: &(StatusCode, String),
    no_rights: &(StatusCode, String),
    reader: Option<&(StatusCode, String)>,
) -> Option<(Rule, String)> {
    let said = |(status, message): &(StatusCode, String)| format!("{} {message}", status.as_u16());
    // 401 for a colleague: the route wants another kind of sign-in, such as the customer portal's.
    let refused = |(status, message): &(StatusCode, String)| {
        *status == StatusCode::UNAUTHORIZED
            || *status == StatusCode::FORBIDDEN && message.starts_with("missing permission ")
    };
    if nobody.0 != StatusCode::UNAUTHORIZED {
        return Some((Rule::Public, said(nobody)));
    }
    if !refused(no_rights) {
        return Some((Rule::Everyone, said(no_rights)));
    }
    reader
        .filter(|r| !refused(r))
        .map(|r| (Rule::Read, said(r)))
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn every_route_is_closed_unless_it_is_listed(db: PgPool) {
    let app = api(db).await;
    let mut found: BTreeMap<(Rule, String), String> = BTreeMap::new();
    let all = operations();
    assert!(all.len() > 900, "only {} operations", all.len());
    for op in &all {
        let nobody = call(&app, op, None).await;
        let no_rights = call(&app, op, Some(NO_RIGHTS)).await;
        let reader = match op.method.as_str() {
            "GET" => None,
            _ => Some(call(&app, op, Some(READER)).await),
        };
        if let Some((rule, said)) = finding(&nobody, &no_rights, reader.as_ref()) {
            found.insert((rule, op.name.clone()), said);
        }
    }
    let listed = parse_exceptions(include_str!("route_permission_exceptions.txt"));
    let mut msg = String::new();
    for ((rule, op), said) in found.iter().filter(|(k, _)| !listed.contains(*k)) {
        msg.push_str(&format!(
            "{} | {op} | REASON   # answered {said}\n",
            rule.word()
        ));
    }
    if !msg.is_empty() {
        msg = format!(
            "These routes are more open than the rule. Ask for a right with `user.require(...)?` \
             before anything else in the handler, or, when it is meant to be open, add the line \
             with the reason to apps/api/tests/route_permission_exceptions.txt:\n\n{msg}"
        );
    }
    for (rule, op) in listed.iter().filter(|k| !found.contains_key(*k)) {
        msg.push_str(&format!(
            "\nNo longer needed, remove it: {} | {op}",
            rule.word()
        ));
    }
    assert!(msg.is_empty(), "{msg}");
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries {
        let p = e.unwrap().path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

/// Path and method of the `.route("...", get(a).post(b))` calls, also over several lines. Whatever
/// else is called on the route, such as `any` or `layer`, counts as a method too, and a route
/// without a call has an empty one: neither is in [`UNDOCUMENTED`], so it is noticed.
fn added_routes(src: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for rest in src.split(".route(").skip(1) {
        let Some((path, handlers)) = rest
            .trim_start()
            .strip_prefix('"')
            .and_then(|r| r.split_once('"'))
        else {
            continue;
        };
        let (mut depth, mut in_text, mut word) = (0, false, String::new());
        let mut methods = Vec::new();
        for c in handlers.chars() {
            match c {
                '"' => in_text = !in_text,
                _ if in_text => {}
                '(' => {
                    if depth == 0 {
                        methods.push(word.to_uppercase());
                    }
                    depth += 1;
                }
                ')' if depth == 0 => break,
                ')' => depth -= 1,
                _ => {}
            }
            if c.is_alphanumeric() || c == '_' {
                word.push(c);
            } else {
                word.clear();
            }
        }
        if methods.is_empty() {
            methods.push(String::new());
        }
        out.extend(methods.into_iter().map(|m| (path.to_string(), m)));
    }
    out
}

#[test]
fn every_method_of_an_added_route_is_found() {
    let src = r#"
        Router::new()
            .route("/a", get(list).post(create))
            .route(
                "/b",
                axum::routing::put(|| async { reply("(", None) }).delete(remove),
            )
            .route("/c", any(all))
            .route("/d", handlers)
            .layer(cors());
        kind.route(id);
    "#;
    let found = added_routes(src);
    let found: Vec<(&str, &str)> = found.iter().map(|(p, m)| (&p[..], &m[..])).collect();
    assert_eq!(
        found,
        [
            ("/a", "GET"),
            ("/a", "POST"),
            ("/b", "PUT"),
            ("/b", "DELETE"),
            ("/c", "ANY"),
            ("/d", ""),
        ]
    );
}

#[test]
fn routes_beside_the_document_are_known() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    rust_files(&root.join("apps/api/src"), &mut files);
    for e in std::fs::read_dir(root.join("crates")).unwrap() {
        rust_files(&e.unwrap().path().join("src"), &mut files);
    }
    let mut found = BTreeSet::new();
    for f in files {
        let rel = f
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .into_owned();
        for (path, method) in added_routes(&std::fs::read_to_string(&f).unwrap()) {
            found.insert((rel.replace('\\', "/"), path, method));
        }
    }
    let known: BTreeSet<(String, String, String)> = UNDOCUMENTED
        .iter()
        .flat_map(|(file, path, ops)| ops.iter().map(move |op| (file, path, op)))
        .map(|(file, path, op)| {
            let method = op.split(' ').next().unwrap();
            (file.to_string(), path.to_string(), method.to_string())
        })
        .collect();
    assert_eq!(
        found, known,
        "every method of a route outside the OpenAPI document has to be in UNDOCUMENTED"
    );
}

#[test]
fn a_forgotten_check_is_found() {
    let answer = |status, message: &str| (status, message.to_string());
    let closed = answer(StatusCode::UNAUTHORIZED, "unauthorized");
    let refused = answer(StatusCode::FORBIDDEN, "missing permission orders.write");
    let rule = |nobody: &_, no_rights: &_, reader: Option<&_>| {
        finding(nobody, no_rights, reader).map(|(rule, _)| rule)
    };
    assert_eq!(rule(&closed, &refused, None), None);
    assert_eq!(rule(&closed, &refused, Some(&refused)), None);
    assert_eq!(rule(&closed, &closed, Some(&closed)), None);
    // Whatever comes instead of the refusal: the handler went on.
    for open in [
        answer(StatusCode::OK, ""),
        answer(StatusCode::NOT_FOUND, "order not found"),
        answer(StatusCode::UNPROCESSABLE_ENTITY, "name is empty"),
        answer(StatusCode::FORBIDDEN, "not your order"),
    ] {
        assert_eq!(rule(&open, &closed, Some(&closed)), Some(Rule::Public));
        assert_eq!(rule(&closed, &open, Some(&open)), Some(Rule::Everyone));
        assert_eq!(rule(&closed, &refused, Some(&open)), Some(Rule::Read));
    }
}

#[test]
fn exceptions_need_a_reason_and_are_listed_once() {
    let list = parse_exceptions("# why\n\npublic | GET /a/{id} | opened by a link\n");
    assert_eq!(list, [(Rule::Public, "GET /a/{id}".into())].into());
    for wrong in [
        "public | GET /a",
        "public | GET /a | ",
        "open | GET /a | a reason",
        "read | PUT /a | a reason\nread | PUT /a | a reason",
    ] {
        assert!(
            std::panic::catch_unwind(|| parse_exceptions(wrong)).is_err(),
            "{wrong}"
        );
    }
}
