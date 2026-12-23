//! Calendar DTOs and endpoints (`/api/v1/calendar/...`, ADR 0124).

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::Client;
use crate::error::ApiError;

/// `public`: colleagues see the details; `private`: everybody else sees only "busy".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MeetingVisibility {
    #[default]
    Public,
    Private,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventStatus {
    Confirmed,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttendeeRole {
    #[default]
    Required,
    Optional,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttendeeResponse {
    NeedsAction,
    Accepted,
    Declined,
    Tentative,
}

/// Which occurrences of a repeating meeting a change or a cancellation is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecurrenceScope {
    This,
    Following,
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MeetingRecordKind {
    Customer,
    Opportunity,
    Quotation,
    Order,
    Ticket,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgendaKind {
    Meeting,
    Busy,
    FieldJob,
    Activity,
    Absence,
}

/// One invited person (OpenAPI schema `Attendee`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attendee {
    pub id: Uuid,
    #[serde(default)]
    pub user_id: Option<Uuid>,
    #[serde(default)]
    pub contact_id: Option<Uuid>,
    #[serde(default)]
    pub email: Option<String>,
    pub display_name: String,
    pub role: AttendeeRole,
    pub response: AttendeeResponse,
    #[serde(default)]
    pub responded_at: Option<DateTime<Utc>>,
    pub is_organizer: bool,
}

/// A meeting, or one occurrence of a series (OpenAPI schema `CalendarEvent`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarEvent {
    pub id: Uuid,
    pub uid: String,
    pub sequence: i32,
    pub title: String,
    pub description: String,
    pub location: String,
    pub online_url: String,
    pub starts_at: DateTime<Utc>,
    /// Exclusive for an all-day meeting.
    pub ends_at: DateTime<Utc>,
    pub all_day: bool,
    #[serde(default)]
    pub start_date: Option<NaiveDate>,
    /// Last day, inclusive.
    #[serde(default)]
    pub end_date: Option<NaiveDate>,
    pub time_zone: String,
    #[serde(default)]
    pub rrule: Option<String>,
    #[serde(default)]
    pub recurrence_id: Option<DateTime<Utc>>,
    pub organizer_id: Uuid,
    pub organizer_name: String,
    pub visibility: MeetingVisibility,
    pub status: EventStatus,
    #[serde(default)]
    pub record_kind: Option<MeetingRecordKind>,
    #[serde(default)]
    pub record_id: Option<Uuid>,
    #[serde(default)]
    pub record_label: Option<String>,
    #[serde(default)]
    pub record_location: Option<String>,
    pub attendees: Vec<Attendee>,
    /// The rooms and other resources the meeting books.
    #[serde(default)]
    pub resources: Vec<EventResource>,
    #[serde(default)]
    pub my_response: Option<AttendeeResponse>,
    pub can_edit: bool,
    #[serde(default)]
    pub client_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Request payload for an invited person (OpenAPI schema `AttendeeInput`): one of a colleague,
/// a contact or a free e-mail address.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttendeeInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<AttendeeRole>,
}

/// Request payload for `POST /api/v1/calendar/events` (OpenAPI schema `EventInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventInput {
    /// A repeated create with the same id returns the meeting that exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<Uuid>,
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub location: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub online_url: String,
    #[serde(default)]
    pub all_day: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ends_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rrule: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visibility: Option<MeetingVisibility>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_kind: Option<MeetingRecordKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attendees: Vec<AttendeeInput>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub team_ids: Vec<Uuid>,
    /// Rooms and other resources to book.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resource_ids: Vec<Uuid>,
}

/// Request payload for `PATCH /api/v1/calendar/events/{id}` (OpenAPI schema `EventPatch`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventPatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub online_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub all_day: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ends_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rrule: Option<String>,
    /// Makes a repeating meeting a one-off.
    #[serde(default, skip_serializing_if = "is_false")]
    pub clear_rrule: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visibility: Option<MeetingVisibility>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_kind: Option<MeetingRecordKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub clear_record: bool,
    /// Replaces the invited people (the organizer stays).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attendees: Option<Vec<AttendeeInput>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub team_ids: Vec<Uuid>,
    /// Replaces the booked resources.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource_ids: Option<Vec<Uuid>>,
}

fn is_false(value: &bool) -> bool {
    !*value
}

/// Request payload for `POST /api/v1/calendar/events/{id}/respond`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RespondInput {
    pub response: AttendeeResponse,
}

