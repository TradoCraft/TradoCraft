//! Customer statements (ADR 0140): what a customer owes on a day, as a PDF in the customer's
//! language or by mail. It lists the open items of the aged balances in the currency of their
//! documents, so the amounts are those on the invoices.

use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use tradocraft_accounting::revaluation::REVALUATION_SOURCE;
use tradocraft_core::mail::{self, Attachment};
use tradocraft_core::translations::{document_labels, mail_texts};
use tradocraft_core::{
    audit, companies, exchange_rates, today, AppError, AppResult, AppState, CurrentUser, Permission,
};
use tradocraft_documents::{format_amount, format_date};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::aged::{open_items_on, AgedItem, Of};
use crate::billing::company_iban;
use crate::payment_reference::printed;

type ErrorBody = tradocraft_core::error::ErrorBody;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_statement))
        .routes(routes!(statement_pdf))
        .routes(routes!(send_statement))
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct StatementParams {
    /// The day at whose end is counted; today when left out.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub day: Option<NaiveDate>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SendStatementInput {
    /// The day at whose end is counted; today when left out.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    #[schema(value_type = Option<String>, format = Date)]
    pub day: Option<NaiveDate>,
    /// Where to send it; the customer's own address when left out.
    pub to: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SentStatement {
    pub to: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct StatementItem {
    #[schema(value_type = String, format = Date)]
    pub date: NaiveDate,
    /// invoice | credit_note | payment | other
    pub kind: String,
    /// The number of the document, or what was written with a payment.
    pub document: String,
    /// What to mention when paying it.
    pub payment_reference: Option<String>,
    /// None for a payment or a credit.
    #[schema(value_type = Option<String>, format = Date)]
    pub due_date: Option<NaiveDate>,
    /// 0 when it is not overdue.
    pub days_overdue: i64,
    #[schema(value_type = String)]
    pub amount: Decimal,
    #[schema(value_type = String)]
    pub open: Decimal,
}

/// The items in one currency.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct StatementCurrency {
    pub currency: String,
    pub items: Vec<StatementItem>,
    /// What is owed, less payments and credits that no invoice took yet.
    #[schema(value_type = String)]
    pub total: Decimal,
    /// The part of the items that is overdue, before those payments and credits.
    #[schema(value_type = String)]
    pub overdue: Decimal,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CustomerStatement {
    pub customer_id: Uuid,
    pub customer_name: String,
    /// The address it is sent to by default.
    pub email: Option<String>,
    pub language: String,
    #[schema(value_type = String, format = Date)]
    pub day: NaiveDate,
    /// The company currency first.
    pub currencies: Vec<StatementCurrency>,
}

/// Groups the items by the currency of their documents. Revaluations are left out: they are not
/// about what the customer owes but about what that is worth to the company.
fn by_currency(
    items: &[AgedItem],
    references: &[(Uuid, String)],
    company_currency: &str,
    day: NaiveDate,
) -> Vec<StatementCurrency> {
    let mut out: Vec<StatementCurrency> = Vec::new();
    for i in items {
        if i.source_type.as_deref() == Some(REVALUATION_SOURCE) {
            continue;
        }
        let (currency, amount, open) = match (&i.currency, i.amount_currency, i.open_currency) {
            (Some(c), Some(amount), Some(open)) => (c.as_str(), amount, open),
            _ => (company_currency, i.amount, i.open),
        };
        if open.is_zero() {
            continue;
        }
        let owed = open > Decimal::ZERO;
        let days_overdue = if owed {
            (day - i.due_date).num_days().max(0)
        } else {
            0
        };
        let kind = match i.source_type.as_deref() {
            Some("customer_invoice") => "invoice",
            Some("customer_credit_note") => "credit_note",
            Some("payment" | "bank_statement_line") => "payment",
            _ => "other",
        };
        let document = [i.reference.trim(), i.label.trim()]
            .into_iter()
            .find(|t| !t.is_empty())
            .or(i.entry_number.as_deref())
            .unwrap_or_default();
        let item = StatementItem {
            date: i.entry_date,
            kind: kind.into(),
            document: document.into(),
            payment_reference: i
                .source_id
                .filter(|_| kind == "invoice")
                .and_then(|id| references.iter().find(|r| r.0 == id))
                .map(|r| r.1.clone()),
            due_date: owed.then_some(i.due_date),
            days_overdue,
            amount,
            open,
        };
        let at = out
            .iter()
            .position(|c| c.currency == currency)
            .unwrap_or_else(|| {
                out.push(StatementCurrency {
                    currency: currency.into(),
                    items: vec![],
                    total: Decimal::ZERO,
                    overdue: Decimal::ZERO,
                });
                out.len() - 1
            });
        let section = &mut out[at];
        section.total += open;
        if days_overdue > 0 {
            section.overdue += open;
        }
        section.items.push(item);
    }
    out.sort_by(|a, b| {
        (a.currency != company_currency, &a.currency)
            .cmp(&(b.currency != company_currency, &b.currency))
    });
    out
}

/// The statement of a customer. A customer who owes nothing, and is owed nothing, has none.
async fn load(
    conn: &mut PgConnection,
    company_id: Uuid,
    customer_id: Uuid,
    day: Option<NaiveDate>,
) -> AppResult<CustomerStatement> {
    let day = day.unwrap_or_else(today);
    let customer: Option<(String, Option<String>, String)> = sqlx::query_as(
        "SELECT name, NULLIF(btrim(email), ''), language::text FROM crm.customers WHERE id = $1",
    )
    .bind(customer_id)
    .fetch_optional(&mut *conn)
    .await?;
    let (customer_name, email, language) = customer.ok_or(AppError::NotFound("customer"))?;
    let items = open_items_on(
        &mut *conn,
        company_id,
        "customer",
        Of::Partner(Some(customer_id)),
        day,
    )
    .await?;
    let documents: Vec<Uuid> = items.iter().filter_map(|i| i.source_id).collect();
    let references: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT id, payment_reference FROM finance.customer_documents
          WHERE company_id = $1 AND id = ANY($2) AND payment_reference IS NOT NULL",
    )
    .bind(company_id)
    .bind(&documents)
    .fetch_all(&mut *conn)
    .await?;
    let own = exchange_rates::company_currency(&mut *conn, company_id).await?;
    let currencies = by_currency(&items, &references, &own, day);
    if currencies.is_empty() {
        return Err(AppError::Validation(format!(
            "{customer_name} has nothing open on {day}"
        )));
    }
    Ok(CustomerStatement {
        customer_id,
        customer_name,
        email,
        language,
        day,
        currencies,
    })
}

/// The name and address of a company or customer, as the templates print them.
async fn party(
    conn: &mut PgConnection,
    sql: &'static str,
    id: Uuid,
) -> AppResult<serde_json::Value> {
    Ok(sqlx::query_scalar(sql).bind(id).fetch_one(conn).await?)
}

async fn render(
    state: &AppState,
    conn: &mut PgConnection,
    company_id: Uuid,
    s: &CustomerStatement,
) -> AppResult<Vec<u8>> {
    let seller = party(
        &mut *conn,
        "SELECT jsonb_build_object('name', name, 'street', street, 'postal_code', postal_code,
                'city', city, 'country_code', country_code, 'vat_number', vat_number)
           FROM core.companies WHERE id = $1",
        company_id,
    )
    .await?;
    let customer = party(
        &mut *conn,
        "SELECT jsonb_build_object('name', name, 'street', street, 'postal_code', postal_code,
                'city', city, 'country_code', country_code, 'vat_number', vat_number)
           FROM crm.customers WHERE id = $1",
        s.customer_id,
    )
    .await?;
    let currencies: Vec<_> = s
        .currencies
        .iter()
        .map(|c| {
            let items: Vec<_> = c
                .items
                .iter()
                .map(|i| {
                    serde_json::json!({
                        "date": format_date(i.date),
                        "kind": i.kind,
                        "document": i.document,
                        "payment_reference": i.payment_reference.as_deref().map(printed),
                        "due_date": i.due_date.map(format_date),
                        "days_overdue": i.days_overdue,
                        "amount": format_amount(i.amount),
                        "open": format_amount(i.open),
                    })
                })
                .collect();
            serde_json::json!({
                "currency": c.currency,
                "items": items,
                "total": format_amount(c.total),
                "overdue": (!c.overdue.is_zero()).then(|| format_amount(c.overdue)),
            })
        })
        .collect();
    let data = serde_json::json!({
        "language": s.language,
        "day": format_date(s.day),
        "seller": seller,
        "customer": customer,
        "currencies": currencies,
        "payment_iban": company_iban(&mut *conn, company_id).await?.as_deref().map(printed),
    });
    let labels = document_labels(&mut *conn, company_id, &s.language).await?;
    let templates =
        tradocraft_documents::Templates::for_company(&mut *conn, &state.documents, company_id)
            .await?;
    Ok(tradocraft_documents::render_pdf(&templates, "customer_statement", &data, &labels).await?)
}

