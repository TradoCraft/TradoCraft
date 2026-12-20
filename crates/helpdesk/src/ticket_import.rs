//! Open cases carried over at cutover. Source rows are immutable for export and replay.
use serde::{Deserialize, Serialize};
use sqlx::{types::Json, PgConnection, PgPool};
use tradocraft_core::{
    import::{
        CellValue, Cells, Column, ColumnKind, ExportTable, ImportEntity, Importable, Row, Table,
    },
    AppError, AppResult, CurrentUser, Permission,
};
use uuid::Uuid;

use crate::{
    automail::valid_address,
    tickets::{add_note, customer_language, next_ticket_number, CATEGORIES, PRIORITIES, STATUSES},
};

const COLUMNS: &[Column] = &[
    Column::new("source_ticket_number", ColumnKind::Code, true),
    Column::new("subject", ColumnKind::Text, true),
    Column::new("status", ColumnKind::Code, true),
    Column::new("priority", ColumnKind::Code, true),
    Column::new("customer_code", ColumnKind::Code, false),
    Column::new("category", ColumnKind::Code, false),
    Column::new("contact_name", ColumnKind::Text, false),
    Column::new("contact_email", ColumnKind::Code, false),
    Column::new("language", ColumnKind::Code, false),
    Column::new("body", ColumnKind::Text, false),
];

struct OpenTickets;

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Source {
    subject: String,
    status: String,
    priority: String,
    customer_code: String,
    category: String,
    contact_name: String,
    contact_email: String,
    language: String,
    body: String,
}

struct Change {
    number: String,
    source: Source,
    customer_id: Option<Uuid>,
}

fn required(cells: &mut Cells<'_>, column: &'static str) -> String {
    cells.trimmed(column).value().unwrap_or_else(|| {
        cells.error(Some(column), "A value is required.");
        String::new()
    })
}

impl Importable for OpenTickets {
    type Stored = (Uuid, Json<Source>);
    type Change = Change;
    type Context = ();

    const KEY: &'static str = "open_helpdesk_tickets";
    const KEY_COLUMN: &'static str = "source_ticket_number";
    const AUDIT_ENTITY: &'static str = "ticket";
    const READ: Permission = Permission::HelpdeskRead;
    const WRITE: Permission = Permission::HelpdeskWrite;
    const FILE_STEM: &'static str = Self::KEY;
    const COLUMNS: &'static [Column] = COLUMNS;

    async fn context(_: &mut PgConnection, _: &CurrentUser, _: &Table) -> AppResult<()> {
        Ok(())
    }

    async fn load(
        conn: &mut PgConnection,
        user: &CurrentUser,
        keys: &[String],
    ) -> AppResult<Vec<(String, Self::Stored)>> {
        // Serialize overlapping imports before checking source keys.
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(format!("open-helpdesk-tickets:{}", user.company_id))
            .execute(&mut *conn)
            .await?;
        let rows: Vec<(String, Uuid, Json<Source>)> = sqlx::query_as(
            "SELECT source_ticket_number, id, imported_source FROM helpdesk.tickets
             WHERE company_id = $1 AND source_ticket_number = ANY($2) FOR UPDATE",
        )
        .bind(user.company_id)
        .bind(keys)
        .fetch_all(conn)
        .await?;
        Ok(rows
            .into_iter()
            .map(|(key, id, source)| (key, (id, source)))
            .collect())
    }

    fn stored_id(stored: &Self::Stored) -> Uuid {
        stored.0
    }