/// One entry of the agenda (OpenAPI schema `AgendaItem`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgendaItem {
    pub key: String,
    pub kind: AgendaKind,
    pub user_id: Uuid,
    pub title: String,
    pub starts_at: DateTime<Utc>,
    /// Exclusive.
    pub ends_at: DateTime<Utc>,
    pub all_day: bool,
    #[serde(default)]
    pub start_date: Option<NaiveDate>,
    #[serde(default)]
    pub end_date: Option<NaiveDate>,
    #[serde(default)]
    pub location: Option<String>,
    #[serde(default)]
    pub event_id: Option<Uuid>,
    #[serde(default)]
    pub recurrence_id: Option<DateTime<Utc>>,
    #[serde(default)]
    pub response: Option<AttendeeResponse>,
    #[serde(default)]
    pub can_edit: bool,
    #[serde(default)]
    pub sub_kind: Option<String>,
    #[serde(default)]
    pub link_kind: Option<String>,
    #[serde(default)]
    pub link_id: Option<Uuid>,
    /// Where the app shows the linked record, e.g. `/jobs/<id>`.
    #[serde(default)]
    pub link_location: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgendaUser {
    pub user_id: Uuid,
    pub display_name: String,
    pub time_zone: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Agenda {
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
    pub users: Vec<AgendaUser>,
    pub items: Vec<AgendaItem>,
    /// More items exist than were returned.
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BusyBlock {
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FreeBusyUser {
    pub user_id: Uuid,
    pub display_name: String,
    pub busy: Vec<BusyBlock>,
    /// The times of the window outside the person's working hours; empty when none are set.
    #[serde(default)]
    pub outside_hours: Vec<BusyBlock>,
}

/// Free times for a meeting (`GET /api/v1/calendar/suggestions`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Suggestions {
    /// Earliest first, each starting on a quarter of an hour.
    pub slots: Vec<BusyBlock>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FreeBusy {
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
    pub users: Vec<FreeBusyUser>,
    /// The resources asked for; absent from a server from before resources.
    #[serde(default)]
    pub resources: Vec<FreeBusyResource>,
}

/// When a room or another resource is booked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FreeBusyResource {
    pub resource_id: Uuid,
    pub name: String,
    pub busy: Vec<BusyBlock>,
}

/// What a bookable resource is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceKind {
    #[default]
    Room,
    Vehicle,
    Equipment,
}

/// A room or another thing that can be booked with a meeting (`GET /api/v1/calendar/resources`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarResource {
    pub id: Uuid,
    pub name: String,
    pub kind: ResourceKind,
    #[serde(default)]
    pub capacity: Option<i32>,
    pub description: String,
    pub active: bool,
}

/// A resource a meeting books.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventResource {
    pub id: Uuid,
    pub name: String,
    pub kind: ResourceKind,
}

/// Request payload for `POST /api/v1/calendar/resources` (OpenAPI schema `ResourceInput`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceInput {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ResourceKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity: Option<i32>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
}

/// Request payload for `PATCH /api/v1/calendar/resources/{id}` (OpenAPI schema `ResourcePatch`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourcePatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ResourceKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity: Option<i32>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub clear_capacity: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
}

