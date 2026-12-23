//! Shared calendar (ADR 0124): meetings, recurrence, the agenda with its overlays, free/busy,
//! private meetings, answers, mail, chatter and the reminder pass.

mod common;

use axum::http::{Method, StatusCode};
use common::{call, setup};
use serde_json::{json, Value};
use sqlx::PgPool;

const ADMIN: &str = "admin@example.com";
const ADMIN_ID: &str = "00000000-0000-7000-8000-000000000101";
const SALES: &str = "sales@example.com"; // sales: no planning.read, reads customers
const SALES_ID: &str = "00000000-0000-7000-8000-000000000102";
const VIEWER: &str = "viewer@example.com"; // read-only
const MANAGER: &str = "manager@example.com";
const MANAGER_ID: &str = "00000000-0000-7000-8000-000000000104";
const TECH: &str = "technician@example.com"; // no customers.read
const TOM: &str = "00000000-0000-7000-8000-000000000107";
const DISPATCHER: &str = "dispatcher@example.com";
const ALPHA: &str = "00000000-0000-7000-8000-000000000401";
const JAN: &str = "00000000-0000-7000-8000-000000000601"; // contact of Alpha

async fn send(
    app: &axum::Router,
    user: &str,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    call(app, user, method, &format!("/api/v1{uri}"), body).await
}
async fn get(app: &axum::Router, user: &str, uri: &str) -> (StatusCode, Value) {
    send(app, user, Method::GET, uri, None).await
}
async fn post(app: &axum::Router, user: &str, uri: &str, b: Value) -> (StatusCode, Value) {
    send(app, user, Method::POST, uri, Some(b)).await
}
async fn patch(app: &axum::Router, user: &str, uri: &str, b: Value) -> (StatusCode, Value) {
    send(app, user, Method::PATCH, uri, Some(b)).await
}
async fn delete(app: &axum::Router, user: &str, uri: &str) -> StatusCode {
    send(app, user, Method::DELETE, uri, None).await.0
}

/// A one-off meeting 2027-04-06 10:00-11:00 Brussels (08:00-09:00Z), merged with `extra`.
fn meeting(extra: Value) -> Value {
    let mut b = json!({
        "title": "Review", "starts_at": "2027-04-06T08:00:00Z", "ends_at": "2027-04-06T09:00:00Z",
        "time_zone": "Europe/Brussels"
    });
    b.as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    b
}

async fn create(app: &axum::Router, user: &str, body: Value) -> Value {
    let (s, v) = post(app, user, "/calendar/events", body).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    v
}

fn id(v: &Value) -> String {
    v["id"].as_str().unwrap().to_string()
}

async fn agenda(app: &axum::Router, user: &str, from: &str, to: &str, users: &str) -> Value {
    let (s, v) = get(
        app,
        user,
        &format!("/calendar/agenda?from={from}&to={to}&users={users}"),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    v
}

fn items<'a>(a: &'a Value, kind: &str) -> Vec<&'a Value> {
    a["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["kind"] == kind)
        .collect()
}

fn starts(a: &Value, kind: &str) -> Vec<String> {
    items(a, kind)
        .iter()
        .map(|i| i["starts_at"].as_str().unwrap().replace(".000", ""))
        .collect()
}

/// The plain notices (invitations with an iCalendar file are tested in `calendar_invites.rs`).
async fn outbox(db: &PgPool) -> Vec<(String, String, String)> {
    sqlx::query_as(
        "SELECT to_address, subject, body FROM core.mail_outbox WHERE calendar_part IS NULL
         ORDER BY created_at, id",
    )
    .fetch_all(db)
    .await
    .unwrap()
}

async fn clear_outbox(db: &PgPool) {
    sqlx::query("DELETE FROM core.mail_outbox")
        .execute(db)
        .await
        .unwrap();
}

async fn english(db: &PgPool) {
    sqlx::query("UPDATE core.users SET language = 'en'")
        .execute(db)
        .await
        .unwrap();
}

