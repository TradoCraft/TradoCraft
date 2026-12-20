//! The record a meeting is about.

use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use tradocraft_chatter::RecordKind;
use tradocraft_core::{AppError, AppResult, CurrentUser, Permission};
use utoipa::ToSchema;
use uuid::Uuid;

/// Mirrored by the `CHECK` on `calendar.events.record_kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MeetingRecordKind {
    Customer,
    Opportunity,
    Quotation,
    Order,
    Ticket,
}

impl MeetingRecordKind {
    pub fn as_str(self) -> &'static str {
        match self {
            MeetingRecordKind::Customer => "customer",
            MeetingRecordKind::Opportunity => "opportunity",
            MeetingRecordKind::Quotation => "quotation",
            MeetingRecordKind::Order => "order",
            MeetingRecordKind::Ticket => "ticket",
        }
    }

    pub fn parse(s: &str) -> Option<MeetingRecordKind> {
        [
            MeetingRecordKind::Customer,
            MeetingRecordKind::Opportunity,
            MeetingRecordKind::Quotation,
            MeetingRecordKind::Order,
            MeetingRecordKind::Ticket,
        ]
        .into_iter()
        .find(|k| k.as_str() == s)
    }

    pub fn read_permission(self) -> Permission {
        match self.chatter() {
            Some(k) => k.read_permission(),
            None => Permission::HelpdeskRead,
        }
    }

    /// The chatter kind, for the kinds that have a chatter (tickets have their own timeline).
    pub fn chatter(self) -> Option<RecordKind> {
        match self {
            MeetingRecordKind::Customer => Some(RecordKind::Customer),
            MeetingRecordKind::Opportunity => Some(RecordKind::Opportunity),
            MeetingRecordKind::Quotation => Some(RecordKind::Quotation),
            MeetingRecordKind::Order => Some(RecordKind::Order),
            MeetingRecordKind::Ticket => None,
        }
    }

    /// Where the app shows the record.
    pub fn location(self, id: Uuid) -> String {
        let base = match self {
            MeetingRecordKind::Customer => "customers",
            MeetingRecordKind::Opportunity => "opportunities",
            MeetingRecordKind::Quotation => "quotations",
            MeetingRecordKind::Order => "orders",
            MeetingRecordKind::Ticket => "helpdesk",
        };
        format!("/{base}/{id}")
    }

    /// The name of the record for a person to read, `None` when it does not exist in the company.
    pub async fn label(
        self,
        conn: &mut PgConnection,
        company_id: Uuid,
        id: Uuid,
    ) -> AppResult<Option<String>> {
        match self.chatter() {
            Some(k) => k.label(conn, company_id, id).await,
            None => tradocraft_helpdesk::teams::ticket_label(conn, company_id, id).await,
        }
    }

    /// The caller may link to the record: they read the kind and the record is in their company.
    /// Returns its label. 404 otherwise, so the existence of a record is not revealed.
    pub async fn check(
        self,
        conn: &mut PgConnection,
        user: &CurrentUser,
        id: Uuid,
    ) -> AppResult<String> {
        user.require(self.read_permission())?;
        self.label(conn, user.company_id, id)
            .await?
            .ok_or(AppError::NotFound("record"))
    }
}