#[derive(Debug, Serialize)]
struct ResourceListParams {
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    include_inactive: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarSettings {
    #[serde(default)]
    pub time_zone: Option<String>,
    pub company_time_zone: String,
    pub effective_time_zone: String,
    /// `None`: no reminder.
    #[serde(default)]
    pub reminder_minutes: Option<i32>,
    pub email_notifications: bool,
    pub activity_reminders: bool,
    /// Meeting mails to this user carry a calendar file (ADR 0126).
    #[serde(default)]
    pub invite_mails: bool,
    /// Meetings this user organizes go to their Microsoft 365 calendar (ADR 0128).
    #[serde(default)]
    pub microsoft_sync: bool,
    /// The company has connected Microsoft 365, so the sync can be switched on.
    #[serde(default)]
    pub microsoft_available: bool,
    /// Meetings this user organizes go to their Google calendar (ADR 0130).
    #[serde(default)]
    pub google_sync: bool,
    /// The company has connected Google, so the sync can be switched on.
    #[serde(default)]
    pub google_available: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarSettingsInput {
    #[serde(default)]
    pub time_zone: Option<String>,
    #[serde(default)]
    pub reminder_minutes: Option<i32>,
    pub email_notifications: bool,
    pub activity_reminders: bool,
    /// `None` keeps the saved value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invite_mails: Option<bool>,
    /// `None` keeps the saved value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub microsoft_sync: Option<bool>,
    /// `None` keeps the saved value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_sync: Option<bool>,
}

/// The company's Google service account for the calendar sync (ADR 0130).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoogleConnection {
    pub client_email: String,
    /// The worker reads `MAILBOX_SECRET_<secret_ref>`, bound by `MAILBOX_BIND_<secret_ref>`.
    pub secret_ref: String,
    pub active: bool,
    #[serde(default)]
    pub last_ok_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub last_error: Option<String>,
    pub updated_at: DateTime<Utc>,
}

/// `GET /api/v1/calendar/google-connection`: absent when the company has none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoogleConnectionView {
    #[serde(default)]
    pub connection: Option<GoogleConnection>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoogleConnectionInput {
    pub client_email: String,
    pub secret_ref: String,
    pub active: bool,
}

/// The company's Microsoft 365 application for the calendar sync (ADR 0128).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MicrosoftConnection {
    pub tenant_id: String,
    pub client_id: String,
    /// The worker reads `MAILBOX_SECRET_<secret_ref>`, bound by `MAILBOX_BIND_<secret_ref>`.
    pub secret_ref: String,
    pub active: bool,
    #[serde(default)]
    pub last_ok_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub last_error: Option<String>,
    pub updated_at: DateTime<Utc>,
}

/// `GET /api/v1/calendar/microsoft-connection`: absent when the company has none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MicrosoftConnectionView {
    #[serde(default)]
    pub connection: Option<MicrosoftConnection>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MicrosoftConnectionInput {
    pub tenant_id: String,
    pub client_id: String,
    pub secret_ref: String,
    pub active: bool,
}

/// Whether the caller has a calendar feed link (`GET /api/v1/calendar/feed-token`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeedTokenStatus {
    pub active: bool,
    #[serde(default)]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub used_at: Option<DateTime<Utc>>,
}

/// A new feed link, shown once (`POST /api/v1/calendar/feed-token`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeedTokenCreated {
    pub token: String,
    /// `/api/v1/calendar/feed/{token}.ics`, relative to the API's address.
    pub path: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompanyTimeZoneInput {
    pub time_zone: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectoryUser {
    pub id: Uuid,
    pub display_name: String,
    pub time_zone: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectoryTeam {
    pub id: Uuid,
    pub name: String,
    pub member_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarDirectory {
    pub users: Vec<DirectoryUser>,
    pub teams: Vec<DirectoryTeam>,
}

/// Query parameters for `GET /api/v1/calendar/agenda`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AgendaParams {
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
    /// Comma-separated user ids; none means the caller.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub users: Option<String>,
    /// Comma-separated team ids.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub teams: Option<String>,
}

/// Query parameters for `GET /api/v1/calendar/free-busy`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FreeBusyParams {
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub users: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub teams: Option<String>,
    /// Comma-separated resource ids.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resources: Option<String>,
    /// Leaves this meeting out, when its own times are being edited.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_event: Option<Uuid>,
}

/// Query parameters for `GET /api/v1/calendar/suggestions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SuggestionParams {
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
    /// Length of the meeting, 5 to 1440 minutes.
    pub duration_minutes: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub users: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub teams: Option<String>,
    /// Comma-separated ids of resources that must be free too.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resources: Option<String>,
    /// Leaves this meeting out, when its own times are being looked for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_event: Option<Uuid>,
    /// 1 to 20; 5 when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<usize>,
    /// Also outside working hours.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub any_time: bool,
}

/// Which occurrence(s) of a repeating meeting a change or cancellation is for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct ScopeParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<RecurrenceScope>,
    /// The original start of the occurrence (`recurrence_id` of an agenda item).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occurrence: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
struct OccurrenceParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    occurrence: Option<DateTime<Utc>>,
}

impl Client {
    /// The calendar of the people and teams (`GET /api/v1/calendar/agenda`).
    pub async fn calendar_agenda(&self, params: &AgendaParams) -> Result<Agenda, ApiError> {
        self.get_json("/api/v1/calendar/agenda", params).await
    }

    /// Colleagues and teams for the attendee picker (`GET /api/v1/calendar/directory`).
    pub async fn calendar_directory(&self) -> Result<CalendarDirectory, ApiError> {
        self.get_json("/api/v1/calendar/directory", &()).await
    }