/// What a customer owes on a day, per currency.
#[utoipa::path(get, path = "/accounting/customer-statements/{customer_id}", tag = "accounting",
    params(("customer_id" = Uuid, Path), StatementParams),
    responses((status = 200, body = CustomerStatement), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 422, body = ErrorBody, description = "The customer has nothing open")))]
async fn get_statement(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(customer_id): Path<Uuid>,
    Query(params): Query<StatementParams>,
) -> AppResult<Json<CustomerStatement>> {
    user.require(Permission::AccountingRead)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(
        load(&mut conn, user.company_id, customer_id, params.day).await?,
    ))
}

/// The statement as PDF, in the customer's language.
#[utoipa::path(get, path = "/accounting/customer-statements/{customer_id}/pdf", tag = "accounting",
    params(("customer_id" = Uuid, Path), StatementParams),
    responses((status = 200, content_type = "application/pdf", body = Vec<u8>),
              (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 422, body = ErrorBody, description = "The customer has nothing open")))]
async fn statement_pdf(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(customer_id): Path<Uuid>,
    Query(params): Query<StatementParams>,
) -> AppResult<Response> {
    user.require(Permission::AccountingRead)?;
    let mut conn = state.db.acquire().await?;
    let s = load(&mut conn, user.company_id, customer_id, params.day).await?;
    let bytes = render(&state, &mut conn, user.company_id, &s).await?;
    Ok((
        [
            (header::CONTENT_TYPE, "application/pdf"),
            (header::CACHE_CONTROL, "private, no-store"),
        ],
        bytes,
    )
        .into_response())
}

