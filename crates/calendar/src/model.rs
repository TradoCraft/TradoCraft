//! Types and queries shared by the event, agenda and reminder code.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{AppError, AppResult, CurrentUser};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::link::MeetingRecordKind;
use crate::recur::{Exception, Timing};
use crate::tz;

macro_rules! text_enum {
    ($(#[$m:meta])* $name:ident { $($var:ident => $s:literal),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
        #[serde(rename_all = "snake_case")]
        pub enum $name { $($var),+ }
        impl $name {
            pub fn as_str(self) -> &'static str { match self { $(Self::$var => $s),+ } }
            pub fn parse(s: &str) -> Option<Self> { match s { $($s => Some(Self::$var),)+ _ => None } }
        }
    };
}

text_enum!(
    /// `private`: everybody but the organizer and the attendees sees only a busy block.
    MeetingVisibility { Public => "public", Private => "private" }
);
text_enum!(EventStatus { Confirmed => "confirmed", Cancelled => "cancelled" });
text_enum!(AttendeeRole { Required => "required", Optional => "optional" });
text_enum!(AttendeeResponse {
    NeedsAction => "needs_action",
    Accepted => "accepted",
    Declined => "declined",
    Tentative => "tentative",
});
text_enum!(
    /// Which occurrences of a repeating meeting a change or a cancellation is for.
    RecurrenceScope { This => "this", Following => "following", All => "all" }
);

#[derive(Debug, Serialize, ToSchema)]
pub struct Attendee {
    pub id: Uuid,
    /// A colleague.
    pub user_id: Option<Uuid>,
    /// A contact of a customer.
    pub contact_id: Option<Uuid>,
    /// A free e-mail address (outside people without a contact record).
    pub email: Option<String>,
    pub display_name: String,
    pub role: AttendeeRole,
    pub response: AttendeeResponse,
    pub responded_at: Option<DateTime<Utc>>,
    pub is_organizer: bool,
}

/// A meeting (a series when `rrule` is set).
#[derive(Debug, Serialize, ToSchema)]
pub struct CalendarEvent {
    pub id: Uuid,
    /// The iCalendar UID.
    pub uid: String,
    /// Raised when the time or the place changes.
    pub sequence: i32,
    pub title: String,
    pub description: String,
    pub location: String,
    pub online_url: String,
    pub starts_at: DateTime<Utc>,
    /// Exclusive for an all-day meeting: local midnight after the last day.
    pub ends_at: DateTime<Utc>,
    pub all_day: bool,
    /// First day, for an all-day meeting, in `time_zone`.
    pub start_date: Option<NaiveDate>,
    /// Last day (inclusive), for an all-day meeting.
    pub end_date: Option<NaiveDate>,
    /// IANA zone the meeting repeats in.
    pub time_zone: String,
    /// RRULE value (`FREQ=WEEKLY;BYDAY=MO`), absent for a one-off meeting.
    pub rrule: Option<String>,
    /// Set when this is one occurrence of a series (`GET ...?occurrence=`): its original start.
    pub recurrence_id: Option<DateTime<Utc>>,
    pub organizer_id: Uuid,
    pub organizer_name: String,
    pub visibility: MeetingVisibility,
    pub status: EventStatus,
    pub record_kind: Option<MeetingRecordKind>,
    pub record_id: Option<Uuid>,
    /// Absent when the caller may not read records of that kind.
    pub record_label: Option<String>,
    pub record_location: Option<String>,
    pub attendees: Vec<Attendee>,
    /// The rooms and other resources the meeting books (ADR 0137).
    /// Not required, so that a client also reads a meeting from an older server.
    #[schema(required = false)]
    pub resources: Vec<crate::resources::EventResource>,
    /// The caller's answer when they are invited.
    pub my_response: Option<AttendeeResponse>,
    /// Whether the caller may change or cancel it (the organizer).
    pub can_edit: bool,
    pub client_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub(crate) struct EventRow {
    pub id: Uuid,
    pub uid: String,
    pub sequence: i32,
    pub title: String,
    pub description: String,
    pub location: String,
    pub online_url: String,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub all_day: bool,
    pub time_zone: String,
    pub rrule: Option<String>,
    pub organizer_id: Uuid,
    pub organizer_name: String,
    pub visibility: String,
    pub status: String,
    pub record_kind: Option<String>,
    pub record_id: Option<Uuid>,
    pub client_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl EventRow {
    pub fn tz(&self) -> chrono_tz::Tz {
        self.time_zone
            .parse()
            .unwrap_or(chrono_tz::Europe::Brussels)
    }

    pub fn timing(&self) -> Timing {
        Timing {
            starts_at: self.starts_at,
            ends_at: self.ends_at,
            tz: self.tz(),
            rrule: self.rrule.clone(),
        }
    }

    pub fn link(&self) -> Option<(MeetingRecordKind, Uuid)> {
        Some((
            MeetingRecordKind::parse(self.record_kind.as_deref()?)?,
            self.record_id?,
        ))
    }

    pub fn is_cancelled(&self) -> bool {
        self.status == EventStatus::Cancelled.as_str()
    }
}

macro_rules! event_columns {
    () => {
        "e.id, e.uid, e.sequence, e.title, e.description, e.location, e.online_url, e.starts_at,
        e.ends_at, e.all_day, e.time_zone, e.rrule, e.organizer_id, o.display_name AS organizer_name,
        e.visibility, e.status, e.record_kind, e.record_id, e.client_id, e.created_at, e.updated_at"
    };
}
pub(crate) use event_columns;

pub(crate) const EVENT_SELECT: &str = concat!(
    "SELECT ",
    event_columns!(),
    " FROM calendar.events e JOIN core.users o ON o.id = e.organizer_id"
);

/// Who may see an event, with `$1` the company and `$2` the caller: public ones, and private
/// ones the caller organizes or is invited to.
pub(crate) const VISIBLE: &str = "e.company_id = $1 AND (e.visibility = 'public'
        OR e.organizer_id = $2
        OR EXISTS (SELECT 1 FROM calendar.attendees v WHERE v.event_id = e.id AND v.user_id = $2))";

#[derive(Debug, Clone, FromRow)]
pub(crate) struct ExceptionRow {
    pub event_id: Uuid,
    pub recurrence_id: DateTime<Utc>,
    pub cancelled: bool,
    pub starts_at: Option<DateTime<Utc>>,
    pub ends_at: Option<DateTime<Utc>>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub location: Option<String>,
    pub online_url: Option<String>,
}

impl ExceptionRow {
    pub fn as_exception(&self) -> Exception {
        Exception {
            recurrence_id: self.recurrence_id,
            cancelled: self.cancelled,
            moved: self.starts_at.zip(self.ends_at),
        }
    }
}

pub(crate) async fn exceptions_of(
    conn: &mut PgConnection,
    event_ids: &[Uuid],
) -> AppResult<Vec<ExceptionRow>> {
    Ok(sqlx::query_as(
        "SELECT event_id, recurrence_id, cancelled, starts_at, ends_at, title, description,
                location, online_url
         FROM calendar.exceptions WHERE event_id = ANY($1) ORDER BY event_id, recurrence_id",
    )
    .bind(event_ids)
    .fetch_all(&mut *conn)
    .await?)
}

#[derive(FromRow)]
struct AttendeeRow {
    id: Uuid,
    event_id: Uuid,
    user_id: Option<Uuid>,
    contact_id: Option<Uuid>,
    email: Option<String>,
    display_name: String,
    role: String,
    response: String,
    responded_at: Option<DateTime<Utc>>,
}

async fn attendees_of(
    conn: &mut PgConnection,
    event_ids: &[Uuid],
) -> AppResult<Vec<(Uuid, Attendee)>> {
    let rows: Vec<AttendeeRow> = sqlx::query_as(
        "SELECT a.id, a.event_id, a.user_id, a.contact_id, a.email,
                coalesce(u.display_name, nullif(btrim(c.first_name || ' ' || c.last_name), ''),
                         a.email, '') AS display_name,
                a.role, a.response, a.responded_at
         FROM calendar.attendees a
         LEFT JOIN core.users u ON u.id = a.user_id
         LEFT JOIN crm.contacts c ON c.id = a.contact_id
         WHERE a.event_id = ANY($1)
         ORDER BY a.created_at, a.id",
    )
    .bind(event_ids)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| {
            (
                r.event_id,
                Attendee {
                    id: r.id,
                    user_id: r.user_id,
                    contact_id: r.contact_id,
                    email: r.email,
                    display_name: r.display_name,
                    role: AttendeeRole::parse(&r.role).unwrap_or(AttendeeRole::Required),
                    response: AttendeeResponse::parse(&r.response)
                        .unwrap_or(AttendeeResponse::NeedsAction),
                    responded_at: r.responded_at,
                    is_organizer: false,
                },
            )
        })
        .collect())
}