    async fn plan_row(
        conn: &mut PgConnection,
        _: &CurrentUser,
        _: &mut (),
        key: &str,
        current: Option<&Self::Stored>,
        _: &Row,
        cells: &mut Cells<'_>,
    ) -> AppResult<Change> {
        let before = cells.error_count();
        let source = Source {
            subject: required(cells, "subject"),
            status: required(cells, "status"),
            priority: required(cells, "priority"),
            customer_code: cells.trimmed("customer_code").value().unwrap_or_default(),
            category: cells
                .trimmed("category")
                .value()
                .unwrap_or_else(|| "question".into()),
            contact_name: cells.trimmed("contact_name").value().unwrap_or_default(),
            contact_email: cells
                .trimmed("contact_email")
                .value()
                .unwrap_or_default()
                .to_lowercase(),
            language: cells
                .language("language")
                .value()
                .unwrap_or_default()
                .to_ascii_lowercase(),
            body: cells
                .text("body")
                .value()
                .filter(|body| !body.trim().is_empty())
                .unwrap_or_default(),
        };
        if !STATUSES.contains(&source.status.as_str()) || source.status == "closed" {
            cells.error(
                Some("status"),
                "Use new, open, pending_customer or pending_internal.",
            );
        }
        if !PRIORITIES.contains(&source.priority.as_str()) {
            cells.error(Some("priority"), "Use low, normal, high or urgent.");
        }
        if !CATEGORIES.contains(&source.category.as_str()) {
            cells.error(
                Some("category"),
                format!("Use one of: {}.", CATEGORIES.join(", ")),
            );
        }
        if !source.contact_email.is_empty() && !valid_address(&source.contact_email) {
            cells.error(Some("contact_email"), "Use a valid email address.");
        }
        if !source.language.is_empty() && !tradocraft_core::is_language(&source.language) {
            cells.error(Some("language"), "Use an ISO 639-1 language code.");
        }
        let mut change = Change {
            number: key.into(),
            source,
            customer_id: None,
        };
        if cells.error_count() != before {
            return Ok(change);
        }
        if let Some(current) = current {
            if !Self::unchanged(current, &change) {
                cells.error(None, "This ticket was already imported with different values. Correct it in Helpdesk.");
            }
        } else if !change.source.customer_code.is_empty() {
            change.customer_id = sqlx::query_scalar(
                "SELECT id FROM crm.customers WHERE code = $1 AND active FOR SHARE",
            )
            .bind(&change.source.customer_code)
            .fetch_optional(conn)
            .await?;
            if change.customer_id.is_none() {
                cells.error(Some("customer_code"), "Use an active customer code.");
            }
        }
        Ok(change)
    }

    fn unchanged(stored: &Self::Stored, change: &Change) -> bool {
        *stored.1 == change.source
    }

    async fn create(
        conn: &mut PgConnection,
        user: &CurrentUser,
        id: Uuid,
        change: &Change,
    ) -> AppResult<()> {
        let source = &change.source;
        let number = next_ticket_number(conn, user.company_id).await?;
        let (language, language_source) = if source.language.is_empty() {
            (
                customer_language(conn, change.customer_id, user.company_id).await?,
                "record",
            )
        } else {
            (source.language.clone(), "agent")
        };
        sqlx::query(
            "INSERT INTO helpdesk.tickets (id, company_id, number, subject, status, priority, category,
                language, language_source, customer_id, contact_name, contact_email, created_by,
                source_ticket_number, imported_source)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15)",
        )
        .bind(id).bind(user.company_id).bind(&number).bind(&source.subject).bind(&source.status)
        .bind(&source.priority).bind(&source.category).bind(language).bind(language_source)
        .bind(change.customer_id).bind(&source.contact_name).bind(&source.contact_email)
        .bind(user.user_id).bind(&change.number).bind(Json(source))
        .execute(&mut *conn).await?;
        if !source.body.is_empty() {
            add_note(conn, user, id, &source.body).await?;
        }
        crate::teams::assign_default_team(conn, user.company_id, id).await?;
        crate::collab::record_event(
            conn,
            user.company_id,
            id,
            "created",
            Some(user.user_id),
            Default::default(),
        )
        .await?;
        // Imported tickets are an existing workload. Do not run creation automation or start
        // SLA breach timers here; normal ticket changes will synchronize the SLA.
        Ok(())
    }

    async fn update(_: &mut PgConnection, _: &CurrentUser, _: Uuid, _: &Change) -> AppResult<()> {
        Err(AppError::Conflict(
            "Imported tickets cannot be overwritten.".into(),
        ))
    }

    async fn export(pool: &PgPool, user: &CurrentUser) -> AppResult<ExportTable> {
        let rows: Vec<(String, Json<Source>)> = sqlx::query_as(
            "SELECT source_ticket_number, imported_source FROM helpdesk.tickets
             WHERE company_id = $1 AND source_ticket_number IS NOT NULL ORDER BY source_ticket_number",
        )
        .bind(user.company_id).fetch_all(pool).await?;
        Ok(ExportTable::fixed::<Self>(
            rows.into_iter()
                .map(|(number, Json(s))| {
                    vec![
                        CellValue::text(number),
                        CellValue::text(s.subject),
                        CellValue::text(s.status),
                        CellValue::text(s.priority),
                        CellValue::text(s.customer_code),
                        CellValue::text(s.category),
                        CellValue::text(s.contact_name),
                        CellValue::text(s.contact_email),
                        CellValue::text(s.language),
                        CellValue::text(s.body),
                    ]
                })
                .collect(),
        ))
    }
}

pub fn open_helpdesk_tickets_import() -> ImportEntity {
    ImportEntity::of::<OpenTickets>()
}
