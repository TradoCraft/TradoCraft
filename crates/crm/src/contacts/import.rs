use sqlx::{PgConnection, PgPool};
use tradocraft_core::import::{
    Cell, CellValue, Cells, Column, ColumnKind, ExportTable, ImportEntity, Importable, Row, Table,
};
use tradocraft_core::{AppError, AppResult, CurrentUser, Permission};
use uuid::Uuid;

use super::{
    assemble, default_address_form, default_scope, default_title, ensure_emails_free,
    insert_contact, write_contact, Checked, Contact, ContactInput, ContactRow, PhoneInput, SELECT,
};

const COLUMNS: &[Column] = &[
    Column::new("email", ColumnKind::Code, true),
    Column::new("customer_code", ColumnKind::Code, true),
    Column::new("first_name", ColumnKind::Text, false),
    Column::new("last_name", ColumnKind::Text, true),
    Column::new("job_title", ColumnKind::Text, false),
    Column::new("title", ColumnKind::Code, false),
    Column::new("address_form", ColumnKind::Code, false),
    Column::new("language", ColumnKind::Code, false),
    Column::new("phone", ColumnKind::Text, false),
    Column::new("notes", ColumnKind::Text, false),
    Column::new("active", ColumnKind::Boolean, false),
];

struct Contacts;

// Row keys are lowercased, so this prefix can only come from a saved reference.
const CONTACT_ID_PREFIX: &str = "ContactId:";

fn contact_key(id: Uuid, email: Option<&str>) -> String {
    email.map_or_else(|| format!("{CONTACT_ID_PREFIX}{id}"), str::to_owned)
}

struct Change {
    customer_id: Uuid,
    input: ContactInput,
    checked: Option<Checked>,
    phone_changed: bool,
}

fn addresses_match(contact: &Contact, checked: &Checked) -> bool {
    contact.phones.len() == checked.phones.len()
        && contact.phones.iter().all(|phone| {
            checked.phones.iter().any(|(label, number, normalized)| {
                phone.label == *label && phone.number == *number && phone.normalized == *normalized
            })
        })
}

fn overlay_optional(cell: Cell<String>, field: &mut String) {
    match cell {
        Cell::Absent => {}
        Cell::Blank => field.clear(),
        Cell::Value(value) => *field = value,
    }
}

impl Importable for Contacts {
    type Stored = Contact;
    type Change = Change;
    type Context = ();

    const KEY: &'static str = "contacts";
    const AUDIT_ENTITY: &'static str = "contact";
    const READ: Permission = Permission::CustomersRead;
    const WRITE: Permission = Permission::ContactsWrite;
    const FILE_STEM: &'static str = "contacts";
    const COLUMNS: &'static [Column] = COLUMNS;
    const KEY_COLUMN: &'static str = "email";
    const EXTERNAL_REFS: bool = true;
    const CUSTOM_FIELDS: Option<&'static str> = Some("contact");

    fn normalize_key(key: String) -> String {
        key.to_lowercase()
    }

    async fn keys_of(
        conn: &mut PgConnection,
        _user: &CurrentUser,
        ids: &[Uuid],
    ) -> AppResult<Option<Vec<(Uuid, String)>>> {
        let rows: Vec<(Uuid, Option<String>)> = sqlx::query_as(
            "SELECT c.id, e.email FROM crm.contacts c
             LEFT JOIN crm.contact_emails e ON e.contact_id = c.id AND e.is_primary
             WHERE c.id = ANY($1)",
        )
        .bind(ids)
        .fetch_all(conn)
        .await?;
        Ok(Some(
            rows.into_iter()
                .map(|(id, email)| (id, contact_key(id, email.as_deref())))
                .collect(),
        ))
    }

    async fn context(
        _conn: &mut PgConnection,
        _user: &CurrentUser,
        _table: &Table,
    ) -> AppResult<()> {
        Ok(())
    }