/// Turns rows into events for `user`, with attendees. Meant for rows the caller may see in full.
pub(crate) async fn to_events(
    conn: &mut PgConnection,
    user: &CurrentUser,
    rows: Vec<EventRow>,
) -> AppResult<Vec<CalendarEvent>> {
    let ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let attendees = attendees_of(conn, &ids).await?;
    let booked = crate::resources::of_events(conn, user.company_id, &ids).await?;
    let mut labels: Vec<((MeetingRecordKind, Uuid), Option<String>)> = Vec::new();
    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        let link = r.link();
        let mut label = None;
        if let Some((kind, id)) = link
            && user.can(kind.read_permission())
        {
            label = match labels.iter().find(|(k, _)| *k == (kind, id)) {
                Some((_, l)) => l.clone(),
                None => {
                    let l = kind.label(conn, user.company_id, id).await?;
                    labels.push(((kind, id), l.clone()));
                    l
                }
            };
        }
        let readable = link.filter(|(k, _)| user.can(k.read_permission()));
        let tz = r.tz();
        let (start_date, end_date) = if r.all_day {
            let s = tz::to_local(tz, r.starts_at).date();
            let e = (tz::to_local(tz, r.ends_at) - chrono::Duration::seconds(1)).date();
            (Some(s), Some(e.max(s)))
        } else {
            (None, None)
        };
        let mut people: Vec<Attendee> = attendees
            .iter()
            .filter(|(e, _)| *e == r.id)
            .map(|(_, a)| Attendee {
                id: a.id,
                user_id: a.user_id,
                contact_id: a.contact_id,
                email: a.email.clone(),
                display_name: a.display_name.clone(),
                role: a.role,
                response: a.response,
                responded_at: a.responded_at,
                is_organizer: a.user_id == Some(r.organizer_id),
            })
            .collect();
        people.sort_by_key(|a| !a.is_organizer);
        let my_response = people
            .iter()
            .find(|a| a.user_id == Some(user.user_id))
            .map(|a| a.response);
        out.push(CalendarEvent {
            id: r.id,
            uid: r.uid,
            sequence: r.sequence,
            title: r.title,
            description: r.description,
            location: r.location,
            online_url: r.online_url,
            starts_at: r.starts_at,
            ends_at: r.ends_at,
            all_day: r.all_day,
            start_date,
            end_date,
            time_zone: r.time_zone,
            rrule: r.rrule,
            recurrence_id: None,
            organizer_id: r.organizer_id,
            organizer_name: r.organizer_name,
            visibility: MeetingVisibility::parse(&r.visibility)
                .unwrap_or(MeetingVisibility::Public),
            status: EventStatus::parse(&r.status).unwrap_or(EventStatus::Confirmed),
            record_kind: readable.map(|(k, _)| k),
            record_id: readable.map(|(_, i)| i),
            record_label: label,
            record_location: readable.map(|(k, i)| k.location(i)),
            attendees: people,
            resources: booked
                .iter()
                .filter(|(e, _)| *e == r.id)
                .map(|(_, b)| b.clone())
                .collect(),
            my_response,
            can_edit: r.organizer_id == user.user_id
                && user.can(tradocraft_core::Permission::CalendarWrite),
            client_id: r.client_id,
            created_at: r.created_at,
            updated_at: r.updated_at,
        });
    }
    Ok(out)
}

/// An event the caller may see (404 otherwise, so a private meeting is not revealed).
pub(crate) async fn load_row(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    lock: bool,
) -> AppResult<EventRow> {
    let row: Option<EventRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{EVENT_SELECT} WHERE e.id = $3 AND {VISIBLE}{}",
        if lock { " FOR UPDATE OF e" } else { "" }
    )))
    .bind(user.company_id)
    .bind(user.user_id)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    row.ok_or(AppError::NotFound("meeting"))
}

pub(crate) async fn load_event(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
) -> AppResult<CalendarEvent> {
    let row = load_row(conn, user, id, false).await?;
    Ok(to_events(conn, user, vec![row]).await?.remove(0))
}