    /// The rooms and other resources (`GET /api/v1/calendar/resources`).
    pub async fn calendar_resources(
        &self,
        include_inactive: bool,
    ) -> Result<Vec<CalendarResource>, ApiError> {
        self.get_json(
            "/api/v1/calendar/resources",
            &ResourceListParams { include_inactive },
        )
        .await
    }

    /// Adds a resource (`POST /api/v1/calendar/resources`).
    pub async fn create_calendar_resource(
        &self,
        input: &ResourceInput,
    ) -> Result<CalendarResource, ApiError> {
        self.post_json("/api/v1/calendar/resources", input).await
    }

    /// Changes a resource (`PATCH /api/v1/calendar/resources/{id}`).
    pub async fn update_calendar_resource(
        &self,
        id: Uuid,
        patch: &ResourcePatch,
    ) -> Result<CalendarResource, ApiError> {
        self.patch_json(&format!("/api/v1/calendar/resources/{id}"), patch)
            .await
    }

    /// Busy blocks of the people (`GET /api/v1/calendar/free-busy`).
    pub async fn calendar_free_busy(&self, params: &FreeBusyParams) -> Result<FreeBusy, ApiError> {
        self.get_json("/api/v1/calendar/free-busy", params).await
    }

    /// Times when the people are free for a meeting (`GET /api/v1/calendar/suggestions`).
    pub async fn calendar_suggestions(
        &self,
        params: &SuggestionParams,
    ) -> Result<Suggestions, ApiError> {
        self.get_json("/api/v1/calendar/suggestions", params).await
    }

    /// One meeting, or one occurrence of a series (`GET /api/v1/calendar/events/{id}`).
    pub async fn get_calendar_event(
        &self,
        id: Uuid,
        occurrence: Option<DateTime<Utc>>,
    ) -> Result<CalendarEvent, ApiError> {
        self.get_json(
            &format!("/api/v1/calendar/events/{id}"),
            &OccurrenceParams { occurrence },
        )
        .await
    }

    /// Plans a meeting (`POST /api/v1/calendar/events`).
    pub async fn create_calendar_event(
        &self,
        input: &EventInput,
    ) -> Result<CalendarEvent, ApiError> {
        self.post_json("/api/v1/calendar/events", input).await
    }

    /// Changes a meeting (`PATCH /api/v1/calendar/events/{id}`).
    pub async fn update_calendar_event(
        &self,
        id: Uuid,
        scope: &ScopeParams,
        patch: &EventPatch,
    ) -> Result<CalendarEvent, ApiError> {
        let path = with_query(&format!("/api/v1/calendar/events/{id}"), scope);
        self.patch_json(&path, patch).await
    }

    /// Cancels a meeting (`DELETE /api/v1/calendar/events/{id}`).
    pub async fn cancel_calendar_event(
        &self,
        id: Uuid,
        scope: &ScopeParams,
    ) -> Result<(), ApiError> {
        self.delete_empty_with_query(&format!("/api/v1/calendar/events/{id}"), scope)
            .await
    }

    /// Answers an invitation (`POST /api/v1/calendar/events/{id}/respond`).
    pub async fn respond_calendar_event(
        &self,
        id: Uuid,
        response: AttendeeResponse,
    ) -> Result<CalendarEvent, ApiError> {
        self.post_json(
            &format!("/api/v1/calendar/events/{id}/respond"),
            &RespondInput { response },
        )
        .await
    }

    /// The caller's calendar settings (`GET /api/v1/calendar/settings`).
    pub async fn calendar_settings(&self) -> Result<CalendarSettings, ApiError> {
        self.get_json("/api/v1/calendar/settings", &()).await
    }

    /// Saves the caller's calendar settings (`PUT /api/v1/calendar/settings`).
    pub async fn save_calendar_settings(
        &self,
        input: &CalendarSettingsInput,
    ) -> Result<CalendarSettings, ApiError> {
        self.put_json("/api/v1/calendar/settings", input).await
    }

    /// Sets the company's time zone (`PUT /api/v1/calendar/company-time-zone`, `users.admin`).
    pub async fn save_company_time_zone(
        &self,
        input: &CompanyTimeZoneInput,
    ) -> Result<CalendarSettings, ApiError> {
        self.put_json("/api/v1/calendar/company-time-zone", input)
            .await
    }

