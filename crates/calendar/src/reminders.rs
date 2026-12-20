//! The reminder pass of the background worker (ADR 0124).
//!
//! * Meeting reminders: one mail per person and occurrence, `reminder_minutes` before it starts
//!   (15 unless the person chose otherwise or switched it off in their calendar settings). A
//!   row in `calendar.sent_reminders` is written in the same transaction as the mail, so a crash
//!   neither sends twice nor loses a reminder. A person who declined, or cannot read the calendar
//!   any more, gets none. All-day meetings have no reminder.
//! * Activity reminders (ADR 0086 listed them as not yet): one digest mail per person with the
//!   open activities assigned to them that are due today or overdue, each activity once
//!   (`chatter.activities.reminded_at`), unless the person switched it off.
//!
//! An advisory lock lets several workers run side by side. Only the outbox is written here;
//! whether the mail leaves the building is decided where the outbox is emptied (ADR 0048).

use std::collections::HashMap;

use chrono::{DateTime, Duration, NaiveDate, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use tradocraft_chatter::RecordKind;
use tradocraft_core::{mail, AppResult, Permission};
use uuid::Uuid;

use crate::model::{event_columns, exceptions_of, EventRow, ExceptionRow};
use crate::notify::{self, Kind, MeetingMail};
use crate::people::{self, Person};
use crate::recur::{self, Exception};

/// One occurrence: its times and, when changed on its own, the exception that changed it.
type Occ = (DateTime<Utc>, DateTime<Utc>, Option<ExceptionRow>);

/// The longest lead time a person can choose.
const HORIZON: Duration = Duration::minutes(10_080);

/// How late a reminder "at the start" (lead time 0) may still go out: the worker runs every few
/// minutes, so the start has usually just passed when it looks.
const AT_START_GRACE: Duration = Duration::minutes(10);

#[derive(FromRow)]
struct Candidate {
    #[sqlx(flatten)]
    event: EventRow,
    company_id: Uuid,
    user_id: Uuid,
}

/// Runs one pass and returns the number of mails queued.
pub async fn send_due_reminders(db: &PgPool) -> AppResult<usize> {
    let mut tx = db.begin().await?;
    let locked: bool =
        sqlx::query_scalar("SELECT pg_try_advisory_xact_lock(hashtext('calendar.reminders'))")
            .fetch_one(&mut *tx)
            .await?;
    if !locked {
        return Ok(0);
    }
    let now = Utc::now();
    let meetings = meeting_reminders(&mut tx, now).await?;
    let activities = activity_reminders(&mut tx, now).await?;
    tx.commit().await?;
    Ok(meetings + activities)
}

async fn meeting_reminders(conn: &mut PgConnection, now: DateTime<Utc>) -> AppResult<usize> {
    let candidates: Vec<Candidate> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {}, e.company_id, a.user_id
         FROM calendar.events e
         JOIN core.users o ON o.id = e.organizer_id
         JOIN calendar.attendees a ON a.event_id = e.id AND a.user_id IS NOT NULL
         WHERE e.status = 'confirmed' AND NOT e.all_day AND a.response <> 'declined'
           AND (e.starts_at <= $2
                OR (e.rrule IS NOT NULL AND EXISTS (
                    SELECT 1 FROM calendar.exceptions x
                    WHERE x.event_id = e.id AND NOT x.cancelled
                      AND x.starts_at > $1 AND x.starts_at <= $2)))
           AND (e.rrule IS NOT NULL OR e.starts_at > $1)
         ORDER BY e.company_id, e.starts_at, e.id",
        event_columns!()
    )))
    .bind(now - AT_START_GRACE)
    .bind(now + HORIZON)
    .fetch_all(&mut *conn)
    .await?;
    if candidates.is_empty() {
        return Ok(0);
    }
    // The people, per company.
    let mut by_company: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for c in &candidates {
        by_company.entry(c.company_id).or_default().push(c.user_id);
    }
    let mut persons: HashMap<(Uuid, Uuid), Person> = HashMap::new();
    for (company, ids) in by_company {
        for p in people::load(conn, company, &ids).await? {
            persons.insert((company, p.user_id), p);
        }
    }
    let recurring: Vec<Uuid> = candidates
        .iter()
        .filter(|c| c.event.rrule.is_some())
        .map(|c| c.event.id)
        .collect();
    let excs = exceptions_of(conn, &recurring).await?;
    let mut occurrences: HashMap<Uuid, Vec<Occ>> = HashMap::new();
    let mut sent = 0;
    for c in candidates {
        let Some(p) = persons.get(&(c.company_id, c.user_id)) else {
            continue;
        };
        let Some(minutes) = p.reminder_minutes else {
            continue;
        };
        let user = p.as_user();
        if !user.can(Permission::CalendarRead) {
            continue;
        }
        let lead = Duration::minutes(i64::from(minutes));
        let occs = occurrences.entry(c.event.id).or_insert_with(|| {
            let own_rows: Vec<ExceptionRow> = excs
                .iter()
                .filter(|x: &&ExceptionRow| x.event_id == c.event.id)
                .cloned()
                .collect();
            let own: Vec<Exception> = own_rows.iter().map(ExceptionRow::as_exception).collect();
            recur::expand(
                &c.event.timing(),
                &own,
                now - AT_START_GRACE,
                now + HORIZON + Duration::days(1),
            )
            .map(|x| {
                x.occurrences
                    .iter()
                    .map(|o| {
                        let exc = o.exception.and_then(|i| own_rows.get(i)).cloned();
                        (o.starts_at, o.ends_at, exc)
                    })
                    .collect()
            })
            .unwrap_or_default()
        });
        for (start, end, exc) in occs.iter() {
            let (start, end) = (*start, *end);
            // Lead time 0: at the start, within the grace; otherwise before the start.
            let due = if lead.is_zero() {
                start <= now && start > now - AT_START_GRACE
            } else {
                start > now && start <= now + lead
            };
            if !due {
                continue;
            }
            let claimed = sqlx::query(
                "INSERT INTO calendar.sent_reminders (event_id, user_id, occurrence_start)
                 VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
            )
            .bind(c.event.id)
            .bind(c.user_id)
            .bind(start)
            .execute(&mut *conn)
            .await?
            .rows_affected();
            if claimed == 0 {
                continue;
            }
            let link = c
                .event
                .link()
                .filter(|(k, _)| user.can(k.read_permission()));
            let label = match link {
                Some((k, id)) => k.label(conn, c.company_id, id).await?,
                None => None,
            };
            // An occurrence changed on its own is reminded with its own title, place and link.
            let pick = |own: Option<&String>, series: &'_ String| own.unwrap_or(series).clone();
            let exc = exc.as_ref();
            let title = pick(exc.and_then(|x| x.title.as_ref()), &c.event.title);
            let location = pick(exc.and_then(|x| x.location.as_ref()), &c.event.location);
            let online_url = pick(exc.and_then(|x| x.online_url.as_ref()), &c.event.online_url);
            let m = MeetingMail {
                title: &title,
                starts_at: start,
                ends_at: end,
                all_day: false,
                location: &location,
                online_url: &online_url,
                organizer: &c.event.organizer_name,
                record_label: label.as_deref(),
                record_permission: None,
                repeats: false,
            };
            let (subject, body) = notify::render(Kind::Reminder, p, &m, "");
            mail::enqueue(conn, c.company_id, &p.email, &subject, &body).await?;
            sent += 1;
        }
    }
    Ok(sent)
}

