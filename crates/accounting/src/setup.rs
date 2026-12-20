//! `POST /accounting/setup`: gives a company what it needs to post (ADR 0123). This is the
//! generic chart of accounts, the journals, the standard analytic dimensions and the fiscal
//! year that holds today. It only adds what is missing, so it is safe to run again. Country
//! charts come as localisation packs later.

use axum::extract::State;
use axum::Json;
use chrono::{Datelike, NaiveDate};
use serde::Serialize;
use sqlx::PgConnection;
use tradocraft_core::{audit, AppResult, AppState, CurrentUser, Permission};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::accounts::{self, AccountInput};
use crate::analytics::{self, STANDARD_DIMENSIONS};
use crate::journals::{self, JournalInput};
use crate::periods::{self, FiscalYearInput};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The generic, country-neutral chart: (code, name, kind, subkind, reconcilable).
pub const GENERIC_CHART: [(&str, &str, &str, &str, bool); 26] = [
    ("1000", "Bank", "asset", "bank", true),
    ("1010", "Cash", "asset", "cash", false),
    ("1100", "Trade receivables", "asset", "receivable", true),
    ("1200", "Stock", "asset", "stock", false),
    ("1300", "VAT receivable", "asset", "vat", false),
    ("1400", "Prepaid expenses", "asset", "", false),
    ("1500", "Fixed assets", "asset", "fixed_asset", false),
    (
        "1510",
        "Accumulated depreciation",
        "asset",
        "fixed_asset",
        false,
    ),
    ("2000", "Trade payables", "liability", "payable", true),
    ("2100", "VAT payable", "liability", "vat", false),
    ("2150", "Goods received not invoiced", "liability", "", true),
    ("2200", "Accrued expenses", "liability", "", false),
    ("2300", "Loans", "liability", "", false),
    ("3000", "Share capital", "equity", "", false),
    ("3100", "Retained earnings", "equity", "", false),
    ("3900", "Opening balance", "equity", "", false),
    ("4000", "Sales of goods", "income", "", false),
    ("4100", "Sales of services", "income", "", false),
    ("4900", "Other income", "income", "", false),
    ("4950", "Exchange gains", "income", "", false),
    ("5000", "Cost of goods sold", "expense", "", false),
    ("5100", "Price differences", "expense", "", false),
    ("5200", "Stock adjustments", "expense", "", false),
    ("6000", "Operating expenses", "expense", "", false),
    ("6100", "Depreciation", "expense", "", false),
    (
        "6900",
        "Bank charges and exchange losses",
        "expense",
        "",
        false,
    ),
];

/// The journals: (code, name, kind, default account code).
pub const STANDARD_JOURNALS: [(&str, &str, &str, Option<&str>); 8] = [
    ("SAL", "Sales", "sales", None),
    ("PUR", "Purchases", "purchase", None),
    ("BNK", "Bank", "bank", Some("1000")),
    ("CSH", "Cash", "cash", Some("1010")),
    ("STK", "Stock", "stock", None),
    ("GEN", "General", "general", None),
    ("OPN", "Opening", "opening", None),
    ("CLS", "Closing", "closing", None),
];

#[derive(Debug, Default, Serialize, ToSchema)]
pub struct SetupResult {
    pub accounts_created: u32,
    pub journals_created: u32,
    pub dimensions_created: u32,
    /// The fiscal year created for today, if there was none.
    pub fiscal_year_id: Option<Uuid>,
}

async fn exists(
    conn: &mut PgConnection,
    sql: &'static str,
    company_id: Uuid,
    code: &str,
) -> AppResult<Option<Uuid>> {
    Ok(sqlx::query_scalar(sql)
        .bind(company_id)
        .bind(code)
        .fetch_optional(conn)
        .await?)
}

/// Adds what is missing of the generic setup.
pub async fn apply_generic(
    conn: &mut PgConnection,
    company_id: Uuid,
    today: NaiveDate,
) -> AppResult<SetupResult> {
    let mut out = SetupResult::default();
    periods::lock_settings(&mut *conn, company_id).await?;
    for (code, name, kind, subkind, reconcilable) in GENERIC_CHART {
        let known = exists(
            &mut *conn,
            "SELECT id FROM accounting.accounts WHERE company_id = $1 AND code = $2",
            company_id,
            code,
        )
        .await?;
        if known.is_none() {
            accounts::insert(
                &mut *conn,
                company_id,
                &AccountInput {
                    code: code.into(),
                    name: name.into(),
                    name_translations: Default::default(),
                    kind: kind.into(),
                    subkind: subkind.into(),
                    reconcilable,
                    active: true,
                    parent_id: None,
                    version: None,
                },
            )
            .await?;
            out.accounts_created += 1;
        }
    }
    for (code, name, kind, account) in STANDARD_JOURNALS {
        let known = exists(
            &mut *conn,
            "SELECT id FROM accounting.journals WHERE company_id = $1 AND code = $2",
            company_id,
            code,
        )
        .await?;
        if known.is_some() {
            continue;
        }
        let default_account_id = match account {
            Some(a) => {
                exists(
                    &mut *conn,
                    "SELECT id FROM accounting.accounts WHERE company_id = $1 AND code = $2",
                    company_id,
                    a,
                )
                .await?
            }
            None => None,
        };
        journals::insert(
            &mut *conn,
            company_id,
            &JournalInput {
                code: code.into(),
                name: name.into(),
                kind: kind.into(),
                default_account_id,
                active: true,
                version: None,
            },
        )
        .await?;
        out.journals_created += 1;
    }
    for (code, name) in STANDARD_DIMENSIONS {
        let known = exists(
            &mut *conn,
            "SELECT id FROM accounting.analytic_dimensions WHERE company_id = $1 AND code = $2",
            company_id,
            code,
        )
        .await?;
        if known.is_none() {
            analytics::insert_dimension(&mut *conn, company_id, code, name).await?;
            out.dimensions_created += 1;
        }
    }
    let has_year: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM accounting.fiscal_years
                         WHERE company_id = $1 AND $2 BETWEEN start_date AND end_date)",
    )
    .bind(company_id)
    .bind(today)
    .fetch_one(&mut *conn)
    .await?;
    if !has_year {
        let start = NaiveDate::from_ymd_opt(today.year(), 1, 1).unwrap_or(today);
        let end = NaiveDate::from_ymd_opt(today.year(), 12, 31).unwrap_or(today);
        out.fiscal_year_id = Some(
            periods::insert_year(
                &mut *conn,
                company_id,
                &FiscalYearInput {
                    name: None,
                    start_date: start,
                    end_date: Some(end),
                },
            )
            .await?,
        );
    }
    Ok(out)
}

/// Gives the company the generic chart of accounts, the journals, the standard analytic
/// dimensions and a fiscal year for the current calendar year. Only what is missing is added.
#[utoipa::path(post, path = "/accounting/setup", tag = "accounting",
    responses((status = 200, body = SetupResult), (status = 403, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "A fiscal year overlaps the current calendar year without holding today")))]
pub(crate) async fn setup(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<SetupResult>> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    let done = apply_generic(&mut tx, user.company_id, tradocraft_core::today()).await?;
    audit::record(
        &mut tx,
        &user,
        "accounting_setup",
        user.company_id,
        "applied",
        serde_json::to_value(&done).unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(done))
}