/// Mails the statement to the customer, as a PDF in the customer's language (audited).
#[utoipa::path(post, path = "/accounting/customer-statements/{customer_id}/send", tag = "accounting",
    params(("customer_id" = Uuid, Path)), request_body = SendStatementInput,
    responses((status = 200, body = SentStatement), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "The customer has no e-mail address"),
              (status = 422, body = ErrorBody)))]
async fn send_statement(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(customer_id): Path<Uuid>,
    Json(input): Json<SendStatementInput>,
) -> AppResult<Json<SentStatement>> {
    user.require(Permission::AccountingWrite)?;
    let mut tx = state.db.begin().await?;
    let s = load(&mut tx, user.company_id, customer_id, input.day).await?;
    let to = input
        .to
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
        .or_else(|| s.email.clone())
        .ok_or_else(|| {
            AppError::Conflict(format!(
                "{} has no e-mail address: add one to the customer, or say where to send it",
                s.customer_name
            ))
        })?;
    if !companies::valid_email(&to) {
        return Err(AppError::Validation(format!(
            "{to} is not an e-mail address"
        )));
    }
    let pdf = render(&state, &mut tx, user.company_id, &s).await?;
    let company: String = sqlx::query_scalar("SELECT name FROM core.companies WHERE id = $1")
        .bind(user.company_id)
        .fetch_one(&mut *tx)
        .await?;
    let texts = mail_texts(&mut *tx, user.company_id, &s.language).await?;
    let date = format_date(s.day);
    let args = [
        ("company", company.as_str()),
        ("customer", s.customer_name.as_str()),
        ("date", date.as_str()),
    ];
    mail::enqueue_with_attachment(
        &mut tx,
        &state.blobs,
        user.company_id,
        &to,
        &texts.format("mail.customer_statement.subject", &args),
        &texts.format("mail.customer_statement.body", &args),
        Attachment {
            filename: &format!("statement-{}.pdf", s.day),
            content_type: "application/pdf",
            data: &pdf,
        },
    )
    .await?;
    audit::record(
        &mut tx,
        &user,
        "customer_statement",
        customer_id,
        "sent",
        serde_json::json!({ "to": to, "day": s.day }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(SentStatement { to }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aged::tests::{day, item};
    use rust_decimal_macros::dec;

    #[test]
    fn a_statement_is_in_the_currency_of_the_documents() {
        let mut dollars = item(Some(1), "2027-03-01", dec!(90));
        dollars.currency = Some("USD".into());
        dollars.amount_currency = Some(dec!(200));
        dollars.open_currency = Some(dec!(100));
        let mut payment = item(Some(1), "2027-02-01", dec!(-30));
        payment.source_type = Some("payment".into());
        payment.reference = String::new();
        let mut revaluation = item(Some(1), "2027-03-01", dec!(5));
        revaluation.source_type = Some(REVALUATION_SOURCE.into());
        let s = by_currency(
            &[
                dollars,
                item(Some(1), "2027-03-31", dec!(100)),
                payment,
                revaluation,
            ],
            &[],
            "EUR",
            day("2027-03-31"),
        );
        assert_eq!(s.len(), 2);
        assert_eq!((s[0].currency.as_str(), s[0].total), ("EUR", dec!(70)));
        // Due today is not overdue, and a payment never is.
        assert_eq!(s[0].overdue, dec!(0));
        assert_eq!(s[0].items[1].kind, "payment");
        assert_eq!(s[0].items[1].document, "SAL/2027/1");
        assert_eq!(s[0].items[1].due_date, None);
        assert_eq!((s[1].total, s[1].overdue), (dec!(100), dec!(100)));
        assert_eq!(s[1].items[0].days_overdue, 30);
        assert_eq!(s[1].items[0].amount, dec!(200));
    }
}
