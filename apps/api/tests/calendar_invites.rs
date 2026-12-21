//! Calendar invitations by e-mail, answers read from the inbox and the feed (ADR 0126).

mod common;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use common::{call, call_raw, setup};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

const ADMIN: &str = "admin@example.com";
const SALES: &str = "sales@example.com";
const SALES_ID: &str = "00000000-0000-7000-8000-000000000102";
const MANAGER: &str = "manager@example.com";
const MANAGER_ID: &str = "00000000-0000-7000-8000-000000000104";
const COMPANY: &str = "00000000-0000-7000-8000-000000000001";
const ALPHA: &str = "00000000-0000-7000-8000-000000000401";
const JAN: &str = "00000000-0000-7000-8000-000000000601"; // contact of Alpha
const JAN_MAIL: &str = "jan.peeters@alpha.example";
const GUEST: &str = "guest@free.example";

async fn send(
    app: &axum::Router,
    user: &str,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    call(app, user, method, &format!("/api/v1{uri}"), body).await
}

/// A one-off meeting 2027-04-06 10:00-11:00 Brussels, merged with `extra`.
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
    let (s, v) = send(app, user, Method::POST, "/calendar/events", Some(body)).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    v
}

fn id(v: &Value) -> String {
    v["id"].as_str().unwrap().to_string()
}

#[derive(Debug, Clone, sqlx::FromRow)]
struct Mail {
    to_address: String,
    subject: String,
    body: String,
    calendar_part: Option<String>,
    calendar_method: Option<String>,
}

async fn outbox(db: &PgPool) -> Vec<Mail> {
    sqlx::query_as(
        "SELECT to_address, subject, body, calendar_part, calendar_method
         FROM core.mail_outbox ORDER BY created_at, id",
    )
    .fetch_all(db)
    .await
    .unwrap()
}

fn to<'a>(mails: &'a [Mail], address: &str) -> Vec<&'a Mail> {
    mails.iter().filter(|m| m.to_address == address).collect()
}

async fn clear_outbox(db: &PgPool) {
    sqlx::query("DELETE FROM core.mail_outbox")
        .execute(db)
        .await
        .unwrap();
}

/// The unfolded calendar text of a mail.
fn ics(m: &Mail) -> String {
    m.calendar_part
        .as_deref()
        .unwrap_or_else(|| panic!("no calendar part in {m:?}"))
        .replace("\r\n ", "")
}

/// The lines of the events (not of the time zones) that hold `key`.
fn line<'a>(ics: &'a str, key: &str) -> Vec<&'a str> {
    let events = ics.find("BEGIN:VEVENT").map_or("", |i| &ics[i..]);
    events
        .lines()
        .filter(|l| {
            l.strip_prefix(key)
                .is_some_and(|r| r.starts_with(':') || r.starts_with(';'))
        })
        .collect()
}

async fn sender(db: &PgPool) -> String {
    let mut conn = db.acquire().await.unwrap();
    tradocraft_core::mail::system_sender(&mut conn, Uuid::parse_str(COMPANY).unwrap())
        .await
        .unwrap()
        .unwrap()
}

async fn set_contact_language(db: &PgPool, language: &str) {
    sqlx::query("UPDATE crm.contacts SET language = $2 WHERE id = $1")
        .bind(Uuid::parse_str(JAN).unwrap())
        .bind(language)
        .execute(db)
        .await
        .unwrap();
}