struct ActivityTexts {
    subject_one: &'static str,
    subject_many: &'static str,
    intro: &'static str,
    due_today: &'static str,
    overdue: &'static str,
    about: &'static str,
    footer: &'static str,
    kinds: [&'static str; 4], // todo, call, email, meeting
}

/// `{n}` in the subject is the number of activities.
fn activity_texts(lang: &str) -> ActivityTexts {
    match lang {
        "nl" => ActivityTexts {
            subject_one: "Herinnering activiteiten: 1 activiteit is aan de beurt",
            subject_many: "Herinnering activiteiten: {n} activiteiten zijn aan de beurt",
            intro: "Deze activiteiten die aan u zijn toegewezen, zijn vandaag of al eerder verschuldigd:",
            due_today: "vandaag",
            overdue: "te laat sinds",
            about: "bij",
            footer: "U krijgt deze herinnering één keer per activiteit. Zet in de agenda-instellingen van de app \"Herinneringen voor activiteiten\" uit om ze te stoppen.",
            kinds: ["Taak", "Bellen", "E-mail", "Vergadering"],
        },
        "fr" => ActivityTexts {
            subject_one: "Rappel d'activités : 1 activité arrive à échéance",
            subject_many: "Rappel d'activités : {n} activités arrivent à échéance",
            intro: "Ces activités qui vous sont attribuées sont à faire aujourd'hui ou en retard :",
            due_today: "aujourd'hui",
            overdue: "en retard depuis le",
            about: "pour",
            footer: "Vous recevez ce rappel une fois par activité. Pour le désactiver, décochez \"Rappels d'activités\" dans les paramètres de l'agenda de l'application.",
            kinds: ["Tâche", "Appel", "E-mail", "Réunion"],
        },
        "de" => ActivityTexts {
            subject_one: "Aktivitätserinnerung: 1 Aktivität ist fällig",
            subject_many: "Aktivitätserinnerung: {n} Aktivitäten sind fällig",
            intro: "Diese Ihnen zugewiesenen Aktivitäten sind heute fällig oder überfällig:",
            due_today: "heute",
            overdue: "überfällig seit",
            about: "zu",
            footer: "Sie erhalten diese Erinnerung einmal pro Aktivität. Zum Abschalten deaktivieren Sie \"Aktivitätserinnerungen\" in den Kalendereinstellungen der App.",
            kinds: ["Aufgabe", "Anruf", "E-Mail", "Besprechung"],
        },
        "es" => ActivityTexts {
            subject_one: "Recordatorio de actividades: 1 actividad vence",
            subject_many: "Recordatorio de actividades: {n} actividades vencen",
            intro: "Estas actividades que se le han asignado vencen hoy o están vencidas:",
            due_today: "hoy",
            overdue: "vencida desde",
            about: "en",
            footer: "Recibe este recordatorio una vez por actividad. Para desactivarlo, desmarque \"Recordatorios de actividades\" en los ajustes del calendario de la aplicación.",
            kinds: ["Tarea", "Llamada", "Correo electrónico", "Reunión"],
        },
        _ => ActivityTexts {
            subject_one: "Activity reminder: 1 activity is due",
            subject_many: "Activity reminder: {n} activities are due",
            intro: "These activities assigned to you are due today or overdue:",
            due_today: "today",
            overdue: "overdue since",
            about: "on",
            footer: "You get this reminder once per activity. To switch it off, turn off \"Activity reminders\" in the calendar settings of the app.",
            kinds: ["To do", "Call", "E-mail", "Meeting"],
        },
    }
}

async fn activity_reminders(conn: &mut PgConnection, now: DateTime<Utc>) -> AppResult<usize> {
    let everyone: Vec<Person> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} WHERE u.active AND NOT u.is_service AND coalesce(s.activity_reminders, true)
         ORDER BY uc.company_id, u.id",
        people::SELECT
    )))
    .fetch_all(&mut *conn)
    .await?;
    // People of one company who are on the same local date are claimed together.
    let mut groups: HashMap<(Uuid, NaiveDate), Vec<Person>> = HashMap::new();
    for p in everyone {
        let today = now.with_timezone(&p.tz()).date_naive();
        groups.entry((p.company_id, today)).or_default().push(p);
    }
    let mut mails = 0;
    for ((company, today), group) in groups {
        // Only people who get the mail are claimed for: a claim marks the activity reminded.
        let group: Vec<Person> = group
            .into_iter()
            .filter(|p| p.as_user().can(Permission::CalendarRead))
            .collect();
        if group.is_empty() {
            continue;
        }
        let ids: Vec<Uuid> = group.iter().map(|p| p.user_id).collect();
        let claimed =
            tradocraft_chatter::claim_activities_to_remind(conn, company, &ids, today).await?;
        // An activity on a record its assignee may no longer read is left out of the mail
        // altogether (not only its record's name) and stays unclaimed for when they may again.
        let mut unreadable: Vec<Uuid> = Vec::new();
        for p in group {
            let user = p.as_user();
            let mine: Vec<_> = claimed
                .iter()
                .filter(|a| a.assignee_id == p.user_id)
                .filter(|a| {
                    let ok = RecordKind::parse(&a.record_kind)
                        .is_some_and(|k| user.can(k.read_permission()));
                    if !ok {
                        unreadable.push(a.id);
                    }
                    ok
                })
                .collect();
            if mine.is_empty() {
                continue;
            }
            let t = activity_texts(&p.language);
            let mut body = format!("{}\n\n", t.intro);
            for a in &mine {
                let kind = match a.kind.as_str() {
                    "call" => t.kinds[1],
                    "email" => t.kinds[2],
                    "meeting" => t.kinds[3],
                    _ => t.kinds[0],
                };
                let when = if a.due_date < today {
                    format!("{} {}", t.overdue, a.due_date.format("%d/%m/%Y"))
                } else {
                    t.due_today.to_string()
                };
                body.push_str(&format!("- {kind}: {} ({when})", a.summary));
                if let Some(k) = RecordKind::parse(&a.record_kind)
                    && let Some(label) = k.label(conn, company, a.record_id).await?
                {
                    body.push_str(&format!(" - {}: {label}", t.about));
                }
                body.push('\n');
            }
            body.push_str(&format!("\n{}\n", t.footer));
            let subject = if mine.len() == 1 {
                t.subject_one.to_string()
            } else {
                t.subject_many.replace("{n}", &mine.len().to_string())
            };
            mail::enqueue(conn, company, &p.email, &subject, &body).await?;
            mails += 1;
        }
        if !unreadable.is_empty() {
            sqlx::query(
                "UPDATE chatter.activities SET reminded_at = NULL
                 WHERE company_id = $1 AND id = ANY($2)",
            )
            .bind(company)
            .bind(&unreadable)
            .execute(&mut *conn)
            .await?;
        }
    }
    Ok(mails)
}
