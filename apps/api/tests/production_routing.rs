//! Work centres, routings and operations (ADR 0062): work centres with their hours and closures,
//! the routing on a BOM revision, the operations a production order snapshots from it, capacity,
//! auto-release of subassemblies and the cost roll-up.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, dec, raw, setup, Who};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";
const VIEWER: &str = "viewer@example.com";
const TECHNICIAN: &str = "technician@example.com"; // no production rights
const PLANNER: &str = "planner@example.com"; // role production
const PM: &str = "pm@example.com"; // role product_manager
const STORES: &str = "stores@example.com"; // role warehouse
const COMPANY: &str = "00000000-0000-7000-8000-000000000001";

async fn add_user(db: &PgPool, email: &str, role: &str) {
    let uid = Uuid::now_v7();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, $2, $3)")
        .bind(uid)
        .bind(email)
        .bind(email)
        .execute(db)
        .await
        .unwrap();
    sqlx::query("INSERT INTO core.user_companies (user_id, company_id, roles, is_default) VALUES ($1, $2::uuid, $3, true)")
        .bind(uid)
        .bind(COMPANY)
        .bind(vec![role.to_string()])
        .execute(db)
        .await
        .unwrap();
}

async fn api(
    app: &axum::Router,
    user: &str,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    call(app, user, method, &format!("/api/v1{uri}"), body).await
}
async fn post(app: &axum::Router, user: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    api(app, user, Method::POST, uri, Some(body)).await
}
async fn put(app: &axum::Router, user: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    api(app, user, Method::PUT, uri, Some(body)).await
}
async fn get(app: &axum::Router, user: &str, uri: &str) -> (StatusCode, Value) {
    api(app, user, Method::GET, uri, None).await
}
async fn delete(app: &axum::Router, user: &str, uri: &str) -> (StatusCode, Value) {
    api(app, user, Method::DELETE, uri, None).await
}

fn q(s: &str) -> Decimal {
    s.parse().unwrap()
}

fn id(v: &Value) -> String {
    v["id"].as_str().unwrap().to_string()
}

struct Env {
    app: axum::Router,
    db: PgPool,
    /// A stock location of the warehouse WH1.
    main: String,
}