    /// Whether the caller has a calendar feed link (`GET /api/v1/calendar/feed-token`).
    pub async fn calendar_feed_token(&self) -> Result<FeedTokenStatus, ApiError> {
        self.get_json("/api/v1/calendar/feed-token", &()).await
    }

    /// Makes a new feed link; the previous one stops working (`POST /api/v1/calendar/feed-token`).
    pub async fn create_calendar_feed_token(&self) -> Result<FeedTokenCreated, ApiError> {
        self.post_empty_json("/api/v1/calendar/feed-token").await
    }

    /// Revokes the caller's feed link (`DELETE /api/v1/calendar/feed-token`).
    pub async fn revoke_calendar_feed_token(&self) -> Result<(), ApiError> {
        self.delete_empty("/api/v1/calendar/feed-token").await
    }

    /// The company's Microsoft 365 connection (`GET /api/v1/calendar/microsoft-connection`,
    /// `users.admin`).
    pub async fn calendar_microsoft_connection(&self) -> Result<MicrosoftConnectionView, ApiError> {
        self.get_json("/api/v1/calendar/microsoft-connection", &())
            .await
    }

    /// Connects Microsoft 365 or changes the connection (`PUT
    /// /api/v1/calendar/microsoft-connection`, `users.admin`).
    pub async fn save_calendar_microsoft_connection(
        &self,
        input: &MicrosoftConnectionInput,
    ) -> Result<MicrosoftConnectionView, ApiError> {
        self.put_json("/api/v1/calendar/microsoft-connection", input)
            .await
    }

    /// Removes the connection (`DELETE /api/v1/calendar/microsoft-connection`, `users.admin`).
    pub async fn delete_calendar_microsoft_connection(&self) -> Result<(), ApiError> {
        self.delete_empty("/api/v1/calendar/microsoft-connection")
            .await
    }

    /// The company's Google connection (`GET /api/v1/calendar/google-connection`,
    /// `users.admin`).
    pub async fn calendar_google_connection(&self) -> Result<GoogleConnectionView, ApiError> {
        self.get_json("/api/v1/calendar/google-connection", &())
            .await
    }

    /// Connects Google or changes the connection (`PUT /api/v1/calendar/google-connection`,
    /// `users.admin`).
    pub async fn save_calendar_google_connection(
        &self,
        input: &GoogleConnectionInput,
    ) -> Result<GoogleConnectionView, ApiError> {
        self.put_json("/api/v1/calendar/google-connection", input)
            .await
    }

    /// Removes the connection (`DELETE /api/v1/calendar/google-connection`, `users.admin`).
    pub async fn delete_calendar_google_connection(&self) -> Result<(), ApiError> {
        self.delete_empty("/api/v1/calendar/google-connection")
            .await
    }
}

/// `path` with the query string of `query` appended (PATCH has no query-aware helper).
fn with_query<Q: Serialize>(path: &str, query: &Q) -> String {
    let mut pairs = Vec::new();
    if let Ok(serde_json::Value::Object(map)) = serde_json::to_value(query) {
        for (k, v) in map {
            let text = match v {
                serde_json::Value::String(s) => s,
                serde_json::Value::Null => continue,
                other => other.to_string(),
            };
            pairs.push(format!("{k}={}", encode(&text)));
        }
    }
    if pairs.is_empty() {
        path.to_string()
    } else {
        format!("{path}?{}", pairs.join("&"))
    }
}

fn encode(text: &str) -> String {
    let mut out = String::new();
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scope_goes_into_the_query_with_the_occurrence_encoded() {
        let occurrence: DateTime<Utc> = "2027-03-08T08:00:00Z".parse().unwrap();
        let q = with_query(
            "/api/v1/calendar/events/x",
            &ScopeParams {
                scope: Some(RecurrenceScope::Following),
                occurrence: Some(occurrence),
            },
        );
        assert!(q.starts_with("/api/v1/calendar/events/x?"));
        assert!(q.contains("scope=following"));
        assert!(q.contains("occurrence=2027-03-08T08%3A00%3A00Z"));
        assert_eq!(
            with_query("/p", &ScopeParams::default()),
            "/p",
            "no scope, no query"
        );
    }

    #[test]
    fn an_event_input_leaves_out_what_is_empty() {
        let json = serde_json::to_value(EventInput {
            title: "Kick-off".into(),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(
            json,
            serde_json::json!({"title": "Kick-off", "all_day": false})
        );
    }
}
