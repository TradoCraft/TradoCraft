//! Open items and payments (ADR 0135, phase L3). The open items are the lines of reconcilable
//! accounts that reconciliations have not taken in full, with their partner. A payment is an
//! entry in a bank or cash journal: a customer receipt credits the receivable and a supplier
//! payment debits the payable, and it is reconciled with the open items it settles in the same
//! transaction. An early-payment discount settles the rest of those items.

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_accounting as accounting;
use tradocraft_accounting::{NewEntry, Reconciliation, Source};
use tradocraft_core::{
    audit, exchange_rates, AppError, AppResult, AppState, CurrentUser, Permission,
};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::ledger::{to_lines, Leg};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The source kind of a payment entry.
pub(crate) const PAYMENT_SOURCE: &str = "payment";

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(open_items))
        .routes(routes!(register_payment))
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct OpenItemParams {
    /// customer | supplier
    pub partner_type: Option<String>,
    pub partner_id: Option<Uuid>,
    pub account_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct OpenItem {
    pub line_id: Uuid,
    pub entry_id: Uuid,
    pub entry_number: Option<String>,
    #[schema(value_type = String, format = Date)]
    pub entry_date: NaiveDate,
    pub journal_code: String,
    pub reference: String,
    pub label: String,
    pub source_type: Option<String>,
    pub source_id: Option<Uuid>,
    pub account_id: Uuid,
    pub account_code: String,
    pub partner_type: Option<String>,
    pub partner_id: Option<Uuid>,
    pub partner_name: Option<String>,
    #[schema(value_type = Option<String>, format = Date)]
    pub due_date: Option<NaiveDate>,
    /// The line, positive for a debit, in the company currency.
    #[schema(value_type = String)]
    pub amount: Decimal,
    /// What is still open of it.
    #[schema(value_type = String)]
    pub residual: Decimal,
    pub currency: Option<String>,
    #[schema(value_type = Option<String>)]
    pub amount_currency: Option<Decimal>,
    #[schema(value_type = Option<String>)]
    pub residual_currency: Option<Decimal>,
}

/// The lines of reconcilable accounts that are still open, the oldest due first.
#[utoipa::path(get, path = "/accounting/open-items", tag = "accounting",
    params(OpenItemParams),
    responses((status = 200, body = Vec<OpenItem>), (status = 403, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn open_items(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(params): Query<OpenItemParams>,
) -> AppResult<Json<Vec<OpenItem>>> {
    user.require(Permission::AccountingRead)?;
    if let Some(t) = &params.partner_type {
        check_partner_type(t)?;
    }
    let mut conn = state.db.acquire().await?;
    let items = list_open_items(
        &mut conn,
        user.company_id,
        params.partner_type.as_deref(),
        params.partner_id,
        params.account_id,
    )
    .await?;
    Ok(Json(items))
}

/// The open items of the company, optionally of one partner type, partner or account.
pub(crate) async fn list_open_items(
    conn: &mut PgConnection,
    company_id: Uuid,
    partner_type: Option<&str>,
    partner_id: Option<Uuid>,
    account_id: Option<Uuid>,
) -> AppResult<Vec<OpenItem>> {
    Ok(sqlx::query_as(
        "SELECT l.id AS line_id, e.id AS entry_id, e.number AS entry_number, e.entry_date,
                j.code AS journal_code, e.reference, l.label, e.source_type, e.source_id,
                l.account_id, a.code AS account_code, l.partner_type, l.partner_id,
                CASE l.partner_type
                  WHEN 'customer' THEN (SELECT c.name FROM crm.customers c WHERE c.id = l.partner_id)
                  WHEN 'supplier' THEN (SELECT s.name FROM purchasing.suppliers s
                                         WHERE s.company_id = l.company_id AND s.id = l.partner_id)
                END AS partner_name,
                l.due_date, l.debit - l.credit AS amount, r.residual,
                l.currency::text AS currency, l.amount_currency, r.residual_currency
           FROM accounting.line_residuals r
           JOIN accounting.journal_lines l ON l.company_id = r.company_id AND l.id = r.line_id
           JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
           JOIN accounting.journals j ON j.company_id = e.company_id AND j.id = e.journal_id
           JOIN accounting.accounts a ON a.company_id = l.company_id AND a.id = l.account_id
          WHERE r.company_id = $1 AND e.status = 'posted'
            AND (r.residual <> 0 OR COALESCE(r.residual_currency, 0) <> 0)
            AND ($2::text IS NULL OR l.partner_type = $2)
            AND ($3::uuid IS NULL OR l.partner_id = $3)
            AND ($4::uuid IS NULL OR l.account_id = $4)
          ORDER BY COALESCE(l.due_date, e.entry_date), e.entry_date, e.number, l.line_no
          LIMIT 1000",
    )
    .bind(company_id)
    .bind(partner_type)
    .bind(partner_id)
    .bind(account_id)
    .fetch_all(conn)
    .await?)
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PaymentInput {
    /// customer (a receipt) | supplier (a payment)
    pub partner_type: String,
    pub partner_id: Uuid,
    /// A bank or cash journal with a default account.
    pub journal_id: Uuid,
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    #[schema(value_type = String, format = Date)]
    pub date: NaiveDate,
    /// What was received or paid, in `currency`.
    #[schema(value_type = String, example = "121.00")]
    pub amount: Decimal,
    /// The currency of the payment; the company currency when left out.
    pub currency: Option<String>,
    #[serde(default)]
    pub reference: String,
    /// An early-payment discount, in `currency`, that settles the rest of the open items.
    #[serde(default)]
    #[schema(value_type = Option<String>, example = "2.42")]
    pub discount: Option<Decimal>,
    /// The open items of the partner that the payment settles; none leaves it open on the
    /// account, to reconcile later.
    #[serde(default)]
    pub line_ids: Vec<Uuid>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Payment {
    pub entry_id: Uuid,
    pub entry_number: Option<String>,
    /// The reconciliation with the open items, when some were given.
    pub reconciliation: Option<Reconciliation>,
}

pub(crate) fn check_partner_type(t: &str) -> AppResult<()> {
    if t == "customer" || t == "supplier" {
        Ok(())
    } else {
        Err(AppError::Validation(
            "the partner type is customer or supplier".into(),
        ))
    }
}

pub(crate) async fn partner_name(
    conn: &mut PgConnection,
    user: &CurrentUser,
    kind: &str,
    id: Uuid,
) -> AppResult<String> {
    let name: Option<String> = if kind == "customer" {
        sqlx::query_scalar("SELECT name FROM crm.customers WHERE id = $1")
            .bind(id)
            .fetch_optional(conn)
            .await?
    } else {
        sqlx::query_scalar(
            "SELECT name FROM purchasing.suppliers WHERE company_id = $1 AND id = $2",
        )
        .bind(user.company_id)
        .bind(id)
        .fetch_optional(conn)
        .await?
    };
    name.ok_or(AppError::NotFound("partner"))
}

/// What the given lines leave open, signed (positive for a debit), in the payment's currency:
/// their residuals in the company currency, or in their own currency for a foreign payment. The
/// lines are locked as a reconciliation locks them.
pub(crate) async fn selected_open(
    conn: &mut PgConnection,
    user: &CurrentUser,
    line_ids: &[Uuid],
    currency: &str,
    company_currency: &str,
) -> AppResult<Decimal> {
    let mut ids = line_ids.to_vec();
    ids.sort();
    ids.dedup();
    sqlx::query(
        "SELECT 1 FROM accounting.journal_lines
          WHERE company_id = $1 AND id = ANY($2) ORDER BY id FOR UPDATE",
    )
    .bind(user.company_id)
    .bind(&ids)
    .execute(&mut *conn)
    .await?;
    let rows: Vec<(Option<String>, Decimal, Option<Decimal>)> = sqlx::query_as(
        "SELECT l.currency::text, r.residual, r.residual_currency
           FROM accounting.line_residuals r
           JOIN accounting.journal_lines l ON l.company_id = r.company_id AND l.id = r.line_id
          WHERE r.company_id = $1 AND r.line_id = ANY($2)",
    )
    .bind(user.company_id)
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    if rows.len() != ids.len() {
        return Err(AppError::NotFound("open item"));
    }
    let mut open = Decimal::ZERO;
    for (line_currency, residual, residual_currency) in rows {
        open += if currency == company_currency {
            residual
        } else if line_currency.as_deref() == Some(currency) {
            residual_currency.unwrap_or_default()
        } else {
            return Err(AppError::Validation(
                "a discount on a payment in another currency needs items in that currency".into(),
            ));
        };
    }
    Ok(open)
}

/// Registers a customer receipt or a supplier payment and reconciles it with the open items it
/// settles, in one transaction.
pub async fn register(
    conn: &mut PgConnection,
    user: &CurrentUser,
    input: PaymentInput,
) -> AppResult<Payment> {
    check_partner_type(&input.partner_type)?;
    if input.amount <= Decimal::ZERO || input.amount.scale() > 2 {
        return Err(AppError::Validation(
            "the amount is a positive amount with at most two decimals".into(),
        ));
    }
    let discount = input.discount.unwrap_or_default();
    if discount < Decimal::ZERO || discount.scale() > 2 {
        return Err(AppError::Validation(
            "the discount is a positive amount with at most two decimals".into(),
        ));
    }
    if !discount.is_zero() && input.line_ids.is_empty() {
        return Err(AppError::Validation(
            "a discount settles open items: choose the items the payment settles".into(),
        ));
    }
    let name = partner_name(&mut *conn, user, &input.partner_type, input.partner_id).await?;
    let journal: Option<(String, Option<Uuid>, bool)> = sqlx::query_as(
        "SELECT kind, default_account_id, active FROM accounting.journals
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(input.journal_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((kind, bank_account, active)) = journal else {
        return Err(AppError::NotFound("journal"));
    };
    if !(kind == "bank" || kind == "cash") || !active {
        return Err(AppError::Validation(
            "a payment goes in an active bank or cash journal".into(),
        ));
    }
    let bank_account = bank_account.ok_or_else(|| {
        AppError::Validation("the journal has no default account: add one to the journal".into())
    })?;
    let company_currency = exchange_rates::company_currency(&mut *conn, user.company_id).await?;
    let currency = input
        .currency
        .as_deref()
        .map(|c| c.trim().to_uppercase())
        .filter(|c| !c.is_empty())
        .unwrap_or_else(|| company_currency.clone());
    let rate = exchange_rates::rate_on(&mut *conn, user.company_id, &currency, input.date).await?;
    let customer = input.partner_type == "customer";
    if !discount.is_zero() {
        let open = selected_open(
            &mut *conn,
            user,
            &input.line_ids,
            &currency,
            &company_currency,
        )
        .await?;
        // What the customer owes is a debit; what is owed to a supplier is a credit.
        let open = if customer { open } else { -open };
        if input.amount + discount > open {
            return Err(AppError::Validation(format!(
                "the discount is more than the items leave open after the payment: at most {}",
                (open - input.amount).max(Decimal::ZERO)
            )));
        }
    }
    let (partner_role, discount_role) = if customer {
        ("receivable", "discount_granted")
    } else {
        ("payable", "discount_received")
    };
    // The payment goes to the account of the items it settles, so they can be matched even when
    // the mapping of the role changed since they were booked; only when every item is the
    // partner line of an invoice or credit note of that side, so that a selection cannot steer
    // the payment to another kind of account.
    let documents: &[&str] = if customer {
        &["customer_invoice", "customer_credit_note"]
    } else {
        &["supplier_invoice", "supplier_credit_note"]
    };
    let item_accounts: Vec<Option<Uuid>> = sqlx::query_scalar(
        "SELECT DISTINCT CASE WHEN e.source_type = ANY($3) THEN l.account_id END
           FROM accounting.journal_lines l
           JOIN accounting.journal_entries e ON e.company_id = l.company_id AND e.id = l.entry_id
          WHERE l.company_id = $1 AND l.id = ANY($2)",
    )
    .bind(user.company_id)
    .bind(&input.line_ids)
    .bind(documents)
    .fetch_all(&mut *conn)
    .await?;
    let partner_account = match item_accounts.as_slice() {
        [Some(account)] => *account,
        _ => accounting::account_for(&mut *conn, user.company_id, partner_role, None).await?,
    };
    // A receipt debits the bank and credits the receivable; a payment does the opposite.
    let sign = if customer {
        Decimal::ONE
    } else {
        -Decimal::ONE
    };
    let reference = input.reference.trim().to_string();
    let mut legs = vec![Leg {
        account_id: bank_account,
        label: reference.clone(),
        amount: sign * input.amount,
        tax_code: None,
        tax_tags: vec![],
        partner: false,
    }];
    if !discount.is_zero() {
        let account =
            accounting::account_for(&mut *conn, user.company_id, discount_role, None).await?;
        legs.push(Leg {
            account_id: account,
            label: "Early-payment discount".into(),
            amount: sign * discount,
            tax_code: None,
            tax_tags: vec![],
            partner: false,
        });
    }
    legs.push(Leg {
        account_id: partner_account,
        label: reference.clone(),
        amount: -sign * (input.amount + discount),
        tax_code: None,
        tax_tags: vec![],
        partner: true,
    });
    let foreign = currency != company_currency;
    let lines = to_lines(
        legs,
        rate,
        foreign.then_some(currency.as_str()),
        (input.partner_type.as_str(), input.partner_id),
        None,
    );
    let journal_id = input.journal_id;
    let id = Uuid::now_v7();
    let entry = accounting::post_entry(
        &mut *conn,
        user,
        NewEntry {
            journal_id,
            entry_date: input.date,
            reference: reference.clone(),
            memo: name,
            source: Some(Source {
                kind: PAYMENT_SOURCE.into(),
                id,
                purpose: String::new(),
            }),
            lines,
        },
    )
    .await?;
    let reconciliation = if input.line_ids.is_empty() {
        None
    } else {
        let own = entry
            .lines
            .iter()
            .find(|l| l.account_id == partner_account && l.partner_id.is_some())
            .map(|l| l.id)
            .ok_or(AppError::NotFound("payment line"))?;
        let mut ids = input.line_ids.clone();
        ids.push(own);
        Some(accounting::reconcile(&mut *conn, user, &ids).await?)
    };
    audit::record(
        &mut *conn,
        user,
        "payment",
        id,
        "registered",
        serde_json::json!({
            "entry_id": entry.id,
            "partner_type": input.partner_type,
            "partner_id": input.partner_id,
            "amount": input.amount.to_string(),
            "currency": currency,
            "discount": discount.to_string(),
            "lines": input.line_ids,
        }),
    )
    .await?;
    Ok(Payment {
        entry_id: entry.id,
        entry_number: entry.number,
        reconciliation,
    })
}

/// Registers a customer receipt or a supplier payment in a bank or cash journal and reconciles
/// it with the open items it settles.
#[utoipa::path(post, path = "/accounting/payments", tag = "accounting",
    request_body = PaymentInput,
    responses((status = 201, body = Payment), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "A closed period"),
              (status = 422, body = ErrorBody)))]
async fn register_payment(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<PaymentInput>,
) -> AppResult<(StatusCode, Json<Payment>)> {
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    let payment = register(&mut tx, &user, input).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(payment)))
}
