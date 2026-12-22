//! The migration that gives meeting reminder receipts the occurrence's place in its series.

use chrono::{DateTime, Duration, Utc};
use sqlx::PgPool;
use tradocraft_api::{run_migrations, MIGRATOR};
use uuid::Uuid;

const BEFORE_REMINDER_OCCURRENCE: i64 = 20270414000001;

fn at(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
}

#[sqlx::test(migrations = false)]
async fn a_receipt_shared_by_two_meetings_at_one_start_covers_both(db: PgPool) {
    MIGRATOR
        .run_to(BEFORE_REMINDER_OCCURRENCE, &db)
        .await
        .unwrap();
    let company = Uuid::now_v7();
    sqlx::query("INSERT INTO core.companies (id, name) VALUES ($1, 'Company')")
        .bind(company)
        .execute(&db)
        .await
        .unwrap();
    let user = Uuid::now_v7();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, $2, 'User')")
        .bind(user)
        .bind(format!("{user}@example.test"))
        .execute(&db)
        .await
        .unwrap();
    // A daily series; the 6th's meeting moved onto the 5th's start, the 8th's moved to the 9th.
    let first = at("2027-01-04T08:00:00Z");
    let event = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO calendar.events
             (id, company_id, uid, title, starts_at, ends_at, time_zone, rrule, organizer_id,
              created_by)
         VALUES ($1, $2, $3, 'Daily', $4, $5, 'UTC', 'FREQ=DAILY', $6, $6)",
    )
    .bind(event)
    .bind(company)
    .bind(event.to_string())
    .bind(first)
    .bind(first + Duration::minutes(15))
    .bind(user)
    .execute(&db)
    .await
    .unwrap();
    let shared = at("2027-01-05T08:00:00Z");
    let alone = at("2027-01-09T10:00:00Z");
    for (rid, start) in [
        (at("2027-01-06T08:00:00Z"), shared),
        (at("2027-01-08T08:00:00Z"), alone),
    ] {
        sqlx::query(
            "INSERT INTO calendar.exceptions (id, event_id, recurrence_id, starts_at, ends_at)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(Uuid::now_v7())
        .bind(event)
        .bind(rid)
        .bind(start)
        .bind(start + Duration::minutes(15))
        .execute(&db)
        .await
        .unwrap();
    }
    for start in [shared, alone] {
        sqlx::query(
            "INSERT INTO calendar.sent_reminders (event_id, user_id, occurrence_start)
             VALUES ($1, $2, $3)",
        )
        .bind(event)
        .bind(user)
        .bind(start)
        .execute(&db)
        .await
        .unwrap();
    }
    run_migrations(&db).await.unwrap();
    let receipts: Vec<(DateTime<Utc>, DateTime<Utc>)> = sqlx::query_as(
        "SELECT recurrence_id, occurrence_start FROM calendar.sent_reminders
         ORDER BY occurrence_start, recurrence_id",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    // It cannot be told which of the two at the 5th's start was reminded: neither is reminded
    // again. The meeting moved on its own to the 9th keeps its receipt.
    assert_eq!(
        receipts,
        [
            (shared, shared),
            (at("2027-01-06T08:00:00Z"), shared),
            (at("2027-01-08T08:00:00Z"), alone),
            (alone, alone),
        ]
    );
}
