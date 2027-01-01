//! Customer portal: passwordless login, what a customer may see, and revocation.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, call_portal, setup};
use serde_json::{json, Value};
use sqlx::PgPool;
use tradocraft_helpdesk::mailer::{process_system_mail, Mailer};

const COMPANY: &str = "00000000-0000-7000-8000-000000000001";
const JAN: &str = "jan.peeters@alpha.example"; // Alpha, nl, formal, scope customer
const SOFIE: &str = "sofie.maes@alpha.example"; // Alpha, nl, informal, scope own
const MARIE: &str = "marie.dupont@beta.example"; // Beta, fr
const HANS: &str = "hans.mueller@gamma.example"; // no portal access
const JAN_ID: &str = "00000000-0000-7000-8000-000000000601";
const SOFIE_ID: &str = "00000000-0000-7000-8000-000000000602";
const ALPHA: &str = "00000000-0000-7000-8000-000000000401";
const SUPPORT: &str = "support@example.com";
const UNIT_100: &str = "00000000-0000-7000-8000-000000000301";

async fn request_link(app: &axum::Router, email: &str) -> StatusCode {
    call_portal(
        app,
        None,
        Method::POST,
        "/api/v1/portal/login-links",
        Some(json!({ "company_id": COMPANY, "email": email })),
    )
    .await
    .0
}