// ---------------------------------------------------------------------------------------------

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn rights_follow_the_roles(db: PgPool) {
    let app = setup(db).await;
    // The read-only viewer looks but does not write.
    assert_eq!(
        get(&app, VIEWER, "/calendar/events").await.0,
        StatusCode::OK
    );
    assert_eq!(
        post(&app, VIEWER, "/calendar/events", meeting(json!({})))
            .await
            .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        get(&app, VIEWER, "/calendar/settings").await.0,
        StatusCode::OK
    );
    // A technician has a calendar.
    assert_eq!(
        post(&app, TECH, "/calendar/events", meeting(json!({})))
            .await
            .0,
        StatusCode::CREATED
    );
    // The service account has none.
    assert_eq!(
        get(&app, "integration@example.com", "/calendar/events")
            .await
            .0,
        StatusCode::FORBIDDEN
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_meeting_is_created_with_attendees_and_is_idempotent(db: PgPool) {
    let app = setup(db).await;
    let client = "11111111-1111-7111-8111-111111111111";
    let (s, ev) = post(
        &app,
        ADMIN,
        "/calendar/events",
        meeting(json!({
            "client_id": client, "description": "Quarterly", "location": "Room 1",
            "online_url": "https://meet.example.test/x",
            "attendees": [
                {"user_id": SALES_ID, "role": "optional"},
                {"contact_id": JAN},
                {"email": " Guest@Example.TEST "},
                {"user_id": ADMIN_ID},
            ]
        })),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{ev}");
    assert_eq!(ev["sequence"], 0);
    assert!(ev["uid"].as_str().unwrap().ends_with("@tradocraft"));
    assert_eq!(ev["status"], "confirmed");
    assert_eq!(ev["visibility"], "public");
    assert_eq!(ev["can_edit"], true);
    let people = ev["attendees"].as_array().unwrap();
    // The organizer first (accepted), listing themselves again changes nothing.
    assert_eq!(people.len(), 4, "{ev}");
    assert_eq!(people[0]["user_id"], ADMIN_ID);
    assert_eq!(people[0]["is_organizer"], true);
    assert_eq!(people[0]["response"], "accepted");
    let sales = people.iter().find(|p| p["user_id"] == SALES_ID).unwrap();
    assert_eq!(sales["role"], "optional");
    assert_eq!(sales["response"], "needs_action");
    assert!(people.iter().any(|p| p["email"] == "guest@example.test"));
    let contact = people.iter().find(|p| p["contact_id"] == JAN).unwrap();
    assert!(contact["display_name"]
        .as_str()
        .unwrap()
        .contains("Peeters"));
    // The same client id returns the meeting that exists.
    let (s, again) = post(
        &app,
        ADMIN,
        "/calendar/events",
        meeting(json!({"client_id": client, "title": "Other"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(again["id"], ev["id"]);
    // Colleagues read it; the invited one has an answer to give.
    let (s, seen) = get(&app, SALES, &format!("/calendar/events/{}", id(&ev))).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(seen["my_response"], "needs_action");
    assert_eq!(seen["can_edit"], false);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn bad_input_is_refused(db: PgPool) {
    let app = setup(db).await;
    let bad = |extra: Value| {
        let app = app.clone();
        async move {
            post(&app, ADMIN, "/calendar/events", meeting(extra))
                .await
                .0
        }
    };
    let unprocessable = StatusCode::UNPROCESSABLE_ENTITY;
    assert_eq!(bad(json!({"title": "  "})).await, unprocessable);
    assert_eq!(
        bad(json!({"time_zone": "Mars/Olympus"})).await,
        unprocessable
    );
    assert_eq!(
        bad(json!({"ends_at": "2027-04-06T08:00:00Z"})).await,
        unprocessable
    );
    assert_eq!(
        bad(json!({"online_url": "javascript:alert(1)"})).await,
        unprocessable
    );
    assert_eq!(bad(json!({"rrule": "FREQ=SOMETIMES"})).await, unprocessable);
    assert_eq!(
        bad(json!({"rrule": "DTSTART:20270101T090000Z\nRRULE:FREQ=DAILY"})).await,
        unprocessable
    );
    assert_eq!(
        bad(json!({"attendees": [{"user_id": SALES_ID, "email": "a@b.test"}]})).await,
        unprocessable
    );
    assert_eq!(
        bad(json!({"attendees": [{"email": "nope"}]})).await,
        unprocessable
    );
    assert_eq!(
        bad(json!({"attendees": [{"user_id": "00000000-0000-7000-8000-0000000fffff"}]})).await,
        unprocessable
    );
    assert_eq!(bad(json!({"record_kind": "customer"})).await, unprocessable);
    assert_eq!(bad(json!({"all_day": true})).await, unprocessable);
    assert_eq!(
        bad(json!({"starts_at": null, "ends_at": null})).await,
        unprocessable
    );
    // A record that does not exist is a 404, and one the caller may not read is refused.
    assert_eq!(
        bad(
            json!({"record_kind": "customer", "record_id": "00000000-0000-7000-8000-0000000fffff"})
        )
        .await,
        StatusCode::NOT_FOUND
    );
    let (s, _) = post(
        &app,
        TECH,
        "/calendar/events",
        meeting(json!({"record_kind": "customer", "record_id": ALPHA})),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn all_day_meetings_run_from_local_midnight(db: PgPool) {
    let app = setup(db).await;
    let ev = create(
        &app,
        ADMIN,
        json!({"title": "Fair", "all_day": true, "start_date": "2027-04-06", "end_date": "2027-04-07",
               "time_zone": "Europe/Brussels"}),
    )
    .await;
    assert_eq!(ev["all_day"], true);
    assert_eq!(ev["start_date"], "2027-04-06");
    assert_eq!(ev["end_date"], "2027-04-07");
    assert_eq!(ev["starts_at"], "2027-04-05T22:00:00Z");
    assert_eq!(ev["ends_at"], "2027-04-07T22:00:00Z");
    let a = agenda(
        &app,
        ADMIN,
        "2027-04-05T00:00:00Z",
        "2027-04-10T00:00:00Z",
        ADMIN_ID,
    )
    .await;
    let m = &items(&a, "meeting")[0];
    assert_eq!(m["all_day"], true);
    assert_eq!(m["start_date"], "2027-04-06");
    // Moving the first day moves the last one with it.
    let (s, moved) = patch(
        &app,
        ADMIN,
        &format!("/calendar/events/{}", id(&ev)),
        json!({"start_date": "2027-04-08"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{moved}");
    assert_eq!(moved["start_date"], "2027-04-08");
    assert_eq!(moved["end_date"], "2027-04-09");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_new_zone_alone_keeps_the_days_of_an_all_day_series(db: PgPool) {
    let app = setup(db).await;
    let ev = create(
        &app,
        ADMIN,
        json!({"title": "Fair", "all_day": true, "start_date": "2027-03-01", "end_date": "2027-03-01",
               "time_zone": "Europe/Brussels", "rrule": "FREQ=DAILY;COUNT=5"}),
    )
    .await;
    let uri = format!("/calendar/events/{}", id(&ev));
    // The third day is moved to the fourth.
    let (s, v) = patch(
        &app,
        ADMIN,
        &format!("{uri}?scope=this&occurrence=2027-03-02T23:00:00Z"),
        json!({"start_date": "2027-03-04", "end_date": "2027-03-04"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    // From that occurrence, only the zone of the whole series changes.
    let (s, v) = patch(
        &app,
        ADMIN,
        &format!("{uri}?scope=all&occurrence=2027-03-02T23:00:00Z"),
        json!({"time_zone": "America/New_York"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (_, v) = send(&app, ADMIN, Method::GET, &uri, None).await;
    assert_eq!(v["time_zone"], "America/New_York");
    assert_eq!(v["start_date"], "2027-03-01", "{v}");
    assert_eq!(v["end_date"], "2027-03-01");
    assert_eq!(v["starts_at"], "2027-03-01T05:00:00Z");
    assert_eq!(v["ends_at"], "2027-03-02T05:00:00Z");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn private_meetings_show_colleagues_only_a_busy_block(db: PgPool) {
    let app = setup(db).await;
    let ev = create(
        &app,
        SALES,
        meeting(
            json!({"title": "Salary talk", "location": "HR", "visibility": "private",
                       "attendees": [{"user_id": ADMIN_ID}]}),
        ),
    )
    .await;
    let uri = format!("/calendar/events/{}", id(&ev));
    // The attendee sees it; a colleague who is not invited gets a 404 and sees no trace in lists.
    assert_eq!(get(&app, ADMIN, &uri).await.0, StatusCode::OK);
    assert_eq!(get(&app, MANAGER, &uri).await.0, StatusCode::NOT_FOUND);
    let (_, list) = get(&app, MANAGER, "/calendar/events").await;
    assert!(list.as_array().unwrap().is_empty(), "{list}");
    let (_, list) = get(&app, ADMIN, "/calendar/events").await;
    assert_eq!(list.as_array().unwrap().len(), 1);
    // In the agenda of the organizer the colleague sees "Busy" and nothing else.
    let a = agenda(
        &app,
        MANAGER,
        "2027-04-06T00:00:00Z",
        "2027-04-07T00:00:00Z",
        SALES_ID,
    )
    .await;
    assert!(items(&a, "meeting").is_empty());
    let busy = &items(&a, "busy");
    assert_eq!(busy.len(), 1);
    let b = busy[0];
    assert_eq!(b["title"], "Busy");
    assert!(b["location"].is_null() && b["event_id"].is_null() && b["link_id"].is_null());
    assert!(!a.to_string().contains("Salary talk") && !a.to_string().contains("HR"));
    // The attendee sees the meeting in full on the same agenda.
    let a = agenda(
        &app,
        ADMIN,
        "2027-04-06T00:00:00Z",
        "2027-04-07T00:00:00Z",
        SALES_ID,
    )
    .await;
    assert_eq!(items(&a, "meeting")[0]["title"], "Salary talk");
    // Only the organizer may move it on the calendar; the busy block cannot be moved either.
    assert_eq!(items(&a, "meeting")[0]["can_edit"], false);
    assert_eq!(b["can_edit"], false);
    let a = agenda(
        &app,
        SALES,
        "2027-04-06T00:00:00Z",
        "2027-04-07T00:00:00Z",
        SALES_ID,
    )
    .await;
    assert_eq!(items(&a, "meeting")[0]["can_edit"], true);
    // A public meeting is visible in full to colleagues.
    let public = create(&app, SALES, meeting(json!({"title": "Open demo", "starts_at": "2027-04-06T12:00:00Z", "ends_at": "2027-04-06T13:00:00Z"}))).await;
    assert_eq!(
        get(&app, MANAGER, &format!("/calendar/events/{}", id(&public)))
            .await
            .0,
        StatusCode::OK
    );
    // Only the organizer changes it.
    let (s, _) = patch(&app, ADMIN, &uri, json!({"title": "x"})).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    assert_eq!(
        patch(&app, MANAGER, &uri, json!({"title": "x"})).await.0,
        StatusCode::NOT_FOUND
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_weekly_series_keeps_its_local_time_across_daylight_saving(db: PgPool) {
    let app = setup(db).await;
    let series = create(
        &app,
        ADMIN,
        json!({"title": "Stand-up", "starts_at": "2027-03-22T08:00:00Z", "ends_at": "2027-03-22T08:30:00Z",
               "time_zone": "Europe/Brussels", "rrule": "FREQ=WEEKLY;BYDAY=MO"}),
    )
    .await;
    let a = agenda(
        &app,
        ADMIN,
        "2027-03-21T00:00:00Z",
        "2027-04-12T00:00:00Z",
        ADMIN_ID,
    )
    .await;
    // 09:00 local is 08:00Z in winter and 07:00Z after the clocks change on 28 March.
    assert_eq!(
        starts(&a, "meeting"),
        [
            "2027-03-22T08:00:00Z",
            "2027-03-29T07:00:00Z",
            "2027-04-05T07:00:00Z"
        ]
    );
    for m in items(&a, "meeting") {
        assert_eq!(m["event_id"], series["id"]);
        assert!(m["recurrence_id"].is_string());
    }
    // The same series in New York is a different wall time, the clocks there changed on 14 March.
    let ny = create(
        &app,
        ADMIN,
        json!({"title": "NY", "starts_at": "2027-03-08T14:00:00Z", "ends_at": "2027-03-08T15:00:00Z",
               "time_zone": "America/New_York", "rrule": "FREQ=WEEKLY;COUNT=3"}),
    )
    .await;
    assert_eq!(ny["time_zone"], "America/New_York");
    let a = agenda(
        &app,
        ADMIN,
        "2027-03-07T00:00:00Z",
        "2027-04-01T00:00:00Z",
        ADMIN_ID,
    )
    .await;
    let ny_starts: Vec<String> = items(&a, "meeting")
        .iter()
        .filter(|i| i["title"] == "NY")
        .map(|i| i["starts_at"].as_str().unwrap().replace(".000", ""))
        .collect();
    // 09:00 New York (EST, UTC-5) on 8 March; EDT (UTC-4) afterwards: 13:00Z.
    assert_eq!(
        ny_starts,
        [
            "2027-03-08T14:00:00Z",
            "2027-03-15T13:00:00Z",
            "2027-03-22T13:00:00Z"
        ]
    );
    // A window of more than 100 days is refused.
    let (s, _) = get(
        &app,
        ADMIN,
        "/calendar/agenda?from=2027-01-01T00:00:00Z&to=2027-12-01T00:00:00Z",
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn one_occurrence_can_be_moved_edited_or_cancelled(db: PgPool) {
    let app = setup(db).await;
    let series = create(
        &app,
        ADMIN,
        json!({"title": "Stand-up", "starts_at": "2027-03-22T08:00:00Z", "ends_at": "2027-03-22T08:30:00Z",
               "time_zone": "Europe/Brussels", "rrule": "FREQ=WEEKLY;BYDAY=MO", "location": "Room 1"}),
    )
    .await;
    let uri = format!("/calendar/events/{}", id(&series));
    // Without the occurrence a partial scope is refused, and so is a start that is no occurrence.
    assert_eq!(
        patch(
            &app,
            ADMIN,
            &format!("{uri}?scope=this"),
            json!({"title": "x"})
        )
        .await
        .0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        patch(
            &app,
            ADMIN,
            &format!("{uri}?scope=this&occurrence=2027-03-30T07:00:00Z"),
            json!({"title": "x"})
        )
        .await
        .0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    // Series-wide fields cannot change for one occurrence.
    assert_eq!(
        patch(
            &app,
            ADMIN,
            &format!("{uri}?scope=this&occurrence=2027-03-29T07:00:00Z"),
            json!({"visibility": "private"})
        )
        .await
        .0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let (s, moved) = patch(
        &app,
        ADMIN,
        &format!("{uri}?scope=this&occurrence=2027-03-29T07:00:00Z"),
        json!({"title": "Moved", "starts_at": "2027-03-29T13:00:00Z", "ends_at": "2027-03-29T13:30:00Z"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{moved}");
    assert_eq!(moved["title"], "Moved");
    assert_eq!(moved["recurrence_id"], "2027-03-29T07:00:00Z");
    assert_eq!(moved["sequence"], 1);
    let s = delete(
        &app,
        ADMIN,
        &format!("{uri}?scope=this&occurrence=2027-04-05T07:00:00Z"),
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let a = agenda(
        &app,
        ADMIN,
        "2027-03-21T00:00:00Z",
        "2027-04-13T00:00:00Z",
        ADMIN_ID,
    )
    .await;
    let found: Vec<(String, String)> = items(&a, "meeting")
        .iter()
        .map(|i| {
            (
                i["title"].as_str().unwrap().to_string(),
                i["starts_at"].as_str().unwrap().replace(".000", ""),
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            ("Stand-up".to_string(), "2027-03-22T08:00:00Z".to_string()),
            ("Moved".to_string(), "2027-03-29T13:00:00Z".to_string()),
            ("Stand-up".to_string(), "2027-04-12T07:00:00Z".to_string()),
        ]
    );
    // The occurrence itself can be fetched with its changes, a cancelled one cannot.
    let (s, one) = get(
        &app,
        ADMIN,
        &format!("{uri}?occurrence=2027-03-29T07:00:00Z"),
    )
    .await;
    assert_eq!((s, one["title"].as_str()), (StatusCode::OK, Some("Moved")));
    assert_eq!(
        get(
            &app,
            ADMIN,
            &format!("{uri}?occurrence=2027-04-05T07:00:00Z")
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    // Changing the whole series in the form (here: its time) drops what was special about single
    // occurrences. A drag, which sends the times alone, keeps them (tested below).
    let (s, all) = patch(
        &app,
        ADMIN,
        &uri,
        json!({"title": "Stand-up", "starts_at": "2027-03-22T09:00:00Z", "ends_at": "2027-03-22T09:30:00Z"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{all}");
    let a = agenda(
        &app,
        ADMIN,
        "2027-03-21T00:00:00Z",
        "2027-04-06T00:00:00Z",
        ADMIN_ID,
    )
    .await;
    assert_eq!(
        starts(&a, "meeting"),
        [
            "2027-03-22T09:00:00Z",
            "2027-03-29T08:00:00Z",
            "2027-04-05T08:00:00Z"
        ]
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_weekly_series_moved_to_another_day_takes_its_weekdays_along(db: PgPool) {
    let app = setup(db).await;
    let series = create(
        &app,
        ADMIN,
        json!({"title": "Stand-up", "starts_at": "2027-03-22T08:00:00Z", "ends_at": "2027-03-22T08:30:00Z",
               "time_zone": "Europe/Brussels", "rrule": "FREQ=WEEKLY;BYDAY=MO;COUNT=6"}),
    )
    .await;
    let uri = format!("/calendar/events/{}", id(&series));
    // The whole series, dragged from its second Monday to the Tuesday after: every Tuesday.
    let (s, all) = patch(
        &app,
        ADMIN,
        &format!("{uri}?scope=all&occurrence=2027-03-29T07:00:00Z"),
        json!({"starts_at": "2027-03-30T07:00:00Z", "ends_at": "2027-03-30T07:30:00Z"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{all}");
    assert_eq!(all["rrule"], "FREQ=WEEKLY;BYDAY=TU;COUNT=6");
    // This and later ones, from the fourth Tuesday, a day earlier again: every Monday.
    let (s, new) = patch(
        &app,
        ADMIN,
        &format!("{uri}?scope=following&occurrence=2027-04-13T07:00:00Z"),
        json!({"starts_at": "2027-04-12T07:00:00Z", "ends_at": "2027-04-12T07:30:00Z"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{new}");
    assert_eq!(new["rrule"], "FREQ=WEEKLY;BYDAY=MO;COUNT=3");
    let a = agenda(
        &app,
        ADMIN,
        "2027-03-21T00:00:00Z",
        "2027-05-30T00:00:00Z",
        ADMIN_ID,
    )
    .await;
    assert_eq!(
        starts(&a, "meeting"),
        [
            "2027-03-23T08:00:00Z",
            "2027-03-30T07:00:00Z",
            "2027-04-06T07:00:00Z",
            "2027-04-12T07:00:00Z",
            "2027-04-19T07:00:00Z",
            "2027-04-26T07:00:00Z"
        ]
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_dragged_series_with_an_end_keeps_its_last_meeting(db: PgPool) {
    let app = setup(db).await;
    // Mondays at 09:00 in Brussels up to the one of 29 March.
    let series = create(
        &app,
        ADMIN,
        json!({"title": "Stand-up", "starts_at": "2027-03-22T08:00:00Z", "ends_at": "2027-03-22T08:30:00Z",
               "time_zone": "Europe/Brussels", "rrule": "FREQ=WEEKLY;BYDAY=MO;UNTIL=20270329T070000Z"}),
    )
    .await;
    let uri = format!("/calendar/events/{}", id(&series));
    let (s, all) = patch(
        &app,
        ADMIN,
        &format!("{uri}?scope=all&occurrence=2027-03-22T08:00:00Z"),
        json!({"starts_at": "2027-03-23T08:00:00Z", "ends_at": "2027-03-23T08:30:00Z"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{all}");
    assert_eq!(all["rrule"], "FREQ=WEEKLY;BYDAY=TU;UNTIL=20270330T070000Z");
    let a = agenda(
        &app,
        ADMIN,
        "2027-03-21T00:00:00Z",
        "2027-04-30T00:00:00Z",
        ADMIN_ID,
    )
    .await;
    assert_eq!(
        starts(&a, "meeting"),
        ["2027-03-23T08:00:00Z", "2027-03-30T07:00:00Z"]
    );
}

/// The meetings of the agenda as (title, start).
fn meetings(a: &Value) -> Vec<(String, String)> {
    items(a, "meeting")
        .iter()
        .map(|i| {
            (
                i["title"].as_str().unwrap().to_string(),
                i["starts_at"].as_str().unwrap().replace(".000", ""),
            )
        })
        .collect()
}

/// Four Mondays at 09:00 in Brussels from 4 January 2027, the second renamed, the third cancelled
/// and the fourth moved to the Wednesday. Returns the series' URI.
async fn series_with_exceptions(app: &axum::Router) -> String {
    let series = create(
        app,
        ADMIN,
        json!({"title": "Stand-up", "starts_at": "2027-01-04T08:00:00Z", "ends_at": "2027-01-04T08:30:00Z",
               "time_zone": "Europe/Brussels", "rrule": "FREQ=WEEKLY;BYDAY=MO;COUNT=4"}),
    )
    .await;
    let uri = format!("/calendar/events/{}", id(&series));
    let (s, v) = patch(
        app,
        ADMIN,
        &format!("{uri}?scope=this&occurrence=2027-01-11T08:00:00Z"),
        json!({"title": "Renamed"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let s = delete(
        app,
        ADMIN,
        &format!("{uri}?scope=this&occurrence=2027-01-18T08:00:00Z"),
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, v) = patch(
        app,
        ADMIN,
        &format!("{uri}?scope=this&occurrence=2027-01-25T08:00:00Z"),
        json!({"title": "Moved", "starts_at": "2027-01-27T13:00:00Z", "ends_at": "2027-01-27T13:30:00Z"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    uri
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_dragged_series_keeps_its_cancelled_and_edited_meetings(db: PgPool) {
    let app = setup(db).await;
    let uri = series_with_exceptions(&app).await;
    let (s, v) = patch(
        &app,
        ADMIN,
        &format!("{uri}?scope=all&occurrence=2027-01-04T08:00:00Z"),
        json!({"starts_at": "2027-01-05T08:00:00Z", "ends_at": "2027-01-05T08:30:00Z"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let a = agenda(
        &app,
        ADMIN,
        "2027-01-01T00:00:00Z",
        "2027-02-01T00:00:00Z",
        ADMIN_ID,
    )
    .await;
    // The renamed meeting moved with the series, the cancelled one stays cancelled, and the one
    // moved on its own stays where it was put.
    assert_eq!(
        meetings(&a),
        [
            ("Stand-up".to_string(), "2027-01-05T08:00:00Z".to_string()),
            ("Renamed".to_string(), "2027-01-12T08:00:00Z".to_string()),
            ("Moved".to_string(), "2027-01-27T13:00:00Z".to_string()),
        ]
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_series_dragged_a_week_on_moves_its_exceptions_onto_each_others_places(db: PgPool) {
    let app = setup(db).await;
    let uri = series_with_exceptions(&app).await;
    // The renamed second meeting takes the place the cancelled third one had, and so on.
    let (s, v) = patch(
        &app,
        ADMIN,
        &format!("{uri}?scope=all&occurrence=2027-01-04T08:00:00Z"),
        json!({"starts_at": "2027-01-11T08:00:00Z", "ends_at": "2027-01-11T08:30:00Z"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let a = agenda(
        &app,
        ADMIN,
        "2027-01-01T00:00:00Z",
        "2027-02-08T00:00:00Z",
        ADMIN_ID,
    )
    .await;
    assert_eq!(
        meetings(&a),
        [
            ("Stand-up".to_string(), "2027-01-11T08:00:00Z".to_string()),
            ("Renamed".to_string(), "2027-01-18T08:00:00Z".to_string()),
            ("Moved".to_string(), "2027-01-27T13:00:00Z".to_string()),
        ]
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_series_dragged_from_a_meeting_on_keeps_its_later_exceptions(db: PgPool) {
    let app = setup(db).await;
    let uri = series_with_exceptions(&app).await;
    let (s, v) = patch(
        &app,
        ADMIN,
        &format!("{uri}?scope=following&occurrence=2027-01-18T08:00:00Z"),
        json!({"starts_at": "2027-01-19T08:00:00Z", "ends_at": "2027-01-19T08:30:00Z"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let a = agenda(
        &app,
        ADMIN,
        "2027-01-01T00:00:00Z",
        "2027-02-01T00:00:00Z",
        ADMIN_ID,
    )
    .await;
    // Before the split nothing changes; after it the cancelled meeting stays cancelled on its
    // new day and the one moved on its own stays where it was put.
    assert_eq!(
        meetings(&a),
        [
            ("Stand-up".to_string(), "2027-01-04T08:00:00Z".to_string()),
            ("Renamed".to_string(), "2027-01-11T08:00:00Z".to_string()),
            ("Moved".to_string(), "2027-01-27T13:00:00Z".to_string()),
        ]
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_series_edited_in_the_form_keeps_the_weekdays_it_names(db: PgPool) {
    let app = setup(db).await;
    let series = create(
        &app,
        ADMIN,
        json!({"title": "Stand-up", "starts_at": "2027-03-22T08:00:00Z", "ends_at": "2027-03-22T08:30:00Z",
               "time_zone": "Europe/Brussels", "rrule": "FREQ=WEEKLY;BYDAY=MO,TU;COUNT=6"}),
    )
    .await;
    let uri = format!("/calendar/events/{}", id(&series));
    // Saved from the form with a later start and the weekdays untouched: still Monday and
    // Tuesday, now from Tuesday on.
    let (s, all) = patch(
        &app,
        ADMIN,
        &format!("{uri}?scope=all&occurrence=2027-03-22T08:00:00Z"),
        json!({"title": "Stand-up", "starts_at": "2027-03-23T08:00:00Z", "ends_at": "2027-03-23T08:30:00Z"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{all}");
    assert_eq!(all["rrule"], "FREQ=WEEKLY;BYDAY=MO,TU;COUNT=6");
    // The same for this and later ones.
    let (s, new) = patch(
        &app,
        ADMIN,
        &format!("{uri}?scope=following&occurrence=2027-03-29T07:00:00Z"),
        json!({"title": "Stand-up", "starts_at": "2027-03-30T07:00:00Z", "ends_at": "2027-03-30T07:30:00Z"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{new}");
    assert!(
        new["rrule"].as_str().unwrap().contains("BYDAY=MO,TU"),
        "{new}"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_series_can_be_shifted_from_one_occurrence_or_split(db: PgPool) {
    let app = setup(db).await;
    let series = create(
        &app,
        ADMIN,
        json!({"title": "Stand-up", "starts_at": "2027-03-22T08:00:00Z", "ends_at": "2027-03-22T08:30:00Z",
               "time_zone": "Europe/Brussels", "rrule": "FREQ=WEEKLY;BYDAY=MO;COUNT=6",
               "attendees": [{"user_id": SALES_ID}]}),
    )
    .await;
    let uri = format!("/calendar/events/{}", id(&series));
    // Scope all with an occurrence: the times are those of that occurrence, the series moves by
    // the difference (an hour later, local time).
    let (s, _) = patch(
        &app,
        ADMIN,
        &format!("{uri}?scope=all&occurrence=2027-03-29T07:00:00Z"),
        json!({"starts_at": "2027-03-29T08:00:00Z", "ends_at": "2027-03-29T08:30:00Z"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let a = agenda(
        &app,
        ADMIN,
        "2027-03-21T00:00:00Z",
        "2027-04-12T00:00:00Z",
        ADMIN_ID,
    )
    .await;
    assert_eq!(
        starts(&a, "meeting"),
        [
            "2027-03-22T09:00:00Z",
            "2027-03-29T08:00:00Z",
            "2027-04-05T08:00:00Z"
        ]
    );
    // Split from 12 April (the 4th occurrence of 6): this and later ones change title.
    let (s, new) = patch(
        &app,
        ADMIN,
        &format!("{uri}?scope=following&occurrence=2027-04-12T08:00:00Z"),
        json!({"title": "Later"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{new}");
    assert_ne!(new["id"], series["id"]);
    assert_ne!(new["uid"], series["uid"]);
    assert_eq!(new["rrule"], "FREQ=WEEKLY;BYDAY=MO;COUNT=3");
    assert_eq!(new["attendees"].as_array().unwrap().len(), 2);
    let (_, old) = get(&app, ADMIN, &uri).await;
    assert!(old["rrule"].as_str().unwrap().contains("UNTIL="), "{old}");
    assert!(!old["rrule"].as_str().unwrap().contains("COUNT"));
    let a = agenda(
        &app,
        ADMIN,
        "2027-03-21T00:00:00Z",
        "2027-05-30T00:00:00Z",
        ADMIN_ID,
    )
    .await;
    let found: Vec<(String, String)> = items(&a, "meeting")
        .iter()
        .map(|i| {
            (
                i["title"].as_str().unwrap().to_string(),
                i["starts_at"].as_str().unwrap().replace(".000", ""),
            )
        })
        .collect();
    assert_eq!(found.len(), 6, "{found:?}");
    assert_eq!(found.iter().filter(|(t, _)| t == "Later").count(), 3);
    assert!(found
        .iter()
        .filter(|(t, _)| t == "Stand-up")
        .all(|(_, s)| s.as_str() < "2027-04-12"));
    // Cancelling "following" from the 19th ends the new series there.
    assert_eq!(
        delete(
            &app,
            ADMIN,
            &format!(
                "/calendar/events/{}?scope=following&occurrence=2027-04-19T08:00:00Z",
                id(&new)
            )
        )
        .await,
        StatusCode::NO_CONTENT
    );
    let a = agenda(
        &app,
        ADMIN,
        "2027-04-01T00:00:00Z",
        "2027-05-30T00:00:00Z",
        ADMIN_ID,
    )
    .await;
    assert_eq!(
        items(&a, "meeting")
            .iter()
            .filter(|i| i["title"] == "Later")
            .count(),
        1
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn answering_an_invitation_updates_the_attendee(db: PgPool) {
    let app = setup(db).await;
    let ev = create(
        &app,
        ADMIN,
        meeting(json!({"attendees": [{"user_id": SALES_ID}]})),
    )
    .await;
    let uri = format!("/calendar/events/{}/respond", id(&ev));
    let (s, v) = post(&app, SALES, &uri, json!({"response": "tentative"})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["my_response"], "tentative");
    let me = v["attendees"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["user_id"] == SALES_ID)
        .unwrap();
    assert_eq!(me["response"], "tentative");
    assert!(me["responded_at"].is_string());
    assert_eq!(
        post(&app, SALES, &uri, json!({"response": "needs_action"}))
            .await
            .0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    // Not invited: forbidden; the organizer has accepted already; the viewer cannot write.
    assert_eq!(
        post(&app, MANAGER, &uri, json!({"response": "accepted"}))
            .await
            .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        post(&app, ADMIN, &uri, json!({"response": "declined"}))
            .await
            .0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        post(&app, VIEWER, &uri, json!({"response": "accepted"}))
            .await
            .0,
        StatusCode::FORBIDDEN
    );
    // Declining takes it off the agenda of the person; changing the time starts the answers over.
    post(&app, SALES, &uri, json!({"response": "declined"})).await;
    let a = agenda(
        &app,
        ADMIN,
        "2027-04-06T00:00:00Z",
        "2027-04-07T00:00:00Z",
        SALES_ID,
    )
    .await;
    assert!(items(&a, "meeting").is_empty());
    post(&app, SALES, &uri, json!({"response": "accepted"})).await;
    let (_, moved) = patch(
        &app,
        ADMIN,
        &format!("/calendar/events/{}", id(&ev)),
        json!({"starts_at": "2027-04-06T10:00:00Z", "ends_at": "2027-04-06T11:00:00Z"}),
    )
    .await;
    let me = moved["attendees"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["user_id"] == SALES_ID)
        .unwrap();
    assert_eq!(me["response"], "needs_action");
    assert_eq!(moved["sequence"], 1);
    // Cancelling: gone from the agenda, repeating it is fine, a colleague may not.
    let uri = format!("/calendar/events/{}", id(&ev));
    assert_eq!(delete(&app, SALES, &uri).await, StatusCode::FORBIDDEN);
    assert_eq!(delete(&app, ADMIN, &uri).await, StatusCode::NO_CONTENT);
    assert_eq!(delete(&app, ADMIN, &uri).await, StatusCode::NO_CONTENT);
    let (_, cancelled) = get(&app, ADMIN, &uri).await;
    assert_eq!(cancelled["status"], "cancelled");
    assert_eq!(cancelled["sequence"], 2);
    let a = agenda(
        &app,
        ADMIN,
        "2027-04-06T00:00:00Z",
        "2027-04-07T00:00:00Z",
        ADMIN_ID,
    )
    .await;
    assert!(items(&a, "meeting").is_empty());
    assert_eq!(
        patch(&app, ADMIN, &uri, json!({"title": "x"})).await.0,
        StatusCode::CONFLICT
    );
    let (_, list) = get(&app, ADMIN, "/calendar/events").await;
    assert!(list.as_array().unwrap().is_empty());
    let (_, list) = get(&app, ADMIN, "/calendar/events?include_cancelled=true").await;
    assert_eq!(list.as_array().unwrap().len(), 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_agenda_merges_jobs_activities_and_absences_by_what_the_caller_may_read(db: PgPool) {
    let app = setup(db.clone()).await;
    // A field job for Tom, an activity for Sales, an absence for Tom.
    let (s, job) = post(
        &app,
        DISPATCHER,
        "/field/jobs?force=true",
        json!({"title": "Service pump", "kind": "maintenance", "customer_id": ALPHA, "technician_ids": [TOM],
               "scheduled_start": "2027-04-06T07:00:00Z", "scheduled_end": "2027-04-06T09:00:00Z"}),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{job}");
    let (s, act) = post(
        &app,
        ADMIN,
        &format!("/chatter/customer/{ALPHA}/activities"),
        json!({"kind": "call", "summary": "Call Alpha", "assignee_id": SALES_ID, "due_date": "2027-04-07"}),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{act}");
    let (s, ab) = post(
        &app,
        DISPATCHER,
        "/planning/absences",
        json!({"user_id": TOM, "from_date": "2027-04-08", "to_date": "2027-04-09", "kind": "vacation"}),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{ab}");
    let (from, to) = ("2027-04-05T00:00:00Z", "2027-04-12T00:00:00Z");
    let both = format!("{TOM},{SALES_ID}");

    let a = agenda(&app, DISPATCHER, from, to, &both).await;
    let j = items(&a, "field_job");
    assert_eq!(j.len(), 1);
    assert_eq!(j[0]["user_id"], TOM);
    assert_eq!(j[0]["link_kind"], "field_job");
    assert!(j[0]["title"].as_str().unwrap().contains("Service pump"));
    let ab = items(&a, "absence");
    assert_eq!(
        (
            ab.len(),
            ab[0]["start_date"].as_str(),
            ab[0]["end_date"].as_str()
        ),
        (1, Some("2027-04-08"), Some("2027-04-09"))
    );
    assert_eq!(ab[0]["all_day"], true);
    // The dispatcher has no customers.read? Dispatchers read customers, so the activity is there.
    let ac = items(&a, "activity");
    assert_eq!(ac.len(), 1);
    assert_eq!(ac[0]["user_id"], SALES_ID);
    assert_eq!(ac[0]["start_date"], "2027-04-07");
    assert_eq!(ac[0]["link_kind"], "customer");
    assert_eq!(ac[0]["link_location"], format!("/customers/{ALPHA}"));
    assert_eq!(ac[0]["sub_kind"], "call");

    // Sales cannot read planning (no absences); a technician cannot read customers (no
    // activities) and sees no one else's jobs.
    let a = agenda(&app, SALES, from, to, &both).await;
    assert!(items(&a, "absence").is_empty());
    assert_eq!(items(&a, "activity").len(), 1);
    assert_eq!(items(&a, "field_job").len(), 1);
    let a = agenda(&app, TECH, from, to, &both).await;
    assert!(items(&a, "activity").is_empty());
    assert_eq!(items(&a, "field_job").len(), 1, "Tom sees his own job");
    sqlx::query("DELETE FROM field.job_technicians")
        .execute(&db)
        .await
        .unwrap();
    let a = agenda(&app, TECH, from, to, &both).await;
    assert!(items(&a, "field_job").is_empty());
    // A disabled module drops its overlay.
    // Planning belongs to the field module: switching it off takes the jobs and the absences.
    sqlx::query("UPDATE core.companies SET disabled_modules = '{field}'")
        .execute(&db)
        .await
        .unwrap();
    let a = agenda(&app, DISPATCHER, from, to, &both).await;
    assert!(items(&a, "field_job").is_empty());
    assert!(items(&a, "absence").is_empty());
    assert_eq!(items(&a, "activity").len(), 1);
    sqlx::query("UPDATE core.companies SET disabled_modules = '{customers}'")
        .execute(&db)
        .await
        .unwrap();
    let a = agenda(&app, DISPATCHER, from, to, &both).await;
    assert!(items(&a, "activity").is_empty());
    assert_eq!(items(&a, "absence").len(), 1);
    // Bad people are refused.
    let (s, _) = get(
        &app,
        ADMIN,
        &format!("/calendar/agenda?from={from}&to={to}&users=00000000-0000-7000-8000-0000000fffff"),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = get(
        &app,
        ADMIN,
        &format!("/calendar/agenda?from={from}&to={to}&users=nope"),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn free_busy_merges_what_blocks_a_person_and_hides_why(db: PgPool) {
    let app = setup(db.clone()).await;
    let first = create(
        &app,
        ADMIN,
        meeting(json!({"title": "A", "attendees": [{"user_id": SALES_ID}]})),
    )
    .await;
    create(
        &app,
        MANAGER,
        meeting(
            json!({"title": "Secret", "visibility": "private", "starts_at": "2027-04-06T09:00:00Z",
                       "ends_at": "2027-04-06T10:00:00Z", "attendees": [{"user_id": SALES_ID}]}),
        ),
    )
    .await;
    post(
        &app,
        DISPATCHER,
        "/planning/absences",
        json!({"user_id": SALES_ID, "from_date": "2027-04-08", "to_date": "2027-04-08", "kind": "sick"}),
    )
    .await;
    let q = format!(
        "/calendar/free-busy?users={SALES_ID}&from=2027-04-05T00:00:00Z&to=2027-04-10T00:00:00Z"
    );
    let (s, fb) = get(&app, TECH, &q).await;
    assert_eq!(s, StatusCode::OK, "{fb}");
    let busy = fb["users"][0]["busy"].as_array().unwrap();
    // 08:00-09:00 and 09:00-10:00 join; the absence is the local day of 8 April.
    assert_eq!(busy.len(), 2, "{fb}");
    assert_eq!(busy[0]["starts_at"], "2027-04-06T08:00:00Z");
    assert_eq!(busy[0]["ends_at"], "2027-04-06T10:00:00Z");
    assert_eq!(busy[1]["starts_at"], "2027-04-07T22:00:00Z");
    assert!(!fb.to_string().contains("Secret") && !fb.to_string().contains("sick"));
    // Leaving a meeting out (while it is being edited), and a declined one does not block.
    let (_, fb) = get(&app, TECH, &format!("{q}&exclude_event={}", id(&first))).await;
    assert_eq!(
        fb["users"][0]["busy"][0]["starts_at"],
        "2027-04-06T09:00:00Z"
    );
    post(
        &app,
        SALES,
        &format!("/calendar/events/{}/respond", id(&first)),
        json!({"response": "declined"}),
    )
    .await;
    let (_, fb) = get(&app, TECH, &q).await;
    assert_eq!(
        fb["users"][0]["busy"][0]["starts_at"],
        "2027-04-06T09:00:00Z"
    );
    // The caller by default.
    let (s, fb) = get(
        &app,
        ADMIN,
        "/calendar/free-busy?from=2027-04-05T00:00:00Z&to=2027-04-10T00:00:00Z",
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(fb["users"][0]["user_id"], ADMIN_ID);
    assert_eq!(fb["users"][0]["busy"].as_array().unwrap().len(), 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn teams_expand_to_their_members_and_the_directory_lists_them(db: PgPool) {
    let app = setup(db.clone()).await;
    let team = uuid::Uuid::now_v7();
    sqlx::query("INSERT INTO helpdesk.teams (id, company_id, name) VALUES ($1, '00000000-0000-7000-8000-000000000001', 'Sales team')")
        .bind(team).execute(&db).await.unwrap();
    for u in [SALES_ID, MANAGER_ID] {
        sqlx::query("INSERT INTO helpdesk.team_members (team_id, user_id) VALUES ($1, $2::uuid)")
            .bind(team)
            .bind(u)
            .execute(&db)
            .await
            .unwrap();
    }
    let (s, dir) = get(&app, TECH, "/calendar/directory").await;
    assert_eq!(s, StatusCode::OK, "{dir}");
    assert!(dir["users"]
        .as_array()
        .unwrap()
        .iter()
        .any(|u| u["id"] == SALES_ID && u["time_zone"] == "Europe/Brussels"));
    assert!(
        !dir.to_string().contains("example.com"),
        "no e-mail addresses"
    );
    assert_eq!(dir["teams"][0]["name"], "Sales team");
    assert_eq!(dir["teams"][0]["member_ids"].as_array().unwrap().len(), 2);
    let ev = create(
        &app,
        ADMIN,
        meeting(json!({"team_ids": [team.to_string()]})),
    )
    .await;
    assert_eq!(ev["attendees"].as_array().unwrap().len(), 3);
    // The agenda of a team is the agenda of its members.
    let a = agenda(
        &app,
        ADMIN,
        "2027-04-06T00:00:00Z",
        "2027-04-07T00:00:00Z",
        "",
    )
    .await;
    assert_eq!(a["users"].as_array().unwrap().len(), 1);
    let (_, a) = get(
        &app,
        ADMIN,
        &format!("/calendar/agenda?from=2027-04-06T00:00:00Z&to=2027-04-07T00:00:00Z&teams={team}"),
    )
    .await;
    assert_eq!(a["users"].as_array().unwrap().len(), 2);
    assert_eq!(items(&a, "meeting").len(), 2);
    // A colleague named next to a team must be active too, or the free times would leave them
    // out without saying so; a team's inactive member is simply left out.
    sqlx::query("UPDATE core.users SET active = false WHERE id = $1::uuid")
        .bind(MANAGER_ID)
        .execute(&db)
        .await
        .unwrap();
    let window = "from=2027-04-06T00:00:00Z&to=2027-04-07T00:00:00Z&duration_minutes=30";
    let (s, v) = get(
        &app,
        ADMIN,
        &format!("/calendar/suggestions?{window}&users={MANAGER_ID}&teams={team}"),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    let (s, v) = get(
        &app,
        ADMIN,
        &format!("/calendar/suggestions?{window}&teams={team}"),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_linked_meeting_is_logged_in_the_chatter_and_needs_a_visible_record(db: PgPool) {
    let app = setup(db).await;
    let ev = create(
        &app,
        SALES,
        meeting(json!({"title": "Site visit", "record_kind": "customer", "record_id": ALPHA})),
    )
    .await;
    assert_eq!(ev["record_kind"], "customer");
    assert_eq!(ev["record_location"], format!("/customers/{ALPHA}"));
    assert!(ev["record_label"].as_str().unwrap().contains("Alpha"));
    let thread = |app: axum::Router| async move {
        let (s, t) = get(&app, ADMIN, &format!("/chatter/customer/{ALPHA}/thread")).await;
        assert_eq!(s, StatusCode::OK, "{t}");
        t.to_string()
    };
    assert!(thread(app.clone()).await.contains("meeting_scheduled"));
    // A colleague who cannot read customers gets the meeting without the link.
    let (_, seen) = get(&app, TECH, &format!("/calendar/events/{}", id(&ev))).await;
    assert!(seen["record_id"].is_null() && seen["record_label"].is_null());
    // The meetings of a record.
    let (_, list) = get(
        &app,
        SALES,
        &format!("/calendar/events?record_kind=customer&record_id={ALPHA}"),
    )
    .await;
    assert_eq!(list.as_array().unwrap().len(), 1);
    assert_eq!(
        delete(&app, SALES, &format!("/calendar/events/{}", id(&ev))).await,
        StatusCode::NO_CONTENT
    );
    assert!(thread(app.clone()).await.contains("meeting_cancelled"));
    // A ticket link needs the helpdesk right and an existing ticket.
    let (s, _) = post(
        &app,
        ADMIN,
        "/calendar/events",
        meeting(
            json!({"record_kind": "ticket", "record_id": "00000000-0000-7000-8000-0000000fffff"}),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = post(
        &app,
        TECH,
        "/calendar/events",
        meeting(
            json!({"record_kind": "ticket", "record_id": "00000000-0000-7000-8000-0000000fffff"}),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn colleagues_are_mailed_in_their_language_unless_they_opted_out(db: PgPool) {
    let app = setup(db.clone()).await;
    sqlx::query("UPDATE core.users SET language = 'nl' WHERE email = $1")
        .bind(SALES)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query("UPDATE core.users SET language = 'en' WHERE email = $1")
        .bind(MANAGER)
        .execute(&db)
        .await
        .unwrap();
    let ev = create(
        &app,
        ADMIN,
        meeting(json!({"location": "Room 1", "attendees": [{"user_id": SALES_ID}, {"user_id": MANAGER_ID}, {"email": "outside@example.test"}]})),
    )
    .await;
    let mails = outbox(&db).await;
    // Colleagues only (outside people get an invitation with an iCalendar file instead),
    // never the organizer.
    assert_eq!(mails.len(), 2, "{mails:?}");
    let nl = mails.iter().find(|m| m.0 == SALES).unwrap();
    assert_eq!(nl.1, "Uitnodiging: Review");
    assert!(
        nl.2.contains("06/04/2027 10:00-11:00 (Europe/Brussels)"),
        "{}",
        nl.2
    );
    assert!(nl.2.contains("Plaats: Room 1"));
    let en = mails.iter().find(|m| m.0 == MANAGER).unwrap();
    assert_eq!(en.1, "Invitation: Review");
    // Opting out stops the mail on a change; a change that is not about time or place sends none.
    let (s, _) = send(&app, SALES, Method::PUT, "/calendar/settings", Some(json!({"email_notifications": false, "activity_reminders": true, "reminder_minutes": 15}))).await;
    assert_eq!(s, StatusCode::OK);
    clear_outbox(&db).await;
    let uri = format!("/calendar/events/{}", id(&ev));
    patch(&app, ADMIN, &uri, json!({"description": "Agenda attached"})).await;
    assert!(outbox(&db).await.is_empty());
    patch(&app, ADMIN, &uri, json!({"location": "Room 2"})).await;
    let mails = outbox(&db).await;
    assert_eq!(mails.len(), 1);
    assert_eq!(mails[0].0, MANAGER);
    assert_eq!(mails[0].1, "Updated: Review");
    clear_outbox(&db).await;
    // A new attendee is invited, one who is removed hears of the cancellation.
    patch(
        &app,
        ADMIN,
        &uri,
        json!({"attendees": [{"user_id": "00000000-0000-7000-8000-000000000105"}]}),
    )
    .await;
    let mut got: Vec<(String, String)> =
        outbox(&db).await.into_iter().map(|m| (m.0, m.1)).collect();
    got.sort();
    assert_eq!(
        got,
        [
            (
                "manager@example.com".to_string(),
                "Cancelled: Review".to_string()
            ),
            (
                "support@example.com".to_string(),
                "Uitnodiging: Review".to_string()
            )
        ]
    );
    clear_outbox(&db).await;
    delete(&app, ADMIN, &uri).await;
    let got = outbox(&db).await;
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].1, "Geannuleerd: Review");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn settings_zones_and_directory(db: PgPool) {
    let app = setup(db).await;
    english_noop();
    let (s, v) = get(&app, SALES, "/calendar/settings").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(
        (
            v["effective_time_zone"].as_str(),
            v["reminder_minutes"].as_i64(),
            v["email_notifications"].as_bool()
        ),
        (Some("Europe/Brussels"), Some(15), Some(true))
    );
    assert!(v["time_zone"].is_null());
    let put = |b: Value| {
        let app = app.clone();
        async move { send(&app, SALES, Method::PUT, "/calendar/settings", Some(b)).await }
    };
    assert_eq!(put(json!({"time_zone": "Mars/Olympus", "email_notifications": true, "activity_reminders": true})).await.0, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(put(json!({"reminder_minutes": 20000, "email_notifications": true, "activity_reminders": true})).await.0, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, v) = put(json!({"time_zone": "America/New_York", "reminder_minutes": null, "email_notifications": true, "activity_reminders": false})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["effective_time_zone"], "America/New_York");
    assert!(v["reminder_minutes"].is_null());
    assert_eq!(v["activity_reminders"], false);
    // A meeting without a zone is planned in the caller's own zone.
    let (s, ev) = post(&app, SALES, "/calendar/events", json!({"title": "Call", "starts_at": "2027-04-06T14:00:00Z", "ends_at": "2027-04-06T15:00:00Z"})).await;
    assert_eq!(
        (s, ev["time_zone"].as_str()),
        (StatusCode::CREATED, Some("America/New_York"))
    );
    // The company's zone is for administrators.
    let company = |u: &'static str| {
        let app = app.clone();
        async move {
            send(
                &app,
                u,
                Method::PUT,
                "/calendar/company-time-zone",
                Some(json!({"time_zone": "Europe/Paris"})),
            )
            .await
        }
    };
    assert_eq!(company(SALES).await.0, StatusCode::FORBIDDEN);
    let (s, v) = company(ADMIN).await;
    assert_eq!(
        (s, v["company_time_zone"].as_str()),
        (StatusCode::OK, Some("Europe/Paris"))
    );
}

fn english_noop() {}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn reminders_are_sent_once_per_occurrence_and_respect_answers_and_settings(db: PgPool) {
    let app = setup(db.clone()).await;
    english(&db).await;
    let start = chrono::Utc::now() + chrono::Duration::minutes(10);
    let iso =
        |t: chrono::DateTime<chrono::Utc>| t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let ev = create(
        &app,
        ADMIN,
        json!({"title": "Soon", "starts_at": iso(start), "ends_at": iso(start + chrono::Duration::minutes(30)),
               "attendees": [{"user_id": SALES_ID}, {"user_id": MANAGER_ID}]}),
    )
    .await;
    // One of the colleagues declines, one switched reminders off.
    post(
        &app,
        SALES,
        &format!("/calendar/events/{}/respond", id(&ev)),
        json!({"response": "declined"}),
    )
    .await;
    send(&app, MANAGER, Method::PUT, "/calendar/settings", Some(json!({"reminder_minutes": null, "email_notifications": true, "activity_reminders": true}))).await;
    clear_outbox(&db).await;
    assert_eq!(
        tradocraft_calendar::send_due_reminders(&db).await.unwrap(),
        1
    );
    let mails = outbox(&db).await;
    assert_eq!(mails.len(), 1);
    assert_eq!(mails[0].0, ADMIN);
    assert_eq!(mails[0].1, "Reminder: Soon");
    // Again: nothing, the reminder was sent.
    assert_eq!(
        tradocraft_calendar::send_due_reminders(&db).await.unwrap(),
        0
    );
    // A meeting further away than the lead time is not reminded yet.
    let later = chrono::Utc::now() + chrono::Duration::hours(3);
    create(&app, ADMIN, json!({"title": "Later", "starts_at": iso(later), "ends_at": iso(later + chrono::Duration::hours(1))})).await;
    assert_eq!(
        tradocraft_calendar::send_due_reminders(&db).await.unwrap(),
        0
    );
    // A cancelled one never is.
    let soon = chrono::Utc::now() + chrono::Duration::minutes(5);
    let c = create(&app, ADMIN, json!({"title": "Gone", "starts_at": iso(soon), "ends_at": iso(soon + chrono::Duration::hours(1))})).await;
    delete(&app, ADMIN, &format!("/calendar/events/{}", id(&c))).await;
    assert_eq!(
        tradocraft_calendar::send_due_reminders(&db).await.unwrap(),
        0
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn every_occurrence_of_a_series_is_reminded_once(db: PgPool) {
    let app = setup(db.clone()).await;
    english(&db).await;
    // A daily series that started a few days ago, today's occurrence in 10 minutes.
    let today = chrono::Utc::now() + chrono::Duration::minutes(10);
    let first = today - chrono::Duration::days(3);
    let iso =
        |t: chrono::DateTime<chrono::Utc>| t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    create(
        &app,
        ADMIN,
        json!({"title": "Daily", "starts_at": iso(first), "ends_at": iso(first + chrono::Duration::minutes(15)),
               "time_zone": "UTC", "rrule": "FREQ=DAILY"}),
    )
    .await;
    clear_outbox(&db).await;
    assert_eq!(
        tradocraft_calendar::send_due_reminders(&db).await.unwrap(),
        1
    );
    assert_eq!(
        tradocraft_calendar::send_due_reminders(&db).await.unwrap(),
        0
    );
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM calendar.sent_reminders")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(n, 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn due_activities_are_mailed_once_in_one_digest(db: PgPool) {
    let app = setup(db.clone()).await;
    english(&db).await;
    let mut ids = Vec::new();
    // Due a month from now, whenever the test runs.
    let later = (chrono::Utc::now().date_naive() + chrono::Duration::days(30)).to_string();
    for (summary, due) in [
        ("Call Alpha", later.as_str()),
        ("Send quote", later.as_str()),
    ] {
        let (s, a) = post(
            &app,
            ADMIN,
            &format!("/chatter/customer/{ALPHA}/activities"),
            json!({"kind": "call", "summary": summary, "assignee_id": SALES_ID, "due_date": due}),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{a}");
        ids.push(id(&a));
    }
    // Not due yet: nothing. Make them due (yesterday, whatever zone the person is in).
    clear_outbox(&db).await;
    assert_eq!(
        tradocraft_calendar::send_due_reminders(&db).await.unwrap(),
        0
    );
    sqlx::query("UPDATE chatter.activities SET due_date = (now() AT TIME ZONE 'UTC')::date - 1")
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(
        tradocraft_calendar::send_due_reminders(&db).await.unwrap(),
        1
    );
    let mails = outbox(&db).await;
    assert_eq!(mails.len(), 1);
    assert_eq!(mails[0].0, SALES);
    assert_eq!(mails[0].1, "Activity reminder: 2 activities are due");
    assert!(mails[0].2.contains("Call Alpha") && mails[0].2.contains("Send quote"));
    assert!(mails[0].2.contains("Alpha Installaties"), "{}", mails[0].2);
    // Once per activity; a new due date makes it due again; a person can opt out.
    assert_eq!(
        tradocraft_calendar::send_due_reminders(&db).await.unwrap(),
        0
    );
    let (s, _) = patch(
        &app,
        ADMIN,
        &format!("/chatter/activities/{}", ids[0]),
        json!({"due_date": "2020-01-01"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    clear_outbox(&db).await;
    assert_eq!(
        tradocraft_calendar::send_due_reminders(&db).await.unwrap(),
        1
    );
    assert_eq!(
        outbox(&db).await[0].1,
        "Activity reminder: 1 activity is due"
    );
    send(&app, SALES, Method::PUT, "/calendar/settings", Some(json!({"reminder_minutes": 15, "email_notifications": true, "activity_reminders": false}))).await;
    patch(
        &app,
        ADMIN,
        &format!("/chatter/activities/{}", ids[0]),
        json!({"due_date": "2020-01-02"}),
    )
    .await;
    assert_eq!(
        tradocraft_calendar::send_due_reminders(&db).await.unwrap(),
        0
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn review_fixes_privacy_scopes_and_validation(db: PgPool) {
    let app = setup(db.clone()).await;
    // A private meeting linked to a record leaves no trace in the record's chatter.
    let private = create(
        &app,
        SALES,
        meeting(json!({"title": "Salary talk", "visibility": "private",
                       "record_kind": "customer", "record_id": ALPHA})),
    )
    .await;
    let (_, t) = get(&app, ADMIN, &format!("/chatter/customer/{ALPHA}/thread")).await;
    assert!(!t.to_string().contains("meeting_"), "{t}");
    assert_eq!(
        delete(&app, SALES, &format!("/calendar/events/{}", id(&private))).await,
        StatusCode::NO_CONTENT
    );
    let (_, t) = get(&app, ADMIN, &format!("/chatter/customer/{ALPHA}/thread")).await;
    assert!(!t.to_string().contains("meeting_"), "{t}");

    // A mail names the linked record only to colleagues who may read it.
    clear_outbox(&db).await;
    create(
        &app,
        SALES,
        meeting(
            json!({"title": "Site visit", "record_kind": "customer", "record_id": ALPHA,
                       "attendees": [{"user_id": ADMIN_ID}, {"user_id": TOM}]}),
        ),
    )
    .await;
    let mails = outbox(&db).await;
    let to_admin = mails.iter().find(|m| m.0 == ADMIN).unwrap();
    assert!(to_admin.2.contains("Alpha"), "{}", to_admin.2);
    let to_tech = mails.iter().find(|m| m.0 == TECH).unwrap();
    assert!(!to_tech.2.contains("Alpha"), "{}", to_tech.2);

    // A weekly rule must repeat on the weekday of its first meeting (22 March 2027 is a Monday).
    let (s, v) = post(
        &app,
        ADMIN,
        "/calendar/events",
        json!({"title": "Stand-up", "starts_at": "2027-03-22T08:00:00Z", "ends_at": "2027-03-22T08:30:00Z",
               "time_zone": "Europe/Brussels", "rrule": "FREQ=WEEKLY;BYDAY=TU"}),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");

    // A cancelled occurrence cannot be edited back into existence by the "this" scope.
    let series = create(
        &app,
        ADMIN,
        json!({"title": "Stand-up", "starts_at": "2027-03-22T08:00:00Z", "ends_at": "2027-03-22T08:30:00Z",
               "time_zone": "Europe/Brussels", "rrule": "FREQ=WEEKLY;BYDAY=MO"}),
    )
    .await;
    let this = format!(
        "/calendar/events/{}?scope=this&occurrence=2027-03-29T07:00:00Z",
        id(&series)
    );
    assert_eq!(delete(&app, ADMIN, &this).await, StatusCode::NO_CONTENT);
    assert_eq!(
        patch(&app, ADMIN, &this, json!({"title": "Back"})).await.0,
        StatusCode::NOT_FOUND
    );

    // The same client id from two people makes two meetings; from one person, one.
    let a = create(
        &app,
        ADMIN,
        meeting(json!({"client_id": "00000000-0000-7000-8000-00000000c1d1"})),
    )
    .await;
    let b = create(
        &app,
        SALES,
        meeting(json!({"client_id": "00000000-0000-7000-8000-00000000c1d1"})),
    )
    .await;
    assert_ne!(id(&a), id(&b));
    let (s, again) = post(
        &app,
        ADMIN,
        "/calendar/events",
        meeting(json!({"client_id": "00000000-0000-7000-8000-00000000c1d1"})),
    )
    .await;
    assert!(s.is_success(), "{again}");
    assert_eq!(id(&again), id(&a));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn unreadable_activities_do_not_hold_up_the_digest(db: PgPool) {
    let _app = setup(db.clone()).await;
    english(&db).await;
    // The dispatcher reads customers but not orders. More than a batch of older activities on
    // orders comes first; the one on a customer must still be mailed.
    sqlx::query(
        "INSERT INTO chatter.activities
            (id, company_id, record_kind, record_id, kind, summary, assignee_id, due_date, created_by)
         SELECT gen_random_uuid(), (SELECT uc.company_id FROM core.user_companies uc WHERE uc.user_id = u.id LIMIT 1), 'order', gen_random_uuid(), 'todo', 'Order task',
                u.id, (now() AT TIME ZONE 'UTC')::date - 3, $2
         FROM core.users u, generate_series(1, 2001)
         WHERE u.email = $1",
    )
    .bind(DISPATCHER)
    .bind(uuid::Uuid::parse_str(ADMIN_ID).unwrap())
    .execute(&db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO chatter.activities
            (id, company_id, record_kind, record_id, kind, summary, assignee_id, due_date, created_by)
         SELECT gen_random_uuid(), (SELECT uc.company_id FROM core.user_companies uc WHERE uc.user_id = u.id LIMIT 1), 'customer', $2, 'call', 'Call Alpha',
                u.id, (now() AT TIME ZONE 'UTC')::date - 1, $3
         FROM core.users u WHERE u.email = $1",
    )
    .bind(DISPATCHER)
    .bind(uuid::Uuid::parse_str(ALPHA).unwrap())
    .bind(uuid::Uuid::parse_str(ADMIN_ID).unwrap())
    .execute(&db)
    .await
    .unwrap();
    assert_eq!(
        tradocraft_calendar::send_due_reminders(&db).await.unwrap(),
        1
    );
    let mails = outbox(&db).await;
    let mine: Vec<_> = mails.iter().filter(|m| m.0 == DISPATCHER).collect();
    assert_eq!(mine.len(), 1, "{mails:?}");
    assert!(mine[0].2.contains("Call Alpha") && !mine[0].2.contains("Order task"));
    // The order activities stay unclaimed for when the dispatcher may read orders.
    let open: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM chatter.activities WHERE record_kind = 'order' AND reminded_at IS NULL",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(open, 2001);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_moved_start_brings_its_end_along_on_the_night_the_clocks_go_back(db: PgPool) {
    let app = setup(db).await;
    // 31 October 2027, Brussels: 02:15 local happens twice (00:15Z and 01:15Z).
    let series = create(
        &app,
        ADMIN,
        json!({"title": "Night shift", "starts_at": "2027-10-24T00:15:00Z", "ends_at": "2027-10-24T00:45:00Z",
               "time_zone": "Europe/Brussels", "rrule": "FREQ=WEEKLY;BYDAY=SU"}),
    )
    .await;
    let (s, moved) = patch(
        &app,
        ADMIN,
        &format!(
            "/calendar/events/{}?scope=this&occurrence=2027-10-31T00:15:00Z",
            id(&series)
        ),
        json!({"starts_at": "2027-10-31T01:15:00Z"}),
    )
    .await;
    // The old end (00:45Z) would lie before the new start: the end follows the start.
    assert_eq!(s, StatusCode::OK, "{moved}");
    assert_eq!(moved["starts_at"], "2027-10-31T01:15:00Z");
    assert_eq!(moved["ends_at"], "2027-10-31T01:45:00Z");
    // An end given before the start is refused in every scope.
    let (s, _) = patch(
        &app,
        ADMIN,
        &format!("/calendar/events/{}", id(&series)),
        json!({"starts_at": "2027-10-24T02:00:00Z", "ends_at": "2027-10-24T01:00:00Z"}),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

/// A daily series whose meeting of today starts in ten minutes; tomorrow's is moved on its own
/// to `moved_to` after today's. Returns the series' address and today's start.
async fn series_with_a_meeting_moved_to_today(
    app: &axum::Router,
    moved_to: chrono::Duration,
) -> (String, chrono::DateTime<chrono::Utc>) {
    let iso =
        |t: chrono::DateTime<chrono::Utc>| t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let now = chrono::Utc::now() + chrono::Duration::minutes(10);
    let today = now - chrono::Duration::nanoseconds(now.timestamp_subsec_nanos().into());
    let first = today - chrono::Duration::days(3);
    let ev = create(
        app,
        ADMIN,
        json!({"title": "Daily", "starts_at": iso(first), "ends_at": iso(first + chrono::Duration::minutes(15)),
               "time_zone": "UTC", "rrule": "FREQ=DAILY"}),
    )
    .await;
    let uri = format!("/calendar/events/{}", id(&ev));
    let tomorrow = today + chrono::Duration::days(1);
    let at = today + moved_to;
    let (s, v) = patch(
        app,
        ADMIN,
        &format!("{uri}?scope=this&occurrence={}", iso(tomorrow)),
        json!({"title": "Moved", "starts_at": iso(at), "ends_at": iso(at + chrono::Duration::minutes(15))}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    (uri, today)
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn two_meetings_of_a_series_at_the_same_time_are_each_reminded(db: PgPool) {
    let app = setup(db.clone()).await;
    english(&db).await;
    series_with_a_meeting_moved_to_today(&app, chrono::Duration::zero()).await;
    clear_outbox(&db).await;
    assert_eq!(
        tradocraft_calendar::send_due_reminders(&db).await.unwrap(),
        2
    );
    let mut subjects: Vec<String> = outbox(&db).await.into_iter().map(|m| m.1).collect();
    subjects.sort();
    assert_eq!(subjects, ["Reminder: Daily", "Reminder: Moved"]);
    assert_eq!(
        tradocraft_calendar::send_due_reminders(&db).await.unwrap(),
        0
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_meeting_kept_in_place_is_not_reminded_again_when_its_series_changes(db: PgPool) {
    let app = setup(db.clone()).await;
    english(&db).await;
    let iso =
        |t: chrono::DateTime<chrono::Utc>| t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    // Today's meeting and tomorrow's, moved to two minutes after it, are both reminded.
    let (uri, today) =
        series_with_a_meeting_moved_to_today(&app, chrono::Duration::minutes(2)).await;
    clear_outbox(&db).await;
    assert_eq!(
        tradocraft_calendar::send_due_reminders(&db).await.unwrap(),
        2
    );
    let tomorrow = today + chrono::Duration::days(1);
    // The series from tomorrow on is renamed (a new series, the meetings where they were),
    let (s, v) = patch(
        &app,
        ADMIN,
        &format!("{uri}?scope=following&occurrence={}", iso(tomorrow)),
        json!({"title": "Renamed"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(
        tradocraft_calendar::send_due_reminders(&db).await.unwrap(),
        0
    );
    // then dragged an hour later (the moved meeting stays where it was put).
    let split: String =
        sqlx::query_scalar("SELECT id::text FROM calendar.events WHERE title = 'Renamed'")
            .fetch_one(&db)
            .await
            .unwrap();
    let split = format!("/calendar/events/{split}");
    let later = tomorrow + chrono::Duration::hours(1);
    let (s, v) = patch(
        &app,
        ADMIN,
        &format!("{split}?scope=all&occurrence={}", iso(tomorrow)),
        json!({"starts_at": iso(later), "ends_at": iso(later + chrono::Duration::minutes(15))}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(
        tradocraft_calendar::send_due_reminders(&db).await.unwrap(),
        0
    );
    assert_eq!(outbox(&db).await.len(), 2);
    // Its reminder went to its new place in the series and is no longer under the old one,
    // which is now another meeting's.
    let places: Vec<chrono::DateTime<chrono::Utc>> = sqlx::query_scalar(
        "SELECT r.recurrence_id FROM calendar.sent_reminders r
         JOIN calendar.events e ON e.id = r.event_id
         WHERE e.title = 'Renamed' AND r.occurrence_start = $1",
    )
    .bind(today + chrono::Duration::minutes(2))
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(places, [later]);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_meeting_kept_in_place_is_not_reminded_again_when_its_series_is_dragged_from_a_meeting_on(
    db: PgPool,
) {
    let app = setup(db.clone()).await;
    english(&db).await;
    let iso =
        |t: chrono::DateTime<chrono::Utc>| t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let (uri, today) =
        series_with_a_meeting_moved_to_today(&app, chrono::Duration::minutes(2)).await;
    clear_outbox(&db).await;
    assert_eq!(
        tradocraft_calendar::send_due_reminders(&db).await.unwrap(),
        2
    );
    // Dragged an hour later from tomorrow's meeting on (not the series' first, so the series is
    // split): the meeting moved to today goes to the new series and stays where it was put.
    let tomorrow = today + chrono::Duration::days(1);
    let later = tomorrow + chrono::Duration::hours(1);
    let (s, v) = patch(
        &app,
        ADMIN,
        &format!("{uri}?scope=following&occurrence={}", iso(tomorrow)),
        json!({"starts_at": iso(later), "ends_at": iso(later + chrono::Duration::minutes(15))}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let series: i64 = sqlx::query_scalar("SELECT count(*) FROM calendar.events")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(series, 2);
    let moved: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM calendar.exceptions x JOIN calendar.events e ON e.id = x.event_id
         WHERE x.title = 'Moved' AND e.starts_at = $1 AND x.recurrence_id = $1
           AND x.starts_at = $2 AND x.ends_at = $3",
    )
    .bind(later)
    .bind(today + chrono::Duration::minutes(2))
    .bind(today + chrono::Duration::minutes(17))
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(moved, 1);
    assert_eq!(
        tradocraft_calendar::send_due_reminders(&db).await.unwrap(),
        0
    );
    assert_eq!(outbox(&db).await.len(), 2);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_series_waits_for_a_running_reminder_pass_before_it_is_dragged(db: PgPool) {
    let app = setup(db.clone()).await;
    let iso =
        |t: chrono::DateTime<chrono::Utc>| t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let (uri, today) =
        series_with_a_meeting_moved_to_today(&app, chrono::Duration::minutes(2)).await;
    // A reminder pass is under way (it holds the pass's locks until it is done).
    let mut pass = db.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('calendar.reminder_receipts'))")
        .execute(&mut *pass)
        .await
        .unwrap();
    let tomorrow = today + chrono::Duration::days(1);
    let later = tomorrow + chrono::Duration::hours(1);
    let drag = tokio::spawn({
        let app = app.clone();
        let uri = format!("{uri}?scope=following&occurrence={}", iso(tomorrow));
        let body =
            json!({"starts_at": iso(later), "ends_at": iso(later + chrono::Duration::minutes(15))});
        async move { patch(&app, ADMIN, &uri, body).await }
    });
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    assert!(
        !drag.is_finished(),
        "the drag did not wait for the reminder pass"
    );
    // An occurrence changed on its own does not wait.
    let (s, v) = patch(
        &app,
        ADMIN,
        &format!("{uri}?scope=this&occurrence={}", iso(today)),
        json!({"title": "Today"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let version = || async {
        sqlx::query_scalar::<_, chrono::DateTime<chrono::Utc>>(
            "SELECT updated_at FROM calendar.events WHERE id = $1",
        )
        .bind(uuid::Uuid::parse_str(uri.trim_start_matches("/calendar/events/")).unwrap())
        .fetch_one(&db)
        .await
        .unwrap()
    };
    let edited = version().await;
    // The pass read the meetings before the drag: it sends today's two reminders under the
    // series as it was, then is done.
    let series = uuid::Uuid::parse_str(uri.trim_start_matches("/calendar/events/")).unwrap();
    for (place, start) in [
        (today, today),
        (tomorrow, today + chrono::Duration::minutes(2)),
    ] {
        sqlx::query(
            "INSERT INTO calendar.sent_reminders
                 (event_id, user_id, recurrence_id, occurrence_start)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(series)
        .bind(uuid::Uuid::parse_str(ADMIN_ID).unwrap())
        .bind(place)
        .bind(start)
        .execute(&mut *pass)
        .await
        .unwrap();
    }
    pass.commit().await.unwrap();
    let (s, v) = drag.await.unwrap();
    assert_eq!(s, StatusCode::OK, "{v}");
    // The drag began before that edit but is the later change: a calendar sync that wrote the
    // edit still sees it.
    assert!(version().await > edited);
    // The meeting kept at its time went to the new series with its reminder: the next pass sends
    // nothing again.
    clear_outbox(&db).await;
    assert_eq!(
        tradocraft_calendar::send_due_reminders(&db).await.unwrap(),
        0
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_reminder_pass_waits_for_a_series_being_dragged_rather_than_skipping(db: PgPool) {
    let app = setup(db.clone()).await;
    english(&db).await;
    series_with_a_meeting_moved_to_today(&app, chrono::Duration::minutes(2)).await;
    clear_outbox(&db).await;
    // A change of a series is under way (it holds its lock until it is done).
    let mut drag = db.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock_shared(hashtext('calendar.reminder_receipts'))")
        .execute(&mut *drag)
        .await
        .unwrap();
    let pass = tokio::spawn({
        let db = db.clone();
        async move { tradocraft_calendar::send_due_reminders(&db).await.unwrap() }
    });
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    assert!(!pass.is_finished(), "the pass did not wait for the change");
    drag.commit().await.unwrap();
    assert_eq!(pass.await.unwrap(), 2);
}

/// Working hours of the planning, Monday to Friday: `(user or company default, start, end)`.
async fn working_hours(db: &PgPool, rows: &[(Option<&str>, &str, &str)]) {
    for (user, start, end) in rows {
        for weekday in 1..=5i16 {
            sqlx::query(
                "INSERT INTO planning.working_hours (id, company_id, user_id, weekday, start_time, end_time)
                 VALUES ($1, '00000000-0000-7000-8000-000000000001', $2::uuid, $3, $4::time, $5::time)",
            )
            .bind(uuid::Uuid::now_v7())
            .bind(*user)
            .bind(weekday)
            .bind(*start)
            .bind(*end)
            .execute(db)
            .await
            .unwrap();
        }
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn free_busy_tells_the_times_outside_working_hours(db: PgPool) {
    let app = setup(db.clone()).await;
    let q = format!(
        "/calendar/free-busy?users={ADMIN_ID},{SALES_ID}&from=2027-04-06T00:00:00Z&to=2027-04-07T00:00:00Z"
    );
    // No working hours: nobody is outside them.
    let (s, fb) = get(&app, TECH, &q).await;
    assert_eq!(s, StatusCode::OK, "{fb}");
    assert_eq!(fb["users"][0]["outside_hours"], json!([]));
    // The company works 09:00-17:00 in the planning's zone (Brussels, UTC+2 in April); one
    // colleague only the afternoon.
    working_hours(
        &db,
        &[(None, "09:00", "17:00"), (Some(SALES_ID), "13:00", "17:00")],
    )
    .await;
    let (_, fb) = get(&app, TECH, &q).await;
    let outside = |who: &str| {
        let u = fb["users"]
            .as_array()
            .unwrap()
            .iter()
            .find(|u| u["user_id"] == who)
            .unwrap();
        u["outside_hours"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| {
                (
                    b["starts_at"].as_str().unwrap().to_string(),
                    b["ends_at"].as_str().unwrap().to_string(),
                )
            })
            .collect::<Vec<_>>()
    };
    let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
    assert_eq!(
        outside(ADMIN_ID),
        [
            pair("2027-04-06T00:00:00Z", "2027-04-06T07:00:00Z"),
            pair("2027-04-06T15:00:00Z", "2027-04-07T00:00:00Z"),
        ]
    );
    assert_eq!(
        outside(SALES_ID),
        [
            pair("2027-04-06T00:00:00Z", "2027-04-06T11:00:00Z"),
            pair("2027-04-06T15:00:00Z", "2027-04-07T00:00:00Z"),
        ]
    );
    // A Saturday is outside them all day.
    let (_, fb) = get(
        &app,
        TECH,
        &format!("/calendar/free-busy?users={ADMIN_ID}&from=2027-04-10T00:00:00Z&to=2027-04-11T00:00:00Z"),
    )
    .await;
    assert_eq!(
        fb["users"][0]["outside_hours"],
        json!([{"starts_at": "2027-04-10T00:00:00Z", "ends_at": "2027-04-11T00:00:00Z"}])
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn free_times_are_suggested_within_everybodys_working_hours(db: PgPool) {
    let app = setup(db.clone()).await;
    // Without any working hours, Monday to Friday 08:00-17:00 in Brussels is assumed, as the
    // planning does; Saturday 10 April is skipped.
    let (s, v) = get(
        &app,
        SALES,
        &format!("/calendar/suggestions?users={ADMIN_ID}&from=2027-04-09T00:00:00Z&to=2027-04-13T00:00:00Z&duration_minutes=540"),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(
        v["slots"],
        json!([
            {"starts_at": "2027-04-09T06:00:00Z", "ends_at": "2027-04-09T15:00:00Z"},
            {"starts_at": "2027-04-12T06:00:00Z", "ends_at": "2027-04-12T15:00:00Z"},
        ])
    );
    working_hours(
        &db,
        &[(None, "09:00", "17:00"), (Some(SALES_ID), "13:00", "17:00")],
    )
    .await;
    // The colleague has a meeting 14:00-15:00 in Brussels.
    let busy = create(
        &app,
        ADMIN,
        meeting(json!({"title": "Busy", "starts_at": "2027-04-06T12:00:00Z",
                       "ends_at": "2027-04-06T13:00:00Z", "attendees": [{"user_id": SALES_ID}]})),
    )
    .await;
    let base = format!(
        "/calendar/suggestions?users={ADMIN_ID},{SALES_ID}&from=2027-04-06T00:00:00Z&to=2027-04-07T00:00:00Z"
    );
    let starts = |v: &Value| {
        v["slots"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["starts_at"].as_str().unwrap().to_string())
            .collect::<Vec<_>>()
    };
    let (s, v) = get(&app, SALES, &format!("{base}&duration_minutes=60")).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    // 13:00-14:00 and 15:00-17:00 in Brussels are left.
    assert_eq!(
        starts(&v),
        [
            "2027-04-06T11:00:00Z",
            "2027-04-06T13:00:00Z",
            "2027-04-06T14:00:00Z"
        ]
    );
    assert_eq!(v["slots"][0]["ends_at"], "2027-04-06T12:00:00Z");
    // A meeting being moved does not stand in its own way; any time of day, and fewer.
    let (_, v) = get(
        &app,
        SALES,
        &format!("{base}&duration_minutes=90&exclude_event={}", id(&busy)),
    )
    .await;
    assert_eq!(starts(&v), ["2027-04-06T11:00:00Z", "2027-04-06T12:30:00Z"]);
    let (_, v) = get(
        &app,
        SALES,
        &format!("{base}&duration_minutes=45&any_time=true&limit=2"),
    )
    .await;
    assert_eq!(starts(&v), ["2027-04-06T00:00:00Z", "2027-04-06T00:45:00Z"]);
    // Nothing fits.
    let (_, v) = get(&app, SALES, &format!("{base}&duration_minutes=300")).await;
    assert_eq!(v["slots"], json!([]));
    for bad in ["duration_minutes=0", "duration_minutes=60&limit=21"] {
        let (s, _) = get(&app, SALES, &format!("{base}&{bad}")).await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{bad}");
    }
}

/// Adds a room (as the administrator) and gives its id.
async fn room(app: &axum::Router, name: &str) -> String {
    let (s, v) = post(
        app,
        ADMIN,
        "/calendar/resources",
        json!({"name": name, "capacity": 8}),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    id(&v)
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn administrators_keep_the_rooms_and_resources_everybody_can_book(db: PgPool) {
    let app = setup(db.clone()).await;
    let (s, v) = post(
        &app,
        ADMIN,
        "/calendar/resources",
        json!({"name": "  Board room ", "capacity": 12, "description": "Second floor"}),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["name"], "Board room");
    assert_eq!(v["kind"], "room");
    assert_eq!(v["capacity"], 12);
    let board = id(&v);
    let (s, v) = post(
        &app,
        ADMIN,
        "/calendar/resources",
        json!({"name": "Van", "kind": "vehicle"}),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let van = id(&v);
    // Only administrators add or change them.
    let (s, _) = post(&app, MANAGER, "/calendar/resources", json!({"name": "X"})).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = patch(
        &app,
        MANAGER,
        &format!("/calendar/resources/{van}"),
        json!({"name": "Car"}),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    // A name is taken once among the active ones, whatever its case.
    let (s, v) = post(
        &app,
        ADMIN,
        "/calendar/resources",
        json!({"name": "board ROOM"}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{v}");
    assert_eq!(v["code"], "resource_name_taken");
    for bad in [
        json!({"name": " "}),
        json!({"name": "Hall", "capacity": 0}),
        json!({"name": "Hall", "kind": "boat"}),
        json!({"name": "x".repeat(101)}),
    ] {
        let (s, _) = post(&app, ADMIN, "/calendar/resources", bad.clone()).await;
        assert!(
            s.is_client_error() && s != StatusCode::CONFLICT,
            "{bad}: {s}"
        );
    }
    // Everybody with the calendar reads the list; an inactive one only on request.
    let (s, list) = get(&app, SALES, "/calendar/resources").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(list.as_array().unwrap().len(), 2);
    assert_eq!(list[0]["name"], "Board room");
    let (s, v) = patch(
        &app,
        ADMIN,
        &format!("/calendar/resources/{board}"),
        json!({"active": false, "clear_capacity": true}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["active"], false);
    assert!(v["capacity"].is_null());
    let (_, list) = get(&app, SALES, "/calendar/resources").await;
    assert_eq!(list.as_array().unwrap().len(), 1);
    let (_, list) = get(&app, SALES, "/calendar/resources?include_inactive=true").await;
    assert_eq!(list.as_array().unwrap().len(), 2);
    // Its name is free again.
    let (s, _) = post(
        &app,
        ADMIN,
        "/calendar/resources",
        json!({"name": "Board room"}),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let (s, _) = patch(
        &app,
        ADMIN,
        "/calendar/resources/00000000-0000-7000-8000-999999999999",
        json!({"name": "Ghost"}),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_room_is_booked_by_one_meeting_at_a_time(db: PgPool) {
    let app = setup(db.clone()).await;
    let board = room(&app, "Board room").await;
    let small = room(&app, "Small room").await;
    let first = create(&app, ADMIN, meeting(json!({"resource_ids": [board]}))).await;
    assert_eq!(
        first["resources"],
        json!([{"id": board, "name": "Board room", "kind": "room"}])
    );
    // Another meeting that overlaps is refused, by anybody; one that only touches is fine.
    let (s, v) = post(
        &app,
        MANAGER,
        "/calendar/events",
        meeting(
            json!({"starts_at": "2027-04-06T08:30:00Z", "ends_at": "2027-04-06T09:30:00Z",
                       "resource_ids": [small, board]}),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{v}");
    assert_eq!(v["code"], "resource_booked");
    assert!(v["message"].as_str().unwrap().contains("Board room"), "{v}");
    let second = create(
        &app,
        MANAGER,
        meeting(
            json!({"starts_at": "2027-04-06T09:00:00Z", "ends_at": "2027-04-06T10:00:00Z",
                       "resource_ids": [board]}),
        ),
    )
    .await;
    let uri = format!("/calendar/events/{}", id(&second));
    // Moving it onto the first one, or booking the room again by a change, is refused too.
    let (s, _) = patch(
        &app,
        MANAGER,
        &uri,
        json!({"starts_at": "2027-04-06T08:45:00Z", "ends_at": "2027-04-06T09:45:00Z"}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    let other = create(
        &app,
        SALES,
        meeting(json!({"starts_at": "2027-04-06T08:15:00Z", "ends_at": "2027-04-06T08:45:00Z"})),
    )
    .await;
    let (s, _) = patch(
        &app,
        SALES,
        &format!("/calendar/events/{}", id(&other)),
        json!({"resource_ids": [board]}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    // Once the first meeting gives the room up, it can be had.
    let (s, v) = patch(
        &app,
        ADMIN,
        &format!("/calendar/events/{}", id(&first)),
        json!({"resource_ids": [small]}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["resources"][0]["name"], "Small room");
    let (s, v) = patch(
        &app,
        SALES,
        &format!("/calendar/events/{}", id(&other)),
        json!({"resource_ids": [board]}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    // A cancelled meeting frees its room.
    assert_eq!(
        delete(&app, SALES, &format!("/calendar/events/{}", id(&other))).await,
        StatusCode::NO_CONTENT
    );
    let (s, _) = patch(
        &app,
        MANAGER,
        &uri,
        json!({"starts_at": "2027-04-06T08:00:00Z", "ends_at": "2027-04-06T09:00:00Z"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    // An inactive room stays on the meetings that have it, but is not booked again; an unknown
    // one is refused.
    patch(
        &app,
        ADMIN,
        &format!("/calendar/resources/{board}"),
        json!({"active": false}),
    )
    .await;
    let (s, v) = patch(
        &app,
        MANAGER,
        &uri,
        json!({"title": "Moved", "resource_ids": [board]}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["resources"][0]["id"], board.as_str());
    for ids in [
        json!([board]),
        json!(["00000000-0000-7000-8000-999999999999"]),
    ] {
        let (s, _) = post(
            &app,
            ADMIN,
            "/calendar/events",
            meeting(
                json!({"starts_at": "2027-05-06T08:00:00Z", "ends_at": "2027-05-06T09:00:00Z",
                           "resource_ids": ids}),
            ),
        )
        .await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    }
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_series_books_its_room_every_time_and_rooms_count_in_free_busy_and_free_times(
    db: PgPool,
) {
    let app = setup(db.clone()).await;
    let board = room(&app, "Board room").await;
    // Every Tuesday 10:00-11:00 in Brussels, from 6 April.
    let series = create(
        &app,
        ADMIN,
        meeting(json!({"rrule": "FREQ=WEEKLY;BYDAY=TU", "resource_ids": [board]})),
    )
    .await;
    let uri = format!("/calendar/events/{}", id(&series));
    // A meeting three weeks on, at the same time, finds the room taken.
    let later = meeting(
        json!({"starts_at": "2027-04-27T08:30:00Z", "ends_at": "2027-04-27T09:30:00Z",
                               "resource_ids": [board]}),
    );
    let (s, v) = post(&app, MANAGER, "/calendar/events", later.clone()).await;
    assert_eq!(s, StatusCode::CONFLICT, "{v}");
    assert!(
        v["message"].as_str().unwrap().contains("2027-04-27 10:30"),
        "{v}"
    );
    // Not once that occurrence is cancelled.
    assert_eq!(
        delete(
            &app,
            ADMIN,
            &format!("{uri}?scope=this&occurrence=2027-04-27T08:00:00Z")
        )
        .await,
        StatusCode::NO_CONTENT
    );
    let (s, v) = post(&app, MANAGER, "/calendar/events", later).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    // Moving another occurrence onto that meeting is refused.
    let (s, _) = patch(
        &app,
        ADMIN,
        &format!("{uri}?scope=this&occurrence=2027-04-20T08:00:00Z"),
        json!({"starts_at": "2027-04-27T09:00:00Z", "ends_at": "2027-04-27T10:00:00Z"}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    // The later meetings, split off, keep the room.
    let (s, v) = patch(
        &app,
        ADMIN,
        &format!("{uri}?scope=following&occurrence=2027-05-04T08:00:00Z"),
        json!({"title": "Review (new)"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["resources"][0]["id"], board.as_str());

    // Free/busy tells when the room is booked, merged; a meeting being edited is left out.
    let q = format!(
        "/calendar/free-busy?resources={board}&from=2027-04-26T00:00:00Z&to=2027-05-05T00:00:00Z"
    );
    let (s, fb) = get(&app, SALES, &q).await;
    assert_eq!(s, StatusCode::OK, "{fb}");
    assert_eq!(fb["resources"][0]["name"], "Board room");
    assert_eq!(
        fb["resources"][0]["busy"],
        json!([
            {"starts_at": "2027-04-27T08:30:00Z", "ends_at": "2027-04-27T09:30:00Z"},
            {"starts_at": "2027-05-04T08:00:00Z", "ends_at": "2027-05-04T09:00:00Z"},
        ])
    );
    let (s, _) = get(
        &app,
        SALES,
        "/calendar/free-busy?resources=00000000-0000-7000-8000-999999999999&from=2027-04-26T00:00:00Z&to=2027-04-27T00:00:00Z",
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    // Free times keep clear of the room's bookings.
    let (s, v) = get(
        &app,
        SALES,
        &format!("/calendar/suggestions?users={SALES_ID}&resources={board}&from=2027-05-04T07:00:00Z&to=2027-05-04T10:00:00Z&duration_minutes=60&any_time=true"),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(
        v["slots"],
        json!([
            {"starts_at": "2027-05-04T07:00:00Z", "ends_at": "2027-05-04T08:00:00Z"},
            {"starts_at": "2027-05-04T09:00:00Z", "ends_at": "2027-05-04T10:00:00Z"},
        ])
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_frequent_series_is_checked_over_its_whole_year(db: PgPool) {
    let app = setup(db.clone()).await;
    let board = room(&app, "Board room").await;
    create(
        &app,
        ADMIN,
        meeting(
            json!({"starts_at": "2027-06-05T08:00:00Z", "ends_at": "2027-06-05T09:00:00Z",
                       "resource_ids": [board]}),
        ),
    )
    .await;
    // Hourly from April 6: the meeting of June 5 lies past the first thousand occurrences.
    let (s, v) = post(
        &app,
        MANAGER,
        "/calendar/events",
        meeting(
            json!({"starts_at": "2027-04-06T08:00:00Z", "ends_at": "2027-04-06T08:05:00Z",
                       "rrule": "FREQ=HOURLY", "resource_ids": [board]}),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{v}");
    assert_eq!(v["code"], "resource_booked");
    assert!(v["message"].as_str().unwrap().contains("2027-06-05"), "{v}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_series_too_dense_to_check_does_not_book_a_room(db: PgPool) {
    let app = setup(db.clone()).await;
    let board = room(&app, "Board room").await;
    create(
        &app,
        ADMIN,
        meeting(
            json!({"starts_at": "2027-06-05T08:00:00Z", "ends_at": "2027-06-05T09:00:00Z",
                       "resource_ids": [board]}),
        ),
    )
    .await;
    // Every minute, a day long each: more than a thousand occurrences run at any moment, so the
    // check cannot get through the series. It is refused rather than booked unchecked.
    let (s, v) = post(
        &app,
        MANAGER,
        "/calendar/events",
        meeting(
            json!({"starts_at": "2027-04-06T08:00:00Z", "ends_at": "2027-04-07T08:00:00Z",
                       "rrule": "FREQ=MINUTELY", "resource_ids": [board]}),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert!(v["message"].as_str().unwrap().contains("too often"), "{v}");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_series_with_moved_occurrences_is_checked_over_its_whole_year(db: PgPool) {
    let app = setup(db.clone()).await;
    let board = room(&app, "Board room").await;
    create(
        &app,
        ADMIN,
        meeting(
            json!({"starts_at": "2027-08-02T08:00:00Z", "ends_at": "2027-08-02T09:00:00Z",
                       "resource_ids": [board]}),
        ),
    )
    .await;
    let series = create(
        &app,
        MANAGER,
        meeting(
            json!({"starts_at": "2027-04-06T08:00:00Z", "ends_at": "2027-04-06T08:05:00Z",
                       "rrule": "FREQ=HOURLY"}),
        ),
    )
    .await;
    // More than a thousand early occurrences cancelled and a late one moved: an expansion cut
    // short (it reads two thousand starts, to late June) then ends on the moved occurrence, far
    // past the starts it read, and the booking of August lies in between.
    let event_id: uuid::Uuid = id(&series).parse().unwrap();
    let start: chrono::DateTime<chrono::Utc> = "2027-04-06T08:00:00Z".parse().unwrap();
    sqlx::query(
        "INSERT INTO calendar.exceptions (id, event_id, recurrence_id, cancelled)
         SELECT gen_random_uuid(), $1, $2 + make_interval(hours => h), true
         FROM generate_series(0, 1009) h",
    )
    .bind(event_id)
    .bind(start)
    .execute(&db)
    .await
    .unwrap();
    let moved: chrono::DateTime<chrono::Utc> = "2027-12-01T08:00:00Z".parse().unwrap();
    sqlx::query(
        "INSERT INTO calendar.exceptions (id, event_id, recurrence_id, starts_at, ends_at)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(uuid::Uuid::now_v7())
    .bind(event_id)
    .bind(moved)
    .bind(moved + chrono::Duration::minutes(30))
    .bind(moved + chrono::Duration::minutes(35))
    .execute(&db)
    .await
    .unwrap();
    let (s, v) = patch(
        &app,
        MANAGER,
        &format!("/calendar/events/{event_id}?scope=all"),
        json!({"resource_ids": [board]}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{v}");
    assert!(v["message"].as_str().unwrap().contains("2027-08-02"), "{v}");
}