    async fn load(
        conn: &mut PgConnection,
        _user: &CurrentUser,
        keys: &[String],
    ) -> AppResult<Vec<(String, Contact)>> {
        let mut emails = Vec::new();
        let mut ids = Vec::new();
        for key in keys {
            if let Some(id) = key
                .strip_prefix(CONTACT_ID_PREFIX)
                .and_then(|id| Uuid::parse_str(id).ok())
            {
                ids.push(id);
            } else {
                emails.push(key.as_str());
            }
        }
        let rows: Vec<ContactRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{SELECT} WHERE c.id IN (
                SELECT e.contact_id FROM crm.contact_emails e
                WHERE e.is_primary AND e.email = ANY($1)
                UNION ALL
                SELECT unnest($2::uuid[])
             ) ORDER BY c.id FOR UPDATE OF c"
        )))
        .bind(&emails)
        .bind(&ids)
        .fetch_all(&mut *conn)
        .await?;
        Ok(assemble(conn, rows)
            .await?
            .into_iter()
            .map(|contact| (contact_key(contact.id, contact.primary_email()), contact))
            .collect())
    }

    fn stored_id(contact: &Contact) -> Uuid {
        contact.id
    }

    async fn plan_row(
        conn: &mut PgConnection,
        _user: &CurrentUser,
        _context: &mut (),
        key: &str,
        current: Option<&Contact>,
        _row: &Row,
        cells: &mut Cells<'_>,
    ) -> AppResult<Change> {
        let customer_code = cells.trimmed("customer_code").value();
        let customer: Option<(Uuid, String)> = match (current, customer_code.as_deref()) {
            (Some(contact), Some(code)) if code != contact.customer_code => {
                cells.error(
                    Some("customer_code"),
                    "the e-mail belongs to another customer",
                );
                None
            }
            (_, Some(code)) => {
                let customer = sqlx::query_as(
                    "SELECT id, country_code::text FROM crm.customers WHERE code = $1",
                )
                .bind(code)
                .fetch_optional(&mut *conn)
                .await?;
                if customer.is_none() {
                    cells.error(
                        Some("customer_code"),
                        format!("unknown customer code {code:?}"),
                    );
                }
                customer
            }
            (Some(contact), None) => Some((
                contact.customer_id,
                super::customer_country(conn, contact.customer_id).await?,
            )),
            (None, None) => {
                cells.error(
                    Some("customer_code"),
                    "customer_code is required for a new contact",
                );
                None
            }
        };

        // Preserve the current addresses and portal settings when matching a saved external reference.
        let mut input = match current {
            Some(c) => ContactInput {
                first_name: c.first_name.clone(),
                last_name: c.last_name.clone(),
                job_title: c.job_title.clone(),
                title: c.title.clone(),
                address_form: c.address_form.clone(),
                language: c.language.clone(),
                roles: c.roles.clone(),
                notes: c.notes.clone(),
                active: c.active,
                portal_access: c.portal_access,
                portal_scope: c.portal_scope.clone(),
                emails: c.emails.iter().map(|email| email.email.clone()).collect(),
                phones: c
                    .phones
                    .iter()
                    .map(|phone| PhoneInput {
                        label: phone.label.clone(),
                        number: phone.number.clone(),
                    })
                    .collect(),
                expected_version: None,
            },
            None => ContactInput {
                first_name: String::new(),
                last_name: String::new(),
                job_title: String::new(),
                title: default_title(),
                address_form: default_address_form(),
                language: None,
                roles: Vec::new(),
                notes: String::new(),
                active: true,
                portal_access: false,
                portal_scope: default_scope(),
                emails: vec![key.to_string()],
                phones: Vec::new(),
                expected_version: None,
            },
        };

        overlay_optional(cells.trimmed("first_name"), &mut input.first_name);
        cells.trimmed("last_name").apply(&mut input.last_name);
        overlay_optional(cells.trimmed("job_title"), &mut input.job_title);
        cells.trimmed("title").apply(&mut input.title);
        cells.trimmed("address_form").apply(&mut input.address_form);
        cells.trimmed("language").apply_opt(&mut input.language);
        overlay_optional(cells.text("notes"), &mut input.notes);
        cells.boolean("active").apply(&mut input.active);

        let phone = cells.trimmed("phone");
        let work_phone = input.phones.iter().position(|phone| phone.label == "work");
        let multiple = input
            .phones
            .iter()
            .filter(|phone| phone.label == "work")
            .count()
            > 1;
        match (phone, work_phone) {
            (Cell::Value(number), Some(index)) if !multiple => input.phones[index].number = number,
            (Cell::Value(number), Some(index)) if number != input.phones[index].number => {
                cells.error(Some("phone"), "contact has multiple work phone numbers");
            }
            (Cell::Value(number), None) => input.phones.push(PhoneInput {
                label: "work".into(),
                number,
            }),
            (Cell::Blank, Some(_)) if multiple => {
                cells.error(Some("phone"), "contact has multiple work phone numbers")
            }
            (Cell::Blank, Some(index)) => {
                input.phones.remove(index);
            }
            _ => {}
        }

        let mut change = Change {
            customer_id: Uuid::nil(),
            input,
            checked: None,
            phone_changed: false,
        };
        if let Some((id, country)) = customer {
            change.customer_id = id;
            match change.input.check(&country) {
                Ok(checked) => {
                    if checked.phones.len() != change.input.phones.len() {
                        cells.error(
                            Some("phone"),
                            "the phone number duplicates another number on this contact",
                        );
                    }
                    if current.is_none() {
                        match ensure_emails_free(conn, &checked.emails, None).await {
                            Ok(()) => {}
                            Err(AppError::Conflict(message)) => cells.error(Some("email"), message),
                            Err(error) => return Err(error),
                        }
                    }
                    change.phone_changed = current.is_some_and(|c| !addresses_match(c, &checked));
                    change.checked = Some(checked);
                }
                Err(AppError::Validation(message)) => cells.problems(
                    [message],
                    &[
                        "last_name",
                        "title",
                        "address_form",
                        "language",
                        "email",
                        "phone",
                    ],
                ),
                Err(error) => return Err(error),
            }
        }
        Ok(change)
    }

    fn unchanged(contact: &Contact, change: &Change) -> bool {
        let input = &change.input;
        change.checked.as_ref().is_some_and(|checked| {
            contact.first_name == input.first_name
                && contact.last_name == input.last_name
                && contact.job_title == input.job_title
                && contact.title == input.title
                && contact.address_form == input.address_form
                && contact.language == checked.language
                && contact.notes == input.notes
                && contact.active == input.active
                && !change.phone_changed
        })
    }

    async fn create(
        conn: &mut PgConnection,
        _user: &CurrentUser,
        id: Uuid,
        change: &Change,
    ) -> AppResult<()> {
        let checked = change
            .checked
            .as_ref()
            .ok_or_else(|| AppError::Validation("contact was not validated".into()))?;
        insert_contact(conn, id, change.customer_id, &change.input, checked).await
    }

    async fn update(
        conn: &mut PgConnection,
        _user: &CurrentUser,
        id: Uuid,
        change: &Change,
    ) -> AppResult<()> {
        let checked = change
            .checked
            .as_ref()
            .ok_or_else(|| AppError::Validation("contact was not validated".into()))?;
        write_contact(conn, id, &change.input, checked, change.phone_changed).await
    }

    async fn export(pool: &PgPool, _user: &CurrentUser) -> AppResult<ExportTable> {
        let mut conn = pool.acquire().await?;
        // Only contacts with a primary e-mail: `email` is the key column, so a row without one
        // could not be imported back (ADR 0067 §3). The entity reference says so.
        let rows: Vec<ContactRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{SELECT} JOIN crm.contact_emails e ON e.contact_id = c.id AND e.is_primary
             ORDER BY e.email"
        )))
        .fetch_all(&mut *conn)
        .await?;
        let contacts = assemble(&mut conn, rows).await?;
        Ok(ExportTable::fixed::<Self>(
            contacts
                .iter()
                .map(|c| {
                    let number = c.phones.iter().find(|phone| phone.label == "work");
                    vec![
                        CellValue::text(c.primary_email().unwrap_or_default()),
                        CellValue::text(&c.customer_code),
                        CellValue::text(&c.first_name),
                        CellValue::text(&c.last_name),
                        CellValue::text(&c.job_title),
                        CellValue::text(&c.title),
                        CellValue::text(&c.address_form),
                        CellValue::text(c.language.as_deref().unwrap_or_default()),
                        CellValue::text(number.map_or("", |phone| phone.number.as_str())),
                        CellValue::text(&c.notes),
                        CellValue::Bool(c.active),
                    ]
                })
                .collect(),
        )
        .with_record_ids(contacts.iter().map(|c| c.id).collect()))
    }
}

pub fn contacts_import() -> ImportEntity {
    ImportEntity::of::<Contacts>()
}