/// The newest login mail to this address: (subject, body, token).
async fn login_mail(db: &PgPool, email: &str) -> Option<(String, String, String)> {
    let row: Option<(String, String)> = sqlx::query_as(
        "SELECT subject, body FROM core.mail_outbox WHERE to_address = $1 ORDER BY created_at DESC LIMIT 1",
    )
    .bind(email)
    .fetch_optional(db)
    .await
    .unwrap();
    row.map(|(subject, body)| {
        let start = body.find("#token=").expect("a link with a token") + "#token=".len();
        let token: String = body[start..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        (subject, body, token)
    })
}

async fn exchange(app: &axum::Router, token: &str) -> (StatusCode, Value) {
    call_portal(
        app,
        None,
        Method::POST,
        "/api/v1/portal/sessions",
        Some(json!({ "token": token })),
    )
    .await
}

/// Full login; returns the session token.
async fn login(app: &axum::Router, db: &PgPool, email: &str) -> String {
    assert_eq!(request_link(app, email).await, StatusCode::ACCEPTED);
    let (_, _, link) = login_mail(db, email).await.expect("login mail queued");
    let (status, s) = exchange(app, &link).await;
    assert_eq!(status, StatusCode::CREATED, "{s}");
    s["token"].as_str().unwrap().to_string()
}

async fn portal(
    app: &axum::Router,
    token: &str,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    call_portal(
        app,
        Some(token),
        method,
        &format!("/api/v1/portal{uri}"),
        body,
    )
    .await
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_contact_logs_in_with_a_link_that_works_once(db: PgPool) {
    let app = setup(db.clone()).await;
    assert_eq!(
        request_link(&app, "Jan.Peeters@Alpha.example").await,
        StatusCode::ACCEPTED
    );

    // The mail is in the customer's language and greets the person the way they want.
    let (subject, body, token) = login_mail(&db, JAN).await.unwrap();
    assert!(subject.contains("klantenportaal"), "{subject}");
    assert!(body.starts_with("Geachte heer Peeters,"), "{body}");
    assert!(
        body.contains("http://localhost:8081/login#token=tcl_"),
        "{body}"
    );

    // The worker sends it from the company address.
    let dir = tempfile::tempdir().unwrap();
    let sent = process_system_mail(
        &db,
        &tradocraft_core::BlobStore::temp_for_tests(),
        &Mailer::Files(dir.path().to_path_buf()),
        10,
    )
    .await
    .unwrap();
    assert_eq!(sent, 1);
    let eml = std::fs::read_to_string(
        std::fs::read_dir(dir.path())
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path(),
    )
    .unwrap();
    assert!(eml.contains("To: jan.peeters@alpha.example"), "{eml}");
    assert!(eml.contains("sales@example.com"), "{eml}");

    // Only a hash is stored.
    let leaked: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM portal.login_links WHERE encode(token_hash, 'escape') LIKE '%tcl_%'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(leaked, 0);

    let (status, s) = exchange(&app, &token).await;
    assert_eq!(status, StatusCode::CREATED, "{s}");
    assert!(s["token"].as_str().unwrap().starts_with("tcs_"));
    assert_eq!(s["profile"]["full_name"], "Jan Peeters");
    assert_eq!(s["profile"]["customer_name"], "Alpha Installaties NV");
    assert_eq!(s["profile"]["effective_language"], "nl");

    // The same link cannot be used again.
    assert_eq!(exchange(&app, &token).await.0, StatusCode::UNAUTHORIZED);
    // The session works; garbage and staff credentials do not.
    let session = s["token"].as_str().unwrap();
    let (status, me) = portal(&app, session, Method::GET, "/me", None).await;
    assert_eq!(status, StatusCode::OK, "{me}");
    assert_eq!(me["email"], JAN);
    assert_eq!(
        call_portal(&app, None, Method::GET, "/api/v1/portal/me", None)
            .await
            .0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        portal(&app, "tcs_nonsense", Method::GET, "/me", None)
            .await
            .0,
        StatusCode::UNAUTHORIZED
    );
    let (status, _) = call(&app, SUPPORT, Method::GET, "/api/v1/portal/me", None).await;
    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "a staff login is not a portal session"
    );
    // A login link is not a session.
    assert_eq!(
        portal(&app, &token, Method::GET, "/me", None).await.0,
        StatusCode::UNAUTHORIZED
    );

    // Logging out ends the session, and the audit trail records it next to the login.
    assert_eq!(
        portal(&app, session, Method::DELETE, "/session", None)
            .await
            .0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        portal(&app, session, Method::GET, "/me", None).await.0,
        StatusCode::UNAUTHORIZED
    );
    let logged: Vec<String> = sqlx::query_scalar(
        "SELECT action FROM audit.events WHERE entity = 'contact' AND entity_id = $1::uuid
           AND action IN ('portal_login', 'portal_logout') ORDER BY id",
    )
    .bind(JAN_ID)
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(logged, ["portal_login", "portal_logout"]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_login_form_does_not_reveal_who_is_a_customer(db: PgPool) {
    let app = setup(db.clone()).await;
    // Everyone gets the same answer ...
    for email in ["nobody@nowhere.example", HANS, "not-an-address", ""] {
        assert_eq!(
            request_link(&app, email).await,
            StatusCode::ACCEPTED,
            "{email}"
        );
    }
    // ... also for another company, and a deactivated person.
    let (status, _) = call_portal(
        &app,
        None,
        Method::POST,
        "/api/v1/portal/login-links",
        Some(json!({ "company_id": "00000000-0000-7000-8000-0000000000ff", "email": JAN })),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED);
    sqlx::query("UPDATE crm.contacts SET active = false WHERE id = $1::uuid")
        .bind(SOFIE_ID)
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(request_link(&app, SOFIE).await, StatusCode::ACCEPTED);
    // ... but no mail is sent to them.
    let mails: i64 = sqlx::query_scalar("SELECT count(*) FROM core.mail_outbox")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(mails, 0);
    let links: i64 = sqlx::query_scalar("SELECT count(*) FROM portal.login_links")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(links, 0);

    // Requesting again right away does not send a second mail.
    assert_eq!(request_link(&app, JAN).await, StatusCode::ACCEPTED);
    assert_eq!(request_link(&app, JAN).await, StatusCode::ACCEPTED);
    let mails: i64 = sqlx::query_scalar("SELECT count(*) FROM core.mail_outbox")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(mails, 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_failed_login_mail_still_answers_202_after_the_same_delay(db: PgPool) {
    let app = setup(db.clone()).await;
    // Queuing the mail fails for a portal user ...
    sqlx::query("ALTER TABLE core.mail_outbox RENAME TO mail_outbox_gone")
        .execute(&db)
        .await
        .unwrap();
    for email in [JAN, "nobody@nowhere.example"] {
        let started = std::time::Instant::now();
        // ... and the answer is still 202, no sooner than for anyone else.
        assert_eq!(
            request_link(&app, email).await,
            StatusCode::ACCEPTED,
            "{email}"
        );
        assert!(
            started.elapsed() >= std::time::Duration::from_millis(250),
            "{email} answered after {:?}",
            started.elapsed()
        );
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn no_login_link_is_built_on_a_portal_url_with_a_query_or_fragment(db: PgPool) {
    let app = setup(db.clone()).await;
    for url in [
        "https://portal.example.com/?lang=nl",
        "https://portal.example.com/#/",
    ] {
        sqlx::query("UPDATE core.companies SET portal_url = $2 WHERE id = $1::uuid")
            .bind(COMPANY)
            .bind(url)
            .execute(&db)
            .await
            .unwrap();
        assert_eq!(request_link(&app, JAN).await, StatusCode::ACCEPTED);
        assert!(login_mail(&db, JAN).await.is_none(), "{url}");
    }
    // A path is fine; the trailing slash is not doubled.
    sqlx::query(
        "UPDATE core.companies SET portal_url = 'https://example.com/portal/' WHERE id = $1::uuid",
    )
    .bind(COMPANY)
    .execute(&db)
    .await
    .unwrap();
    assert_eq!(request_link(&app, JAN).await, StatusCode::ACCEPTED);
    let (_, body, _) = login_mail(&db, JAN).await.expect("login mail queued");
    assert!(
        body.contains("https://example.com/portal/login#token="),
        "{body}"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn expired_links_and_links_for_former_contacts_are_refused(db: PgPool) {
    let app = setup(db.clone()).await;
    assert_eq!(request_link(&app, JAN).await, StatusCode::ACCEPTED);
    let (_, _, token) = login_mail(&db, JAN).await.unwrap();
    sqlx::query("UPDATE portal.login_links SET expires_at = now() - interval '1 second'")
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(exchange(&app, &token).await.0, StatusCode::UNAUTHORIZED);

    // Access is withdrawn between asking for the link and using it.
    assert_eq!(request_link(&app, MARIE).await, StatusCode::ACCEPTED);
    let (_, _, token) = login_mail(&db, MARIE).await.unwrap();
    sqlx::query("UPDATE crm.contacts SET portal_access = false WHERE id = '00000000-0000-7000-8000-000000000603'").execute(&db).await.unwrap();
    assert_eq!(exchange(&app, &token).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(exchange(&app, "tcl_0000").await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(exchange(&app, "").await.0, StatusCode::UNAUTHORIZED);
}

async fn staff_ticket(app: &axum::Router, contact: &str, subject: &str, internal: bool) -> Value {
    let (status, t) = call(app, SUPPORT, Method::POST, "/api/v1/tickets",
        Some(json!({ "subject": subject, "contact_id": contact, "internal": internal, "body": "INTERNAL: do not show" }))).await;
    assert_eq!(status, StatusCode::CREATED, "{t}");
    t
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_customer_sees_only_what_their_scope_allows_and_nothing_internal(db: PgPool) {
    let app = setup(db.clone()).await;
    let jans = staff_ticket(&app, JAN_ID, "Jan's question", false).await;
    let sofies = staff_ticket(&app, SOFIE_ID, "Sofie's pump", false).await;
    let hidden = staff_ticket(&app, JAN_ID, "Internal matter", true).await;
    let beta = staff_ticket(
        &app,
        "00000000-0000-7000-8000-000000000603",
        "Beta's ticket",
        false,
    )
    .await;
    let sofies_id = sofies["ticket"]["id"].as_str().unwrap();

    // Staff answers by e-mail, writes a note and logs a call on Sofie's ticket.
    call(
        &app,
        SUPPORT,
        Method::POST,
        &format!("/api/v1/tickets/{sofies_id}/notes"),
        Some(json!({ "body": "Customer is difficult" })),
    )
    .await;
    call(
        &app,
        SUPPORT,
        Method::POST,
        "/api/v1/helpdesk/calls",
        Some(json!({ "ticket_id": sofies_id, "direction": "in", "summary": "Called, angry" })),
    )
    .await;
    let (status, _) = call(
        &app,
        SUPPORT,
        Method::POST,
        &format!("/api/v1/tickets/{sofies_id}/replies"),
        Some(json!({ "body": "We will come by." })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    // Jan (scope customer) sees both tickets of his company, not the internal or Beta's.
    let jan = login(&app, &db, JAN).await;
    let (_, list) = portal(&app, &jan, Method::GET, "/tickets", None).await;
    let subjects: Vec<&str> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["subject"].as_str().unwrap())
        .collect();
    assert_eq!(subjects.len(), 2, "{list}");
    assert!(subjects.contains(&"Jan's question") && subjects.contains(&"Sofie's pump"));
    // Sofie (scope own) sees only hers.
    let sofie = login(&app, &db, SOFIE).await;
    let (_, list) = portal(&app, &sofie, Method::GET, "/tickets", None).await;
    assert_eq!(list.as_array().unwrap().len(), 1);
    assert_eq!(list[0]["subject"], "Sofie's pump");
    // After our reply the ticket waits for the customer.
    assert_eq!(list[0]["status"], "pending_customer");

    // The conversation shows what the customer got, never notes or calls.
    let (status, d) = portal(
        &app,
        &sofie,
        Method::GET,
        &format!("/tickets/{sofies_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{d}");
    let messages = d["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 1, "{d}");
    assert_eq!(messages[0]["direction"], "outgoing");
    assert_eq!(messages[0]["author_name"], "Support Agent");
    assert_eq!(messages[0]["body"], "We will come by.");
    let all = d.to_string();
    assert!(
        !all.contains("INTERNAL") && !all.contains("difficult") && !all.contains("angry"),
        "{all}"
    );

    // Not visible: a colleague's ticket (scope own), internal, another customer's. All 404.
    for t in [&jans, &hidden, &beta] {
        let id = t["ticket"]["id"].as_str().unwrap();
        assert_eq!(
            portal(&app, &sofie, Method::GET, &format!("/tickets/{id}"), None)
                .await
                .0,
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            portal(
                &app,
                &sofie,
                Method::POST,
                &format!("/tickets/{id}/messages"),
                Some(json!({ "body": "hi" }))
            )
            .await
            .0,
            StatusCode::NOT_FOUND
        );
    }
    let hidden_id = hidden["ticket"]["id"].as_str().unwrap();
    assert_eq!(
        portal(
            &app,
            &jan,
            Method::GET,
            &format!("/tickets/{hidden_id}"),
            None
        )
        .await
        .0,
        StatusCode::NOT_FOUND,
        "internal stays internal for every scope"
    );
    let beta_id = beta["ticket"]["id"].as_str().unwrap();
    assert_eq!(
        portal(
            &app,
            &jan,
            Method::GET,
            &format!("/tickets/{beta_id}"),
            None
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_customer_opens_tickets_and_replies_which_staff_sees(db: PgPool) {
    let app = setup(db.clone()).await;
    let sofie = login(&app, &db, SOFIE).await;

    let (status, t) = portal(
        &app,
        &sofie,
        Method::POST,
        "/tickets",
        Some(json!({
            "subject": "  Pomp lekt ", "category": "service", "body": "De pomp lekt sinds gisteren."
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{t}");
    assert_eq!(t["ticket"]["status"], "open");
    assert_eq!(t["ticket"]["subject"], "Pomp lekt");
    assert_eq!(t["ticket"]["contact_name"], "Sofie Maes");
    assert_eq!(t["messages"][0]["direction"], "incoming");
    assert_eq!(t["messages"][0]["author_name"], "Sofie Maes");
    let id = t["ticket"]["id"].as_str().unwrap();

    // Staff sees a new ticket from this person, unassigned, in her language.
    let (_, st) = call(
        &app,
        SUPPORT,
        Method::GET,
        &format!("/api/v1/tickets/{id}"),
        None,
    )
    .await;
    assert_eq!(st["ticket"]["status"], "new");
    assert_eq!(st["ticket"]["contact_id"], SOFIE_ID);
    assert_eq!(st["ticket"]["customer_id"], ALPHA);
    assert_eq!(st["ticket"]["language"], "nl");
    assert_eq!(st["ticket"]["category"], "service");
    assert_eq!(st["ticket"]["owner_user_id"], Value::Null);
    assert_eq!(st["articles"][0]["kind"], "portal_in");

    // Staff closes it; her reply reopens it.
    let mut update = json!({
        "subject": "Pomp lekt", "status": "closed", "priority": "normal", "category": "service", "language": "nl",
        "owner_user_id": null, "customer_id": ALPHA, "contact_id": SOFIE_ID,
        "contact_name": "Sofie Maes", "contact_email": SOFIE
    });
    call(
        &app,
        SUPPORT,
        Method::PUT,
        &format!("/api/v1/tickets/{id}"),
        Some(update.clone()),
    )
    .await;
    let (_, closed) = portal(&app, &sofie, Method::GET, &format!("/tickets/{id}"), None).await;
    assert_eq!(closed["ticket"]["status"], "closed");
    let (status, d) = portal(
        &app,
        &sofie,
        Method::POST,
        &format!("/tickets/{id}/messages"),
        Some(json!({ "body": "Het lekt nog steeds." })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{d}");
    assert_eq!(d["ticket"]["status"], "open");
    assert_eq!(d["messages"].as_array().unwrap().len(), 2);
    update["status"] = json!("pending_internal");
    call(
        &app,
        SUPPORT,
        Method::PUT,
        &format!("/api/v1/tickets/{id}"),
        Some(update),
    )
    .await;
    let (_, d) = portal(&app, &sofie, Method::GET, &format!("/tickets/{id}"), None).await;
    assert_eq!(
        d["ticket"]["status"], "open",
        "'waiting for production' is not shown"
    );

    // The audit trail records who acted, without a staff user.
    let events: i64 = sqlx::query_scalar("SELECT count(*) FROM audit.events WHERE user_id IS NULL AND action IN ('created_in_portal', 'portal_message', 'portal_login')")
        .fetch_one(&db).await.unwrap();
    assert_eq!(events, 3);

    for (body, what) in [
        (json!({ "subject": "", "body": "x" }), "empty subject"),
        (json!({ "subject": "x", "body": "   " }), "empty body"),
        (
            json!({ "subject": "x", "body": "x", "category": "lead" }),
            "category staff only",
        ),
        (
            json!({ "subject": "x".repeat(201), "body": "x" }),
            "long subject",
        ),
        (
            json!({ "subject": "x", "body": "x".repeat(20_001) }),
            "long body",
        ),
    ] {
        assert_eq!(
            portal(&app, &sofie, Method::POST, "/tickets", Some(body))
                .await
                .0,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{what}"
        );
    }
    assert_eq!(
        portal(
            &app,
            &sofie,
            Method::POST,
            &format!("/tickets/{id}/messages"),
            Some(json!({ "body": "" }))
        )
        .await
        .0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn customers_set_how_they_are_addressed_and_staff_can_cut_access(db: PgPool) {
    let app = setup(db.clone()).await;
    let sofie = login(&app, &db, SOFIE).await;
    let (_, me) = portal(&app, &sofie, Method::GET, "/me", None).await;
    assert_eq!(me["greeting"], "Dag Sofie,");

    let (status, me) = portal(
        &app,
        &sofie,
        Method::PUT,
        "/me",
        Some(json!({ "language": "fr", "address_form": "formal", "title": "ms" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{me}");
    assert_eq!(me["effective_language"], "fr");
    assert_eq!(me["customer_language"], "nl");
    assert_eq!(me["greeting"], "Bonjour Madame Maes,");
    // Staff sees the same person data.
    let (_, c) = call(
        &app,
        SUPPORT,
        Method::GET,
        &format!("/api/v1/contacts/{SOFIE_ID}"),
        None,
    )
    .await;
    assert_eq!(c["language"], "fr");
    // Back to "same as the company".
    let (_, me) = portal(
        &app,
        &sofie,
        Method::PUT,
        "/me",
        Some(json!({ "language": null, "address_form": "informal", "title": "ms" })),
    )
    .await;
    assert_eq!(me["language"], Value::Null);
    assert_eq!(me["effective_language"], "nl");
    for body in [
        json!({ "language": "xx", "address_form": "formal", "title": "ms" }),
        json!({ "language": "nl", "address_form": "rude", "title": "ms" }),
        json!({ "language": "nl", "address_form": "formal", "title": "dr" }),
    ] {
        assert_eq!(
            portal(&app, &sofie, Method::PUT, "/me", Some(body)).await.0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }

    // Switching off portal access ends the session straight away ...
    let (_, full) = call(
        &app,
        SUPPORT,
        Method::GET,
        &format!("/api/v1/contacts/{SOFIE_ID}"),
        None,
    )
    .await;
    let mut update = json!({
        "first_name": "Sofie", "last_name": "Maes", "title": "ms", "address_form": "informal", "roles": ["technical"],
        "emails": [SOFIE], "phones": [], "portal_access": false, "portal_scope": "own", "active": true
    });
    assert_eq!(full["portal_access"], true);
    let (status, u) = call(
        &app,
        SUPPORT,
        Method::PUT,
        &format!("/api/v1/contacts/{SOFIE_ID}"),
        Some(update.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{u}");
    assert_eq!(
        portal(&app, &sofie, Method::GET, "/me", None).await.0,
        StatusCode::UNAUTHORIZED
    );
    // ... and no new link is sent.
    sqlx::query("DELETE FROM core.mail_outbox")
        .execute(&db)
        .await
        .unwrap();
    sqlx::query("DELETE FROM portal.login_links")
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(request_link(&app, SOFIE).await, StatusCode::ACCEPTED);
    assert!(login_mail(&db, SOFIE).await.is_none());

    // Granting it again and deactivating the customer also closes the portal.
    update["portal_access"] = json!(true);
    call(
        &app,
        SUPPORT,
        Method::PUT,
        &format!("/api/v1/contacts/{SOFIE_ID}"),
        Some(update),
    )
    .await;
    let jan = login(&app, &db, JAN).await;
    sqlx::query("UPDATE crm.customers SET active = false WHERE id = $1::uuid")
        .bind(ALPHA)
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(
        portal(&app, &jan, Method::GET, "/me", None).await.0,
        StatusCode::UNAUTHORIZED
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn deactivating_a_customer_revokes_sessions_that_reactivation_does_not_restore(db: PgPool) {
    let app = setup(db.clone()).await;
    let jan = login(&app, &db, JAN).await;
    let customer = |active: bool| {
        json!({ "code": "C0001", "name": "Alpha NV", "price_zone_id": "00000000-0000-7000-8000-000000000202",
                "active": active })
    };
    for active in [false, true] {
        let (status, c) = call(
            &app,
            "sales@example.com",
            Method::PUT,
            &format!("/api/v1/customers/{ALPHA}"),
            Some(customer(active)),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{c}");
        assert_eq!(c["active"], active);
    }
    // The customer is active again, but the session from before stays revoked.
    assert_eq!(
        portal(&app, &jan, Method::GET, "/me", None).await.0,
        StatusCode::UNAUTHORIZED
    );
}

/// ADR 0101: the portal app loads the interface languages the company installed.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_portal_serves_installed_interface_languages(db: PgPool) {
    let app = setup(db.clone()).await;
    let token = login(&app, &db, JAN).await;
    let (s, langs) = call_portal(
        &app,
        Some(&token),
        Method::GET,
        "/api/v1/portal/translations/app",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(langs, json!([]));
    let (s, _) = call(
        &app,
        "admin@example.com",
        Method::PUT,
        "/api/v1/admin/translations/app/pt",
        Some(json!({ "entries": { "portalTitle": "Portal do cliente" } })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (_, langs) = call_portal(
        &app,
        Some(&token),
        Method::GET,
        "/api/v1/portal/translations/app",
        None,
    )
    .await;
    assert_eq!(langs, json!(["pt"]));
    let (s, texts) = call_portal(
        &app,
        Some(&token),
        Method::GET,
        "/api/v1/portal/translations/app/pt",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(texts, json!({ "portalTitle": "Portal do cliente" }));
    let (s, _) = call_portal(
        &app,
        None,
        Method::GET,
        "/api/v1/portal/translations/app",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn concurrent_login_link_requests_only_queue_one_mail(db: PgPool) {
    let app = setup(db.clone()).await;
    let body = json!({ "company_id": COMPANY, "email": SOFIE });

    let mut tasks = Vec::new();
    for _ in 0..8 {
        let app = app.clone();
        let body = body.clone();
        tasks.push(tokio::spawn(async move {
            call_portal(
                &app,
                None,
                Method::POST,
                "/api/v1/portal/login-links",
                Some(body),
            )
            .await
            .0
        }));
    }
    for t in tasks {
        assert_eq!(t.await.unwrap(), StatusCode::ACCEPTED);
    }

    let links: i64 = sqlx::query_scalar("SELECT count(*) FROM portal.login_links")
        .fetch_one(&db)
        .await
        .unwrap();
    let mails: i64 = sqlx::query_scalar("SELECT count(*) FROM core.mail_outbox")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(links, 1, "concurrent requests must not bypass 60s throttle");
    assert_eq!(mails, 1, "only one login mail should be queued");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn two_valid_links_redeemed_at_once_sign_in_once_without_an_error(db: PgPool) {
    let app = setup(db.clone()).await;
    // Each round makes four sign-in calls; the limit is ten a minute.
    for round in 0..2 {
        sqlx::query("DELETE FROM portal.login_links")
            .execute(&db)
            .await
            .unwrap();
        let mut tokens = Vec::new();
        for _ in 0..2 {
            assert_eq!(request_link(&app, SOFIE).await, StatusCode::ACCEPTED);
            tokens.push(login_mail(&db, SOFIE).await.unwrap().2);
            // Past the 60-second throttle, so the next request sends a second link.
            sqlx::query(
                "UPDATE portal.login_links SET created_at = created_at - interval '2 minutes'",
            )
            .execute(&db)
            .await
            .unwrap();
        }
        assert_ne!(tokens[0], tokens[1]);
        let mut tasks = Vec::new();
        for token in tokens {
            let app = app.clone();
            tasks.push(tokio::spawn(async move { exchange(&app, &token).await.0 }));
        }
        let mut statuses = Vec::new();
        for t in tasks {
            statuses.push(t.await.unwrap());
        }
        statuses.sort_by_key(|s| s.as_u16());
        assert_eq!(
            statuses,
            [StatusCode::CREATED, StatusCode::UNAUTHORIZED],
            "round {round}: one link signs in, the other is void"
        );
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_session_left_unused_for_an_hour_ends(db: PgPool) {
    let app = setup(db.clone()).await;
    let jan = login(&app, &db, JAN).await;
    let idle = |minutes: i32| {
        let db = db.clone();
        async move {
            sqlx::query(
                "UPDATE portal.sessions SET last_seen_at = now() - make_interval(mins => $1)",
            )
            .bind(minutes)
            .execute(&db)
            .await
            .unwrap();
        }
    };

    // Used within the hour: it goes on, and the request counts as activity.
    idle(59).await;
    assert_eq!(
        portal(&app, &jan, Method::GET, "/me", None).await.0,
        StatusCode::OK
    );
    let recent: bool = sqlx::query_scalar(
        "SELECT last_seen_at > now() - interval '1 minute' FROM portal.sessions",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert!(recent, "a request moves the last-seen time on");

    // A minute later nothing is written again, so most requests only read.
    idle(0).await;
    let before: chrono::DateTime<chrono::Utc> =
        sqlx::query_scalar("SELECT last_seen_at FROM portal.sessions")
            .fetch_one(&db)
            .await
            .unwrap();
    portal(&app, &jan, Method::GET, "/me", None).await;
    let after: chrono::DateTime<chrono::Utc> =
        sqlx::query_scalar("SELECT last_seen_at FROM portal.sessions")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(before, after);

    // Left for longer than an hour: the session is over, although it had hours left.
    idle(61).await;
    assert_eq!(
        portal(&app, &jan, Method::GET, "/me", None).await.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        portal(&app, &jan, Method::GET, "/tickets", None).await.0,
        StatusCode::UNAUTHORIZED
    );
    let expires_later: bool =
        sqlx::query_scalar("SELECT expires_at > now() + interval '20 hours' FROM portal.sessions")
            .fetch_one(&db)
            .await
            .unwrap();
    assert!(expires_later);
}

/// A portal ticket sets off the same mail as one by e-mail: the SLA acknowledgement to the
/// customer and an automation rule's mail. Both run as the portal's database role, and a failing
/// automation mail is only logged, so the mail itself is what shows the role may send it.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_portal_ticket_is_acknowledged_and_runs_mail_rules(db: PgPool) {
    let app = setup(db.clone()).await;
    let (status, r) = call(
        &app,
        "admin@example.com",
        Method::PUT,
        "/api/v1/helpdesk/sla-notices",
        Some(json!({ "rules": [{ "team_id": null, "priority": null, "ack_enabled": true, "breach_enabled": false }] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let (status, r) = call(
        &app,
        "admin@example.com",
        Method::POST,
        "/api/v1/helpdesk/automation/rules",
        Some(
            json!({ "name": "Mail ops", "trigger": "created", "actions": [{
            "kind": "send_email", "recipient": "address", "address": "ops@example.com",
            "subject": "New {ticket_number}", "body": "A customer wrote."
        }] }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{r}");

    let sofie = login(&app, &db, SOFIE).await;
    sqlx::query("DELETE FROM core.mail_outbox") // the login link
        .execute(&db)
        .await
        .unwrap();
    let (status, t) = portal(
        &app,
        &sofie,
        Method::POST,
        "/tickets",
        Some(json!({ "subject": "Pomp lekt", "category": "service", "body": "Sinds gisteren." })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{t}");
    let id = t["ticket"]["id"].as_str().unwrap();

    let mut to: Vec<String> = sqlx::query_scalar(
        "SELECT to_address FROM core.mail_outbox
         WHERE delivery = 'queued' AND to_address IN ($1, 'ops@example.com')",
    )
    .bind(SOFIE)
    .fetch_all(&db)
    .await
    .unwrap();
    to.sort();
    assert_eq!(to, ["ops@example.com", SOFIE]);
    let logged: (i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM helpdesk.sla_notice_log WHERE ticket_id = $1::uuid),
                (SELECT count(*) FROM helpdesk.automation_mail_log WHERE ticket_id = $1::uuid)",
    )
    .bind(id)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(logged, (1, 1));
}

/// The acknowledgement and a rule's mail can both use a prepared answer, also one that names the
/// quotation of the ticket. The portal's database role must be able to read what they need.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn portal_tickets_use_prepared_answers_in_their_mails(db: PgPool) {
    let app = setup(db.clone()).await;
    let staff = |method: Method, path: &'static str, body: Value| {
        call(&app, "admin@example.com", method, path, Some(body))
    };
    let mut ids = Vec::new();
    for (code, kind, subject) in [
        ("ack", "notice", "Received {{ticket.number}}"),
        ("rule", "reply", "About {{quotation.number}}"),
    ] {
        let (status, a) = staff(
            Method::POST,
            "/api/v1/prepared-answers",
            json!({ "code": code, "name": code, "kind": kind,
                    "texts": [{ "language": "en", "subject": subject, "body": "Hello" }] }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{a}");
        ids.push(a["id"].clone());
    }
    let (status, r) = staff(
        Method::PUT,
        "/api/v1/helpdesk/sla-notices",
        json!({ "rules": [{ "team_id": null, "priority": null, "ack_enabled": true,
                            "ack_answer_id": ids[0], "breach_enabled": false }] }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let (status, r) = staff(
        Method::POST,
        "/api/v1/helpdesk/automation/rules",
        json!({ "name": "Mail ops", "trigger": "customer_replied", "actions": [{
            "kind": "send_email", "recipient": "address", "address": "ops@example.com",
            "answer_id": ids[1] }] }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{r}");

    let sofie = login(&app, &db, SOFIE).await;
    let (status, t) = portal(
        &app,
        &sofie,
        Method::POST,
        "/tickets",
        Some(json!({ "subject": "Pomp lekt", "category": "service", "body": "Sinds gisteren." })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{t}");
    let id = t["ticket"]["id"].as_str().unwrap();
    let (status, q) = call(
        &app,
        "sales@example.com",
        Method::POST,
        "/api/v1/quotations",
        Some(
            json!({ "customer_id": ALPHA, "lines": [{ "product_id": UNIT_100, "quantity": "1" }] }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{q}");
    let quotation = q["number"].as_str().unwrap();
    sqlx::query("UPDATE helpdesk.tickets SET quotation_id = $2::uuid WHERE id = $1::uuid")
        .bind(id)
        .bind(q["id"].as_str().unwrap())
        .execute(&db)
        .await
        .unwrap();
    let (status, t) = portal(
        &app,
        &sofie,
        Method::POST,
        &format!("/tickets/{id}/messages"),
        Some(json!({ "body": "Nog altijd." })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{t}");

    let number = t["ticket"]["number"].as_str().unwrap();
    let subjects: Vec<String> = sqlx::query_scalar(
        "SELECT subject FROM core.mail_outbox
         WHERE subject LIKE 'Received %' OR subject LIKE 'About %' ORDER BY subject",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(
        subjects,
        [
            format!("About {quotation}"),
            format!("Received {number} [Ticket#{number}]")
        ]
    );
}

/// A rule may make a ticket internal. The customer no longer sees it, but what they wrote is kept.
#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_rule_that_makes_a_ticket_internal_does_not_lose_what_the_customer_wrote(db: PgPool) {
    let app = setup(db.clone()).await;
    for (trigger, subject) in [("created", "secret"), ("customer_replied", "later")] {
        let (status, r) = call(
            &app,
            "admin@example.com",
            Method::POST,
            "/api/v1/helpdesk/automation/rules",
            Some(json!({ "name": trigger, "trigger": trigger,
                         "conditions": { "subject_contains": subject },
                         "actions": [{ "kind": "set_internal", "flag": true }] })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{r}");
    }
    let sofie = login(&app, &db, SOFIE).await;
    let mut ids = Vec::new();
    for subject in ["secret", "later"] {
        let (status, t) = portal(
            &app,
            &sofie,
            Method::POST,
            "/tickets",
            Some(json!({ "subject": subject, "category": "complaint", "body": "First." })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{t}");
        ids.push(t["ticket"]["id"].as_str().unwrap().to_string());
    }
    let (status, t) = portal(
        &app,
        &sofie,
        Method::POST,
        &format!("/tickets/{}/messages", ids[1]),
        Some(json!({ "body": "Second." })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{t}");
    assert_eq!(t["messages"].as_array().unwrap().len(), 2);

    let kept: Vec<(bool, i64)> = sqlx::query_as(
        "SELECT t.internal, (SELECT count(*) FROM helpdesk.articles a WHERE a.ticket_id = t.id)
         FROM helpdesk.tickets t WHERE t.id::text = ANY($1) ORDER BY t.number",
    )
    .bind(&ids)
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(kept, [(true, 1), (true, 2)]);
    let (status, _) = portal(
        &app,
        &sofie,
        Method::GET,
        &format!("/tickets/{}", ids[1]),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_portal_ticket_gets_the_checklist_of_a_rule(db: PgPool) {
    let app = setup(db.clone()).await;
    let staff = |path: &'static str, body: Value| {
        call(&app, "admin@example.com", Method::POST, path, Some(body))
    };
    let (status, template) = staff(
        "/api/v1/helpdesk/checklist-templates",
        json!({ "name": "Leak", "items": [{ "description": "Close the valve" }, { "description": "Send a photo" }] }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{template}");
    let (status, r) = staff(
        "/api/v1/helpdesk/automation/rules",
        json!({ "name": "Leaks", "trigger": "created",
                "actions": [{ "kind": "apply_checklist", "template_id": template["id"] }] }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{r}");

    let sofie = login(&app, &db, SOFIE).await;
    let (status, t) = portal(
        &app,
        &sofie,
        Method::POST,
        "/tickets",
        Some(json!({ "subject": "Pomp lekt", "category": "service", "body": "Sinds gisteren." })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{t}");
    let items: Vec<String> = sqlx::query_scalar(
        "SELECT description FROM helpdesk.ticket_checklist_items
         WHERE ticket_id = $1::uuid ORDER BY position",
    )
    .bind(t["ticket"]["id"].as_str().unwrap())
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(items, ["Close the valve", "Send a photo"]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn signing_out_everywhere_ends_every_session_of_that_contact_only(db: PgPool) {
    let app = setup(db.clone()).await;
    let laptop = login(&app, &db, JAN).await;
    // Past the 60-second throttle, so the second request sends a new link.
    sqlx::query("UPDATE portal.login_links SET created_at = created_at - interval '2 minutes'")
        .execute(&db)
        .await
        .unwrap();
    let phone = login(&app, &db, JAN).await;
    let colleague = login(&app, &db, SOFIE).await;
    assert_ne!(laptop, phone);
    // Two older sessions that had already stopped working: one past its day (though used
    // recently), one left idle (though its day is not over).
    sqlx::query(
        "INSERT INTO portal.sessions (id, contact_id, company_id, token_hash, expires_at, last_seen_at)
         SELECT gen_random_uuid(), contact_id, company_id, sha256(token_hash || old.tag), old.expires, old.seen
           FROM (SELECT * FROM portal.sessions WHERE contact_id = $1::uuid LIMIT 1) s,
                (VALUES (decode('01', 'hex'), now() - interval '1 hour', now()),
                        (decode('02', 'hex'), now() + interval '20 hours', now() - interval '2 hours')) old(tag, expires, seen)",
    )
    .bind(JAN_ID)
    .execute(&db)
    .await
    .unwrap();

    assert_eq!(
        portal(&app, &phone, Method::DELETE, "/sessions", None)
            .await
            .0,
        StatusCode::NO_CONTENT
    );
    for token in [&laptop, &phone] {
        assert_eq!(
            portal(&app, token, Method::GET, "/me", None).await.0,
            StatusCode::UNAUTHORIZED
        );
    }
    assert_eq!(
        portal(&app, &colleague, Method::GET, "/me", None).await.0,
        StatusCode::OK,
        "another contact of the same customer stays signed in"
    );
    // Once signed out, the call is refused like any other.
    assert_eq!(
        portal(&app, &phone, Method::DELETE, "/sessions", None)
            .await
            .0,
        StatusCode::UNAUTHORIZED
    );

    let logged: Vec<Value> = sqlx::query_scalar(
        "SELECT data FROM audit.events WHERE entity = 'contact' AND entity_id = $1::uuid
           AND action = 'portal_logout_everywhere'",
    )
    .bind(JAN_ID)
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(logged.len(), 1);
    assert_eq!(
        logged[0]["sessions_ended"], 2,
        "only the sessions that still worked are counted"
    );
    // All four are revoked, so a request that read the idle one just before cannot revive it.
    let open: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM portal.sessions WHERE contact_id = $1::uuid AND revoked_at IS NULL",
    )
    .bind(JAN_ID)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(open, 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn signing_out_everywhere_waits_for_a_sign_in_under_way(db: PgPool) {
    let app = setup(db.clone()).await;
    let jan = login(&app, &db, JAN).await;
    // A sign-in of the same contact that has not committed yet holds this lock.
    let mut sign_in = db.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!("portal.login_links:{COMPANY}:{JAN_ID}"))
        .execute(&mut *sign_in)
        .await
        .unwrap();

    let sign_out = tokio::spawn({
        let app = app.clone();
        async move {
            portal(&app, &jan, Method::DELETE, "/sessions", None)
                .await
                .0
        }
    });
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    assert!(!sign_out.is_finished(), "it waits for the sign-in");
    sign_in.commit().await.unwrap();
    assert_eq!(sign_out.await.unwrap(), StatusCode::NO_CONTENT);
}