async fn env(db: PgPool) -> Env {
    let app = setup(db.clone()).await;
    add_user(&db, PLANNER, "production").await;
    add_user(&db, PM, "product_manager").await;
    add_user(&db, STORES, "warehouse").await;
    let (status, w) = post(
        &app,
        ADMIN,
        "/inventory/warehouses",
        json!({ "code": "WH1", "name": "Main warehouse" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{w}");
    Env {
        app,
        db,
        main: w["locations"][0]["id"].as_str().unwrap().into(),
    }
}

impl Env {
    /// A work centre made by the administrator; extra fields are merged into the body.
    async fn work_centre(&self, code: &str, extra: Value) -> Value {
        let mut body = json!({ "code": code, "name": format!("Work centre {code}") });
        for (k, v) in extra.as_object().unwrap() {
            body[k] = v.clone();
        }
        let (status, w) = post(&self.app, ADMIN, "/production/work-centres", body).await;
        assert_eq!(status, StatusCode::CREATED, "{w}");
        w
    }

    async fn division(&self, code: &str) -> String {
        let (status, d) = post(
            &self.app,
            ADMIN,
            "/production/divisions",
            json!({ "code": code, "name": format!("Division {code}") }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{d}");
        id(&d)
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn work_centres_are_kept_by_the_administrator_and_seen_by_production(db: PgPool) {
    let e = env(db).await;
    let w = e
        .work_centre(
            "CNC1",
            json!({ "capacity": 2, "cost_per_hour": "45.5", "notes": " lathe " }),
        )
        .await;
    assert_eq!(w["code"], "CNC1");
    assert_eq!(w["capacity"], 2);
    assert_eq!(w["notes"], "lathe", "trimmed");
    assert_eq!(w["active"], true);
    assert_eq!(w["open_operations"], 0);
    assert_eq!(w["hours"], json!([]), "no hours: the default week applies");
    let wid = id(&w);

    // Reading is for everyone who sees production; changing is for the administrator.
    for who in [PLANNER, SALES, VIEWER, PM] {
        let (status, list) = get(&e.app, who, "/production/work-centres").await;
        assert_eq!(status, StatusCode::OK, "{who}");
        assert_eq!(list.as_array().unwrap().len(), 1, "{who}");
    }
    assert_eq!(
        get(&e.app, TECHNICIAN, "/production/work-centres").await.0,
        StatusCode::FORBIDDEN
    );
    let body = json!({ "code": "X", "name": "X" });
    for who in [PLANNER, PM, SALES, VIEWER] {
        assert_eq!(
            post(&e.app, who, "/production/work-centres", body.clone())
                .await
                .0,
            StatusCode::FORBIDDEN,
            "{who} create"
        );
        assert_eq!(
            put(
                &e.app,
                who,
                &format!("/production/work-centres/{wid}"),
                body.clone()
            )
            .await
            .0,
            StatusCode::FORBIDDEN,
            "{who} update"
        );
        assert_eq!(
            delete(&e.app, who, &format!("/production/work-centres/{wid}"))
                .await
                .0,
            StatusCode::FORBIDDEN,
            "{who} delete"
        );
    }

    // The code is unique within the company.
    let (status, _) = post(
        &e.app,
        ADMIN,
        "/production/work-centres",
        json!({ "code": "CNC1", "name": "Again" }),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Update, deactivate, filter.
    let (status, u) = put(
        &e.app,
        ADMIN,
        &format!("/production/work-centres/{wid}"),
        json!({ "code": "CNC1", "name": "Lathe", "capacity": 3, "active": false, "sort_order": 5 }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{u}");
    assert_eq!(u["name"], "Lathe");
    assert_eq!(u["capacity"], 3);
    assert_eq!(u["active"], false);
    let (_, inactive) = get(&e.app, ADMIN, "/production/work-centres?active=false").await;
    assert_eq!(inactive.as_array().unwrap().len(), 1);
    let (_, active) = get(&e.app, ADMIN, "/production/work-centres?active=true").await;
    assert_eq!(active.as_array().unwrap().len(), 0);

    // Remove one that nothing uses; an unknown one is 404.
    let (status, _) = delete(&e.app, ADMIN, &format!("/production/work-centres/{wid}")).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = delete(&e.app, ADMIN, &format!("/production/work-centres/{wid}")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = put(
        &e.app,
        ADMIN,
        &format!("/production/work-centres/{}", Uuid::now_v7()),
        body,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // Every change is audited; the refused ones are not.
    let actions: Vec<String> = sqlx::query_scalar(
        "SELECT action FROM audit.events WHERE entity = 'production_work_centre' ORDER BY id",
    )
    .fetch_all(&e.db)
    .await
    .unwrap();
    assert_eq!(actions, ["created", "updated", "deleted"]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_work_centre_needs_valid_values(db: PgPool) {
    let e = env(db).await;
    for (what, body) in [
        ("empty code", json!({ "code": " ", "name": "A" })),
        ("empty name", json!({ "code": "A", "name": "" })),
        (
            "no capacity",
            json!({ "code": "A", "name": "A", "capacity": 0 }),
        ),
        (
            "too much capacity",
            json!({ "code": "A", "name": "A", "capacity": 1001 }),
        ),
        (
            "negative rate",
            json!({ "code": "A", "name": "A", "cost_per_hour": "-1" }),
        ),
        (
            "fine rate",
            json!({ "code": "A", "name": "A", "cost_per_hour": "1.00001" }),
        ),
        (
            "unknown division",
            json!({ "code": "A", "name": "A", "division_id": Uuid::now_v7() }),
        ),
    ] {
        let (status, r) = post(&e.app, ADMIN, "/production/work-centres", body).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{what}: {r}");
    }
    let (_, list) = get(&e.app, ADMIN, "/production/work-centres").await;
    assert_eq!(list.as_array().unwrap().len(), 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_cost_per_hour_is_only_shown_to_those_who_may_see_cost(db: PgPool) {
    let e = env(db).await;
    e.work_centre("ASM", json!({ "cost_per_hour": "60" })).await;
    for who in [ADMIN, PM] {
        let (_, list) = get(&e.app, who, "/production/work-centres").await;
        assert_eq!(
            dec(&list[0]["cost_per_hour"]),
            q("60"),
            "{who} sees the rate"
        );
    }
    for who in [PLANNER, SALES, VIEWER] {
        let (_, list) = get(&e.app, who, "/production/work-centres").await;
        assert!(
            list[0]["cost_per_hour"].is_null(),
            "{who} must not see it: {list}"
        );
    }
    // Saving without a change keeps the rate (the administrator holds the cost right, so the
    // stored value is replaced only by what they send).
    let wid = id(&get(&e.app, ADMIN, "/production/work-centres").await.1[0]);
    let (status, w) = put(
        &e.app,
        ADMIN,
        &format!("/production/work-centres/{wid}"),
        json!({ "code": "ASM", "name": "Assembly", "cost_per_hour": "62.5" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{w}");
    assert_eq!(dec(&w["cost_per_hour"]), q("62.5"));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn work_centres_belong_to_a_division_that_stays_while_they_use_it(db: PgPool) {
    let e = env(db).await;
    let div = e.division("ASM").await;
    let w = e.work_centre("BENCH", json!({ "division_id": div })).await;
    assert_eq!(w["division_id"], div.as_str());
    assert_eq!(w["division_name"], "Division ASM");
    let (_, by_division) = get(
        &e.app,
        PLANNER,
        &format!("/production/work-centres?division_id={div}"),
    )
    .await;
    assert_eq!(by_division.as_array().unwrap().len(), 1);
    let (_, other) = get(
        &e.app,
        PLANNER,
        &format!("/production/work-centres?division_id={}", Uuid::now_v7()),
    )
    .await;
    assert_eq!(other.as_array().unwrap().len(), 0);

    let (status, r) = delete(&e.app, ADMIN, &format!("/production/divisions/{div}")).await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");

    // A deactivated division cannot be chosen for another work centre, but the one that already
    // has it keeps it on update.
    let (status, _) = put(
        &e.app,
        ADMIN,
        &format!("/production/divisions/{div}"),
        json!({ "code": "ASM", "name": "Division ASM", "active": false }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = post(
        &e.app,
        ADMIN,
        "/production/work-centres",
        json!({ "code": "B2", "name": "B2", "division_id": div }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, kept) = put(
        &e.app,
        ADMIN,
        &format!("/production/work-centres/{}", id(&w)),
        json!({ "code": "BENCH", "name": "Bench", "division_id": div }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{kept}");

    // Moved away, the division can go.
    let (status, _) = put(
        &e.app,
        ADMIN,
        &format!("/production/work-centres/{}", id(&w)),
        json!({ "code": "BENCH", "name": "Bench" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = delete(&e.app, ADMIN, &format!("/production/divisions/{div}")).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn opening_hours_are_replaced_as_a_whole_and_validated(db: PgPool) {
    let e = env(db).await;
    let w = e.work_centre("CNC1", json!({})).await;
    let uri = format!("/production/work-centres/{}/hours", id(&w));
    let slot = |weekday: i64, from: &str, to: &str| json!({ "weekday": weekday, "start_time": from, "end_time": to });

    let (status, w2) = put(
        &e.app,
        ADMIN,
        &uri,
        json!({ "slots": [slot(2, "13:00:00", "17:00:00"), slot(1, "06:00:00", "14:30:00"), slot(2, "08:00:00", "12:00:00")] }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{w2}");
    let hours = w2["hours"].as_array().unwrap();
    assert_eq!(hours.len(), 3);
    assert_eq!(
        hours[0],
        slot(1, "06:00:00", "14:30:00"),
        "sorted by weekday then start"
    );
    assert_eq!(hours[1], slot(2, "08:00:00", "12:00:00"));

    // The list carries the hours too.
    let (_, list) = get(&e.app, PLANNER, "/production/work-centres").await;
    assert_eq!(list[0]["hours"].as_array().unwrap().len(), 3);

    for (what, slots) in [
        ("weekday 0", json!([slot(0, "08:00:00", "12:00:00")])),
        ("weekday 8", json!([slot(8, "08:00:00", "12:00:00")])),
        (
            "ends before it starts",
            json!([slot(1, "12:00:00", "08:00:00")]),
        ),
        ("zero length", json!([slot(1, "08:00:00", "08:00:00")])),
        (
            "overlap",
            json!([
                slot(1, "08:00:00", "12:00:00"),
                slot(1, "11:00:00", "15:00:00")
            ]),
        ),
    ] {
        let (status, r) = put(&e.app, ADMIN, &uri, json!({ "slots": slots })).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{what}: {r}");
    }
    // A refused change leaves the hours alone.
    let (_, list) = get(&e.app, PLANNER, "/production/work-centres").await;
    assert_eq!(list[0]["hours"].as_array().unwrap().len(), 3);

    // Only the administrator; unknown work centres are 404.
    for who in [PLANNER, PM] {
        assert_eq!(
            put(&e.app, who, &uri, json!({ "slots": [] })).await.0,
            StatusCode::FORBIDDEN,
            "{who}"
        );
    }
    let (status, _) = put(
        &e.app,
        ADMIN,
        &format!("/production/work-centres/{}/hours", Uuid::now_v7()),
        json!({ "slots": [] }),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // No blocks: the default week applies again.
    let (status, back) = put(&e.app, ADMIN, &uri, json!({ "slots": [] })).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(back["hours"], json!([]));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn closures_are_entered_by_planners_for_a_work_centre_or_the_whole_plant(db: PgPool) {
    let e = env(db).await;
    let w = e.work_centre("CNC1", json!({})).await;
    let other = e.work_centre("CNC2", json!({})).await;
    let wid = id(&w);

    // Dates may arrive as date-times, as the generated client sends them.
    let (status, plant) = post(
        &e.app,
        PLANNER,
        "/production/closures",
        json!({ "from_date": "2027-04-05T00:00:00.000", "to_date": "2027-04-05", "kind": "holiday", "note": "Easter Monday" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{plant}");
    assert!(plant["work_centre_id"].is_null());
    assert_eq!(plant["from_date"], "2027-04-05");
    let (status, mine) = post(
        &e.app,
        PLANNER,
        "/production/closures",
        json!({ "work_centre_id": wid, "from_date": "2027-03-01", "to_date": "2027-03-03", "kind": "maintenance" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{mine}");
    assert_eq!(mine["work_centre_code"], "CNC1");
    let (status, _) = post(
        &e.app,
        ADMIN,
        "/production/closures",
        json!({ "work_centre_id": id(&other), "from_date": "2027-06-01", "to_date": "2027-06-01" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "kind defaults to other");

    let (_, all) = get(&e.app, VIEWER, "/production/closures").await;
    assert_eq!(all.as_array().unwrap().len(), 3);
    assert_eq!(all[0]["from_date"], "2027-03-01", "earliest first");
    // One work centre: its own closures and the whole-plant ones.
    let (_, one) = get(
        &e.app,
        VIEWER,
        &format!("/production/closures?work_centre_id={wid}"),
    )
    .await;
    assert_eq!(one.as_array().unwrap().len(), 2);
    // A period.
    let (_, april) = get(
        &e.app,
        VIEWER,
        "/production/closures?from=2027-04-01&to=2027-04-30",
    )
    .await;
    assert_eq!(april.as_array().unwrap().len(), 1);
    assert_eq!(april[0]["kind"], "holiday");

    // Validation.
    for (what, body) in [
        (
            "ends before it starts",
            json!({ "from_date": "2027-05-02", "to_date": "2027-05-01" }),
        ),
        (
            "bad kind",
            json!({ "from_date": "2027-05-01", "to_date": "2027-05-01", "kind": "party" }),
        ),
        (
            "unknown work centre",
            json!({ "work_centre_id": Uuid::now_v7(), "from_date": "2027-05-01", "to_date": "2027-05-01" }),
        ),
    ] {
        let (status, r) = post(&e.app, PLANNER, "/production/closures", body).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{what}: {r}");
    }

    // Reading is for production readers; writing needs production.write (not the viewer or sales).
    for who in [VIEWER, SALES, PM] {
        let (status, _) = post(
            &e.app,
            who,
            "/production/closures",
            json!({ "from_date": "2027-05-01", "to_date": "2027-05-01" }),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{who}");
    }
    assert_eq!(
        get(&e.app, TECHNICIAN, "/production/closures").await.0,
        StatusCode::FORBIDDEN
    );

    // Change and remove.
    let cid = id(&mine);
    let (status, u) = put(
        &e.app,
        PLANNER,
        &format!("/production/closures/{cid}"),
        json!({ "from_date": "2027-03-01", "to_date": "2027-03-10", "kind": "maintenance", "note": "overhaul" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{u}");
    assert!(u["work_centre_id"].is_null(), "now the whole plant");
    assert_eq!(u["to_date"], "2027-03-10");
    let (status, _) = delete(&e.app, PLANNER, &format!("/production/closures/{cid}")).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = delete(&e.app, PLANNER, &format!("/production/closures/{cid}")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = put(
        &e.app,
        PLANNER,
        &format!("/production/closures/{cid}"),
        json!({ "from_date": "2027-03-01", "to_date": "2027-03-02" }),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Removing a work centre takes its closures along.
    let (status, _) = delete(
        &e.app,
        ADMIN,
        &format!("/production/work-centres/{}", id(&other)),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, left) = get(&e.app, VIEWER, "/production/closures").await;
    assert_eq!(
        left.as_array().unwrap().len(),
        1,
        "only the whole-plant holiday is left"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn work_centres_and_closures_stay_within_their_company(db: PgPool) {
    let e = env(db).await;
    let w = e.work_centre("CNC1", json!({})).await;
    let (_, closure) = post(
        &e.app,
        PLANNER,
        "/production/closures",
        json!({ "work_centre_id": id(&w), "from_date": "2027-03-01", "to_date": "2027-03-02" }),
    )
    .await;

    let other = Uuid::now_v7();
    sqlx::query("INSERT INTO core.companies (id, name, country_code, currency) VALUES ($1, 'Other BV', 'BE', 'EUR')")
        .bind(other)
        .execute(&e.db)
        .await
        .unwrap();
    let user = Uuid::now_v7();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, 'other@example.com', 'Other')")
        .bind(user)
        .execute(&e.db)
        .await
        .unwrap();
    sqlx::query("INSERT INTO core.user_companies (user_id, company_id, roles, is_default) VALUES ($1, $2, '{admin}', true)")
        .bind(user)
        .bind(other)
        .execute(&e.db)
        .await
        .unwrap();
    let theirs = "other@example.com";

    let (_, list) = get(&e.app, theirs, "/production/work-centres").await;
    assert_eq!(list.as_array().unwrap().len(), 0);
    let (_, closures) = get(&e.app, theirs, "/production/closures").await;
    assert_eq!(closures.as_array().unwrap().len(), 0);
    let wid = id(&w);
    for (what, status) in [
        (
            "update",
            put(
                &e.app,
                theirs,
                &format!("/production/work-centres/{wid}"),
                json!({ "code": "Z", "name": "Z" }),
            )
            .await
            .0,
        ),
        (
            "delete",
            delete(&e.app, theirs, &format!("/production/work-centres/{wid}"))
                .await
                .0,
        ),
        (
            "hours",
            put(
                &e.app,
                theirs,
                &format!("/production/work-centres/{wid}/hours"),
                json!({ "slots": [] }),
            )
            .await
            .0,
        ),
        (
            "update closure",
            put(
                &e.app,
                theirs,
                &format!("/production/closures/{}", id(&closure)),
                json!({ "from_date": "2027-03-01", "to_date": "2027-03-02" }),
            )
            .await
            .0,
        ),
        (
            "delete closure",
            delete(
                &e.app,
                theirs,
                &format!("/production/closures/{}", id(&closure)),
            )
            .await
            .0,
        ),
    ] {
        assert_eq!(status, StatusCode::NOT_FOUND, "{what}");
    }
    // Their closure cannot point at our work centre; their code does not clash with ours.
    let (status, _) = post(
        &e.app,
        theirs,
        "/production/closures",
        json!({ "work_centre_id": wid, "from_date": "2027-03-01", "to_date": "2027-03-02" }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = post(
        &e.app,
        theirs,
        "/production/work-centres",
        json!({ "code": "CNC1", "name": "Theirs" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    // Ours is untouched.
    let (_, ours) = get(&e.app, ADMIN, "/production/work-centres").await;
    assert_eq!(ours.as_array().unwrap().len(), 1);
    assert_eq!(ours[0]["name"], "Work centre CNC1");
}

// ---- Routings on the BOM (ADR 0062) ----

const FRAME: &str = "00000000-0000-7000-8000-000000000307"; // manufactured, active BOM revision 1
const FRAME_BOM: &str = "00000000-0000-7000-8000-000000000502";

fn op(name: &str, work_centre: &str, setup: i64, run: &str) -> Value {
    json!({ "name": name, "work_centre_id": work_centre, "setup_minutes": setup, "run_minutes_per_unit": run })
}

impl Env {
    /// Starts a draft revision of the product (copying the active one) and returns its id.
    async fn draft_bom(&self, product: &str, body: Value) -> String {
        let (status, b) = post(&self.app, PM, &format!("/products/{product}/boms"), body).await;
        assert_eq!(status, StatusCode::CREATED, "{b}");
        id(&b)
    }

    async fn set_routing(&self, bom: &str, ops: Vec<Value>) -> Value {
        let (status, r) = put(
            &self.app,
            PM,
            &format!("/boms/{bom}/routing"),
            json!({ "operations": ops }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{r}");
        r
    }

    async fn routing(&self, who: &str, bom: &str) -> Value {
        let (status, r) = get(&self.app, who, &format!("/boms/{bom}/routing")).await;
        assert_eq!(status, StatusCode::OK, "{who}: {r}");
        r
    }
}

fn op_names(routing: &Value) -> Vec<String> {
    routing["operations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["name"].as_str().unwrap().to_string())
        .collect()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_routing_is_kept_on_a_draft_bom_revision_by_whoever_may_edit_boms(db: PgPool) {
    let e = env(db).await;
    let cut = e.work_centre("SAW", json!({})).await;
    let weld = e.work_centre("WELD", json!({})).await;
    let draft = e.draft_bom(FRAME, json!({})).await;

    // A new draft starts without a routing.
    let r = e.routing(PLANNER, &draft).await;
    assert_eq!(r["bom_status"], "draft");
    assert_eq!(r["bom_revision"], 2);
    assert_eq!(r["product_id"], FRAME);
    assert_eq!(r["operations"], json!([]));

    let r = e
        .set_routing(
            &draft,
            vec![
                op(" Cut profile ", &id(&cut), 15, "1.5"),
                op("Weld frame", &id(&weld), 0, "6.25"),
            ],
        )
        .await;
    let ops = r["operations"].as_array().unwrap();
    assert_eq!(ops.len(), 2);
    assert_eq!(ops[0]["position"], 1);
    assert_eq!(ops[0]["name"], "Cut profile", "trimmed");
    assert_eq!(ops[0]["work_centre_code"], "SAW");
    assert_eq!(ops[0]["setup_minutes"], 15);
    assert_eq!(dec(&ops[0]["run_minutes_per_unit"]), q("1.5"));
    assert_eq!(ops[1]["position"], 2);
    assert_eq!(dec(&ops[1]["run_minutes_per_unit"]), q("6.25"));

    // Reading is for everyone who sees production; the technician has no production rights.
    for who in [ADMIN, PM, PLANNER, SALES, VIEWER] {
        assert_eq!(
            op_names(&e.routing(who, &draft).await),
            ["Cut profile", "Weld frame"],
            "{who}"
        );
    }
    assert_eq!(
        get(&e.app, TECHNICIAN, &format!("/boms/{draft}/routing"))
            .await
            .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        get(&e.app, ADMIN, &format!("/boms/{}/routing", Uuid::now_v7()))
            .await
            .0,
        StatusCode::NOT_FOUND
    );

    // Replacing swaps the whole list; the order of the list is the order of the operations.
    let r = e
        .set_routing(&draft, vec![op("Weld frame", &id(&weld), 0, "6")])
        .await;
    assert_eq!(op_names(&r), ["Weld frame"]);
    assert_eq!(r["operations"][0]["position"], 1);
    let r = e.set_routing(&draft, vec![]).await;
    assert_eq!(
        r["operations"],
        json!([]),
        "an empty list removes the routing"
    );
    e.set_routing(&draft, vec![op("Cut profile", &id(&cut), 15, "1.5")])
        .await;

    // Only bom.write may change it (the administrator and the product manager); production
    // planners and the rest read.
    for who in [PLANNER, SALES, VIEWER] {
        let (status, _) = put(
            &e.app,
            who,
            &format!("/boms/{draft}/routing"),
            json!({ "operations": [] }),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{who}");
    }
    let (status, _) = put(
        &e.app,
        ADMIN,
        &format!("/boms/{draft}/routing"),
        json!({ "operations": [op("Cut profile", &id(&cut), 10, "1")] }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // An active or obsolete revision is frozen.
    let (status, r) = put(
        &e.app,
        PM,
        &format!("/boms/{FRAME_BOM}/routing"),
        json!({ "operations": [op("Cut profile", &id(&cut), 0, "1")] }),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    let (status, _) = put(
        &e.app,
        PM,
        &format!("/boms/{}/routing", Uuid::now_v7()),
        json!({ "operations": [] }),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, a) = post(&e.app, PM, &format!("/boms/{draft}/activate"), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{a}");
    let (status, _) = put(
        &e.app,
        PM,
        &format!("/boms/{draft}/routing"),
        json!({ "operations": [] }),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "frozen once active");
    assert_eq!(
        op_names(&e.routing(PLANNER, FRAME_BOM).await),
        Vec::<String>::new(),
        "the obsolete revision never had one"
    );
    let actions: Vec<String> = sqlx::query_scalar(
        "SELECT action FROM audit.events WHERE entity = 'bom' AND entity_id = $1::uuid ORDER BY id",
    )
    .bind(&draft)
    .fetch_all(&e.db)
    .await
    .unwrap();
    assert!(
        actions.contains(&"routing_updated".to_string()),
        "{actions:?}"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_routing_needs_valid_operations_on_usable_work_centres(db: PgPool) {
    let e = env(db).await;
    let saw = e.work_centre("SAW", json!({})).await;
    let retired = e.work_centre("OLD", json!({})).await;
    let draft = e.draft_bom(FRAME, json!({})).await;
    let uri = format!("/boms/{draft}/routing");
    let saw_id = id(&saw);

    // A second company with a work centre of its own.
    let other = Uuid::now_v7();
    sqlx::query("INSERT INTO core.companies (id, name, country_code, currency) VALUES ($1, 'Other BV', 'BE', 'EUR')")
        .bind(other)
        .execute(&e.db)
        .await
        .unwrap();
    let foreign = Uuid::now_v7();
    sqlx::query("INSERT INTO production.work_centres (id, company_id, code, name) VALUES ($1, $2, 'THEIRS', 'Theirs')")
        .bind(foreign)
        .bind(other)
        .execute(&e.db)
        .await
        .unwrap();

    let too_many: Vec<Value> = (0..101)
        .map(|i| op(&format!("op {i}"), &saw_id, 0, "1"))
        .collect();
    for (what, ops) in [
        ("no name", vec![op(" ", &saw_id, 0, "1")]),
        ("negative setup", vec![op("a", &saw_id, -1, "1")]),
        ("silly setup", vec![op("a", &saw_id, 2_000_000, "1")]),
        ("negative run", vec![op("a", &saw_id, 0, "-0.5")]),
        (
            "run with five decimals",
            vec![op("a", &saw_id, 0, "0.00001")],
        ),
        (
            "unknown work centre",
            vec![op("a", &Uuid::now_v7().to_string(), 0, "1")],
        ),
        (
            "a work centre of another company",
            vec![op("a", &foreign.to_string(), 0, "1")],
        ),
        ("too many operations", too_many),
    ] {
        let (status, r) = put(&e.app, PM, &uri, json!({ "operations": ops })).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{what}: {r}");
    }
    assert_eq!(
        e.routing(PM, &draft).await["operations"],
        json!([]),
        "a refused change leaves the routing alone"
    );

    // A deactivated work centre cannot be put into a routing, but one the routing already has
    // stays when the routing is saved again.
    e.set_routing(&draft, vec![op("Old way", &id(&retired), 0, "2")])
        .await;
    let (status, _) = put(
        &e.app,
        ADMIN,
        &format!("/production/work-centres/{}", id(&retired)),
        json!({ "code": "OLD", "name": "Old", "active": false }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, r) = put(
        &e.app,
        PM,
        &uri,
        json!({ "operations": [op("Old way", &id(&retired), 0, "3"), op("New way", &saw_id, 0, "1")] }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "kept: {r}");
    let other_draft = e
        .draft_bom("00000000-0000-7000-8000-000000000301", json!({}))
        .await;
    let (status, r) = put(
        &e.app,
        PM,
        &format!("/boms/{other_draft}/routing"),
        json!({ "operations": [op("Old way", &id(&retired), 0, "3")] }),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "another BOM may not pick it: {r}"
    );

    // A work centre that a routing uses cannot be deleted, only deactivated.
    let (status, r) = delete(
        &e.app,
        ADMIN,
        &format!("/production/work-centres/{}", id(&retired)),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_new_revision_starts_with_the_routing_of_the_one_it_copies(db: PgPool) {
    let e = env(db).await;
    let saw = e.work_centre("SAW", json!({})).await;
    let weld = e.work_centre("WELD", json!({})).await;

    // Revision 2 gets a routing and is activated; revision 1 is obsolete and has none.
    let rev2 = e.draft_bom(FRAME, json!({})).await;
    e.set_routing(
        &rev2,
        vec![
            op("Cut", &id(&saw), 5, "1"),
            op("Weld", &id(&weld), 10, "4.5"),
        ],
    )
    .await;
    let (status, a) = post(&e.app, PM, &format!("/boms/{rev2}/activate"), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{a}");

    // Revision 3 copies the active one: lines and routing.
    let rev3 = e.draft_bom(FRAME, json!({})).await;
    let r3 = e.routing(PLANNER, &rev3).await;
    assert_eq!(r3["bom_revision"], 3);
    assert_eq!(op_names(&r3), ["Cut", "Weld"]);
    assert_eq!(r3["operations"][1]["setup_minutes"], 10);
    assert_eq!(dec(&r3["operations"][1]["run_minutes_per_unit"]), q("4.5"));
    let r2 = e.routing(PLANNER, &rev2).await;
    assert_ne!(
        r3["operations"][0]["id"], r2["operations"][0]["id"],
        "a copy, not the same rows"
    );

    // Editing the copy leaves the original alone.
    e.set_routing(&rev3, vec![op("Weld", &id(&weld), 10, "4")])
        .await;
    assert_eq!(op_names(&e.routing(PLANNER, &rev2).await), ["Cut", "Weld"]);

    // `copy_from` picks the source: revision 1 had no routing, so the new draft has none.
    let (status, a) = post(&e.app, PM, &format!("/boms/{rev3}/activate"), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{a}");
    let rev4 = e.draft_bom(FRAME, json!({ "copy_from": FRAME_BOM })).await;
    assert_eq!(e.routing(PLANNER, &rev4).await["operations"], json!([]));
    // ... and copying the (now obsolete) revision 2 brings its routing back.
    let (status, a) = post(&e.app, PM, &format!("/boms/{rev4}/activate"), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{a}");
    let rev5 = e.draft_bom(FRAME, json!({ "copy_from": rev2 })).await;
    assert_eq!(op_names(&e.routing(PLANNER, &rev5).await), ["Cut", "Weld"]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn each_company_keeps_its_own_routing_for_a_shared_bom(db: PgPool) {
    let e = env(db).await;
    let ours = e.work_centre("SAW", json!({})).await;
    let draft = e.draft_bom(FRAME, json!({})).await;
    e.set_routing(&draft, vec![op("Cut", &id(&ours), 0, "1")])
        .await;
    let (status, _) = post(&e.app, PM, &format!("/boms/{draft}/activate"), json!({})).await;
    assert_eq!(status, StatusCode::OK);

    // Another company has its own routing on the same BOM revision.
    let other = Uuid::now_v7();
    sqlx::query("INSERT INTO core.companies (id, name, country_code, currency) VALUES ($1, 'Other BV', 'BE', 'EUR')")
        .bind(other)
        .execute(&e.db)
        .await
        .unwrap();
    let user = Uuid::now_v7();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, 'other@example.com', 'Other')")
        .bind(user)
        .execute(&e.db)
        .await
        .unwrap();
    sqlx::query("INSERT INTO core.user_companies (user_id, company_id, roles, is_default) VALUES ($1, $2, '{admin}', true)")
        .bind(user)
        .bind(other)
        .execute(&e.db)
        .await
        .unwrap();
    let theirs = "other@example.com";
    let (_, w) = post(
        &e.app,
        theirs,
        "/production/work-centres",
        json!({ "code": "LASER", "name": "Laser" }),
    )
    .await;
    // Their BOM draft is the same shared BOM as ours once copied; give them a routing on the
    // current draft of the next revision.
    let next = e.draft_bom(FRAME, json!({})).await;
    let (status, r) = put(
        &e.app,
        theirs,
        &format!("/boms/{next}/routing"),
        json!({ "operations": [op("Laser cut", &id(&w), 0, "2")] }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(
        op_names(&e.routing(PM, &next).await),
        ["Cut"],
        "ours is untouched"
    );
    assert_eq!(op_names(&e.routing(theirs, &next).await), ["Laser cut"]);

    // A revision copied from this one carries both companies' routings, each its own.
    let (status, _) = post(&e.app, PM, &format!("/boms/{next}/activate"), json!({})).await;
    assert_eq!(status, StatusCode::OK);
    let after = e.draft_bom(FRAME, json!({})).await;
    assert_eq!(op_names(&e.routing(PM, &after).await), ["Cut"]);
    assert_eq!(op_names(&e.routing(theirs, &after).await), ["Laser cut"]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn routings_are_off_with_the_production_module(db: PgPool) {
    let e = env(db).await;
    let saw = e.work_centre("SAW", json!({})).await;
    let draft = e.draft_bom(FRAME, json!({})).await;
    e.set_routing(&draft, vec![op("Cut", &id(&saw), 0, "1")])
        .await;

    sqlx::query("UPDATE core.companies SET disabled_modules = '{production}'")
        .execute(&e.db)
        .await
        .unwrap();
    // bom.write belongs to Engineering, which is still on, but the routing is Production's.
    let (status, r) = put(
        &e.app,
        PM,
        &format!("/boms/{draft}/routing"),
        json!({ "operations": [] }),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{r}");
    assert_eq!(
        get(&e.app, PM, &format!("/boms/{draft}/routing")).await.0,
        StatusCode::FORBIDDEN
    );
    // The BOM itself still works, and a new revision still copies the routing rows along.
    let (status, _) = post(&e.app, PM, &format!("/boms/{draft}/activate"), json!({})).await;
    assert_eq!(status, StatusCode::OK);
    let rev = e.draft_bom(FRAME, json!({})).await;
    let copied: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM production.routing_operations WHERE bom_id = $1::uuid",
    )
    .bind(&rev)
    .fetch_one(&e.db)
    .await
    .unwrap();
    assert_eq!(copied, 1);
}

// ---- Operations on production orders (ADR 0062) ----

const ALPHA: &str = "00000000-0000-7000-8000-000000000401";
const PROFILE: &str = "00000000-0000-7000-8000-000000000308";
const BOLT: &str = "00000000-0000-7000-8000-000000000309";

fn uid() -> String {
    Uuid::now_v7().to_string()
}

/// Opens the closure of a work centre (or, without one, the whole plant) for the planner.
async fn close(e: &Env, work_centre: Option<&str>, from: &str, to: &str) {
    let (status, c) = post(
        &e.app,
        PLANNER,
        "/production/closures",
        json!({ "work_centre_id": work_centre, "from_date": from, "to_date": to, "kind": "maintenance" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{c}");
}

impl Env {
    async fn receive(&self, product: &str, quantity: &str) {
        let (status, m) = post(
            &self.app,
            STORES,
            "/inventory/receipts",
            json!({ "id": uid(), "location_id": self.main, "product_id": product, "quantity": quantity }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{m}");
    }

    /// Parts for two frames: 14.3 m of profile and 48.96 bolts are needed, so this is plenty.
    async fn frame_parts(&self) {
        self.receive(PROFILE, "20").await;
        self.receive(BOLT, "100").await;
    }

    /// A confirmed order of one line; returns (order id, line id).
    async fn order(&self, product: &str, quantity: &str) -> (String, String) {
        let (status, qn) = post(&self.app, SALES, "/quotations", json!({ "customer_id": ALPHA, "lines": [{ "product_id": product, "quantity": quantity }] })).await;
        assert_eq!(status, StatusCode::CREATED, "{qn}");
        let qid = id(&qn);
        post(
            &self.app,
            SALES,
            &format!("/quotations/{qid}/send"),
            json!({}),
        )
        .await;
        let (status, o) = post(
            &self.app,
            SALES,
            &format!("/quotations/{qid}/convert"),
            json!({ "customer_reference": "PO" }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{o}");
        let order = id(&o["order"]);
        post(
            &self.app,
            SALES,
            &format!("/orders/{order}/send"),
            json!({}),
        )
        .await;
        let (status, o) = post(
            &self.app,
            SALES,
            &format!("/orders/{order}/confirm"),
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{o}");
        (order, o["lines"][0]["id"].as_str().unwrap().into())
    }

    async fn release(&self, order: &str, line: &str, body: Value) -> (StatusCode, Value) {
        let mut b = body;
        b["order_id"] = json!(order);
        b["order_line_id"] = json!(line);
        post(&self.app, PLANNER, "/production-orders", b).await
    }

    async fn build_for_stock(&self, product: &str, quantity: &str, extra: Value) -> Value {
        let mut b = json!({ "product_id": product, "quantity": quantity });
        for (k, v) in extra.as_object().unwrap() {
            b[k] = v.clone();
        }
        let (status, po) = post(&self.app, PLANNER, "/production-orders", b).await;
        assert_eq!(status, StatusCode::CREATED, "{po}");
        po
    }

    async fn production_order(&self, who: &str, po: &str) -> Value {
        let (status, o) = get(&self.app, who, &format!("/production-orders/{po}")).await;
        assert_eq!(status, StatusCode::OK, "{o}");
        o
    }

    async fn order_status(&self, order: &str) -> String {
        sqlx::query_scalar("SELECT status FROM sales.orders WHERE id = $1::uuid")
            .bind(order)
            .fetch_one(&self.db)
            .await
            .unwrap()
    }

    /// Gives the frame a routing (Cut on SAW: 30 min + 10 per frame; Weld on WELD: 60 per frame)
    /// as the active BOM revision. Returns (SAW id, WELD id).
    async fn frame_routing(&self) -> (String, String) {
        let saw = id(&self
            .work_centre("SAW", json!({ "cost_per_hour": "30" }))
            .await);
        let weld = id(&self
            .work_centre("WELD", json!({ "cost_per_hour": "60" }))
            .await);
        let draft = self.draft_bom(FRAME, json!({})).await;
        self.set_routing(
            &draft,
            vec![op("Cut", &saw, 30, "10"), op("Weld", &weld, 0, "60")],
        )
        .await;
        let (status, a) = post(&self.app, PM, &format!("/boms/{draft}/activate"), json!({})).await;
        assert_eq!(status, StatusCode::OK, "{a}");
        (saw, weld)
    }
}

fn operation<'a>(po: &'a Value, name: &str) -> &'a Value {
    po["operations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["name"] == name)
        .unwrap_or_else(|| panic!("no operation {name} in {po}"))
}

fn minutes(po: &Value, name: &str) -> i64 {
    operation(po, name)["planned_minutes"].as_i64().unwrap()
}

fn dates(po: &Value, name: &str) -> (String, String) {
    let o = operation(po, name);
    (
        o["planned_start"].as_str().unwrap().into(),
        o["planned_end"].as_str().unwrap().into(),
    )
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn releasing_snapshots_the_routing_and_schedules_it_on_the_calendars(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    let (_, weld) = e.frame_routing().await;
    // WELD is down on Monday 1 March 2027.
    close(&e, Some(&weld), "2027-03-01", "2027-03-01").await;
    let (order, line) = e.order(FRAME, "2").await;

    let (status, po) = e
        .release(
            &order,
            &line,
            json!({ "start_date": "2027-03-01T00:00:00.000" }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{po}");
    let ops = po["operations"].as_array().unwrap();
    assert_eq!(ops.len(), 2);
    assert_eq!(ops[0]["name"], "Cut");
    assert_eq!(ops[0]["position"], 1);
    assert_eq!(ops[0]["status"], "pending");
    assert_eq!(ops[0]["work_centre_code"], "SAW");
    assert_eq!(ops[0]["setup_minutes"], 30);
    // 30 setup + 10 per frame x 2; 60 x 2.
    assert_eq!(minutes(&po, "Cut"), 50);
    assert_eq!(minutes(&po, "Weld"), 120);
    // Cut works on Monday; Weld cannot (maintenance), so it starts on Tuesday.
    assert_eq!(
        dates(&po, "Cut"),
        ("2027-03-01".into(), "2027-03-01".into())
    );
    assert_eq!(
        dates(&po, "Weld"),
        ("2027-03-02".into(), "2027-03-02".into())
    );
    assert_eq!(po["scheduled_end"], "2027-03-02");
    assert_eq!(po["operation_count"], 2);
    assert_eq!(po["operations_done"], 0);
    // The schedule is a suggestion: the planned-ready date and so the sales order are untouched.
    assert!(po["planned_ready_date"].is_null());
    assert_eq!(po["behind_schedule"], false);
    assert_eq!(e.order_status(&order).await, "in_planning");

    // The rate is a cost: the administrator sees it, production does not.
    let id = id(&po);
    let admin = e.production_order(ADMIN, &id).await;
    assert_eq!(dec(&operation(&admin, "Weld")["cost_rate"]), q("60"));
    let planner = e.production_order(PLANNER, &id).await;
    assert!(operation(&planner, "Weld")["cost_rate"].is_null());

    // The planned-ready date is the planner's call; behind_schedule compares with it.
    for (date, behind) in [
        ("2027-03-01", true),
        ("2027-03-02", false),
        ("2027-03-05", false),
    ] {
        let (status, u) = put(
            &e.app,
            PLANNER,
            &format!("/production-orders/{id}"),
            json!({ "planned_ready_date": date }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{u}");
        assert_eq!(u["behind_schedule"], behind, "ready {date}: {u}");
        let (_, queue) = get(&e.app, PLANNER, "/production-orders").await;
        assert_eq!(queue["items"][0]["behind_schedule"], behind, "{date}");
        assert_eq!(queue["items"][0]["operation_count"], 2);
    }

    // The snapshot is frozen: a later revision with another routing does not change the order.
    let draft = e.draft_bom(FRAME, json!({})).await;
    let weld_op = &e.routing(PM, &draft).await["operations"][1]["work_centre_id"];
    e.set_routing(
        &draft,
        vec![op("Just weld", weld_op.as_str().unwrap(), 0, "5")],
    )
    .await;
    post(&e.app, PM, &format!("/boms/{draft}/activate"), json!({})).await;
    let again = e.production_order(PLANNER, &id).await;
    assert_eq!(again["operations"].as_array().unwrap().len(), 2);
    assert_eq!(minutes(&again, "Weld"), 120);
    // ... while a new order gets the new routing.
    let fresh = e.build_for_stock(FRAME, "1", json!({})).await;
    assert_eq!(fresh["operations"].as_array().unwrap().len(), 1);
    assert_eq!(fresh["operations"][0]["name"], "Just weld");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_long_operation_runs_over_several_working_days_from_today_by_default(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    e.frame_routing().await;
    let po = e.build_for_stock(FRAME, "2", json!({})).await;
    let today = chrono::Utc::now().date_naive().to_string();
    let (start, end) = dates(&po, "Cut");
    assert!(
        start >= today,
        "work starts today or the next working day: {start}"
    );
    assert!(end >= start);

    // 20 frames: Weld takes 1200 minutes, 2.5 working days of 480.
    let big = e
        .build_for_stock(FRAME, "20", json!({ "start_date": "2027-03-01" }))
        .await;
    assert_eq!(minutes(&big, "Weld"), 1200);
    let (cut_start, cut_end) = dates(&big, "Cut");
    assert_eq!(
        (cut_start.as_str(), cut_end.as_str()),
        ("2027-03-01", "2027-03-01")
    );
    // Cut 230 on Monday leaves 250 for Weld on Monday; 1200 - 250 = 950 = 480 + 470: Tuesday and Wednesday.
    assert_eq!(
        dates(&big, "Weld"),
        ("2027-03-01".into(), "2027-03-03".into())
    );
    assert_eq!(big["scheduled_end"], "2027-03-03");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_order_without_a_routing_has_no_operations_and_works_as_before(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    let po = e.build_for_stock(FRAME, "1", json!({})).await;
    assert_eq!(po["operations"], json!([]));
    assert!(po["scheduled_end"].is_null());
    assert_eq!(po["operation_count"], 0);
    assert_eq!(po["behind_schedule"], false);
    let id = id(&po);
    let (status, done) = post(
        &e.app,
        STORES,
        &format!("/production-orders/{id}/complete"),
        json!({ "output": { "quantity": "1", "location_id": e.main } }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{done}");
    assert_eq!(done["operations"], json!([]));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_release_is_refused_when_a_work_centre_has_no_working_time(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    e.frame_routing().await;
    // The whole plant is closed for years.
    close(&e, None, "2027-01-01", "2031-12-31").await;
    let (status, r) = post(
        &e.app,
        PLANNER,
        "/production-orders",
        json!({ "product_id": FRAME, "quantity": "1", "start_date": "2027-03-01" }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    assert!(
        r["message"].as_str().unwrap().contains("no working time"),
        "{r}"
    );
    // Nothing was created: not the order, not its reservations.
    let orders: i64 = sqlx::query_scalar("SELECT count(*) FROM production.production_orders")
        .fetch_one(&e.db)
        .await
        .unwrap();
    assert_eq!(orders, 0);
    let held: i64 = sqlx::query_scalar("SELECT count(*) FROM inventory.reservations")
        .fetch_one(&e.db)
        .await
        .unwrap();
    assert_eq!(held, 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_shop_floor_starts_and_finishes_operations_with_the_minutes_worked(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    e.frame_routing().await;
    let (order, line) = e.order(FRAME, "2").await;
    let (_, po) = e
        .release(&order, &line, json!({ "start_date": "2027-03-01" }))
        .await;
    let n = id(&po);
    let cut = id(operation(&po, "Cut"));
    let weld = id(operation(&po, "Weld"));
    let uri = |op: &str, action: &str| format!("/production-orders/{n}/operations/{op}/{action}");

    // Production and the warehouse run operations; sales and viewers do not.
    for who in [SALES, VIEWER, TECHNICIAN] {
        assert_eq!(
            post(&e.app, who, &uri(&cut, "start"), json!({})).await.0,
            StatusCode::FORBIDDEN,
            "{who}"
        );
    }
    assert_eq!(e.order_status(&order).await, "in_planning");

    // Starting the first operation starts the order, and the sales order follows.
    let (status, started) = post(&e.app, STORES, &uri(&cut, "start"), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{started}");
    assert_eq!(operation(&started, "Cut")["status"], "in_progress");
    assert!(!operation(&started, "Cut")["started_at"].is_null());
    assert_eq!(started["status"], "in_progress");
    assert!(!started["started_at"].is_null());
    assert_eq!(e.order_status(&order).await, "in_production");
    let (status, _) = post(&e.app, STORES, &uri(&cut, "start"), json!({})).await;
    assert_eq!(status, StatusCode::CONFLICT, "already started");

    // Finishing records the minutes and who finished it.
    for (what, body) in [
        ("negative", json!({ "actual_minutes": -1 })),
        ("silly", json!({ "actual_minutes": 5_000_000 })),
    ] {
        let (status, r) = post(&e.app, STORES, &uri(&cut, "finish"), body).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{what}: {r}");
    }
    let (status, fin) = post(
        &e.app,
        STORES,
        &uri(&cut, "finish"),
        json!({ "actual_minutes": 65, "note": "  a burr on the first one  " }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{fin}");
    let cut_op = operation(&fin, "Cut");
    assert_eq!(cut_op["status"], "done");
    assert_eq!(cut_op["actual_minutes"], 65);
    assert_eq!(cut_op["completed_by_name"], STORES);
    assert!(!cut_op["completed_at"].is_null());
    assert_eq!(cut_op["notes"], "a burr on the first one");
    assert_eq!(fin["operations_done"], 1);
    assert_eq!(
        fin["status"], "in_progress",
        "finishing operations does not complete the order"
    );
    assert_eq!(
        post(&e.app, STORES, &uri(&cut, "finish"), json!({}))
            .await
            .0,
        StatusCode::CONFLICT,
        "already finished"
    );

    // An operation that was never started is started and finished at once, with the planned
    // minutes unless told otherwise. Reopening takes it back to work.
    let (status, fin) = post(&e.app, PLANNER, &uri(&weld, "finish"), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{fin}");
    assert_eq!(operation(&fin, "Weld")["actual_minutes"], 120);
    assert!(!operation(&fin, "Weld")["started_at"].is_null());
    let (status, re) = post(&e.app, PLANNER, &uri(&weld, "reopen"), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{re}");
    let weld_op = operation(&re, "Weld");
    assert_eq!(weld_op["status"], "in_progress");
    assert!(weld_op["actual_minutes"].is_null());
    assert!(weld_op["completed_by"].is_null());
    assert_eq!(re["operations_done"], 1);
    assert_eq!(
        post(&e.app, PLANNER, &uri(&weld, "reopen"), json!({}))
            .await
            .0,
        StatusCode::CONFLICT,
        "only a finished operation can be reopened"
    );
    let (status, _) = post(
        &e.app,
        PLANNER,
        &uri(&weld, "finish"),
        json!({ "actual_minutes": 140 }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // Unknown operations and operations of another order are 404.
    other_order_is_not_found(&e, &uri(&weld, "start")).await;
    for action in ["start", "finish", "reopen"] {
        assert_eq!(
            post(&e.app, STORES, &uri(&uid(), action), json!({}))
                .await
                .0,
            StatusCode::NOT_FOUND,
            "{action}"
        );
    }

    // Every step is in the history of the order.
    let actions: Vec<String> = sqlx::query_scalar(
        "SELECT action FROM audit.events WHERE entity = 'production_order' AND entity_id = $1::uuid ORDER BY id",
    )
    .bind(&n)
    .fetch_all(&e.db)
    .await
    .unwrap();
    assert!(
        actions.contains(&"operation_started".to_string()),
        "{actions:?}"
    );
    assert_eq!(
        actions
            .iter()
            .filter(|a| *a == "operation_finished")
            .count(),
        3,
        "{actions:?}"
    );
    assert!(
        actions.contains(&"operation_reopened".to_string()),
        "{actions:?}"
    );
}

/// The operation `uri` belongs to one order; another order's id in the same place is 404.
async fn other_order_is_not_found(e: &Env, uri: &str) {
    let po = e.build_for_stock(FRAME, "1", json!({})).await;
    let other = uri.replacen(uri.split('/').nth(2).unwrap(), &id(&po), 1);
    assert_eq!(
        post(&e.app, STORES, &other, json!({})).await.0,
        StatusCode::NOT_FOUND,
        "{other}"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn operations_can_only_be_worked_on_while_the_order_is_open(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    e.frame_routing().await;
    let po = e.build_for_stock(FRAME, "1", json!({})).await;
    let n = id(&po);
    let cut = id(operation(&po, "Cut"));
    let (status, c) = post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{n}/cancel"),
        json!({ "reason": "not needed" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{c}");
    for (method, action, body) in [
        (Method::POST, "start", json!({})),
        (Method::POST, "finish", json!({})),
        (Method::POST, "reopen", json!({})),
    ] {
        let (status, r) = api(
            &e.app,
            STORES,
            method,
            &format!("/production-orders/{n}/operations/{cut}/{action}"),
            Some(body),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{action}: {r}");
    }
    let (status, _) = put(
        &e.app,
        PLANNER,
        &format!("/production-orders/{n}/operations/{cut}"),
        json!({ "planned_start": "2027-03-01" }),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _) = post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{n}/schedule"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
}

/// Completes a production order of two frames with `extra` merged into the body.
async fn complete_two(e: &Env, n: &str, extra: Value) -> (StatusCode, Value) {
    let mut body = json!({ "output": { "quantity": "2", "location_id": e.main } });
    for (k, v) in extra.as_object().unwrap() {
        body[k] = v.clone();
    }
    post(
        &e.app,
        STORES,
        &format!("/production-orders/{n}/complete"),
        body,
    )
    .await
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn completing_an_order_finishes_the_named_operations_and_skips_the_rest(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    e.frame_routing().await;
    let po = e
        .build_for_stock(FRAME, "2", json!({ "start_date": "2027-03-01" }))
        .await;
    let n = id(&po);
    let cut = id(operation(&po, "Cut"));
    let weld = id(operation(&po, "Weld"));
    let complete = |extra: Value| complete_two(&e, &n, extra);

    // Refused: another order's operation, twice the same one, silly minutes. Nothing changes.
    let stranger = e.build_for_stock(FRAME, "1", json!({})).await;
    for (what, ops) in [
        (
            "an operation of another order",
            json!([{ "operation_id": id(&stranger["operations"][0]) }]),
        ),
        ("unknown", json!([{ "operation_id": uid() }])),
        (
            "twice",
            json!([{ "operation_id": cut }, { "operation_id": cut, "actual_minutes": 5 }]),
        ),
        (
            "negative",
            json!([{ "operation_id": cut, "actual_minutes": -5 }]),
        ),
    ] {
        let (status, r) = complete(json!({ "operations": ops })).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{what}: {r}");
    }
    assert_eq!(e.production_order(PLANNER, &n).await["status"], "released");

    // Weld was finished on the floor already; the dialog names Cut (65 min) and leaves out Weld.
    let (status, _) = post(
        &e.app,
        STORES,
        &format!("/production-orders/{n}/operations/{weld}/finish"),
        json!({ "actual_minutes": 130 }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, done) = complete(json!({ "operations": [
        { "operation_id": cut, "actual_minutes": 65 },
        { "operation_id": weld, "actual_minutes": 1 },
    ] }))
    .await;
    assert_eq!(status, StatusCode::OK, "{done}");
    assert_eq!(done["status"], "completed");
    assert_eq!(operation(&done, "Cut")["status"], "done");
    assert_eq!(operation(&done, "Cut")["actual_minutes"], 65);
    assert_eq!(
        operation(&done, "Weld")["actual_minutes"],
        130,
        "a finished operation is left alone"
    );
    assert!(done["scheduled_end"].is_null(), "nothing is open any more");
    assert_eq!(done["operations_done"], 2);
    let data: Value = sqlx::query_scalar(
        "SELECT data FROM audit.events WHERE entity = 'production_order' AND action = 'completed' AND entity_id = $1::uuid",
    )
    .bind(&n)
    .fetch_one(&e.db)
    .await
    .unwrap();
    assert_eq!(data["operations_finished"], 1);
    assert_eq!(data["operations_skipped"], 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn open_operations_never_stop_an_order_from_being_completed(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    e.frame_routing().await;
    let po = e.build_for_stock(FRAME, "2", json!({})).await;
    let n = id(&po);
    let cut = id(operation(&po, "Cut"));
    // Cut is running when the order is completed without naming any operation (an older client
    // sends none): both open operations are skipped, with nothing recorded for them.
    post(
        &e.app,
        STORES,
        &format!("/production-orders/{n}/operations/{cut}/start"),
        json!({}),
    )
    .await;
    let (status, done) = post(
        &e.app,
        STORES,
        &format!("/production-orders/{n}/complete"),
        json!({ "output": { "quantity": "2", "location_id": e.main } }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{done}");
    for name in ["Cut", "Weld"] {
        let o = operation(&done, name);
        assert_eq!(o["status"], "skipped", "{name}");
        assert!(o["actual_minutes"].is_null());
        assert_eq!(o["completed_by_name"], STORES);
    }
    assert_eq!(done["operations_done"], 0);
    assert!(done["scheduled_end"].is_null());
    assert_eq!(done["behind_schedule"], false);
    // A skipped operation can be reopened for a correction only while the order is open: it is not.
    let (status, _) = post(
        &e.app,
        STORES,
        &format!("/production-orders/{n}/operations/{cut}/reopen"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let data: Value = sqlx::query_scalar(
        "SELECT data FROM audit.events WHERE entity = 'production_order' AND action = 'completed' AND entity_id = $1::uuid",
    )
    .bind(&n)
    .fetch_one(&e.db)
    .await
    .unwrap();
    assert_eq!(data["operations_skipped"], 2);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn planners_move_operations_and_schedule_the_rest_again(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    let (saw, _weld) = e.frame_routing().await;
    let spare = e
        .work_centre("SPARE", json!({ "cost_per_hour": "99" }))
        .await;
    let retired = e.work_centre("OLD", json!({})).await;
    put(
        &e.app,
        ADMIN,
        &format!("/production/work-centres/{}", id(&retired)),
        json!({ "code": "OLD", "name": "Old", "active": false }),
    )
    .await;
    let (order, line) = e.order(FRAME, "2").await;
    let (_, po) = e
        .release(&order, &line, json!({ "start_date": "2027-03-01" }))
        .await;
    let n = id(&po);
    let cut = id(operation(&po, "Cut"));
    let weld_op = id(operation(&po, "Weld"));
    let edit = |op: &str| format!("/production-orders/{n}/operations/{op}");

    // Move Cut to another work centre and other dates: the rate is taken again.
    let (status, moved) = put(
        &e.app,
        PLANNER,
        &edit(&cut),
        json!({ "work_centre_id": id(&spare), "planned_start": "2027-03-08", "planned_end": "2027-03-09T00:00:00.000" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{moved}");
    assert_eq!(operation(&moved, "Cut")["work_centre_code"], "SPARE");
    assert_eq!(
        dates(&moved, "Cut"),
        ("2027-03-08".into(), "2027-03-09".into())
    );
    let as_admin = e.production_order(ADMIN, &n).await;
    assert_eq!(dec(&operation(&as_admin, "Cut")["cost_rate"]), q("99"));
    assert_eq!(moved["scheduled_end"], "2027-03-09");
    // What is left out stays.
    let (status, moved) = put(
        &e.app,
        PLANNER,
        &edit(&cut),
        json!({ "planned_end": "2027-03-10" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{moved}");
    assert_eq!(operation(&moved, "Cut")["work_centre_code"], "SPARE");
    assert_eq!(
        dates(&moved, "Cut"),
        ("2027-03-08".into(), "2027-03-10".into())
    );

    for (what, body) in [
        (
            "ends before it starts",
            json!({ "planned_start": "2027-03-20", "planned_end": "2027-03-19" }),
        ),
        (
            "only the end, before the start",
            json!({ "planned_end": "2027-03-01" }),
        ),
        (
            "an inactive work centre",
            json!({ "work_centre_id": id(&retired) }),
        ),
        ("an unknown work centre", json!({ "work_centre_id": uid() })),
    ] {
        let (status, r) = put(&e.app, PLANNER, &edit(&cut), body).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{what}: {r}");
    }
    // Planners change plans; the floor and sales do not.
    for who in [STORES, SALES, VIEWER] {
        let (status, _) = put(
            &e.app,
            who,
            &edit(&cut),
            json!({ "planned_end": "2027-03-11" }),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{who}");
    }

    // Weld is running; scheduling again places only what has not started, after the running one.
    post(
        &e.app,
        STORES,
        &format!("{}/start", edit(&weld_op)),
        json!({}),
    )
    .await;
    let (status, ready) = put(
        &e.app,
        PLANNER,
        &format!("/production-orders/{n}"),
        json!({ "planned_ready_date": "2027-06-30" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{ready}");
    let (status, again) = post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{n}/schedule"),
        json!({ "start_date": "2027-04-05" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{again}");
    // SPARE has the default week: Cut takes 50 minutes on Monday 5 April.
    assert_eq!(
        dates(&again, "Cut"),
        ("2027-04-05".into(), "2027-04-05".into())
    );
    assert_eq!(
        dates(&again, "Weld"),
        dates(&ready, "Weld"),
        "the running operation is not moved"
    );
    assert_eq!(
        again["planned_ready_date"], "2027-06-30",
        "the promise stays the planner's"
    );
    assert_eq!(again["scheduled_end"], "2027-04-05");
    // Nothing pending: scheduling again is fine and changes nothing.
    post(&e.app, STORES, &format!("{}/finish", edit(&cut)), json!({})).await;
    let (status, same) = post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{n}/schedule"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{same}");
    assert_eq!(
        dates(&same, "Cut"),
        ("2027-04-05".into(), "2027-04-05".into())
    );
    for who in [STORES, SALES] {
        assert_eq!(
            post(
                &e.app,
                who,
                &format!("/production-orders/{n}/schedule"),
                json!({})
            )
            .await
            .0,
            StatusCode::FORBIDDEN,
            "{who}"
        );
    }
    // Scheduling is refused when a work centre has no working time at all.
    close(&e, Some(&saw), "2027-01-01", "2031-12-31").await;
    let (status, r) = put(
        &e.app,
        PLANNER,
        &edit(&weld_op),
        json!({ "work_centre_id": saw }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "moving does not schedule: {r}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn operations_stay_within_their_company(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    e.frame_routing().await;
    let po = e.build_for_stock(FRAME, "1", json!({})).await;
    let n = id(&po);
    let cut = id(operation(&po, "Cut"));

    let other = Uuid::now_v7();
    sqlx::query("INSERT INTO core.companies (id, name, country_code, currency) VALUES ($1, 'Other BV', 'BE', 'EUR')")
        .bind(other)
        .execute(&e.db)
        .await
        .unwrap();
    let user = Uuid::now_v7();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, 'other@example.com', 'Other')")
        .bind(user)
        .execute(&e.db)
        .await
        .unwrap();
    sqlx::query("INSERT INTO core.user_companies (user_id, company_id, roles, is_default) VALUES ($1, $2, '{admin}', true)")
        .bind(user)
        .bind(other)
        .execute(&e.db)
        .await
        .unwrap();
    let theirs = "other@example.com";
    for action in ["start", "finish", "reopen"] {
        assert_eq!(
            post(
                &e.app,
                theirs,
                &format!("/production-orders/{n}/operations/{cut}/{action}"),
                json!({})
            )
            .await
            .0,
            StatusCode::NOT_FOUND,
            "{action}"
        );
    }
    assert_eq!(
        put(
            &e.app,
            theirs,
            &format!("/production-orders/{n}/operations/{cut}"),
            json!({})
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        post(
            &e.app,
            theirs,
            &format!("/production-orders/{n}/schedule"),
            json!({})
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        e.production_order(PLANNER, &n).await["operations"][0]["status"],
        "pending"
    );
}

// ---- Capacity (ADR 0062) ----

/// The days of a capacity answer for one work centre as (date, available, load, overloaded).
fn capacity_days(cap: &Value, code: &str) -> Vec<(String, i64, i64, bool)> {
    cap["centres"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["code"] == code)
        .unwrap_or_else(|| panic!("no work centre {code} in {cap}"))["days"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            (
                d["date"].as_str().unwrap().to_string(),
                d["available_minutes"].as_i64().unwrap(),
                d["load_minutes"].as_i64().unwrap(),
                d["overloaded"].as_bool().unwrap(),
            )
        })
        .collect()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn capacity_shows_what_each_day_offers(db: PgPool) {
    let e = env(db).await;
    let saw = e.work_centre("SAW", json!({})).await;
    let press = e.work_centre("PRESS", json!({ "capacity": 3 })).await;
    // PRESS works Monday only, 06:00-10:00, and is down on Monday 8 March.
    let (status, _) = put(
        &e.app,
        ADMIN,
        &format!("/production/work-centres/{}/hours", id(&press)),
        json!({ "slots": [{ "weekday": 1, "start_time": "06:00:00", "end_time": "10:00:00" }] }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    close(&e, Some(&id(&press)), "2027-03-08", "2027-03-08").await;
    close(&e, None, "2027-03-04", "2027-03-04").await; // a holiday for everyone

    let (status, cap) = get(
        &e.app,
        VIEWER,
        "/production/capacity?from=2027-03-01&to=2027-03-09",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{cap}");
    assert_eq!(cap["from"], "2027-03-01");
    let saw_days = capacity_days(&cap, "SAW");
    assert_eq!(saw_days.len(), 9, "one entry per day of the period");
    let avail: Vec<i64> = saw_days.iter().map(|d| d.1).collect();
    // Monday to Wednesday, a holiday, Friday, the weekend, Monday and Tuesday.
    assert_eq!(avail, [480, 480, 480, 0, 480, 0, 0, 480, 480]);
    assert!(
        saw_days.iter().all(|d| d.2 == 0 && !d.3),
        "no load, no overload"
    );
    let press_avail: Vec<i64> = capacity_days(&cap, "PRESS").iter().map(|d| d.1).collect();
    // 240 minutes x 3 units on Mondays; nothing on 8 March (down) and the other days.
    assert_eq!(press_avail, [720, 0, 0, 0, 0, 0, 0, 0, 0]);
    let centre = &cap["centres"][0];
    assert_eq!(centre["code"], "PRESS", "sorted by sort order, then code");
    assert_eq!(centre["capacity"], 3);
    assert_eq!(centre["total_available_minutes"], 720);
    assert_eq!(centre["total_load_minutes"], 0);
    let _ = saw;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn capacity_asks_for_a_sensible_period_and_production_rights(db: PgPool) {
    let e = env(db).await;
    e.work_centre("SAW", json!({})).await;
    // 62 days is the most; dates may come as date-times.
    let (status, ok) = get(
        &e.app,
        PLANNER,
        "/production/capacity?from=2027-03-01T00:00:00.000&to=2027-04-30T00:00:00.000",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{ok}");
    assert_eq!(ok["centres"][0]["days"].as_array().unwrap().len(), 61);
    for (what, uri) in [
        (
            "63 days",
            "/production/capacity?from=2027-03-01&to=2027-05-02",
        ),
        (
            "backwards",
            "/production/capacity?from=2027-03-02&to=2027-03-01",
        ),
    ] {
        let (status, r) = get(&e.app, PLANNER, uri).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{what}: {r}");
    }
    let (status, ok) = get(
        &e.app,
        PLANNER,
        "/production/capacity?from=2027-03-01&to=2027-03-01",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "a single day: {ok}");
    for uri in [
        "/production/capacity",
        "/production/capacity?from=2027-03-01",
    ] {
        let (status, _) = get(&e.app, PLANNER, uri).await;
        assert!(status.is_client_error(), "{uri}: {status}");
    }
    for who in [SALES, VIEWER, STORES, PM] {
        assert_eq!(
            get(
                &e.app,
                who,
                "/production/capacity?from=2027-03-01&to=2027-03-02"
            )
            .await
            .0,
            StatusCode::OK,
            "{who}"
        );
    }
    assert_eq!(
        get(
            &e.app,
            TECHNICIAN,
            "/production/capacity?from=2027-03-01&to=2027-03-02"
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn open_operations_load_their_work_centre_and_overload_shows(db: PgPool) {
    let e = env(db).await;
    e.receive(PROFILE, "200").await;
    e.receive(BOLT, "1000").await;
    let (_, weld) = e.frame_routing().await;
    // Three orders of 20 frames, all from Monday 1 March: Cut 230 min and Weld 1200 min each.
    let mut orders = Vec::new();
    for _ in 0..3 {
        orders.push(
            e.build_for_stock(FRAME, "20", json!({ "start_date": "2027-03-01" }))
                .await,
        );
    }
    let uri = "/production/capacity?from=2027-03-01&to=2027-03-05";
    let (_, cap) = get(&e.app, PLANNER, uri).await;
    // Cut: 3 x 230 on Monday against 480. Weld: 3 x 1200 over Monday to Wednesday, 1200 a day
    // against 480; Thursday and Friday are free.
    let saw: Vec<(i64, bool)> = capacity_days(&cap, "SAW")
        .iter()
        .map(|d| (d.2, d.3))
        .collect();
    assert_eq!(
        saw,
        [(690, true), (0, false), (0, false), (0, false), (0, false)]
    );
    let welding: Vec<(i64, bool)> = capacity_days(&cap, "WELD")
        .iter()
        .map(|d| (d.2, d.3))
        .collect();
    assert_eq!(
        welding,
        [
            (1200, true),
            (1200, true),
            (1200, true),
            (0, false),
            (0, false)
        ]
    );
    let weld_centre = cap["centres"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["code"] == "WELD")
        .unwrap();
    assert_eq!(weld_centre["total_load_minutes"], 3600);

    // Three units at the work centre carry the load: 3 x 480 = 1440 a day.
    let (status, _) = put(
        &e.app,
        ADMIN,
        &format!("/production/work-centres/{weld}"),
        json!({ "code": "WELD", "name": "Welding", "capacity": 3 }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, cap) = get(&e.app, PLANNER, uri).await;
    let welding = capacity_days(&cap, "WELD");
    assert_eq!(welding[0], ("2027-03-01".into(), 1440, 1200, false));

    // A window that starts in the middle counts only its own days of the spread.
    let (_, cap) = get(
        &e.app,
        PLANNER,
        "/production/capacity?from=2027-03-03&to=2027-03-04",
    )
    .await;
    let welding: Vec<i64> = capacity_days(&cap, "WELD").iter().map(|d| d.2).collect();
    assert_eq!(welding, [1200, 0]);

    // Finishing an order's operations takes its load away; so does cancelling or completing it.
    let first = id(&orders[0]);
    for op in orders[0]["operations"].as_array().unwrap() {
        post(
            &e.app,
            STORES,
            &format!("/production-orders/{first}/operations/{}/finish", id(op)),
            json!({}),
        )
        .await;
    }
    let (status, _) = post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{}/cancel", id(&orders[1])),
        json!({ "reason": "changed our mind" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, cap) = get(&e.app, PLANNER, uri).await;
    let saw: Vec<i64> = capacity_days(&cap, "SAW").iter().map(|d| d.2).collect();
    assert_eq!(
        saw[0], 230,
        "one order is left: the cancelled order's pending operations do not count"
    );
    let welding: Vec<i64> = capacity_days(&cap, "WELD").iter().map(|d| d.2).collect();
    assert_eq!(&welding[..3], [400, 400, 400]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn late_work_counts_from_the_first_day_of_the_period(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    e.frame_routing().await;
    e.build_for_stock(FRAME, "2", json!({ "start_date": "2027-03-01" }))
        .await; // Cut 50, Weld 120
                // Looking at April: the March work is not done, so it is still to do on 1 April.
    let (_, cap) = get(
        &e.app,
        PLANNER,
        "/production/capacity?from=2027-04-01&to=2027-04-07",
    )
    .await;
    let saw = capacity_days(&cap, "SAW");
    assert_eq!(saw[0], ("2027-04-01".into(), 480, 50, false));
    assert_eq!(capacity_days(&cap, "WELD")[0].2, 120);
    // A window before the work starts shows nothing of it.
    let (_, early) = get(
        &e.app,
        PLANNER,
        "/production/capacity?from=2027-02-01&to=2027-02-07",
    )
    .await;
    assert!(capacity_days(&early, "SAW").iter().all(|d| d.2 == 0));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn capacity_can_be_limited_to_a_division_and_hides_idle_inactive_work_centres(db: PgPool) {
    let e = env(db).await;
    let div = e.division("ASM").await;
    e.work_centre("BENCH", json!({ "division_id": div })).await;
    e.work_centre("LASER", json!({})).await;
    let idle = e.work_centre("OLD", json!({})).await;
    put(
        &e.app,
        ADMIN,
        &format!("/production/work-centres/{}", id(&idle)),
        json!({ "code": "OLD", "name": "Old", "active": false }),
    )
    .await;
    let codes = |cap: &Value| -> Vec<String> {
        cap["centres"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["code"].as_str().unwrap().to_string())
            .collect()
    };
    let (_, all) = get(
        &e.app,
        PLANNER,
        "/production/capacity?from=2027-03-01&to=2027-03-02",
    )
    .await;
    assert_eq!(
        codes(&all),
        ["BENCH", "LASER"],
        "an inactive work centre without work is left out"
    );
    let (_, one) = get(
        &e.app,
        PLANNER,
        &format!("/production/capacity?from=2027-03-01&to=2027-03-02&division_id={div}"),
    )
    .await;
    assert_eq!(codes(&one), ["BENCH"]);
    assert_eq!(one["centres"][0]["division_id"], div.as_str());
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn capacity_stays_within_the_company(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    e.frame_routing().await;
    e.build_for_stock(FRAME, "1", json!({ "start_date": "2027-03-01" }))
        .await;
    let other = Uuid::now_v7();
    sqlx::query("INSERT INTO core.companies (id, name, country_code, currency) VALUES ($1, 'Other BV', 'BE', 'EUR')")
        .bind(other)
        .execute(&e.db)
        .await
        .unwrap();
    let user = Uuid::now_v7();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, 'other@example.com', 'Other')")
        .bind(user)
        .execute(&e.db)
        .await
        .unwrap();
    sqlx::query("INSERT INTO core.user_companies (user_id, company_id, roles, is_default) VALUES ($1, $2, '{admin}', true)")
        .bind(user)
        .bind(other)
        .execute(&e.db)
        .await
        .unwrap();
    let (_, cap) = get(
        &e.app,
        "other@example.com",
        "/production/capacity?from=2027-03-01&to=2027-03-05",
    )
    .await;
    assert_eq!(cap["centres"], json!([]));
}

// ---- Multi-level auto-release (ADR 0062) ----

const UNIT_100: &str = "00000000-0000-7000-8000-000000000301"; // serial; frame, 2 pumps, controller, 8 bolts

impl Env {
    /// A manufactured product with an active BOM of `parts` (product id, quantity per unit).
    async fn make_product(&self, code: &str, tracking: &str, parts: &[(&str, &str)]) -> String {
        let (status, p) = post(
            &self.app,
            ADMIN,
            "/products",
            json!({ "code": code, "name": code, "vat_rate": "21", "product_type": "manufactured", "tracking": tracking }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{p}");
        let product = id(&p);
        let draft = self.draft_bom(&product, json!({})).await;
        let lines: Vec<Value> = parts
            .iter()
            .map(|(c, q)| json!({ "component_product_id": c, "quantity": q }))
            .collect();
        let (status, b) = put(
            &self.app,
            PM,
            &format!("/boms/{draft}"),
            json!({ "notes": "", "lines": lines }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{b}");
        let (status, a) = post(&self.app, PM, &format!("/boms/{draft}/activate"), json!({})).await;
        assert_eq!(status, StatusCode::OK, "{a}");
        product
    }

    async fn production_orders(&self) -> Value {
        get(&self.app, ADMIN, "/production-orders?limit=200")
            .await
            .1
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn auto_release_builds_the_short_subassembly_below_the_order(db: PgPool) {
    let e = env(db).await;
    let (order, line) = e.order(UNIT_100, "2").await;
    let (status, po) = e
        .release(&order, &line, json!({ "auto_release_subassemblies": true }))
        .await;
    assert_eq!(status, StatusCode::CREATED, "{po}");

    // The frame is a subassembly that stock cannot cover: 2 are needed, none exist. The pumps,
    // controller and bolts are not built.
    let subs = po["sub_orders"].as_array().unwrap();
    assert_eq!(subs.len(), 1, "{po}");
    assert_eq!(subs[0]["product_code"], "FRAME-A");
    assert_eq!(dec(&subs[0]["quantity"]), q("2"));
    assert_eq!(subs[0]["status"], "released");
    let child = e
        .production_order(PLANNER, subs[0]["id"].as_str().unwrap())
        .await;
    assert_eq!(child["parent_order_id"], po["id"]);
    assert_eq!(child["parent_order_number"], po["number"]);
    assert!(
        child["order_id"].is_null(),
        "a subassembly is built for stock"
    );
    assert_eq!(
        child["short_components"], 2,
        "its profile and bolts are not in stock either"
    );

    // The sales order only sees the order it was released for.
    assert_eq!(e.order_status(&order).await, "in_planning");
    let (_, for_order) = get(
        &e.app,
        PLANNER,
        &format!("/production-orders?order_id={order}"),
    )
    .await;
    assert_eq!(for_order["total"], 1);
    let (_, all) = get(&e.app, PLANNER, "/production-orders").await;
    assert_eq!(all["total"], 2);
    let (_, todo) = get(&e.app, PLANNER, "/production/to-release").await;
    assert!(
        todo.as_array()
            .unwrap()
            .iter()
            .all(|t| t["order_line_id"] != line.as_str()),
        "the line is covered by the one order"
    );
    // The planned-ready date of the parent alone moves the sales order: the subassembly has none.
    let (_, ready) = put(
        &e.app,
        PLANNER,
        &format!("/production-orders/{}", id(&po)),
        json!({ "planned_ready_date": "2027-06-01" }),
    )
    .await;
    assert_eq!(ready["planned_ready_date"], "2027-06-01");
    assert_eq!(e.order_status(&order).await, "planned");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn auto_release_builds_only_what_stock_does_not_cover(db: PgPool) {
    let e = env(db).await;
    // One frame is on the shelf, two are needed: reserving is all or nothing, so the order is
    // short, and the subassembly order covers the one that is missing.
    e.receive(FRAME, "1").await;
    let (status, po) = post(
        &e.app,
        PLANNER,
        "/production-orders",
        json!({ "product_id": UNIT_100, "quantity": "2", "auto_release_subassemblies": true }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{po}");
    assert_eq!(dec(&po["sub_orders"][0]["quantity"]), q("1"));

    // Enough on the shelf: nothing is built.
    e.receive(FRAME, "5").await;
    let (_, po) = post(
        &e.app,
        PLANNER,
        "/production-orders",
        json!({ "product_id": UNIT_100, "quantity": "2", "auto_release_subassemblies": true }),
    )
    .await;
    assert_eq!(po["sub_orders"], json!([]));
    assert_eq!(component(&po, "FRAME-A")["short"], false);

    // And without the flag, as before: the component is short and no order is made for it.
    let (_, none) = post(
        &e.app,
        PLANNER,
        "/production-orders",
        json!({ "product_id": UNIT_100, "quantity": "9" }),
    )
    .await;
    assert_eq!(none["sub_orders"], json!([]));
    assert_eq!(component(&none, "FRAME-A")["short"], true);
    let all = e.production_orders().await;
    assert_eq!(
        all["total"], 4,
        "three parents and the one subassembly order"
    );
}

fn component<'a>(po: &'a Value, code: &str) -> &'a Value {
    po["components"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["component_code"] == code)
        .unwrap_or_else(|| panic!("no component {code} in {po}"))
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn auto_release_goes_down_the_levels(db: PgPool) {
    let e = env(db).await;
    // A line that takes two of the serial-tracked unit, which contains the frame.
    let line = e.make_product("LINE-X", "none", &[(UNIT_100, "2")]).await;
    let (status, po) = post(
        &e.app,
        PLANNER,
        "/production-orders",
        json!({ "product_id": line, "quantity": "1", "auto_release_subassemblies": true }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{po}");
    let unit = &po["sub_orders"][0];
    assert_eq!(unit["product_code"], "UNIT-100");
    assert_eq!(dec(&unit["quantity"]), q("2"));
    // The unit contains the frame, built one level further down for the two units.
    let unit_po = e
        .production_order(PLANNER, unit["id"].as_str().unwrap())
        .await;
    assert_eq!(unit_po["sub_orders"][0]["product_code"], "FRAME-A");
    assert_eq!(dec(&unit_po["sub_orders"][0]["quantity"]), q("2"));
    assert_eq!(unit_po["parent_order_number"], po["number"]);
    assert_eq!(e.production_orders().await["total"], 3);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_failure_further_down_undoes_the_whole_release(db: PgPool) {
    let e = env(db).await;
    e.frame_routing().await;
    // The frame has a routing now, and the whole plant is closed for years.
    close(&e, None, "2027-01-01", "2031-12-31").await;
    let (status, r) = post(
        &e.app,
        PLANNER,
        "/production-orders",
        json!({ "product_id": UNIT_100, "quantity": "1", "start_date": "2027-03-01", "auto_release_subassemblies": true }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    let orders: i64 = sqlx::query_scalar("SELECT count(*) FROM production.production_orders")
        .fetch_one(&e.db)
        .await
        .unwrap();
    assert_eq!(
        orders, 0,
        "neither the unit nor the frame order is left behind"
    );
    // The numbers are not used up either (the sequence is part of the transaction).
    let (status, ok) = post(
        &e.app,
        PLANNER,
        "/production-orders",
        json!({ "product_id": UNIT_100, "quantity": "1" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{ok}");
    assert!(ok["number"].as_str().unwrap().ends_with("-00001"), "{ok}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn subassemblies_may_be_nested_five_levels_deep(db: PgPool) {
    let e = env(db).await;
    // P0 contains P1 contains ... P5, which contains bolts: a chain of six products.
    let mut below = BOLT.to_string();
    let mut chain = Vec::new();
    for i in (0..6).rev() {
        below = e
            .make_product(&format!("P{i}"), "none", &[(&below, "1")])
            .await;
        chain.push(below.clone());
    }
    let top = chain.last().unwrap().clone();
    let (status, po) = post(
        &e.app,
        PLANNER,
        "/production-orders",
        json!({ "product_id": top, "quantity": "1", "auto_release_subassemblies": true }),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::CREATED,
        "five levels below the order are fine: {po}"
    );
    assert_eq!(e.production_orders().await["total"], 6);

    // One more level is too deep, and nothing of it is kept.
    let deeper = e.make_product("P-TOP", "none", &[(&top, "1")]).await;
    let (status, r) = post(
        &e.app,
        PLANNER,
        "/production-orders",
        json!({ "product_id": deeper, "quantity": "1", "auto_release_subassemblies": true }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    assert!(
        r["message"].as_str().unwrap().contains("levels deep"),
        "{r}"
    );
    assert_eq!(
        e.production_orders().await["total"],
        6,
        "still only the first chain"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_parents_own_work_is_scheduled_after_its_subassemblies(db: PgPool) {
    let e = env(db).await;
    e.frame_routing().await; // Cut (SAW) and Weld (WELD) on the frame
    let assemble = id(&e.work_centre("ASM", json!({})).await);
    let draft = e.draft_bom(UNIT_100, json!({})).await;
    e.set_routing(&draft, vec![op("Assemble", &assemble, 0, "30")])
        .await;
    post(&e.app, PM, &format!("/boms/{draft}/activate"), json!({})).await;

    // Without auto-release the unit starts when told to: Monday 1 March.
    let plain = e
        .build_for_stock(UNIT_100, "1", json!({ "start_date": "2027-03-01" }))
        .await;
    assert_eq!(dates(&plain, "Assemble").0, "2027-03-01");

    // With it, the frame (Cut 40, Weld 60 minutes: all on Monday) is ready first, so the unit
    // starts the day after.
    let (status, po) = post(
        &e.app,
        PLANNER,
        "/production-orders",
        json!({ "product_id": UNIT_100, "quantity": "1", "start_date": "2027-03-01", "auto_release_subassemblies": true }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{po}");
    let frame = e
        .production_order(PLANNER, po["sub_orders"][0]["id"].as_str().unwrap())
        .await;
    assert_eq!(frame["scheduled_end"], "2027-03-01");
    assert_eq!(po["sub_orders"][0]["scheduled_end"], "2027-03-01");
    assert_eq!(
        dates(&po, "Assemble"),
        ("2027-03-02".into(), "2027-03-02".into())
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_short_component_can_be_built_for_the_shortfall_only_once(db: PgPool) {
    let e = env(db).await;
    // Three frames are needed and two are on the shelf, but a reservation is all or nothing.
    e.receive(FRAME, "2").await;
    let po = e.build_for_stock(UNIT_100, "3", json!({})).await;
    let n = id(&po);
    let frame = id(component(&po, "FRAME-A"));
    assert_eq!(component(&po, "FRAME-A")["short"], true);
    let uri = format!("/production-orders/{n}/components/{frame}/build");

    let (status, child) = post(&e.app, PLANNER, &uri, json!({})).await;
    assert_eq!(status, StatusCode::CREATED, "{child}");
    assert_eq!(child["product_code"], "FRAME-A");
    assert_eq!(dec(&child["quantity"]), q("1"), "3 needed, 2 free");
    assert_eq!(child["parent_order_number"], po["number"]);
    assert_eq!(
        e.production_order(PLANNER, &n).await["sub_orders"][0]["id"],
        child["id"]
    );

    // The open order covers the rest: a second click is refused rather than doubling it.
    let (status, r) = post(&e.app, PLANNER, &uri, json!({})).await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");

    // Components that are bought are not built; other orders' components are not found.
    let bolt = id(component(&po, "BOLT-M8"));
    let (status, _) = post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{n}/components/{bolt}/build"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{n}/components/{}/build", uid()),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // Only planners release; a closed order has no more subassemblies to build.
    for who in [STORES, SALES, VIEWER] {
        assert_eq!(
            post(&e.app, who, &uri, json!({})).await.0,
            StatusCode::FORBIDDEN,
            "{who}"
        );
    }
    let (status, _) = post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{n}/cancel"),
        json!({ "reason": "no" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        post(&e.app, PLANNER, &uri, json!({})).await.0,
        StatusCode::CONFLICT
    );

    // When stock covers it by itself there is nothing to build.
    e.receive(FRAME, "10").await;
    let again = e.build_for_stock(UNIT_100, "1", json!({})).await;
    let frame = id(component(&again, "FRAME-A"));
    assert_eq!(component(&again, "FRAME-A")["short"], false);
    let (status, r) = post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{}/components/{frame}/build", id(&again)),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");

    // The older way, a release with a parent order, still works.
    let (status, legacy) = post(
        &e.app,
        PLANNER,
        "/production-orders",
        json!({ "product_id": FRAME, "quantity": "1", "parent_order_id": id(&again) }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{legacy}");
    assert_eq!(legacy["parent_order_number"], again["number"]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn building_a_component_can_release_its_own_subassemblies(db: PgPool) {
    let e = env(db).await;
    let line = e.make_product("LINE-Y", "none", &[(UNIT_100, "1")]).await;
    let po = e.build_for_stock(&line, "1", json!({})).await;
    let unit = id(component(&po, "UNIT-100"));
    let (status, child) = post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{}/components/{unit}/build", id(&po)),
        json!({ "auto_release_subassemblies": true }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{child}");
    assert_eq!(child["sub_orders"][0]["product_code"], "FRAME-A");
    assert_eq!(e.production_orders().await["total"], 3);
}

// ---- Cost roll-up and order costs (ADR 0062) ----

const PUMP: &str = "00000000-0000-7000-8000-000000000303"; // serial, bought
const CTRL: &str = "00000000-0000-7000-8000-000000000310"; // serial, bought
const BUYER: &str = "buyer@example.com"; // role purchaser: may see cost, not production

impl Env {
    /// Standard costs for what the frame and the unit are made of.
    async fn standard_costs(&self) {
        for (product, cost) in [(PROFILE, "10"), (BOLT, "0.5"), (PUMP, "100"), (CTRL, "40")] {
            sqlx::query(
                "UPDATE products.products SET standard_cost = $2::numeric WHERE id = $1::uuid",
            )
            .bind(product)
            .bind(cost)
            .execute(&self.db)
            .await
            .unwrap();
        }
    }

    /// Routings for the frame (Cut 30 + 10/unit at 30 an hour, Weld 60/unit at 60 an hour) and
    /// for the unit (Assemble 30/unit at 48 an hour). Returns the assembly work centre's id.
    async fn unit_routing(&self) -> String {
        self.frame_routing().await;
        let asm = id(&self
            .work_centre("ASM", json!({ "cost_per_hour": "48" }))
            .await);
        let draft = self.draft_bom(UNIT_100, json!({})).await;
        self.set_routing(&draft, vec![op("Assemble", &asm, 0, "30")])
            .await;
        let (status, a) = post(&self.app, PM, &format!("/boms/{draft}/activate"), json!({})).await;
        assert_eq!(status, StatusCode::OK, "{a}");
        asm
    }

    async fn rollup(&self, who: &str, product: &str, quantity: &str) -> (StatusCode, Value) {
        get(
            &self.app,
            who,
            &format!("/production/products/{product}/cost-rollup?quantity={quantity}"),
        )
        .await
    }
}

fn cost_of(order: &Value, which: &str) -> (Decimal, Decimal, Decimal, bool) {
    let c = &order[which];
    (
        dec(&c["material_cost"]),
        dec(&c["labour_cost"]),
        dec(&c["total_cost"]),
        c["incomplete"].as_bool().unwrap(),
    )
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_rollup_costs_material_and_labour_through_every_level(db: PgPool) {
    let e = env(db).await;
    e.standard_costs().await;
    e.unit_routing().await;

    let (status, r) = e.rollup(PM, UNIT_100, "2").await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(r["product_code"], "UNIT-100");
    assert_eq!(r["currency"], "EUR");
    assert_eq!(dec(&r["quantity"]), q("2"));
    // The unit: 4 pumps (400), 2 controllers (80), 16 bolts (8) and Assemble 60 min at 48 an hour.
    // The frame is costed from its own BOM and routing for the 2 needed: profile 14.3 m (143),
    // bolts 48.96 (24.48); Cut 50 min at 30 (25), Weld 120 min at 60 (120).
    assert_eq!(dec(&r["material_cost"]), q("655.48"));
    assert_eq!(dec(&r["labour_cost"]), q("193"));
    assert_eq!(dec(&r["total_cost"]), q("848.48"));
    assert_eq!(dec(&r["unit_cost"]), q("424.24"));
    assert_eq!(r["gaps"], json!([]));
    let levels = r["levels"].as_array().unwrap();
    assert_eq!(levels.len(), 2);
    assert_eq!(
        (
            levels[0]["level"].as_i64(),
            levels[0]["product_code"].as_str()
        ),
        (Some(0), Some("UNIT-100"))
    );
    assert_eq!(dec(&levels[0]["material_cost"]), q("488"));
    assert_eq!(dec(&levels[0]["labour_cost"]), q("48"));
    assert_eq!(levels[0]["minutes"], 60);
    assert_eq!(
        (
            levels[1]["level"].as_i64(),
            levels[1]["product_code"].as_str()
        ),
        (Some(1), Some("FRAME-A"))
    );
    assert_eq!(dec(&levels[1]["quantity"]), q("2"));
    assert_eq!(dec(&levels[1]["material_cost"]), q("167.48"));
    assert_eq!(dec(&levels[1]["labour_cost"]), q("145"));
    assert_eq!(levels[1]["minutes"], 170);

    // The default is one; the frame on its own is cheaper.
    let (_, one) = e.rollup(ADMIN, FRAME, "1").await;
    assert_eq!(
        dec(&one["material_cost"]),
        q("83.74"),
        "7.15 m x 10 + 24.48 bolts x 0.5"
    );
    assert_eq!(
        dec(&one["labour_cost"]),
        q("80"),
        "Cut 40 min at 30, Weld 60 min at 60"
    );
    let (_, default) = get(
        &e.app,
        ADMIN,
        &format!("/production/products/{FRAME}/cost-rollup"),
    )
    .await;
    assert_eq!(dec(&default["total_cost"]), q("163.74"));
    assert_eq!(dec(&default["unit_cost"]), q("163.74"));
    // Setup is counted once however many are built: 10 frames take 130 + 600 minutes.
    let (_, ten) = e.rollup(ADMIN, FRAME, "10").await;
    assert_eq!(ten["levels"][0]["minutes"], 130 + 600);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn what_has_no_cost_is_left_out_and_reported(db: PgPool) {
    let e = env(db).await;
    e.standard_costs().await;
    let asm = e.unit_routing().await;
    sqlx::query("UPDATE products.products SET standard_cost = NULL WHERE id = $1::uuid")
        .bind(CTRL)
        .execute(&e.db)
        .await
        .unwrap();
    let (status, _) = put(
        &e.app,
        ADMIN,
        &format!("/production/work-centres/{asm}"),
        json!({ "code": "ASM", "name": "Assembly" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "no rate any more");
    let (_, r) = e.rollup(ADMIN, UNIT_100, "2").await;
    assert_eq!(
        dec(&r["material_cost"]),
        q("575.48"),
        "the controllers (80) are left out"
    );
    assert_eq!(
        dec(&r["labour_cost"]),
        q("145"),
        "assembly (48) is left out"
    );
    assert_eq!(
        r["gaps"],
        json!([
            { "kind": "standard_cost", "code": "CTRL-01" },
            { "kind": "cost_per_hour", "code": "ASM" },
        ])
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_rollup_asks_for_a_buildable_product_a_sensible_quantity_and_the_cost_right(
    db: PgPool,
) {
    let e = env(db).await;
    e.standard_costs().await;
    e.unit_routing().await;
    for (what, status, product, quantity) in [
        ("unknown product", StatusCode::NOT_FOUND, uid(), "1"),
        (
            "a bought product has no BOM",
            StatusCode::UNPROCESSABLE_ENTITY,
            PROFILE.to_string(),
            "1",
        ),
        (
            "no quantity",
            StatusCode::UNPROCESSABLE_ENTITY,
            FRAME.to_string(),
            "0",
        ),
        (
            "negative",
            StatusCode::UNPROCESSABLE_ENTITY,
            FRAME.to_string(),
            "-1",
        ),
        (
            "fine quantity",
            StatusCode::UNPROCESSABLE_ENTITY,
            FRAME.to_string(),
            "1.00001",
        ),
    ] {
        let (got, r) = e.rollup(ADMIN, &product, quantity).await;
        assert_eq!(got, status, "{what}: {r}");
    }
    add_user(&e.db, BUYER, "purchaser").await;
    // Cost is for those who hold inventory.cost and see production: the administrator and the
    // product manager. Production, sales, viewers, the technician and the warehouse are not.
    for who in [ADMIN, PM] {
        assert_eq!(e.rollup(who, FRAME, "1").await.0, StatusCode::OK, "{who}");
    }
    for who in [PLANNER, SALES, VIEWER, TECHNICIAN, STORES, BUYER] {
        assert_eq!(
            e.rollup(who, FRAME, "1").await.0,
            StatusCode::FORBIDDEN,
            "{who}"
        );
    }
    // ... and not at all where the Production module is off.
    sqlx::query("UPDATE core.companies SET disabled_modules = '{production}'")
        .execute(&e.db)
        .await
        .unwrap();
    assert_eq!(e.rollup(PM, FRAME, "1").await.0, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_order_shows_its_planned_and_actual_cost_to_those_who_may_see_cost(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    e.standard_costs().await;
    e.frame_routing().await;
    let po = e
        .build_for_stock(FRAME, "2", json!({ "start_date": "2027-03-01" }))
        .await;
    let n = id(&po);

    // The plan: 14.3 m of profile (143) and 48.96 bolts (24.48); Cut 50 min at 30 an hour (25) and
    // Weld 120 min at 60 an hour (120). Nothing has happened yet, so there is no actual cost.
    let as_pm = e.production_order(PM, &n).await;
    assert_eq!(
        cost_of(&as_pm, "planned_cost"),
        (q("167.48"), q("145"), q("312.48"), false)
    );
    assert!(as_pm["actual_cost"].is_null());
    assert!(!e.production_order(ADMIN, &n).await["planned_cost"].is_null());
    // The people who run production, sell and read do not see cost anywhere on the order.
    for who in [PLANNER, STORES, SALES, VIEWER] {
        let o = e.production_order(who, &n).await;
        assert!(o["planned_cost"].is_null(), "{who}");
        assert!(o["actual_cost"].is_null(), "{who}");
        assert!(o["operations"][0]["cost_rate"].is_null(), "{who}");
    }

    // Standard costs are frozen on the order: a later change does not move it.
    sqlx::query("UPDATE products.products SET standard_cost = 99 WHERE id = $1::uuid")
        .bind(PROFILE)
        .execute(&e.db)
        .await
        .unwrap();
    assert_eq!(
        cost_of(&e.production_order(PM, &n).await, "planned_cost"),
        (q("167.48"), q("145"), q("312.48"), false)
    );
    let frozen: Vec<Option<Decimal>> = sqlx::query_scalar(
        "SELECT standard_cost FROM production.order_components WHERE production_order_id = $1::uuid ORDER BY position",
    )
    .bind(&n)
    .fetch_all(&e.db)
    .await
    .unwrap();
    assert_eq!(frozen, [Some(q("10")), Some(q("0.5"))]);

    // The work on the floor: Cut took 65 minutes, Weld 100. Material is booked at completion.
    let cut = id(operation(&po, "Cut"));
    let weld = id(operation(&po, "Weld"));
    for (op, minutes) in [(&cut, 65), (&weld, 100)] {
        let (status, r) = post(
            &e.app,
            STORES,
            &format!("/production-orders/{n}/operations/{op}/finish"),
            json!({ "actual_minutes": minutes }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{r}");
    }
    let running = e.production_order(PM, &n).await;
    assert_eq!(
        cost_of(&running, "actual_cost"),
        (q("0"), q("132.5"), q("132.5"), false)
    );
    let (status, done) = post(
        &e.app,
        STORES,
        &format!("/production-orders/{n}/complete"),
        json!({ "output": { "quantity": "2", "location_id": e.main } }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{done}");
    let as_pm = e.production_order(PM, &n).await;
    // Consumed 14.3 m and 48.96 bolts at the frozen costs: 167.48; labour 65 min at 30 and 100 at 60.
    assert_eq!(
        cost_of(&as_pm, "actual_cost"),
        (q("167.48"), q("132.5"), q("299.98"), false)
    );
    assert_eq!(
        cost_of(&as_pm, "planned_cost").2,
        q("312.48"),
        "the plan stays for comparison"
    );
    assert!(
        done["actual_cost"].is_null(),
        "completing as the warehouse shows no cost"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_order_says_when_a_cost_is_missing(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    e.standard_costs().await;
    e.frame_routing().await;
    sqlx::query("UPDATE products.products SET standard_cost = NULL WHERE id = $1::uuid")
        .bind(BOLT)
        .execute(&e.db)
        .await
        .unwrap();
    let po = e.build_for_stock(FRAME, "2", json!({})).await;
    let n = id(&po);
    // The bolts have no cost: the profile (143) and the labour (145) are counted, the order is flagged.
    assert_eq!(
        cost_of(&e.production_order(ADMIN, &n).await, "planned_cost"),
        (q("143"), q("145"), q("288"), true)
    );
    // An operation without a rate: the same.
    sqlx::query("UPDATE production.order_operations SET cost_rate = NULL WHERE production_order_id = $1::uuid AND name = 'Weld'")
        .bind(&n)
        .execute(&e.db)
        .await
        .unwrap();
    assert_eq!(
        cost_of(&e.production_order(ADMIN, &n).await, "planned_cost"),
        (q("143"), q("25"), q("168"), true)
    );
    // Without a routing there is no labour, and that is not a gap.
    let plain = e.build_for_stock(UNIT_100, "1", json!({})).await;
    let c = cost_of(
        &e.production_order(ADMIN, &id(&plain)).await,
        "planned_cost",
    );
    assert_eq!(c.1, q("0"));
}

// ---- The traveller PDF (ADR 0062) ----

async fn pdf(
    e: &Env,
    who: &str,
    po: &str,
    query: &str,
) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    raw(
        &e.app,
        Who::Staff(who),
        Method::GET,
        &format!("/api/v1/production-orders/{po}/pdf{query}"),
        None,
    )
    .await
}

/// The text of a PDF; fails when pdftotext (poppler-utils) is missing so it never passes unchecked.
fn pdf_text(bytes: &[u8]) -> String {
    let dir = std::env::temp_dir().join(format!("traveller-{}-{}", std::process::id(), uid()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("t.pdf"), bytes).unwrap();
    let out = std::process::Command::new("pdftotext")
        .arg(dir.join("t.pdf"))
        .arg("-")
        .output()
        .expect("pdftotext (poppler-utils) must be installed to check the traveller");
    let _ = std::fs::remove_dir_all(&dir);
    String::from_utf8_lossy(&out.stdout).to_string()
}

impl Env {
    /// A confirmed order of the frame whose line carries an internal production remark.
    async fn order_with_remark(&self, quantity: &str, remark: &str) -> (String, String) {
        let (status, qn) = post(
            &self.app,
            SALES,
            "/quotations",
            json!({ "customer_id": ALPHA, "lines": [{ "product_id": FRAME, "quantity": quantity, "production_remark": remark }] }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{qn}");
        let qid = id(&qn);
        post(
            &self.app,
            SALES,
            &format!("/quotations/{qid}/send"),
            json!({}),
        )
        .await;
        let (_, o) = post(
            &self.app,
            SALES,
            &format!("/quotations/{qid}/convert"),
            json!({ "customer_reference": "PO" }),
        )
        .await;
        let order = id(&o["order"]);
        post(
            &self.app,
            SALES,
            &format!("/orders/{order}/send"),
            json!({}),
        )
        .await;
        let (status, o) = post(
            &self.app,
            SALES,
            &format!("/orders/{order}/confirm"),
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{o}");
        (order, o["lines"][0]["id"].as_str().unwrap().into())
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_traveller_is_a_pdf_for_everyone_who_sees_production(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    e.frame_routing().await;
    let (order, line) = e
        .order_with_remark("2", "SECRETSHOPNOTE paint RAL 5010")
        .await;
    let (_, po) = e
        .release(&order, &line, json!({ "start_date": "2027-03-01" }))
        .await;
    let n = id(&po);
    assert_eq!(po["production_remark"], "SECRETSHOPNOTE paint RAL 5010");

    for who in [PLANNER, STORES, SALES, VIEWER, ADMIN, PM] {
        let (status, headers, bytes) = pdf(&e, who, &n, "").await;
        assert_eq!(status, StatusCode::OK, "{who}");
        assert_eq!(headers["content-type"], "application/pdf");
        assert!(bytes.starts_with(b"%PDF"), "{who}");
        let disposition = headers["content-disposition"].to_str().unwrap();
        assert!(
            disposition.contains(po["number"].as_str().unwrap()),
            "{disposition}"
        );
        assert!(disposition.contains(".pdf"));
    }
    for lang in ["nl", "fr", "en", "de", "es", "DE"] {
        let (status, _, bytes) = pdf(&e, PLANNER, &n, &format!("?lang={lang}")).await;
        assert_eq!(status, StatusCode::OK, "{lang}");
        assert!(bytes.starts_with(b"%PDF"), "{lang}");
    }
    assert_eq!(
        pdf(&e, PLANNER, &n, "?lang=xx").await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(pdf(&e, TECHNICIAN, &n, "").await.0, StatusCode::FORBIDDEN);
    assert_eq!(pdf(&e, PLANNER, &uid(), "").await.0, StatusCode::NOT_FOUND);

    // What is printed: the order, the product, the components, the operations with their work
    // centres and dates, the customer and the internal remark.
    let (_, _, bytes) = pdf(&e, PLANNER, &n, "?lang=en").await;
    let text = pdf_text(&bytes);
    for expected in [
        "Production order",
        po["number"].as_str().unwrap(),
        po["order_number"].as_str().unwrap(),
        "FRAME-A",
        "PROFILE-40",
        "BOLT-M8",
        "14,3",
        "Cut",
        "Weld",
        "SAW",
        "WELD",
        "01/03/2027",
        "Planned (min)",
        "SECRETSHOPNOTE paint RAL 5010",
        "Normal",
    ] {
        assert!(text.contains(expected), "missing {expected:?} in:\n{text}");
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_traveller_never_prints_cost_not_even_for_those_who_may_see_it(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    e.standard_costs().await;
    for (product, cost) in [(PROFILE, "7777.77"), (BOLT, "8888.88")] {
        sqlx::query("UPDATE products.products SET standard_cost = $2::numeric WHERE id = $1::uuid")
            .bind(product)
            .bind(cost)
            .execute(&e.db)
            .await
            .unwrap();
    }
    let saw = id(&e
        .work_centre("SAW", json!({ "cost_per_hour": "6666.66" }))
        .await);
    let draft = e.draft_bom(FRAME, json!({})).await;
    e.set_routing(&draft, vec![op("Cut", &saw, 0, "1")]).await;
    post(&e.app, PM, &format!("/boms/{draft}/activate"), json!({})).await;
    let po = e.build_for_stock(FRAME, "1", json!({})).await;
    let n = id(&po);
    // The cost is on the order for the administrator ...
    assert!(!e.production_order(ADMIN, &n).await["planned_cost"].is_null());
    // ... and in no language on the paper.
    for lang in ["nl", "fr", "en", "de", "es"] {
        let (status, _, bytes) = pdf(&e, ADMIN, &n, &format!("?lang={lang}")).await;
        assert_eq!(status, StatusCode::OK);
        let text = pdf_text(&bytes);
        for secret in ["7777", "7.777", "8888", "8.888", "6666", "6.666"] {
            assert!(
                !text.contains(secret),
                "{lang}: {secret} printed in:\n{text}"
            );
        }
        assert!(text.contains("PROFILE-40"), "{lang}");
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_traveller_speaks_the_language_of_the_user_else_of_the_company(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    let po = e.build_for_stock(FRAME, "1", json!({})).await;
    let n = id(&po);
    let title = |lang: &str| match lang {
        "nl" => "Productieorder",
        "fr" => "Ordre de fabrication",
        "en" => "Production order",
        "de" => "Fertigungsauftrag",
        "es" => "Orden de producción",
        other => panic!("{other}"),
    };
    let text_of = |lang: &'static str| {
        let e = &e;
        let n = n.clone();
        async move { pdf_text(&pdf(e, PLANNER, &n, lang).await.2) }
    };
    // Without a language of their own the company's default is used.
    let company: String = sqlx::query_scalar("SELECT default_language::text FROM core.companies")
        .fetch_one(&e.db)
        .await
        .unwrap();
    assert!(text_of("").await.contains(title(&company)));
    // The user's own language wins; ?lang wins over both.
    sqlx::query("UPDATE core.users SET language = 'fr' WHERE email = $1")
        .bind(PLANNER)
        .execute(&e.db)
        .await
        .unwrap();
    assert!(text_of("").await.contains("Ordre de fabrication"));
    let german = text_of("?lang=de").await;
    assert!(german.contains("Fertigungsauftrag"), "{german}");
    assert!(!german.contains("Ordre de fabrication"));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_traveller_without_a_routing_or_an_order_still_prints(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    let po = e.build_for_stock(FRAME, "2", json!({})).await;
    let (status, _, bytes) = pdf(&e, PLANNER, &id(&po), "?lang=en").await;
    assert_eq!(status, StatusCode::OK);
    let text = pdf_text(&bytes);
    assert!(text.contains("Components"), "{text}");
    assert!(
        !text.contains("Operations"),
        "no routing, no operations: {text}"
    );
    assert!(!text.contains("Sales order"), "built for stock: {text}");
    // Subassemblies are listed on the parent.
    let unit = e
        .build_for_stock(UNIT_100, "1", json!({ "auto_release_subassemblies": true }))
        .await;
    let (_, _, bytes) = pdf(&e, PLANNER, &id(&unit), "?lang=en").await;
    let text = pdf_text(&bytes);
    assert!(
        text.contains("Subassemblies with their own order"),
        "{text}"
    );
    assert!(text.contains("FRAME-A"), "{text}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_traveller_of_another_company_is_not_found(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    let po = e.build_for_stock(FRAME, "1", json!({})).await;
    let other = Uuid::now_v7();
    sqlx::query("INSERT INTO core.companies (id, name, country_code, currency) VALUES ($1, 'Other BV', 'BE', 'EUR')")
        .bind(other)
        .execute(&e.db)
        .await
        .unwrap();
    let user = Uuid::now_v7();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, 'other@example.com', 'Other')")
        .bind(user)
        .execute(&e.db)
        .await
        .unwrap();
    sqlx::query("INSERT INTO core.user_companies (user_id, company_id, roles, is_default) VALUES ($1, $2, '{admin}', true)")
        .bind(user)
        .bind(other)
        .execute(&e.db)
        .await
        .unwrap();
    assert_eq!(
        pdf(&e, "other@example.com", &id(&po), "").await.0,
        StatusCode::NOT_FOUND
    );
}

// ---- The API contract (ADR 0062) ----

#[test]
fn the_new_endpoints_are_in_the_api_contract_without_name_clashes() {
    // Schema names and operation ids are global in the OpenAPI document: a clash silently replaces one
    // with the other and the generated clients then send the wrong body or call the wrong method.
    let doc = serde_json::to_value(tradocraft_api::openapi()).unwrap();
    // (Other modules share a few ids, such as `get_settings`, which is harmless as the clients are
    // per tag; the ones of this item must stay unique.)
    let mut uses: std::collections::HashMap<String, Vec<String>> = Default::default();
    for (path, item) in doc["paths"].as_object().unwrap() {
        for (method, operation) in item.as_object().unwrap() {
            if let Some(id) = operation["operationId"].as_str() {
                uses.entry(id.to_string())
                    .or_default()
                    .push(format!("{method} {path}"));
            }
        }
    }
    let schemas = &doc["components"]["schemas"];
    for (name, field) in [
        ("WorkCentreInput", "code"),
        ("WorkCentreHoursInput", "slots"),
        ("WorkCentreClosureInput", "from_date"),
        ("BomRoutingInput", "operations"),
        ("RoutingOperationInput", "work_centre_id"),
        ("ProductionOperationFinish", "actual_minutes"),
        ("ProductionOperationActual", "operation_id"),
        ("ProductionOperationUpdate", "planned_start"),
        ("ProductionScheduleInput", "start_date"),
        (
            "ProductionBuildComponentInput",
            "auto_release_subassemblies",
        ),
        ("ReleaseProductionInput", "auto_release_subassemblies"),
        ("ReleaseProductionInput", "start_date"),
        ("CompleteProductionInput", "operations"),
        ("ProductionOrder", "operations"),
        ("ProductionOrder", "scheduled_end"),
        ("ProductionOrder", "planned_cost"),
        ("ProductionSummary", "behind_schedule"),
        ("ProductionCostRollup", "gaps"),
        ("ProductionCapacityDay", "overloaded"),
    ] {
        // A flattened struct (`ProductionOrder`) keeps its own fields in an `allOf` member.
        let schema = &schemas[name];
        let found = schema["properties"].get(field).is_some()
            || schema["allOf"].as_array().is_some_and(|parts| {
                parts
                    .iter()
                    .any(|part| part["properties"].get(field).is_some())
            });
        assert!(found, "{name} lacks {field}");
    }
    // The field service's own completion body is a different schema and was not replaced.
    assert!(schemas["CompleteInput"]["properties"]
        .get("notes")
        .is_some());
    let paths = doc["paths"].as_object().unwrap();
    for (path, method) in [
        ("/api/v1/production/work-centres", "post"),
        ("/api/v1/production/work-centres/{id}/hours", "put"),
        ("/api/v1/production/closures", "post"),
        ("/api/v1/boms/{id}/routing", "put"),
        (
            "/api/v1/production-orders/{id}/operations/{operation_id}/finish",
            "post",
        ),
        ("/api/v1/production-orders/{id}/schedule", "post"),
        (
            "/api/v1/production-orders/{id}/components/{component_id}/build",
            "post",
        ),
        ("/api/v1/production-orders/{id}/pdf", "get"),
        ("/api/v1/production/capacity", "get"),
        ("/api/v1/production/work-centres/{id}/queue", "put"),
        (
            "/api/v1/production-orders/{id}/operations/{operation_id}/slots",
            "get",
        ),
        ("/api/v1/production/products/{id}/cost-rollup", "get"),
    ] {
        let operation = paths[path]
            .get(method)
            .unwrap_or_else(|| panic!("{method} {path} is missing"));
        let id = operation["operationId"].as_str().unwrap();
        assert_eq!(
            uses[id].len(),
            1,
            "operation id {id} of {method} {path} is also used by {:?}",
            uses[id]
        );
    }
}

// ---- Review follow-ups (ADR 0062) ----

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn work_spread_from_before_the_period_respects_closures_before_it(db: PgPool) {
    let e = env(db).await;
    e.receive(PROFILE, "200").await;
    e.receive(BOLT, "1000").await;
    let (_, weld) = e.frame_routing().await;
    // Weld takes 1200 minutes: Monday to Wednesday.
    let po = e
        .build_for_stock(FRAME, "20", json!({ "start_date": "2027-03-01" }))
        .await;
    assert_eq!(
        dates(&po, "Weld"),
        ("2027-03-01".into(), "2027-03-03".into())
    );
    // Welding is then closed on Monday. Looking at Tuesday and Wednesday only, the work is spread
    // over the two days it can still be done on, not three.
    close(&e, Some(&weld), "2027-03-01", "2027-03-01").await;
    let (_, cap) = get(
        &e.app,
        PLANNER,
        "/production/capacity?from=2027-03-02&to=2027-03-03",
    )
    .await;
    let welding: Vec<i64> = capacity_days(&cap, "WELD").iter().map(|d| d.2).collect();
    assert_eq!(welding, [600, 600]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_cost_rollup_refuses_a_structure_that_is_too_large_to_walk(db: PgPool) {
    let e = env(db).await;
    // A diamond per level: two distinct subassemblies each use the top of the level below, and
    // the level's top uses both. Lines for one product are merged into a single need, so the
    // walk only doubles when the two uses are different products.
    let mut below = BOLT.to_string();
    let mut tops = Vec::new();
    for i in 0..9 {
        let a = e
            .make_product(&format!("A{i}"), "none", &[(&below, "1")])
            .await;
        let b = e
            .make_product(&format!("B{i}"), "none", &[(&below, "1")])
            .await;
        below = e
            .make_product(&format!("D{i}"), "none", &[(&a, "1"), (&b, "1")])
            .await;
        tops.push(below.clone());
    }
    // Visits per top: v(0) = 3 (D0, A0, B0), v(i) = 3 + 2 * v(i - 1), so 3, 9, 21, 45, ... 1533.
    // D3 is 45 built products over 8 levels, well within the limit; D8 is 1533 (17 levels deep,
    // inside the depth limit), so it is the visit limit that refuses it.
    let (status, small) = e.rollup(ADMIN, &tops[3], "1").await;
    assert_eq!(status, StatusCode::OK, "{small}");
    assert_eq!(small["levels"].as_array().unwrap().len(), 45);
    let (status, big) = e.rollup(ADMIN, &tops[8], "1").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{big}");
    assert!(
        big["message"].as_str().unwrap().contains("more than 1000"),
        "{big}"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_order_cancelled_after_work_began_keeps_its_actual_cost(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    e.standard_costs().await;
    e.frame_routing().await;
    let po = e.build_for_stock(FRAME, "2", json!({})).await;
    let n = id(&po);
    let cut = id(operation(&po, "Cut"));
    let (status, _) = post(
        &e.app,
        STORES,
        &format!("/production-orders/{n}/operations/{cut}/finish"),
        json!({ "actual_minutes": 65 }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{n}/cancel"),
        json!({ "reason": "customer withdrew" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    // 65 minutes at 30 an hour were worked; nothing was consumed.
    let cancelled = e.production_order(PM, &n).await;
    assert_eq!(cancelled["status"], "cancelled");
    assert_eq!(
        cost_of(&cancelled, "actual_cost"),
        (q("0"), q("32.5"), q("32.5"), false)
    );
    // An order that never began has no actual cost, cancelled or not.
    let idle = e.build_for_stock(FRAME, "1", json!({})).await;
    post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{}/cancel", id(&idle)),
        json!({ "reason": "duplicate" }),
    )
    .await;
    assert!(e.production_order(PM, &id(&idle)).await["actual_cost"].is_null());
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_work_centre_counts_only_the_open_operations_of_open_orders(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    e.frame_routing().await;
    let po = e.build_for_stock(FRAME, "1", json!({})).await;
    let open = |who: &'static str| {
        let e = &e;
        async move {
            let (_, list) = get(&e.app, who, "/production/work-centres").await;
            list.as_array()
                .unwrap()
                .iter()
                .map(|w| w["open_operations"].as_i64().unwrap())
                .sum::<i64>()
        }
    };
    assert_eq!(open(ADMIN).await, 2, "Cut and Weld");
    // Cancelling the order leaves its operations pending, but they are no work to do.
    post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{}/cancel", id(&po)),
        json!({ "reason": "no" }),
    )
    .await;
    assert_eq!(open(ADMIN).await, 0);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_traveller_of_a_cancelled_order_says_so(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    let live = e.build_for_stock(FRAME, "1", json!({})).await;
    let dead = e.build_for_stock(FRAME, "1", json!({})).await;
    post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{}/cancel", id(&dead)),
        json!({ "reason": "no" }),
    )
    .await;
    for (lang, word) in [
        ("en", "CANCELLED"),
        ("nl", "GEANNULEERD"),
        ("fr", "ANNULÉ"),
        ("de", "STORNIERT"),
        ("es", "CANCELADO"),
    ] {
        let (status, _, bytes) = pdf(&e, PLANNER, &id(&dead), &format!("?lang={lang}")).await;
        assert_eq!(status, StatusCode::OK);
        assert!(pdf_text(&bytes).contains(word), "{lang}");
        let (_, _, bytes) = pdf(&e, PLANNER, &id(&live), &format!("?lang={lang}")).await;
        assert!(
            !pdf_text(&bytes).contains(word),
            "{lang}: a live order is not cancelled"
        );
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn auto_release_does_not_count_the_same_free_stock_twice(db: PgPool) {
    let e = env(db).await;
    // The set lists the frame twice, 5 each: 10 are needed, and 3 are on the shelf. A reservation
    // is all or nothing, so neither line holds them. The two lines are one need, built once: one
    // subassembly order covers the other 7 (not two orders of 2 and 5).
    let dup = e
        .make_product("DUP", "none", &[(FRAME, "5"), (FRAME, "5")])
        .await;
    e.receive(FRAME, "3").await;
    let (status, po) = post(
        &e.app,
        PLANNER,
        "/production-orders",
        json!({ "product_id": dup, "quantity": "1", "auto_release_subassemblies": true }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{po}");
    let built: Vec<Decimal> = po["sub_orders"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| dec(&s["quantity"]))
        .collect();
    assert_eq!(built, [q("7")]);
}

/// A top product that needs 4 frames and a subassembly that needs 3 frames of its own, with 3
/// frames on the shelf, released with auto-release. Whichever of the two comes first in the BOM,
/// the tree must build the 4 frames that are missing (4 + 3 needed, 3 in stock): the 3 on the
/// shelf are counted on once. Returns the quantities of the frame orders below the top order.
async fn frames_built_for_shared_stock(db: PgPool, subassembly_first: bool) -> Vec<Decimal> {
    let e = env(db).await;
    let sub = e.make_product("SUB", "none", &[(FRAME, "3")]).await;
    let parts = if subassembly_first {
        [(sub.as_str(), "1"), (FRAME, "4")]
    } else {
        [(FRAME, "4"), (sub.as_str(), "1")]
    };
    let top = e.make_product("TOP", "none", &parts).await;
    e.receive(FRAME, "3").await;
    let (status, po) = post(
        &e.app,
        PLANNER,
        "/production-orders",
        json!({ "product_id": top, "quantity": "1", "auto_release_subassemblies": true }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{po}");
    let all = e.production_orders().await;
    let mut frames: Vec<Decimal> = all["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|o| o["product_code"] == "FRAME-A")
        .map(|o| dec(&o["quantity"]))
        .collect();
    frames.sort();
    frames
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_later_branch_does_not_reserve_the_stock_an_earlier_line_counts_on(db: PgPool) {
    // The frames come first: the line counts on the 3 on the shelf and builds 1. The subassembly's
    // order must not take those 3 for its own frames, or the top order would stay 3 short; it
    // builds its 3 frames itself.
    assert_eq!(
        frames_built_for_shared_stock(db, false).await,
        [q("1"), q("3")]
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_branches_build_the_same_frames_in_either_bom_order(db: PgPool) {
    // The subassembly comes first: its order reserves the 3 on the shelf, and the 4 frames of the
    // top order are all built. The same 4 frames are built as the other way round.
    assert_eq!(frames_built_for_shared_stock(db, true).await, [q("4")]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn auto_release_refuses_a_fractional_serial_need_even_when_stock_is_claimed(db: PgPool) {
    let e = env(db).await;
    // One serial unit of P is on the shelf. The top order needs 3 of P (so the unit is claimed) and
    // a subassembly that needs half a P: a fraction of a serial-tracked product can never be
    // reserved, and the release is refused as it is without a claim, instead of leaving a
    // component that could never be reserved.
    let p = e.make_product("SERP", "serial", &[(PROFILE, "1")]).await;
    let sub = e.make_product("SUBF", "none", &[(p.as_str(), "0.5")]).await;
    let top = e
        .make_product("TOPF", "none", &[(p.as_str(), "3"), (sub.as_str(), "1")])
        .await;
    let (status, m) = post(
        &e.app,
        STORES,
        "/inventory/receipts",
        json!({ "id": uid(), "location_id": e.main, "product_id": p, "quantity": "1", "serial_number": "SERP-1" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{m}");
    let (status, r) = post(
        &e.app,
        PLANNER,
        "/production-orders",
        json!({ "product_id": top, "quantity": "1", "auto_release_subassemblies": true }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    assert!(
        r["message"].as_str().unwrap().contains("whole units"),
        "{r}"
    );
    assert_eq!(e.production_orders().await["total"], 0, "nothing was kept");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn building_a_component_listed_twice_covers_all_its_lines_once(db: PgPool) {
    let e = env(db).await;
    let dup = e
        .make_product("DUP", "none", &[(FRAME, "5"), (FRAME, "5")])
        .await;
    let po = e.build_for_stock(&dup, "1", json!({})).await;
    let n = id(&po);
    let rows: Vec<&Value> = po["components"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["component_code"] == "FRAME-A")
        .collect();
    assert_eq!(rows.len(), 2);
    // The first build serves both lines (10), so building for the second finds them covered.
    let (status, child) = post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{n}/components/{}/build", id(rows[0])),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{child}");
    assert_eq!(dec(&child["quantity"]), q("10"));
    let (status, r) = post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{n}/components/{}/build", id(rows[1])),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
}

// ---- Work-centre planning board (ADR 0090) ----
// 2027-03-01 is a Monday; the default week is Monday to Friday, 480 minutes a day.

impl Env {
    /// Plenty of parts for the big orders of the board tests.
    async fn board_parts(&self) {
        self.receive(PROFILE, "600").await;
        self.receive(BOLT, "3000").await;
    }

    async fn release_frames(&self, quantity: &str) -> Value {
        self.release_frames_from(quantity, "2027-03-01").await
    }

    async fn release_frames_from(&self, quantity: &str, start: &str) -> Value {
        let (order, line) = self.order(FRAME, quantity).await;
        let (status, po) = self
            .release(&order, &line, json!({ "start_date": start }))
            .await;
        assert_eq!(status, StatusCode::CREATED, "{po}");
        po
    }

    async fn board(&self, who: &str, query: &str) -> (StatusCode, Value) {
        get(
            &self.app,
            who,
            &format!("/production/planning-board?{query}"),
        )
        .await
    }
}

fn conflict_kinds(r: &Value) -> Vec<String> {
    r["conflicts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["kind"].as_str().unwrap().to_string())
        .collect()
}

fn find_conflict<'a>(r: &'a Value, kind: &str) -> &'a Value {
    r["conflicts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["kind"] == kind)
        .unwrap_or_else(|| panic!("no {kind} conflict in {r}"))
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_board_lists_open_operations_with_capacity_and_their_neighbours(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    let (saw, weld) = e.frame_routing().await;
    let po = e.release_frames("2").await;
    let n = id(&po);

    let (status, b) = e.board(PLANNER, "from=2027-03-01&to=2027-03-07").await;
    assert_eq!(status, StatusCode::OK, "{b}");
    assert_eq!(b["from"], "2027-03-01");
    let centres = b["centres"].as_array().unwrap();
    assert_eq!(centres.len(), 2);
    let saw_centre = centres.iter().find(|c| c["id"] == saw.as_str()).unwrap();
    assert_eq!(saw_centre["days"].as_array().unwrap().len(), 7);
    assert_eq!(saw_centre["days"][0]["available_minutes"], 480);
    assert_eq!(
        saw_centre["days"][0]["load_minutes"], 50,
        "cut: 30 + 10 x 2"
    );
    assert_eq!(saw_centre["days"][5]["available_minutes"], 0, "saturday");

    let ops = b["operations"].as_array().unwrap();
    assert_eq!(ops.len(), 2);
    let cut = ops.iter().find(|o| o["name"] == "Cut").unwrap();
    let weld_op = ops.iter().find(|o| o["name"] == "Weld").unwrap();
    assert_eq!(cut["production_order_id"], n.as_str());
    assert_eq!(cut["work_centre_id"], saw.as_str());
    assert_eq!(cut["planned_minutes"], 50);
    assert_eq!(cut["predecessor_end"], Value::Null);
    assert_eq!(cut["successor_start"], weld_op["planned_start"]);
    assert_eq!(weld_op["work_centre_id"], weld.as_str());
    assert_eq!(weld_op["predecessor_end"], cut["planned_end"]);
    assert_eq!(weld_op["successor_start"], Value::Null);
    assert_eq!(cut["locked"], false);
    assert_eq!(cut["late"], false);

    // A period after the work shows it as late; one before the work does not list it.
    let (_, later) = e.board(PLANNER, "from=2027-03-15&to=2027-03-21").await;
    let ops = later["operations"].as_array().unwrap();
    assert_eq!(ops.len(), 2);
    assert!(ops.iter().all(|o| o["late"] == true));
    let (_, earlier) = e.board(PLANNER, "from=2027-02-15&to=2027-02-21").await;
    assert_eq!(earlier["operations"], json!([]));

    // A running operation is shown but locked.
    let started = id(operation(&po, "Cut"));
    post(
        &e.app,
        STORES,
        &format!("/production-orders/{n}/operations/{started}/start"),
        json!({}),
    )
    .await;
    let (_, b) = e.board(PLANNER, "from=2027-03-01&to=2027-03-07").await;
    let cut = b["operations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["name"] == "Cut")
        .unwrap();
    assert_eq!(cut["status"], "in_progress");
    assert_eq!(cut["locked"], true);

    // Reading is for whoever sees production; a period is at most 62 days.
    assert_eq!(
        e.board(TECHNICIAN, "from=2027-03-01&to=2027-03-07").await.0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        e.board(VIEWER, "from=2027-03-01&to=2027-03-07").await.0,
        StatusCode::OK
    );
    assert_eq!(
        e.board(PLANNER, "from=2027-03-01&to=2027-05-31").await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        e.board(PLANNER, "from=2027-03-07&to=2027-03-01").await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    // 62 days counted inclusively are fine (`to` is 61 days after `from`), 63 are not.
    for (to, expected) in [
        ("2027-05-01", StatusCode::OK),
        ("2027-05-02", StatusCode::UNPROCESSABLE_ENTITY),
    ] {
        assert_eq!(
            e.board(PLANNER, &format!("from=2027-03-01&to={to}"))
                .await
                .0,
            expected,
            "board to {to}"
        );
        assert_eq!(
            get(
                &e.app,
                PLANNER,
                &format!("/production/capacity?from=2027-03-01&to={to}")
            )
            .await
            .0,
            expected,
            "capacity to {to}"
        );
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_move_is_checked_before_it_is_made(db: PgPool) {
    let e = env(db).await;
    e.frame_parts().await;
    let (saw, _weld) = e.frame_routing().await;
    let po = e.release_frames("2").await;
    let n = id(&po);
    let cut = id(operation(&po, "Cut"));
    let weld_op = id(operation(&po, "Weld"));
    let mv = |op: &str, flags: &str| format!("/production-orders/{n}/operations/{op}/move{flags}");
    let cut_dates = |po: Value| dates(&po, "Cut");

    // A dry run reports and changes nothing: onto Saturday (closed) and after the next operation.
    let (status, r) = put(
        &e.app,
        PLANNER,
        &mv(&cut, "?dry_run=true"),
        json!({ "planned_start": "2027-03-06", "planned_end": "2027-03-06" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(r["applied"], false);
    assert_eq!(r["order"], Value::Null);
    let kinds = conflict_kinds(&r);
    assert!(kinds.contains(&"on_closure".into()), "{r}");
    assert!(kinds.contains(&"after_successor".into()), "{r}");
    assert_eq!(find_conflict(&r, "on_closure")["severity"], "error");
    assert_eq!(find_conflict(&r, "on_closure")["day"], "2027-03-06");
    assert_eq!(
        find_conflict(&r, "on_closure")["message_key"],
        "production.conflict.on_closure"
    );
    assert_eq!(find_conflict(&r, "after_successor")["severity"], "warning");
    let unchanged = e.production_order(PLANNER, &n).await;
    assert_eq!(
        cut_dates(unchanged),
        ("2027-03-01".into(), "2027-03-01".into())
    );

    // The same move for real is refused (409) without force and nothing changes.
    let body = json!({ "planned_start": "2027-03-06", "planned_end": "2027-03-06" });
    let (status, r) = put(&e.app, PLANNER, &mv(&cut, ""), body.clone()).await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    // The refusal carries the whole report, warnings included, and nothing was applied.
    assert_eq!(r["applied"], false, "{r}");
    assert_eq!(r["order"], Value::Null);
    assert!(conflict_kinds(&r).contains(&"on_closure".into()), "{r}");
    assert_eq!(find_conflict(&r, "on_closure")["day"], "2027-03-06");
    assert_eq!(find_conflict(&r, "on_closure")["severity"], "error");
    assert_eq!(find_conflict(&r, "after_successor")["severity"], "warning");
    assert_eq!(
        cut_dates(e.production_order(PLANNER, &n).await),
        ("2027-03-01".into(), "2027-03-01".into())
    );

    // With force it is made, and the override is in the audit trail.
    let (status, r) = put(&e.app, PLANNER, &mv(&cut, "?force=true"), body).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(r["applied"], true);
    assert_eq!(
        cut_dates(r["order"].clone()),
        ("2027-03-06".into(), "2027-03-06".into())
    );
    let actions: Vec<String> = sqlx::query_scalar(
        "SELECT action FROM audit.events WHERE entity = 'production_order' AND entity_id = $1::uuid
           AND action IN ('operation_updated', 'operation_move_forced') ORDER BY id",
    )
    .bind(&n)
    .fetch_all(&e.db)
    .await
    .unwrap();
    assert_eq!(actions, ["operation_updated", "operation_move_forced"]);

    // Starting before the previous operation ends is an error; ending after the next starts only
    // warns and goes through without force.
    let (_, r) = put(
        &e.app,
        PLANNER,
        &mv(&weld_op, "?dry_run=true"),
        json!({ "planned_start": "2027-02-26", "planned_end": "2027-02-26" }),
    )
    .await;
    assert_eq!(find_conflict(&r, "before_predecessor")["severity"], "error");
    let (status, r) = put(
        &e.app,
        PLANNER,
        &mv(&cut, ""),
        json!({ "planned_start": "2027-03-02", "planned_end": "2027-03-02" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(conflict_kinds(&r), ["after_successor"]);
    assert_eq!(r["applied"], true);

    // Another work centre that works on the day: no conflict, and the rate is taken again.
    let other = e
        .work_centre("SPARE", json!({ "cost_per_hour": "99" }))
        .await;
    let (status, r) = put(
        &e.app,
        PLANNER,
        &mv(&cut, ""),
        json!({ "work_centre_id": id(&other), "planned_start": "2027-03-01", "planned_end": "2027-03-01" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(conflict_kinds(&r), Vec::<String>::new());
    assert_eq!(operation(&r["order"], "Cut")["work_centre_code"], "SPARE");
    let as_admin = e.production_order(ADMIN, &n).await;
    assert_eq!(dec(&operation(&as_admin, "Cut")["cost_rate"]), q("99"));

    // A closure of the centre on the day is the same error as a weekend.
    close(&e, Some(&saw), "2027-03-10", "2027-03-10").await;
    let (_, r) = put(
        &e.app,
        PLANNER,
        &mv(&cut, "?dry_run=true"),
        json!({ "work_centre_id": saw, "planned_start": "2027-03-10", "planned_end": "2027-03-10" }),
    )
    .await;
    assert_eq!(find_conflict(&r, "on_closure")["day"], "2027-03-10");

    // Validation and permissions.
    let (status, _) = put(
        &e.app,
        PLANNER,
        &mv(&cut, ""),
        json!({ "planned_start": "2027-03-04", "planned_end": "2027-03-03" }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = put(
        &e.app,
        PLANNER,
        &mv(&cut, ""),
        json!({ "work_centre_id": uid() }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "unknown centre");
    for who in [STORES, SALES, VIEWER, TECHNICIAN] {
        let (status, _) = put(
            &e.app,
            who,
            &mv(&cut, "?dry_run=true"),
            json!({ "planned_end": "2027-03-03" }),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{who}");
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_overloaded_day_is_an_error_and_a_started_operation_is_never_moved(db: PgPool) {
    let e = env(db).await;
    e.board_parts().await;
    let (_saw, _weld) = e.frame_routing().await;
    // 45 frames: Cut is 30 + 10 x 45 = 480 minutes, a full day on SAW on Monday 1 March.
    let big = e.release_frames("45").await;
    assert_eq!(minutes(&big, "Cut"), 480);
    let po = e.release_frames("2").await;
    let n = id(&po);
    let cut = id(operation(&po, "Cut"));
    let mv = |flags: &str| format!("/production-orders/{n}/operations/{cut}/move{flags}");

    // The small order's Cut already shares the day with the full one: staying is an overload.
    let (_, r) = put(
        &e.app,
        PLANNER,
        &mv("?dry_run=true"),
        json!({ "planned_start": "2027-03-01", "planned_end": "2027-03-01" }),
    )
    .await;
    assert_eq!(find_conflict(&r, "overload")["day"], "2027-03-01");
    assert_eq!(find_conflict(&r, "overload")["severity"], "error");
    // The next day is free.
    let (_, r) = put(
        &e.app,
        PLANNER,
        &mv("?dry_run=true"),
        json!({ "planned_start": "2027-03-02", "planned_end": "2027-03-02" }),
    )
    .await;
    assert!(!conflict_kinds(&r).contains(&"overload".into()), "{r}");

    // The capacity page agrees: Monday is over.
    let (_, cap) = get(
        &e.app,
        PLANNER,
        "/production/capacity?from=2027-03-01&to=2027-03-02",
    )
    .await;
    let day = &cap["centres"][0]["days"][0];
    assert_eq!(day["overloaded"], true, "{cap}");

    // A running operation, and one on an inactive work centre, are refused even with force.
    post(
        &e.app,
        STORES,
        &format!("/production-orders/{n}/operations/{cut}/start"),
        json!({}),
    )
    .await;
    let (_, r) = put(
        &e.app,
        PLANNER,
        &mv("?dry_run=true"),
        json!({ "planned_start": "2027-03-02", "planned_end": "2027-03-02" }),
    )
    .await;
    assert_eq!(find_conflict(&r, "operation_started")["severity"], "error");
    let (status, r) = put(
        &e.app,
        PLANNER,
        &mv("?force=true"),
        json!({ "planned_start": "2027-03-02", "planned_end": "2027-03-02" }),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");

    let retired = e.work_centre("OLD", json!({})).await;
    put(
        &e.app,
        ADMIN,
        &format!("/production/work-centres/{}", id(&retired)),
        json!({ "code": "OLD", "name": "Old", "active": false }),
    )
    .await;
    let weld_op = id(operation(&po, "Weld"));
    let to_old = json!({ "work_centre_id": id(&retired) });
    let uri = format!("/production-orders/{n}/operations/{weld_op}/move");
    let (_, r) = put(
        &e.app,
        PLANNER,
        &format!("{uri}?dry_run=true"),
        to_old.clone(),
    )
    .await;
    assert!(
        conflict_kinds(&r).contains(&"inactive_work_centre".into()),
        "{r}"
    );
    let (status, r) = put(&e.app, PLANNER, &format!("{uri}?force=true"), to_old).await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_finite_schedule_places_work_around_other_orders(db: PgPool) {
    let e = env(db).await;
    e.board_parts().await;
    e.frame_routing().await;
    let big = e.release_frames("45").await;
    assert_eq!(
        dates(&big, "Cut"),
        ("2027-03-01".into(), "2027-03-01".into())
    );
    let po = e.release_frames("2").await;
    let n = id(&po);
    // Released as before: infinite capacity, on top of the full day.
    assert_eq!(
        dates(&po, "Cut"),
        ("2027-03-01".into(), "2027-03-01".into())
    );

    // The default stays infinite.
    let (status, r) = post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{n}/schedule"),
        json!({ "start_date": "2027-03-01" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(dates(&r, "Cut"), ("2027-03-01".into(), "2027-03-01".into()));

    // Finite: SAW is full on Monday, so Cut goes to Tuesday and Weld follows the same day.
    let (status, r) = post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{n}/schedule"),
        json!({ "start_date": "2027-03-01", "finite": true }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(dates(&r, "Cut"), ("2027-03-02".into(), "2027-03-02".into()));
    // Weld follows the same day, but the big order's 2700 minutes of welding leave WELD only about
    // 30 free minutes a day, so the 120 minutes spread over the days that have room.
    let (weld_start, weld_end) = dates(&r, "Weld");
    assert_eq!(weld_start, "2027-03-02");
    assert!(
        weld_end.as_str() > "2027-03-02",
        "spread over free days: {weld_end}"
    );
    // The other order did not move.
    let big_now = e.production_order(PLANNER, &id(&big)).await;
    assert_eq!(
        dates(&big_now, "Cut"),
        ("2027-03-01".into(), "2027-03-01".into())
    );
    // Scheduling finitely again gives the same answer: the order's own pending work is not counted
    // against itself.
    let (_, again) = post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{n}/schedule"),
        json!({ "start_date": "2027-03-01", "finite": true }),
    )
    .await;
    assert_eq!(
        dates(&again, "Cut"),
        ("2027-03-02".into(), "2027-03-02".into())
    );
    // What was placed passes the same check as a move onto the stored dates: no overload.
    let weld_id = id(operation(&again, "Weld"));
    let (weld_from, weld_to) = dates(&again, "Weld");
    let (_, check) = put(
        &e.app,
        PLANNER,
        &format!("/production-orders/{n}/operations/{weld_id}/move?dry_run=true"),
        json!({ "planned_start": weld_from, "planned_end": weld_to }),
    )
    .await;
    assert!(
        !conflict_kinds(&check).contains(&"overload".into()),
        "{check}"
    );
    let data: Value = sqlx::query_scalar(
        "SELECT data FROM audit.events WHERE entity = 'production_order' AND action = 'scheduled'
           AND entity_id = $1::uuid ORDER BY id DESC LIMIT 1",
    )
    .bind(&n)
    .fetch_one(&e.db)
    .await
    .unwrap();
    assert_eq!(data["finite"], true);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_booking_that_starts_before_a_closure_is_spread_with_it(db: PgPool) {
    let e = env(db).await;
    e.board_parts().await;
    let (saw, _weld) = e.frame_routing().await;
    // The first order's Cut is 480 minutes; it is stretched over Monday to Friday, and SAW is
    // closed on Tuesday, so it works four days: 120 minutes on each, 120 on Thursday too.
    let first = e.release_frames("45").await;
    let first_id = id(&first);
    let first_cut = id(operation(&first, "Cut"));
    let (status, r) = put(
        &e.app,
        PLANNER,
        &format!("/production-orders/{first_id}/operations/{first_cut}"),
        json!({ "planned_start": "2027-03-01", "planned_end": "2027-03-05" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    close(&e, Some(&saw), "2027-03-02", "2027-03-02").await;
    // The second order's Cut is 370 minutes: on Thursday it adds to 120 and overloads the day
    // (490 of 480); with the closure missed the first booking would be only 96 a day (466).
    // It is released from Thursday, so its own dates do not reach back to the closure.
    let second = e.release_frames_from("34", "2027-03-04").await;
    assert_eq!(minutes(&second, "Cut"), 370);
    let n = id(&second);
    let cut = id(operation(&second, "Cut"));
    let (_, r) = put(
        &e.app,
        PLANNER,
        &format!("/production-orders/{n}/operations/{cut}/move?dry_run=true"),
        json!({ "planned_start": "2027-03-04", "planned_end": "2027-03-04" }),
    )
    .await;
    assert_eq!(find_conflict(&r, "overload")["day"], "2027-03-04", "{r}");
    // The capacity page counts the same 120 on that Thursday.
    let (_, cap) = get(
        &e.app,
        PLANNER,
        "/production/capacity?from=2027-03-04&to=2027-03-04",
    )
    .await;
    let day = cap["centres"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == saw.as_str())
        .unwrap()["days"][0]
        .clone();
    assert_eq!(day["load_minutes"], 120 + 370, "{cap}");
}

// ---- Free slots and the order of work within a day (ADR 0163) ----

/// A Monday far enough ahead never to be in the past.
const MONDAY: &str = "2031-03-03";
const TUESDAY: &str = "2031-03-04";

impl Env {
    async fn slots(&self, who: &str, po: &str, op: &str, query: &str) -> (StatusCode, Value) {
        let uri = format!("/production-orders/{po}/operations/{op}/slots{query}");
        get(&self.app, who, &uri).await
    }

    async fn queue(&self, centre: &str, date: &str, ops: &[&str]) -> (StatusCode, Value) {
        put(
            &self.app,
            PLANNER,
            &format!("/production/work-centres/{centre}/queue"),
            json!({ "date": date, "operation_ids": ops }),
        )
        .await
    }

    /// The operations that start on the day on a work centre, in the order of the board.
    async fn day_of(&self, centre: &str, date: &str) -> Vec<String> {
        let (status, b) = self.board(PLANNER, &format!("from={date}&to={date}")).await;
        assert_eq!(status, StatusCode::OK, "{b}");
        b["operations"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|o| o["work_centre_id"] == centre && o["planned_start"] == date)
            .map(id)
            .collect()
    }

    async fn other_company_user(&self) -> &'static str {
        let other = Uuid::now_v7();
        sqlx::query("INSERT INTO core.companies (id, name, country_code, currency) VALUES ($1, 'Other BV', 'BE', 'EUR')")
            .bind(other)
            .execute(&self.db)
            .await
            .unwrap();
        let user = Uuid::now_v7();
        sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, 'other@example.com', 'Other')")
            .bind(user)
            .execute(&self.db)
            .await
            .unwrap();
        sqlx::query("INSERT INTO core.user_companies (user_id, company_id, roles, is_default) VALUES ($1, $2, '{admin}', true)")
            .bind(user)
            .bind(other)
            .execute(&self.db)
            .await
            .unwrap();
        "other@example.com"
    }
}

fn slot_list(r: &Value) -> Vec<(String, String, String)> {
    let text = |s: &Value, k: &str| s[k].as_str().unwrap().to_string();
    r["slots"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            (
                text(s, "work_centre_code"),
                text(s, "planned_start"),
                text(s, "planned_end"),
            )
        })
        .collect()
}

fn slot(code: &str, start: &str, end: &str) -> (String, String, String) {
    (code.into(), start.into(), end.into())
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_earliest_free_slot_is_found_on_the_work_centres_of_the_division(db: PgPool) {
    let e = env(db).await;
    e.board_parts().await;
    let (saw, _) = e.frame_routing().await;
    let division = e.division("D9").await;
    e.work_centre("LASER", json!({ "division_id": division }))
        .await;
    e.work_centre("OLD", json!({ "active": false })).await;
    // SAW is full on Monday; WELD is busy with the big order from Tuesday on.
    let big = e.release_frames_from("45", MONDAY).await;
    let po = e.release_frames_from("2", MONDAY).await;
    let n = id(&po);
    let cut = id(operation(&po, "Cut"));
    let weld = id(operation(&po, "Weld"));

    // Not the centre of another division, not the inactive one; what is done first comes first.
    let from = format!("?from={MONDAY}");
    let (status, r) = e.slots(PLANNER, &n, &cut, &from).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(r["from"], MONDAY);
    assert_eq!(
        slot_list(&r),
        [slot("WELD", MONDAY, MONDAY), slot("SAW", TUESDAY, TUESDAY)]
    );
    assert_eq!(r["slots"][0]["conflicts"], json!([]));
    // Welding is planned on Monday, so sawing on Tuesday comes with a warning, not an error.
    assert_eq!(conflict_kinds(&r["slots"][1]), ["after_successor"]);
    assert_eq!(r["slots"][1]["conflicts"][0]["severity"], "warning");
    // Nothing was moved, and the slot is accepted without force.
    assert_eq!(
        dates(&e.production_order(PLANNER, &n).await, "Cut").0,
        MONDAY
    );
    let (status, m) = put(
        &e.app,
        PLANNER,
        &format!("/production-orders/{n}/operations/{cut}/move"),
        json!({ "work_centre_id": saw, "planned_start": TUESDAY, "planned_end": TUESDAY }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{m}");

    // The next operation is not proposed before the previous one ends.
    let (_, r) = e.slots(PLANNER, &n, &weld, &from).await;
    assert_eq!(r["from"], TUESDAY, "{r}");
    // Nor before the subassembly it waits for is ready.
    sqlx::query(
        "UPDATE production.production_orders SET parent_order_id = $1::uuid WHERE id = $2::uuid",
    )
    .bind(&n)
    .bind(id(&big))
    .execute(&e.db)
    .await
    .unwrap();
    let ready = dates(&big, "Weld").1;
    let (_, r) = e.slots(PLANNER, &n, &weld, &from).await;
    assert!(r["from"].as_str().unwrap() > ready.as_str(), "{r}");
    // Also when the order between them has no operations of its own; scheduling says the same.
    let between = e.release_frames_from("1", MONDAY).await;
    sqlx::query("DELETE FROM production.order_operations WHERE production_order_id = $1::uuid")
        .bind(id(&between))
        .execute(&e.db)
        .await
        .unwrap();
    for (child, parent) in [(id(&between), n.clone()), (id(&big), id(&between))] {
        sqlx::query(
            "UPDATE production.production_orders SET parent_order_id = $1::uuid WHERE id = $2::uuid",
        )
        .bind(parent)
        .bind(child)
        .execute(&e.db)
        .await
        .unwrap();
    }
    let (_, r) = e.slots(PLANNER, &n, &weld, &from).await;
    assert!(r["from"].as_str().unwrap() > ready.as_str(), "{r}");
    let (status, r) = post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{n}/schedule"),
        json!({ "start_date": MONDAY }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert!(dates(&r, "Cut").0 > ready, "{r}");

    // Who may not see production, another company, and work that has started.
    assert_eq!(
        e.slots(TECHNICIAN, &n, &cut, "").await.0,
        StatusCode::FORBIDDEN
    );
    let other = e.other_company_user().await;
    assert_eq!(e.slots(other, &n, &cut, "").await.0, StatusCode::NOT_FOUND);
    let (status, s) = post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{n}/operations/{cut}/start"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{s}");
    assert_eq!(e.slots(PLANNER, &n, &cut, "").await.0, StatusCode::CONFLICT);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn late_work_takes_the_first_free_time_before_a_slot_is_proposed(db: PgPool) {
    use chrono::Datelike;
    let e = env(db).await;
    e.board_parts().await;
    e.frame_routing().await;
    let big = e.release_frames_from("45", MONDAY).await;
    let po = e.release_frames_from("2", MONDAY).await;
    // A full day of sawing should have been done long ago.
    sqlx::query(
        "UPDATE production.order_operations SET planned_start = '2020-01-06', planned_end = '2020-01-06'
         WHERE id = $1::uuid",
    )
    .bind(id(operation(&big, "Cut")))
    .execute(&e.db)
    .await
    .unwrap();
    let second_working_day = tradocraft_core::today()
        .iter_days()
        .filter(|d| d.weekday().number_from_monday() <= 5)
        .nth(1)
        .unwrap()
        .to_string();
    let (_, r) = e
        .slots(
            PLANNER,
            &id(&po),
            &id(operation(&po, "Cut")),
            "?from=2020-01-01",
        )
        .await;
    assert!(
        slot_list(&r).contains(&slot("SAW", &second_working_day, &second_working_day)),
        "{r}"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_work_of_a_day_is_put_in_order(db: PgPool) {
    let e = env(db).await;
    e.board_parts().await;
    let (saw, _) = e.frame_routing().await;
    let mut orders = Vec::new();
    for _ in 0..3 {
        orders.push(e.release_frames_from("1", MONDAY).await);
    }
    let cuts: Vec<String> = orders.iter().map(|o| id(operation(o, "Cut"))).collect();
    let (a, b, c) = (cuts[0].as_str(), cuts[1].as_str(), cuts[2].as_str());
    let mv = |o: &Value, op: &str| format!("/production-orders/{}/operations/{op}/move", id(o));
    // By order number until a planner decides otherwise.
    assert_eq!(e.day_of(&saw, MONDAY).await, [a, b, c]);
    let (status, r) = e.queue(&saw, MONDAY, &[c, a, b]).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{r}");
    assert_eq!(e.day_of(&saw, MONDAY).await, [c, a, b]);
    // Saying the same again is not a change.
    let (status, r) = e.queue(&saw, MONDAY, &[c, a, b]).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{r}");
    let events: i64 =
        sqlx::query_scalar("SELECT count(*) FROM audit.events WHERE action = 'queue_ordered'")
            .fetch_one(&e.db)
            .await
            .unwrap();
    assert_eq!(events, 1);

    // The list has to be the work that waits there, each once.
    assert_eq!(e.queue(&saw, MONDAY, &[c, a]).await.0, StatusCode::CONFLICT);
    assert_eq!(
        e.queue(&saw, TUESDAY, &[c, a, b]).await.0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        e.queue(&saw, MONDAY, &[c, a, a]).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(e.day_of(&saw, MONDAY).await, [c, a, b]);

    // Moved away and back again, an operation joins the end of the queue.
    for day in [TUESDAY, MONDAY] {
        let (status, r) = put(
            &e.app,
            PLANNER,
            &mv(&orders[2], c),
            json!({ "planned_start": day, "planned_end": day }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{r}");
    }
    assert_eq!(e.day_of(&saw, MONDAY).await, [a, b, c]);
    // Scheduled again on the same day it keeps its place; on another day it does not.
    e.queue(&saw, MONDAY, &[b, c, a]).await;
    for (day, expected) in [
        (MONDAY, vec![b, c, a]),
        (TUESDAY, vec![c, a]),
        (MONDAY, vec![c, a, b]),
    ] {
        let (status, r) = post(
            &e.app,
            PLANNER,
            &format!("/production-orders/{}/schedule", id(&orders[1])),
            json!({ "start_date": day }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{r}");
        assert_eq!(e.day_of(&saw, MONDAY).await, expected, "after {day}");
    }

    // Two operations of one order on the same work centre stay in the order of the routing, also
    // when the first one comes back to a day on which the second had a place.
    let weld = id(operation(&orders[0], "Weld"));
    let (status, r) = put(
        &e.app,
        PLANNER,
        &mv(&orders[0], &weld),
        json!({ "work_centre_id": saw, "planned_start": MONDAY, "planned_end": MONDAY }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let (status, r) = e.queue(&saw, MONDAY, &[&weld, a, b, c]).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{r}");
    let (status, r) = e.queue(&saw, MONDAY, &[a, &weld, b, c]).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{r}");
    for day in [TUESDAY, MONDAY] {
        put(
            &e.app,
            PLANNER,
            &format!("{}?force=true", mv(&orders[0], a)),
            json!({ "planned_start": day, "planned_end": day }),
        )
        .await;
    }
    assert_eq!(e.day_of(&saw, MONDAY).await, [b, c, a, &weld]);

    // Started work is first and is no longer in the list.
    let (status, r) = post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{}/operations/{c}/start", id(&orders[2])),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(e.day_of(&saw, MONDAY).await, [c, b, a, &weld]);
    assert_eq!(
        e.queue(&saw, MONDAY, &[c, b, a, &weld]).await.0,
        StatusCode::CONFLICT
    );

    // Planners only, and only their own company.
    let uri = format!("/production/work-centres/{saw}/queue");
    let body = json!({ "date": MONDAY, "operation_ids": [b, a, weld] });
    assert_eq!(
        put(&e.app, STORES, &uri, body.clone()).await.0,
        StatusCode::FORBIDDEN
    );
    let other = e.other_company_user().await;
    assert_eq!(
        put(&e.app, other, &uri, body.clone()).await.0,
        StatusCode::NOT_FOUND
    );
    // The app sends a day with a time.
    let mut timed = body;
    timed["date"] = json!(format!("{MONDAY}T00:00:00.000"));
    assert_eq!(
        put(&e.app, PLANNER, &uri, timed).await.0,
        StatusCode::NO_CONTENT
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_day_keeps_its_order_when_only_other_work_of_the_order_moves(db: PgPool) {
    const WEDNESDAY: &str = "2031-03-05";
    let e = env(db).await;
    e.board_parts().await;
    let (saw, weld) = e.frame_routing().await;
    // Welding is closed until Wednesday, so it stays there whichever day the sawing is on.
    close(&e, Some(&weld), MONDAY, TUESDAY).await;
    let first = e.release_frames_from("1", MONDAY).await;
    let second = e.release_frames_from("1", MONDAY).await;
    let (a, b) = (
        id(operation(&first, "Weld")),
        id(operation(&second, "Weld")),
    );
    let (status, r) = e.queue(&weld, WEDNESDAY, &[&b, &a]).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{r}");
    let (status, r) = post(
        &e.app,
        PLANNER,
        &format!("/production-orders/{}/schedule", id(&second)),
        json!({ "start_date": TUESDAY }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(dates(&r, "Cut").0, TUESDAY);
    assert_eq!(dates(&r, "Weld").0, WEDNESDAY);
    assert_eq!(e.day_of(&weld, WEDNESDAY).await, [b, a]);
    assert_eq!(e.day_of(&saw, TUESDAY).await.len(), 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn putting_a_day_in_order_waits_for_a_move_that_is_under_way(db: PgPool) {
    let e = env(db).await;
    e.board_parts().await;
    let (saw, weld_centre) = e.frame_routing().await;
    let po = e.release_frames_from("1", MONDAY).await;
    let (cut, weld) = (id(operation(&po, "Cut")), id(operation(&po, "Weld")));
    // Another planner is moving the sawing to the day and the work centre of the welding. As a
    // move does, it holds the order.
    let mut other = e.db.begin().await.unwrap();
    sqlx::query("SELECT id FROM production.production_orders WHERE id = $1::uuid FOR UPDATE")
        .bind(id(&po))
        .execute(&mut *other)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE production.order_operations SET work_centre_id = $1::uuid WHERE id = $2::uuid",
    )
    .bind(&weld_centre)
    .bind(&cut)
    .execute(&mut *other)
    .await
    .unwrap();
    let ops = [weld.as_str()];
    let queue = e.queue(&weld_centre, MONDAY, &ops);
    tokio::pin!(queue);
    assert!(
        tokio::time::timeout(std::time::Duration::from_secs(1), &mut queue)
            .await
            .is_err(),
        "it waits for the move"
    );
    other.commit().await.unwrap();
    // The day now has the sawing too, so the list is out of date.
    let (status, r) = queue.await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    assert_eq!(e.day_of(&weld_centre, MONDAY).await, [cut, weld.clone()]);
    assert!(e.day_of(&saw, MONDAY).await.is_empty());
}