async fn english_colleagues(db: &PgPool) {
    sqlx::query("UPDATE core.users SET language = 'en'")
        .execute(db)
        .await
        .unwrap();
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn contacts_and_outside_addresses_get_an_invitation_and_a_cancellation(db: PgPool) {
    let app = setup(db.clone()).await;
    english_colleagues(&db).await;
    set_contact_language(&db, "fr").await;
    let ev = create(
        &app,
        ADMIN,
        meeting(json!({
            "location": "Room 1",
            "attendees": [
                {"contact_id": JAN},
                {"email": GUEST, "role": "optional"},
                {"user_id": SALES_ID}
            ]
        })),
    )
    .await;
    let uid = format!("{}@tradocraft", id(&ev));
    let mails = outbox(&db).await;
    // The colleague keeps the plain notice (invite_mails is off until they switch it on).
    let colleague = to(&mails, SALES);
    assert_eq!(colleague.len(), 1);
    assert!(colleague[0].calendar_part.is_none());
    assert_eq!(colleague[0].subject, "Invitation: Review");

    // The contact, in the contact's own language, with the file.
    let jan = to(&mails, JAN_MAIL);
    assert_eq!(jan.len(), 1, "{mails:?}");
    let jan = jan[0];
    assert_eq!(jan.calendar_method.as_deref(), Some("REQUEST"));
    assert_eq!(jan.subject, "Invitation : Review");
    assert!(jan.body.contains("Lieu: Room 1"), "{}", jan.body);
    assert!(jan.body.contains("invite.ics"));
    let file = ics(jan);
    assert!(file.contains("METHOD:REQUEST"), "{file}");
    assert_eq!(line(&file, "UID"), [format!("UID:{uid}").as_str()]);
    assert_eq!(line(&file, "SEQUENCE"), ["SEQUENCE:0"]);
    assert_eq!(
        line(&file, "DTSTART"),
        ["DTSTART;TZID=Europe/Brussels:20270406T100000"]
    );
    assert!(file.contains("BEGIN:VTIMEZONE\r\nTZID:Europe/Brussels"));
    // Answers come back to the company's sending address; the organizer's name is shown.
    assert_eq!(
        line(&file, "ORGANIZER"),
        [format!("ORGANIZER;CN=Admin User:mailto:{}", sender(&db).await).as_str()]
    );
    let attendees = line(&file, "ATTENDEE");
    assert_eq!(attendees.len(), 3, "{file}");
    assert!(attendees.contains(
        &"ATTENDEE;CN=Jan Peeters;CUTYPE=INDIVIDUAL;PARTSTAT=NEEDS-ACTION;ROLE=REQ-PARTICIPANT;RSVP=TRUE:mailto:jan.peeters@alpha.example"
    ), "{attendees:?}");
    assert!(attendees.contains(
        &"ATTENDEE;CUTYPE=INDIVIDUAL;PARTSTAT=NEEDS-ACTION;ROLE=OPT-PARTICIPANT;RSVP=TRUE:mailto:guest@free.example"
    ), "{attendees:?}");
    // The free address is written to in the company's language (Dutch in the seed).
    let guest = to(&mails, GUEST);
    assert_eq!(guest.len(), 1);
    assert_eq!(guest[0].subject, "Uitnodiging: Review");
    // The organizer gets nothing.
    assert!(to(&mails, ADMIN).is_empty());

    // A new place: an update with a higher SEQUENCE to everybody outside.
    clear_outbox(&db).await;
    let uri = format!("/calendar/events/{}", id(&ev));
    let (s, _) = send(
        &app,
        ADMIN,
        Method::PATCH,
        &uri,
        Some(json!({"location": "Room 2"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let mails = outbox(&db).await;
    let jan = to(&mails, JAN_MAIL);
    assert_eq!(jan.len(), 1);
    assert_eq!(jan[0].subject, "Modifié : Review");
    let file = ics(jan[0]);
    assert_eq!(line(&file, "SEQUENCE"), ["SEQUENCE:1"]);
    assert_eq!(line(&file, "LOCATION"), ["LOCATION:Room 2"]);
    assert_eq!(to(&mails, GUEST).len(), 1);
    // A change of the description alone sends nothing.
    clear_outbox(&db).await;
    send(
        &app,
        ADMIN,
        Method::PATCH,
        &uri,
        Some(json!({"description": "Agenda"})),
    )
    .await;
    assert!(outbox(&db).await.is_empty());

    // Taking the guest off the list cancels it for the guest only, naming the guest.
    let (s, _) = send(
        &app,
        ADMIN,
        Method::PATCH,
        &uri,
        Some(json!({"attendees": [{"contact_id": JAN}, {"user_id": SALES_ID}]})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let mails = outbox(&db).await;
    assert!(to(&mails, JAN_MAIL).is_empty(), "{mails:?}");
    let guest = to(&mails, GUEST);
    assert_eq!(guest.len(), 1);
    assert_eq!(guest[0].calendar_method.as_deref(), Some("CANCEL"));
    assert_eq!(guest[0].subject, "Geannuleerd: Review");
    let file = ics(guest[0]);
    assert!(file.contains("METHOD:CANCEL"));
    assert_eq!(line(&file, "ATTENDEE").len(), 1);
    assert!(line(&file, "ATTENDEE")[0].ends_with(":mailto:guest@free.example"));
    // A higher SEQUENCE than the guest's last invitation, or the calendar would ignore it.
    assert_eq!(line(&file, "SEQUENCE"), ["SEQUENCE:2"]);

    // Cancelling the meeting sends CANCEL to who is still invited.
    clear_outbox(&db).await;
    let (s, _) = send(&app, ADMIN, Method::DELETE, &uri, None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let mails = outbox(&db).await;
    let jan = to(&mails, JAN_MAIL);
    assert_eq!(jan.len(), 1, "{mails:?}");
    assert_eq!(jan[0].calendar_method.as_deref(), Some("CANCEL"));
    assert_eq!(jan[0].subject, "Annulé : Review");
    let file = ics(jan[0]);
    assert!(file.contains("METHOD:CANCEL"));
    assert_eq!(line(&file, "STATUS"), ["STATUS:CANCELLED"]);
    assert_eq!(line(&file, "UID"), [format!("UID:{uid}").as_str()]);
    let sequence: i32 = sqlx::query_scalar("SELECT sequence FROM calendar.events WHERE uid = $1")
        .bind(&uid)
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(
        line(&file, "SEQUENCE"),
        [format!("SEQUENCE:{sequence}").as_str()]
    );
    assert!(to(&mails, GUEST).is_empty());
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_colleague_who_asks_for_them_gets_invitations_instead_of_notices(db: PgPool) {
    let app = setup(db.clone()).await;
    english_colleagues(&db).await;
    let (s, v) = send(&app, SALES, Method::GET, "/calendar/settings", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["invite_mails"], false);
    let (s, v) = send(
        &app,
        SALES,
        Method::PUT,
        "/calendar/settings",
        Some(json!({"email_notifications": true, "activity_reminders": true, "reminder_minutes": 15, "invite_mails": true})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["invite_mails"], true);
    // A client that does not know the switch keeps it as it is.
    let (_, v) = send(
        &app,
        SALES,
        Method::PUT,
        "/calendar/settings",
        Some(json!({"email_notifications": true, "activity_reminders": true, "reminder_minutes": 10})),
    )
    .await;
    assert_eq!(v["invite_mails"], true);
    create(
        &app,
        ADMIN,
        meeting(json!({"attendees": [{"user_id": SALES_ID}, {"user_id": MANAGER_ID}]})),
    )
    .await;
    let mails = outbox(&db).await;
    let sales = to(&mails, SALES);
    assert_eq!(sales.len(), 1, "{mails:?}");
    assert_eq!(sales[0].calendar_method.as_deref(), Some("REQUEST"));
    assert!(ics(sales[0]).contains("mailto:sales@example.com"));
    // A colleague's invitation still says how to switch the mail off.
    assert!(sales[0].body.contains("calendar settings"));
    let manager = to(&mails, MANAGER);
    assert_eq!(manager.len(), 1);
    assert!(manager[0].calendar_part.is_none());
    // Switching the mail off stops the invitations too.
    send(
        &app,
        SALES,
        Method::PUT,
        "/calendar/settings",
        Some(json!({"email_notifications": false, "activity_reminders": true, "reminder_minutes": 10, "invite_mails": true})),
    )
    .await;
    clear_outbox(&db).await;
    create(
        &app,
        ADMIN,
        meeting(json!({"attendees": [{"user_id": SALES_ID}]})),
    )
    .await;
    assert!(to(&outbox(&db).await, SALES).is_empty());
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn occurrences_of_a_series_are_moved_and_cancelled_in_the_file(db: PgPool) {
    let app = setup(db.clone()).await;
    let ev = create(
        &app,
        ADMIN,
        meeting(json!({
            "rrule": "FREQ=WEEKLY;BYDAY=TU;COUNT=6",
            "attendees": [{"email": GUEST}]
        })),
    )
    .await;
    let mails = outbox(&db).await;
    let file = ics(to(&mails, GUEST)[0]);
    assert_eq!(line(&file, "RRULE"), ["RRULE:FREQ=WEEKLY;BYDAY=TU;COUNT=6"]);
    let uri = format!("/calendar/events/{}", id(&ev));

    // Move the second occurrence: the whole series goes out with the moved one as its own VEVENT.
    clear_outbox(&db).await;
    let (s, v) = send(
        &app,
        ADMIN,
        Method::PATCH,
        &format!("{uri}?scope=this&occurrence=2027-04-13T08:00:00Z"),
        Some(json!({"starts_at": "2027-04-13T12:00:00Z", "ends_at": "2027-04-13T13:00:00Z"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let mails = outbox(&db).await;
    let file = ics(to(&mails, GUEST)[0]);
    assert_eq!(file.matches("BEGIN:VEVENT").count(), 2, "{file}");
    assert_eq!(
        line(&file, "RECURRENCE-ID"),
        ["RECURRENCE-ID;TZID=Europe/Brussels:20270413T100000"]
    );
    assert!(line(&file, "DTSTART").contains(&"DTSTART;TZID=Europe/Brussels:20270413T140000"));

    // Cancel the third: a CANCEL for that occurrence only.
    clear_outbox(&db).await;
    let (s, _) = send(
        &app,
        ADMIN,
        Method::DELETE,
        &format!("{uri}?scope=this&occurrence=2027-04-20T08:00:00Z"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let mails = outbox(&db).await;
    let guest = to(&mails, GUEST);
    assert_eq!(guest.len(), 1);
    assert_eq!(guest[0].calendar_method.as_deref(), Some("CANCEL"));
    let file = ics(guest[0]);
    assert_eq!(
        line(&file, "RECURRENCE-ID"),
        ["RECURRENCE-ID;TZID=Europe/Brussels:20270420T100000"]
    );
    assert!(line(&file, "RRULE").is_empty());

    // The next full update lists the cancelled one as an EXDATE.
    clear_outbox(&db).await;
    send(
        &app,
        ADMIN,
        Method::PATCH,
        &uri,
        Some(json!({"location": "Room 9"})),
    )
    .await;
    let file = ics(to(&outbox(&db).await, GUEST)[0]);
    assert_eq!(
        line(&file, "EXDATE"),
        ["EXDATE;TZID=Europe/Brussels:20270420T100000"]
    );

    // This and the following: the old series ends, the new one (its own UID) is invited.
    clear_outbox(&db).await;
    let (s, v) = send(
        &app,
        ADMIN,
        Method::PATCH,
        &format!("{uri}?scope=following&occurrence=2027-04-27T08:00:00Z"),
        Some(json!({"title": "Review (new)"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let mails = outbox(&db).await;
    let guest = to(&mails, GUEST);
    assert_eq!(guest.len(), 2, "{mails:?}");
    let old = ics(guest[0]);
    assert!(line(&old, "RRULE")[0].contains("UNTIL="), "{old}");
    let new = ics(guest[1]);
    assert_eq!(
        line(&new, "UID"),
        [format!("UID:{}@tradocraft", id(&v)).as_str()]
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn all_day_meetings_are_sent_as_dates(db: PgPool) {
    let app = setup(db.clone()).await;
    create(
        &app,
        ADMIN,
        json!({"title": "Fair", "all_day": true, "start_date": "2027-04-06", "end_date": "2027-04-07",
               "time_zone": "Europe/Brussels", "attendees": [{"email": GUEST}]}),
    )
    .await;
    let file = ics(to(&outbox(&db).await, GUEST)[0]);
    assert_eq!(line(&file, "DTSTART"), ["DTSTART;VALUE=DATE:20270406"]);
    assert_eq!(line(&file, "DTEND"), ["DTEND;VALUE=DATE:20270408"]);
    assert!(!file.contains("VTIMEZONE"));
}

// ---------------------------------------------------------------------------------------------
// Answers
// ---------------------------------------------------------------------------------------------

/// [`reply_mail`] written at another time (DTSTAMP, `YYYYMMDDTHHMMSSZ`).
fn reply_mail_stamped(
    from: &str,
    uid: &str,
    partstat: &str,
    sequence: i32,
    attendee: &str,
    stamp: &str,
) -> Vec<u8> {
    String::from_utf8(reply_mail(from, uid, partstat, sequence, attendee))
        .unwrap()
        .replace("DTSTAMP:20261201T080000Z", &format!("DTSTAMP:{stamp}"))
        .into_bytes()
}

/// An answer by mail, written (DTSTAMP) on 1 December 2026 at 08:00 UTC.
fn reply_mail(from: &str, uid: &str, partstat: &str, sequence: i32, attendee: &str) -> Vec<u8> {
    let ics = format!(
        "BEGIN:VCALENDAR\r\nPRODID:-//Google Inc//Google Calendar 70.9054//EN\r\nVERSION:2.0\r\n\
METHOD:REPLY\r\nBEGIN:VEVENT\r\nDTSTART:20270406T080000Z\r\nDTEND:20270406T090000Z\r\n\
DTSTAMP:20261201T080000Z\r\nORGANIZER;CN=Admin User:mailto:sales@example.com\r\nUID:{uid}\r\n\
ATTENDEE;CUTYPE=INDIVIDUAL;ROLE=REQ-PARTICIPANT;PARTSTAT={partstat};CN=Jan:mailto:{attendee}\r\n\
SEQUENCE:{sequence}\r\nSTATUS:CONFIRMED\r\nSUMMARY:Review\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    );
    format!(
        "From: Jan <{from}>\r\nTo: sales@example.com\r\nSubject: Accepted: Review\r\n\
Message-ID: <{}@alpha.example>\r\nMIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=\"m\"\r\n\r\n--m\r\n\
Content-Type: multipart/alternative; boundary=\"a\"\r\n\r\n--a\r\n\
Content-Type: text/plain; charset=utf-8\r\n\r\nJan has accepted this invitation.\r\n--a\r\n\
Content-Type: text/calendar; charset=UTF-8; method=REPLY\r\n\r\n{ics}--a--\r\n--m\r\n\
Content-Type: application/ics; name=\"invite.ics\"\r\n\
Content-Disposition: attachment; filename=\"invite.ics\"\r\n\r\n{ics}--m--\r\n",
        Uuid::new_v4()
    )
    .into_bytes()
}

/// Takes `raw` in as the worker does with mail fetched from the server (an uploaded file
/// records no answers): `ticket_id` and `calendar_reply` as the import endpoint names them.
async fn import(db: &PgPool, raw: Vec<u8>) -> Value {
    use tradocraft_helpdesk::ingest::{self, Ingested};
    let blobs = tradocraft_core::BlobStore::temp_for_tests();
    match ingest::ingest(db, &blobs, Uuid::parse_str(COMPANY).unwrap(), &raw)
        .await
        .unwrap()
    {
        Ingested::Ticket(t) => json!({"ticket_id": t.ticket_id, "calendar_reply": false}),
        Ingested::CalendarReply(_) => json!({"ticket_id": null, "calendar_reply": true}),
    }
}

async fn tickets(db: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM helpdesk.tickets")
        .fetch_one(db)
        .await
        .unwrap()
}

async fn answer(db: &PgPool, event: &str) -> (String, bool) {
    sqlx::query_as(
        "SELECT response, responded_at IS NOT NULL FROM calendar.attendees
         WHERE event_id = $1 AND contact_id = $2",
    )
    .bind(Uuid::parse_str(event).unwrap())
    .bind(Uuid::parse_str(JAN).unwrap())
    .fetch_one(db)
    .await
    .unwrap()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_answer_by_mail_updates_the_attendee_and_makes_no_ticket(db: PgPool) {
    let app = setup(db.clone()).await;
    let ev = create(
        &app,
        ADMIN,
        meeting(json!({
            "record_kind": "customer", "record_id": ALPHA,
            "attendees": [{"contact_id": JAN}]
        })),
    )
    .await;
    let uid = format!("{}@tradocraft", id(&ev));
    let before = tickets(&db).await;

    let r = import(&db, reply_mail(JAN_MAIL, &uid, "ACCEPTED", 0, JAN_MAIL)).await;
    assert_eq!(r["calendar_reply"], true, "{r}");
    assert!(r["ticket_id"].is_null());
    assert_eq!(tickets(&db).await, before);
    assert_eq!(answer(&db, &id(&ev)).await, ("accepted".into(), true));
    let (_, v) = send(
        &app,
        ADMIN,
        Method::GET,
        &format!("/calendar/events/{}", id(&ev)),
        None,
    )
    .await;
    let jan = v["attendees"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["contact_id"] == JAN)
        .unwrap();
    assert_eq!(jan["response"], "accepted");
    // The customer's chatter says who answered what.
    let logged: Value = sqlx::query_scalar(
        "SELECT changes FROM chatter.messages
         WHERE record_kind = 'customer' AND record_id = $1 AND changes::text LIKE '%meeting_answered%'",
    )
    .bind(Uuid::parse_str(ALPHA).unwrap())
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(logged[0]["from"], "Jan Peeters");
    assert_eq!(logged[0]["to"], "accepted");

    // The worker's entry point does the same (Outlook says tentative).
    let blobs = tradocraft_core::BlobStore::temp_for_tests();
    let out = tradocraft_helpdesk::ingest::ingest_from(
        &db,
        &blobs,
        Uuid::parse_str(COMPANY).unwrap(),
        &reply_mail_stamped(JAN_MAIL, &uid, "TENTATIVE", 0, JAN_MAIL, "20261201T090000Z"),
        None,
    )
    .await
    .unwrap();
    assert!(matches!(
        out,
        tradocraft_helpdesk::ingest::Ingested::CalendarReply(
            tradocraft_helpdesk::ingest::CalendarReplyOutcome::Recorded
        )
    ));
    assert_eq!(answer(&db, &id(&ev)).await.0, "tentative");

    // An uploaded file is no proof of who sent it: its answer is not recorded, and makes no
    // ticket either.
    let (s, r) = call_raw(
        &app,
        ADMIN,
        "/api/v1/helpdesk/inbound",
        "message/rfc822",
        reply_mail_stamped(JAN_MAIL, &uid, "DECLINED", 0, JAN_MAIL, "20261201T093000Z"),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(r["calendar_reply"], true);
    assert!(r["ticket_id"].is_null());
    assert_eq!(answer(&db, &id(&ev)).await.0, "tentative");
    assert_eq!(tickets(&db).await, before);

    // Someone else cannot answer for Jan.
    let r = import(
        &db,
        reply_mail_stamped(
            "mallory@evil.example",
            &uid,
            "DECLINED",
            0,
            JAN_MAIL,
            "20261201T100000Z",
        ),
    )
    .await;
    assert_eq!(r["calendar_reply"], true);
    assert_eq!(answer(&db, &id(&ev)).await.0, "tentative");
    // An answer to an older version is stale once the time changed (the answers started over).
    send(
        &app,
        ADMIN,
        Method::PATCH,
        &format!("/calendar/events/{}", id(&ev)),
        Some(json!({"starts_at": "2027-04-06T09:00:00Z", "ends_at": "2027-04-06T10:00:00Z"})),
    )
    .await;
    assert_eq!(answer(&db, &id(&ev)).await, ("needs_action".into(), false));
    import(&db, reply_mail(JAN_MAIL, &uid, "ACCEPTED", 0, JAN_MAIL)).await;
    assert_eq!(answer(&db, &id(&ev)).await.0, "needs_action");
    import(
        &db,
        reply_mail_stamped(JAN_MAIL, &uid, "DECLINED", 1, JAN_MAIL, "20261201T110000Z"),
    )
    .await;
    assert_eq!(answer(&db, &id(&ev)).await.0, "declined");

    // An unknown meeting: no ticket, nothing changes.
    let r = import(
        &db,
        reply_mail(JAN_MAIL, "nope@elsewhere", "ACCEPTED", 0, JAN_MAIL),
    )
    .await;
    assert_eq!(r["calendar_reply"], true);
    assert_eq!(tickets(&db).await, before);
    // An ordinary mail still becomes a ticket.
    let r = import(
        &db,
        format!("From: {JAN_MAIL}\r\nTo: sales@example.com\r\nSubject: Question\r\n\r\nHello\r\n")
            .into_bytes(),
    )
    .await;
    assert_eq!(r["calendar_reply"], false);
    assert!(r["ticket_id"].is_string());
    assert_eq!(tickets(&db).await, before + 1);
}

// ---------------------------------------------------------------------------------------------
// Feed
// ---------------------------------------------------------------------------------------------

/// GET without any login, as a calendar program does.
async fn fetch(app: &axum::Router, path: &str) -> (StatusCode, String, Option<String>) {
    let req = Request::builder()
        .method(Method::GET)
        .uri(path)
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let ct = res
        .headers()
        .get("content-type")
        .map(|v| v.to_str().unwrap().to_string());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&bytes).into_owned(), ct)
}

async fn new_feed(app: &axum::Router, user: &str) -> String {
    let (s, v) = send(app, user, Method::POST, "/calendar/feed-token", None).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let token = v["token"].as_str().unwrap();
    assert!(token.starts_with("tcf_"));
    assert_eq!(v["path"], format!("/api/v1/calendar/feed/{token}.ics"));
    v["path"].as_str().unwrap().to_string()
}

/// A meeting about now, so it falls inside the feed's window.
fn soon(title: &str, extra: Value) -> Value {
    let start = chrono::Utc::now() + chrono::Duration::days(2);
    let mut b = json!({
        "title": title,
        "starts_at": start.to_rfc3339(),
        "ends_at": (start + chrono::Duration::hours(1)).to_rfc3339(),
        "time_zone": "Europe/Brussels"
    });
    b.as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    b
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_feed_link_is_made_rotated_and_revoked(db: PgPool) {
    let app = setup(db.clone()).await;
    let (_, v) = send(&app, SALES, Method::GET, "/calendar/feed-token", None).await;
    assert_eq!(v["active"], false);
    create(&app, SALES, soon("Plan", json!({}))).await;
    let path = new_feed(&app, SALES).await;
    let (s, body, ct) = fetch(&app, &path).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    assert!(ct.unwrap().starts_with("text/calendar"));
    assert!(body.starts_with("BEGIN:VCALENDAR"));
    assert!(body.contains("SUMMARY:Plan"));
    assert!(!body.contains("METHOD:"));
    // Only the hash is stored.
    let token = path
        .trim_start_matches("/api/v1/calendar/feed/")
        .trim_end_matches(".ics");
    let stored: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM calendar.feed_tokens WHERE token_hash = sha256($1::bytea)",
    )
    .bind(token.as_bytes())
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(stored, 1);
    let plain: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM calendar.feed_tokens WHERE encode(token_hash, 'escape') LIKE '%tcf_%'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(plain, 0);
    let (_, v) = send(&app, SALES, Method::GET, "/calendar/feed-token", None).await;
    assert_eq!(v["active"], true);
    assert!(v["used_at"].is_string());

    // Rotating: the old link stops working, the new one works.
    let rotated = new_feed(&app, SALES).await;
    assert_ne!(rotated, path);
    assert_eq!(fetch(&app, &path).await.0, StatusCode::NOT_FOUND);
    assert_eq!(fetch(&app, &rotated).await.0, StatusCode::OK);
    // Revoking: nothing works any more.
    let (s, _) = send(&app, SALES, Method::DELETE, "/calendar/feed-token", None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    assert_eq!(fetch(&app, &rotated).await.0, StatusCode::NOT_FOUND);
    let (_, v) = send(&app, SALES, Method::GET, "/calendar/feed-token", None).await;
    assert_eq!(v["active"], false);
    // Bad tokens.
    for bad in [
        "/api/v1/calendar/feed/nope.ics",
        "/api/v1/calendar/feed/tcf_0000000000000000000000000000000000000000000000000000000000000000.ics",
        "/api/v1/calendar/feed/tcf_.ics",
    ] {
        assert_eq!(fetch(&app, bad).await.0, StatusCode::NOT_FOUND, "{bad}");
    }
    // Someone who left the company loses the feed.
    let path = new_feed(&app, SALES).await;
    sqlx::query("UPDATE core.users SET active = false WHERE email = $1")
        .bind(SALES)
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(fetch(&app, &path).await.0, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_feed_lists_ones_own_meetings_and_hides_those_of_others(db: PgPool) {
    let app = setup(db.clone()).await;
    // Own private meeting: in full.
    create(
        &app,
        SALES,
        soon(
            "Dentist",
            json!({"visibility": "private", "location": "Dr. Smile"}),
        ),
    )
    .await;
    // Invited to a colleague's private meeting: it is the person's own meeting too.
    create(
        &app,
        ADMIN,
        soon(
            "Salary talk",
            json!({"visibility": "private", "attendees": [{"user_id": SALES_ID}]}),
        ),
    )
    .await;
    // Not invited: neither a colleague's private nor public meeting appears.
    create(
        &app,
        ADMIN,
        soon("Board secret", json!({"visibility": "private"})),
    )
    .await;
    create(&app, MANAGER, soon("Team lunch", json!({}))).await;
    // Declined and cancelled meetings are left out.
    let declined = create(
        &app,
        ADMIN,
        soon(
            "Declined one",
            json!({"attendees": [{"user_id": SALES_ID}]}),
        ),
    )
    .await;
    send(
        &app,
        SALES,
        Method::POST,
        &format!("/calendar/events/{}/respond", id(&declined)),
        Some(json!({"response": "declined"})),
    )
    .await;
    let cancelled = create(&app, SALES, soon("Called off", json!({}))).await;
    send(
        &app,
        SALES,
        Method::DELETE,
        &format!("/calendar/events/{}", id(&cancelled)),
        None,
    )
    .await;
    // Far in the past or the future: outside the window.
    create(
        &app,
        SALES,
        json!({"title": "Long ago", "starts_at": "2020-01-01T08:00:00Z", "ends_at": "2020-01-01T09:00:00Z"}),
    )
    .await;

    let path = new_feed(&app, SALES).await;
    let (s, body, _) = fetch(&app, &path).await;
    assert_eq!(s, StatusCode::OK);
    let body = body.replace("\r\n ", "");
    assert!(body.contains("SUMMARY:Dentist"), "{body}");
    assert!(body.contains("LOCATION:Dr. Smile"));
    assert!(body.contains("CLASS:PRIVATE"));
    assert!(body.contains("SUMMARY:Salary talk"));
    for hidden in [
        "Board secret",
        "Team lunch",
        "Declined one",
        "Called off",
        "Long ago",
        "Busy",
    ] {
        assert!(!body.contains(hidden), "{hidden} in {body}");
    }
    assert_eq!(body.matches("BEGIN:VEVENT").count(), 2);
    // No attendee addresses in the feed.
    assert!(!body.contains("ATTENDEE"));
    assert!(body.contains("X-WR-CALNAME:Sales User"));
}

/// [`reply_mail`] written at `stamp` (DTSTAMP), with extra headers.
fn reply_mail_at(partstat: &str, uid: &str, stamp: &str, headers: &str) -> Vec<u8> {
    let raw = String::from_utf8(reply_mail(JAN_MAIL, uid, partstat, 0, JAN_MAIL)).unwrap();
    raw.replace("DTSTAMP:20261201T080000Z", &format!("DTSTAMP:{stamp}"))
        .replacen("From: ", &format!("{headers}From: "), 1)
        .into_bytes()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn answers_count_in_the_order_they_were_written_and_from_checked_senders(db: PgPool) {
    let app = setup(db.clone()).await;
    let ev = create(
        &app,
        ADMIN,
        meeting(json!({"attendees": [{"contact_id": JAN}]})),
    )
    .await;
    let uid = format!("{}@tradocraft", id(&ev));
    let before = tickets(&db).await;
    import(&db, reply_mail_at("DECLINED", &uid, "20261201T100000Z", "")).await;
    assert_eq!(answer(&db, &id(&ev)).await.0, "declined");
    // An answer written earlier arrives later: it does not undo the newer one.
    import(&db, reply_mail_at("ACCEPTED", &uid, "20261201T090000Z", "")).await;
    assert_eq!(answer(&db, &id(&ev)).await.0, "declined");
    // The same mail imported again changes nothing either.
    import(&db, reply_mail_at("DECLINED", &uid, "20261201T100000Z", "")).await;
    assert_eq!(answer(&db, &id(&ev)).await.0, "declined");
    // A newer answer from an address the receiving server could not confirm is not taken,
    // and makes no ticket.
    let r = import(&db,
        reply_mail_at(
            "ACCEPTED",
            &uid,
            "20261202T100000Z",
            "Authentication-Results: mx.example; spf=fail smtp.mailfrom=alpha.example; dkim=none; dmarc=fail\r\n",
        ),
    )
    .await;
    assert_eq!(r["calendar_reply"], true, "{r}");
    assert_eq!(answer(&db, &id(&ev)).await.0, "declined");
    assert_eq!(tickets(&db).await, before);
    // Checked, it is.
    import(
        &db,
        reply_mail_at(
            "ACCEPTED",
            &uid,
            "20261202T100000Z",
            "Authentication-Results: mx.example; spf=pass; dkim=pass; dmarc=pass\r\n",
        ),
    )
    .await;
    assert_eq!(answer(&db, &id(&ev)).await.0, "accepted");
    // A reply without SEQUENCE answers the first version: stale once the time changed.
    send(
        &app,
        ADMIN,
        Method::PATCH,
        &format!("/calendar/events/{}", id(&ev)),
        Some(json!({"starts_at": "2027-04-06T09:00:00Z", "ends_at": "2027-04-06T10:00:00Z"})),
    )
    .await;
    let no_sequence = String::from_utf8(reply_mail_at("ACCEPTED", &uid, "20261203T100000Z", ""))
        .unwrap()
        .replace("SEQUENCE:0\r\n", "");
    import(&db, no_sequence.into_bytes()).await;
    assert_eq!(answer(&db, &id(&ev)).await.0, "needs_action");

    // A DTSTAMP ahead of the clock is recorded as now; the same mail imported again later
    // still changes nothing, and a newer one still counts.
    import(
        &db,
        String::from_utf8(reply_mail_at("DECLINED", &uid, "20991231T100000Z", ""))
            .unwrap()
            .replace("SEQUENCE:0", "SEQUENCE:1")
            .into_bytes(),
    )
    .await;
    assert_eq!(answer(&db, &id(&ev)).await.0, "declined");
    sqlx::query("UPDATE calendar.attendees SET responded_at = responded_at - interval '1 hour'")
        .execute(&db)
        .await
        .unwrap();
    let ahead = |partstat: &str, stamp: &str| {
        String::from_utf8(reply_mail_at(partstat, &uid, stamp, ""))
            .unwrap()
            .replace("SEQUENCE:0", "SEQUENCE:1")
            .into_bytes()
    };
    import(&db, ahead("ACCEPTED", "20991231T100000Z")).await;
    assert_eq!(answer(&db, &id(&ev)).await.0, "declined");
    import(&db, ahead("ACCEPTED", "20991231T110000Z")).await;
    assert_eq!(answer(&db, &id(&ev)).await.0, "accepted");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn someone_added_from_one_occurrence_on_is_invited_to_the_new_series(db: PgPool) {
    let app = setup(db.clone()).await;
    let series = create(
        &app,
        ADMIN,
        meeting(
            json!({"rrule": "FREQ=WEEKLY;BYDAY=TU;COUNT=4", "attendees": [{"contact_id": JAN}]}),
        ),
    )
    .await;
    clear_outbox(&db).await;
    let (s, v) = send(
        &app,
        ADMIN,
        Method::PATCH,
        &format!(
            "/calendar/events/{}?scope=following&occurrence=2027-04-13T08:00:00Z",
            id(&series)
        ),
        Some(json!({"attendees": [{"contact_id": JAN}, {"email": GUEST}]})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let mails = outbox(&db).await;
    let guest = to(&mails, GUEST);
    assert_eq!(guest.len(), 1, "{mails:?}");
    assert_eq!(guest[0].subject, "Uitnodiging: Review");
    // Jan already had the series: the new one is a change for him.
    assert!(to(&mails, JAN_MAIL)
        .iter()
        .all(|m| !m.subject.starts_with("Invitation")));
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_feed_finds_an_occurrence_moved_into_its_window(db: PgPool) {
    let app = setup(db.clone()).await;
    use chrono::{DurationRound, TimeDelta};
    let far = (chrono::Utc::now() + chrono::Duration::days(400))
        .duration_trunc(TimeDelta::hours(1))
        .unwrap();
    let series = create(
        &app,
        SALES,
        json!({"title": "Far away", "starts_at": far.to_rfc3339(),
               "ends_at": (far + chrono::Duration::hours(1)).to_rfc3339(),
               "time_zone": "Europe/Brussels", "rrule": "FREQ=DAILY;COUNT=2"}),
    )
    .await;
    let near = far - chrono::Duration::days(390);
    let (s, v) = send(
        &app,
        SALES,
        Method::PATCH,
        &format!(
            "/calendar/events/{}?scope=this&occurrence={}",
            id(&series),
            far.format("%Y-%m-%dT%H:%M:%SZ")
        ),
        Some(json!({"starts_at": near.to_rfc3339(), "ends_at": (near + chrono::Duration::hours(1)).to_rfc3339()})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let path = new_feed(&app, SALES).await;
    let (_, body, _) = fetch(&app, &path).await;
    assert!(body.contains("SUMMARY:Far away"), "{body}");
}
