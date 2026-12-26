//! Where documents post to (ADR 0123, phase L2). An account mapping gives the account of a
//! posting role for the company, and may be overridden per product family or per product. A tax
//! mapping gives, per direction, VAT regime and rate, the VAT account and the tax grid tags.
//!
//! The modules with documents resolve their accounts here when they post. A missing mapping is a
//! 422 that names the role (and the product) or the VAT regime and rate: nothing goes to a
//! suspense account, and the document is not saved either.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{audit, new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// A posting role: (code, what it is for, can be overridden per product, account of the generic
/// chart).
pub const ROLES: [(&str, &str, bool, &str); 22] = [
    ("receivable", "Amounts customers owe", false, "1100"),
    ("payable", "Amounts owed to suppliers", false, "2000"),
    ("sales_goods", "Revenue from goods", true, "4000"),
    ("sales_services", "Revenue from services", true, "4100"),
    ("stock", "Value of the stock", true, "1200"),
    (
        "goods_received_not_invoiced",
        "Goods received and not yet invoiced",
        true,
        "2150",
    ),
    ("cost_of_goods_sold", "Cost of goods shipped", true, "5000"),
    (
        "price_difference",
        "Supplier price differences and cost adjustments",
        true,
        "5100",
    ),
    (
        "stock_adjustment",
        "Stock found or lost in counts and adjustments",
        true,
        "5200",
    ),
    ("scrap", "Scrapped stock", true, "5300"),
    ("work_in_progress", "Production in progress", true, "1250"),
    (
        "service_cost",
        "Parts used for repairs and field service",
        true,
        "5400",
    ),
    (
        "purchase_expense",
        "Purchases that are not stocked",
        true,
        "6000",
    ),
    (
        "production_labour",
        "Labour added to the cost of production",
        false,
        "5500",
    ),
    (
        "opening_balance",
        "Stock that was on hand before the stock was valued or posted",
        false,
        "3900",
    ),
    (
        "exchange_gain",
        "Exchange gains realised when foreign amounts are reconciled",
        false,
        "4950",
    ),
    (
        "exchange_loss",
        "Exchange losses realised when foreign amounts are reconciled",
        false,
        "6900",
    ),
    (
        "discount_granted",
        "Early-payment discounts given to customers",
        false,
        "6050",
    ),
    (
        "discount_received",
        "Early-payment discounts taken from suppliers",
        false,
        "4960",
    ),
    (
        "unrealised_exchange_gain",
        "Exchange gains on foreign items that are still open, booked by a revaluation",
        false,
        "4950",
    ),
    (
        "unrealised_exchange_loss",
        "Exchange losses on foreign items that are still open, booked by a revaluation",
        false,
        "6900",
    ),
    (
        "retained_earnings",
        "The result of a fiscal year when it is closed",
        false,
        "3100",
    ),
];

/// The VAT regimes of the documents (`core::vat`).
pub const VAT_REGIMES: [&str; 4] = [
    "domestic",
    "domestic_reverse_charge",
    "intra_eu",
    "outside_eu",
];

fn role(code: &str) -> Option<&'static (&'static str, &'static str, bool, &'static str)> {
    ROLES.iter().find(|r| r.0 == code)
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct AccountMapping {
    pub id: Uuid,
    /// One of the posting roles, such as `sales_goods`.
    pub role: String,
    /// Set when the mapping is for one product family.
    pub product_family_id: Option<Uuid>,
    /// Set when the mapping is for one product.
    pub product_id: Option<Uuid>,
    pub account_id: Uuid,
    pub account_code: String,
    pub account_name: String,
    pub version: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AccountMappingInput {
    pub role: String,
    pub product_family_id: Option<Uuid>,
    pub product_id: Option<Uuid>,
    pub account_id: Uuid,
    /// The version that was read, for `PUT`.
    pub version: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PostingRole {
    pub code: String,
    pub description: String,
    /// Whether a product family or a product can have its own account for this role.
    pub per_product: bool,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct TaxMapping {
    pub id: Uuid,
    /// sales | purchase
    pub direction: String,
    /// domestic | domestic_reverse_charge | intra_eu | outside_eu
    pub vat_regime: String,
    /// The rate charged; 0 for sales without VAT. For purchases without VAT: the rate at which
    /// the company owes it itself (reverse charge), or 0 when it does not.
    #[schema(value_type = String, example = "21.00")]
    pub vat_rate: Decimal,
    /// The VAT account: for purchases, of the deductible VAT. Only needed when there is VAT to
    /// post.
    pub account_id: Option<Uuid>,
    /// Reverse charge on purchases: the account of the VAT that is due.
    pub due_account_id: Option<Uuid>,
    pub tax_code: String,
    /// Tax grid tags of the base (net) lines.
    pub base_tags: Vec<String>,
    /// Tax grid tags of the VAT line.
    pub tax_tags: Vec<String>,
    /// Tax grid tags of the line of the VAT that is due.
    pub due_tags: Vec<String>,
    pub version: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct TaxMappingInput {
    pub direction: String,
    pub vat_regime: String,
    #[schema(value_type = String, example = "21.00")]
    pub vat_rate: Decimal,
    pub account_id: Option<Uuid>,
    /// Only for purchases without VAT, with a rate.
    pub due_account_id: Option<Uuid>,
    #[serde(default)]
    pub tax_code: String,
    #[serde(default)]
    pub base_tags: Vec<String>,
    #[serde(default)]
    pub tax_tags: Vec<String>,
    #[serde(default)]
    pub due_tags: Vec<String>,
    /// The version that was read, for `PUT`.
    pub version: Option<i64>,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
pub struct DeleteParams {
    /// The version that was read.
    pub version: Option<i64>,
}

/// A product as the posting rules see it: its id, its family and its code for the messages.
#[derive(Debug, Clone, Copy)]
pub struct ProductRef<'a> {
    pub id: Uuid,
    pub family_id: Option<Uuid>,
    pub code: &'a str,
}

/// Whether the company's documents post to the ledger: automatic posting is on and the
/// accounting module is enabled for the company.
pub async fn posting_active(conn: &mut PgConnection, company_id: Uuid) -> AppResult<bool> {
    let active: Option<bool> = sqlx::query_scalar(
        "SELECT s.automatic_posting AND NOT ('accounting' = ANY (c.disabled_modules))
           FROM accounting.settings s JOIN core.companies c ON c.id = s.company_id
          WHERE s.company_id = $1",
    )
    .bind(company_id)
    .fetch_optional(conn)
    .await?;
    Ok(active.unwrap_or(false))
}

/// The account of a role: the product's own mapping, else its family's, else the company's.
pub async fn account_for(
    conn: &mut PgConnection,
    company_id: Uuid,
    role_code: &str,
    product: Option<ProductRef<'_>>,
) -> AppResult<Uuid> {
    let found: Option<Uuid> = sqlx::query_scalar(
        "SELECT account_id FROM accounting.account_mappings
          WHERE company_id = $1 AND role = $2
            AND ((product_id IS NULL AND product_family_id IS NULL)
                 OR product_id = $3 OR product_family_id = $4)
          ORDER BY (product_id IS NOT NULL) DESC, (product_family_id IS NOT NULL) DESC
          LIMIT 1",
    )
    .bind(company_id)
    .bind(role_code)
    .bind(product.map(|p| p.id))
    .bind(product.and_then(|p| p.family_id))
    .fetch_optional(conn)
    .await?;
    found.ok_or_else(|| {
        let what = match product {
            Some(p) => format!(" (product {})", p.code),
            None => String::new(),
        };
        AppError::Validation(format!(
            "no account is mapped for {role_code}{what}: add an account mapping in the accounting settings"
        ))
    })
}

/// The tax mapping of a direction, VAT regime and rate. A 422 names them when there is none.
pub async fn tax_for(
    conn: &mut PgConnection,
    company_id: Uuid,
    direction: &str,
    vat_regime: &str,
    vat_rate: Decimal,
) -> AppResult<TaxMapping> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_TAX} WHERE company_id = $1 AND direction = $2 AND vat_regime = $3 AND vat_rate = $4"
    )))
    .bind(company_id)
    .bind(direction)
    .bind(vat_regime)
    .bind(vat_rate)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| {
        AppError::Validation(format!(
            "no VAT mapping for {direction}, {vat_regime}, {}%: add a tax mapping in the accounting settings",
            vat_rate.normalize()
        ))
    })
}

/// The roles of automatic posting that have no account for the company as a whole. Closing a year
/// asks for its own account when it is needed: a company that exports its entries never does.
pub(crate) async fn missing_company_roles(
    conn: &mut PgConnection,
    company_id: Uuid,
) -> AppResult<Vec<&'static str>> {
    let mapped: Vec<String> = sqlx::query_scalar(
        "SELECT role FROM accounting.account_mappings
          WHERE company_id = $1 AND product_id IS NULL AND product_family_id IS NULL",
    )
    .bind(company_id)
    .fetch_all(conn)
    .await?;
    Ok(ROLES
        .iter()
        .map(|r| r.0)
        .filter(|r| *r != "retained_earnings" && !mapped.iter().any(|m| m == r))
        .collect())
}

const SELECT_MAPPING: &str = "SELECT m.id, m.role, m.product_family_id, m.product_id, m.account_id,
            a.code AS account_code, a.name AS account_name, m.version
       FROM accounting.account_mappings m
       JOIN accounting.accounts a ON a.company_id = m.company_id AND a.id = m.account_id";

const SELECT_TAX: &str = "SELECT id, direction, vat_regime, vat_rate, account_id, due_account_id,
            tax_code, base_tags, tax_tags, due_tags, version
       FROM accounting.tax_mappings";

async fn load_mapping(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<AccountMapping> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_MAPPING} WHERE m.company_id = $1 AND m.id = $2"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("account mapping"))
}

async fn load_tax(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<TaxMapping> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_TAX} WHERE company_id = $1 AND id = $2"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound("tax mapping"))
}

fn check_mapping(i: &AccountMappingInput) -> AppResult<()> {
    let Some(r) = role(&i.role) else {
        return Err(AppError::Validation(format!(
            "the role is one of {}",
            ROLES.map(|r| r.0).join(", ")
        )));
    };
    if i.product_family_id.is_some() && i.product_id.is_some() {
        return Err(AppError::Validation(
            "a mapping is for a product family or a product, not both".into(),
        ));
    }
    if !r.2 && (i.product_family_id.is_some() || i.product_id.is_some()) {
        return Err(AppError::Validation(format!(
            "{} has one account for the company, not per product",
            r.0
        )));
    }
    Ok(())
}

fn check_tax(i: &TaxMappingInput) -> AppResult<()> {
    if !matches!(i.direction.as_str(), "sales" | "purchase") {
        return Err(AppError::Validation(
            "the direction is sales or purchase".into(),
        ));
    }
    if !VAT_REGIMES.contains(&i.vat_regime.as_str()) {
        return Err(AppError::Validation(format!(
            "the VAT regime is one of {}",
            VAT_REGIMES.join(", ")
        )));
    }
    if i.vat_rate < Decimal::ZERO
        || i.vat_rate > Decimal::ONE_HUNDRED
        || i.vat_rate.round_dp(2) != i.vat_rate
    {
        return Err(AppError::Validation(
            "the VAT rate is 0 to 100 with at most 2 decimals".into(),
        ));
    }
    let exempt = tradocraft_core::vat::vat_exempt_for_regime(&i.vat_regime);
    if exempt && i.direction == "sales" && !i.vat_rate.is_zero() {
        return Err(AppError::Validation(format!(
            "{} charges no VAT: its rate is 0",
            i.vat_regime
        )));
    }
    let reverse_charge = exempt && i.direction == "purchase" && !i.vat_rate.is_zero();
    if !reverse_charge && (i.due_account_id.is_some() || !i.due_tags.is_empty()) {
        return Err(AppError::Validation(
            "VAT that is due is only for purchases without VAT, with a rate".into(),
        ));
    }
    if i.tax_code.chars().count() > 32 {
        return Err(AppError::Validation(
            "the tax code has at most 32 characters".into(),
        ));
    }
    for tag in i.base_tags.iter().chain(&i.tax_tags).chain(&i.due_tags) {
        if tag.trim().is_empty() || tag.chars().count() > 32 {
            return Err(AppError::Validation(
                "a tax grid tag has 1 to 32 characters".into(),
            ));
        }
    }
    Ok(())
}

fn mapping_error(e: sqlx::Error) -> AppError {
    match AppError::from(e) {
        AppError::Conflict(_) => {
            AppError::Conflict("this role already has an account for that scope".into())
        }
        AppError::Validation(_) => AppError::Validation("unknown account".into()),
        other => other,
    }
}

fn tax_error(e: sqlx::Error) -> AppError {
    match AppError::from(e) {
        AppError::Conflict(_) => AppError::Conflict(
            "a tax mapping for this direction, VAT regime and rate already exists".into(),
        ),
        AppError::Validation(_) => AppError::Validation("unknown account".into()),
        other => other,
    }
}

pub(crate) async fn insert_mapping(
    conn: &mut PgConnection,
    company_id: Uuid,
    i: &AccountMappingInput,
) -> AppResult<Uuid> {
    check_mapping(i)?;
    let id = new_id();
    sqlx::query(
        "INSERT INTO accounting.account_mappings
             (id, company_id, role, product_family_id, product_id, account_id)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(company_id)
    .bind(&i.role)
    .bind(i.product_family_id)
    .bind(i.product_id)
    .bind(i.account_id)
    .execute(conn)
    .await
    .map_err(mapping_error)?;
    Ok(id)
}

pub(crate) async fn insert_tax(
    conn: &mut PgConnection,
    company_id: Uuid,
    i: &TaxMappingInput,
) -> AppResult<Uuid> {
    check_tax(i)?;
    let id = new_id();
    sqlx::query(
        "INSERT INTO accounting.tax_mappings
             (id, company_id, direction, vat_regime, vat_rate, account_id, tax_code, base_tags, tax_tags,
              due_account_id, due_tags)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
    )
    .bind(id)
    .bind(company_id)
    .bind(&i.direction)
    .bind(&i.vat_regime)
    .bind(i.vat_rate)
    .bind(i.account_id)
    .bind(i.tax_code.trim())
    .bind(trimmed(&i.base_tags))
    .bind(trimmed(&i.tax_tags))
    .bind(i.due_account_id)
    .bind(trimmed(&i.due_tags))
    .execute(conn)
    .await
    .map_err(tax_error)?;
    Ok(id)
}

fn trimmed(tags: &[String]) -> Vec<String> {
    tags.iter().map(|t| t.trim().to_string()).collect()
}

/// The posting roles and what each is for.
#[utoipa::path(get, path = "/accounting/posting-roles", tag = "accounting",
    responses((status = 200, body = Vec<PostingRole>), (status = 403, body = ErrorBody)))]
pub(crate) async fn list_roles(user: CurrentUser) -> AppResult<Json<Vec<PostingRole>>> {
    user.require(Permission::AccountingRead)?;
    Ok(Json(
        ROLES
            .iter()
            .map(|r| PostingRole {
                code: r.0.into(),
                description: r.1.into(),
                per_product: r.2,
            })
            .collect(),
    ))
}

#[utoipa::path(get, path = "/accounting/account-mappings", tag = "accounting",
    responses((status = 200, body = Vec<AccountMapping>), (status = 403, body = ErrorBody)))]
pub(crate) async fn list_mappings(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<AccountMapping>>> {
    user.require(Permission::AccountingRead)?;
    let items = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_MAPPING} WHERE m.company_id = $1
          ORDER BY m.role, m.product_id IS NOT NULL, m.product_family_id IS NOT NULL, m.id"
    )))
    .bind(user.company_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(items))
}

/// Maps a role to an account, for the company or one product family or product (audited).
#[utoipa::path(post, path = "/accounting/account-mappings", tag = "accounting", request_body = AccountMappingInput,
    responses((status = 201, body = AccountMapping), (status = 403, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn create_mapping(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<AccountMappingInput>,
) -> AppResult<(StatusCode, Json<AccountMapping>)> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    let id = insert_mapping(&mut tx, user.company_id, &input).await?;
    let saved = load_mapping(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "account_mapping",
        id,
        "created",
        serde_json::to_value(&saved).unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(saved)))
}

/// Changes the account of a mapping (audited). Its role and scope are fixed.
#[utoipa::path(put, path = "/accounting/account-mappings/{id}", tag = "accounting", params(("id" = Uuid, Path)),
    request_body = AccountMappingInput,
    responses((status = 200, body = AccountMapping), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn update_mapping(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<AccountMappingInput>,
) -> AppResult<Json<AccountMapping>> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    lock_row(
        &mut tx,
        "account_mappings",
        user.company_id,
        id,
        "account mapping",
    )
    .await?;
    let old = load_mapping(&mut tx, user.company_id, id).await?;
    tradocraft_core::concurrency::check_version(input.version, old.version, "the mapping")?;
    if input.role != old.role
        || input.product_family_id != old.product_family_id
        || input.product_id != old.product_id
    {
        return Err(AppError::Validation(
            "the role and scope of a mapping are fixed: add a new mapping instead".into(),
        ));
    }
    sqlx::query(
        "UPDATE accounting.account_mappings SET account_id = $3, updated_at = now()
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(input.account_id)
    .execute(&mut *tx)
    .await
    .map_err(mapping_error)?;
    let saved = load_mapping(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "account_mapping",
        id,
        "updated",
        serde_json::json!({ "old": old, "new": saved }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(saved))
}

/// Removes a mapping (audited). A company mapping cannot be removed while automatic posting is
/// on, because every document would then fail to post.
#[utoipa::path(delete, path = "/accounting/account-mappings/{id}", tag = "accounting",
    params(("id" = Uuid, Path), DeleteParams),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody)))]
pub(crate) async fn delete_mapping(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(params): Query<DeleteParams>,
) -> AppResult<StatusCode> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    crate::periods::lock_settings(&mut tx, user.company_id).await?;
    lock_row(
        &mut tx,
        "account_mappings",
        user.company_id,
        id,
        "account mapping",
    )
    .await?;
    let old = load_mapping(&mut tx, user.company_id, id).await?;
    tradocraft_core::concurrency::check_version(params.version, old.version, "the mapping")?;
    if old.product_id.is_none()
        && old.product_family_id.is_none()
        && automatic_posting(&mut tx, user.company_id).await?
    {
        return Err(AppError::Conflict(format!(
            "automatic posting is on and needs an account for {}: change the account instead",
            old.role
        )));
    }
    sqlx::query("DELETE FROM accounting.account_mappings WHERE company_id = $1 AND id = $2")
        .bind(user.company_id)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    audit::record(
        &mut tx,
        &user,
        "account_mapping",
        id,
        "deleted",
        serde_json::to_value(&old).unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(get, path = "/accounting/tax-mappings", tag = "accounting",
    responses((status = 200, body = Vec<TaxMapping>), (status = 403, body = ErrorBody)))]
pub(crate) async fn list_tax_mappings(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<TaxMapping>>> {
    user.require(Permission::AccountingRead)?;
    let items = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_TAX} WHERE company_id = $1 ORDER BY direction, vat_regime, vat_rate"
    )))
    .bind(user.company_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(items))
}

/// Adds a tax mapping (audited).
#[utoipa::path(post, path = "/accounting/tax-mappings", tag = "accounting", request_body = TaxMappingInput,
    responses((status = 201, body = TaxMapping), (status = 403, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn create_tax_mapping(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<TaxMappingInput>,
) -> AppResult<(StatusCode, Json<TaxMapping>)> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    let id = insert_tax(&mut tx, user.company_id, &input).await?;
    let saved = load_tax(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "tax_mapping",
        id,
        "created",
        serde_json::to_value(&saved).unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(saved)))
}

/// Changes the account, tax code or tags of a tax mapping (audited). Its direction, regime and
/// rate are fixed.
#[utoipa::path(put, path = "/accounting/tax-mappings/{id}", tag = "accounting", params(("id" = Uuid, Path)),
    request_body = TaxMappingInput,
    responses((status = 200, body = TaxMapping), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn update_tax_mapping(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<TaxMappingInput>,
) -> AppResult<Json<TaxMapping>> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    lock_row(&mut tx, "tax_mappings", user.company_id, id, "tax mapping").await?;
    let old = load_tax(&mut tx, user.company_id, id).await?;
    tradocraft_core::concurrency::check_version(input.version, old.version, "the tax mapping")?;
    check_tax(&input)?;
    if input.direction != old.direction
        || input.vat_regime != old.vat_regime
        || input.vat_rate != old.vat_rate
    {
        return Err(AppError::Validation(
            "the direction, VAT regime and rate of a tax mapping are fixed: add a new one instead"
                .into(),
        ));
    }
    sqlx::query(
        "UPDATE accounting.tax_mappings
            SET account_id = $3, tax_code = $4, base_tags = $5, tax_tags = $6,
                due_account_id = $7, due_tags = $8, updated_at = now()
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(input.account_id)
    .bind(input.tax_code.trim())
    .bind(trimmed(&input.base_tags))
    .bind(trimmed(&input.tax_tags))
    .bind(input.due_account_id)
    .bind(trimmed(&input.due_tags))
    .execute(&mut *tx)
    .await
    .map_err(tax_error)?;
    let saved = load_tax(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "tax_mapping",
        id,
        "updated",
        serde_json::json!({ "old": old, "new": saved }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(saved))
}

/// Removes a tax mapping (audited). Documents with that regime and rate then fail to post.
#[utoipa::path(delete, path = "/accounting/tax-mappings/{id}", tag = "accounting",
    params(("id" = Uuid, Path), DeleteParams),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody)))]
pub(crate) async fn delete_tax_mapping(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(params): Query<DeleteParams>,
) -> AppResult<StatusCode> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    lock_row(&mut tx, "tax_mappings", user.company_id, id, "tax mapping").await?;
    let old = load_tax(&mut tx, user.company_id, id).await?;
    tradocraft_core::concurrency::check_version(params.version, old.version, "the tax mapping")?;
    sqlx::query("DELETE FROM accounting.tax_mappings WHERE company_id = $1 AND id = $2")
        .bind(user.company_id)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    audit::record(
        &mut tx,
        &user,
        "tax_mapping",
        id,
        "deleted",
        serde_json::to_value(&old).unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn lock_row(
    conn: &mut PgConnection,
    table: &'static str,
    company_id: Uuid,
    id: Uuid,
    what: &'static str,
) -> AppResult<()> {
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "SELECT 1 FROM accounting.{table} WHERE company_id = $1 AND id = $2 FOR UPDATE"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound(what))?;
    Ok(())
}

async fn automatic_posting(conn: &mut PgConnection, company_id: Uuid) -> AppResult<bool> {
    let on: Option<bool> = sqlx::query_scalar(
        "SELECT automatic_posting FROM accounting.settings WHERE company_id = $1",
    )
    .bind(company_id)
    .fetch_optional(conn)
    .await?;
    Ok(on.unwrap_or(false))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn tax(regime: &str, rate: Decimal) -> TaxMappingInput {
        TaxMappingInput {
            direction: "sales".into(),
            vat_regime: regime.into(),
            vat_rate: rate,
            account_id: None,
            due_account_id: None,
            tax_code: String::new(),
            base_tags: vec![],
            tax_tags: vec![],
            due_tags: vec![],
            version: None,
        }
    }

    #[test]
    fn roles_are_unique_and_partners_are_per_company() {
        let mut codes: Vec<_> = ROLES.iter().map(|r| r.0).collect();
        codes.sort();
        codes.dedup();
        assert_eq!(codes.len(), ROLES.len());
        let m = |role: &str, product: bool| AccountMappingInput {
            role: role.into(),
            product_family_id: None,
            product_id: product.then(Uuid::nil),
            account_id: Uuid::nil(),
            version: None,
        };
        assert!(check_mapping(&m("receivable", false)).is_ok());
        assert!(check_mapping(&m("receivable", true)).is_err());
        assert!(check_mapping(&m("sales_goods", true)).is_ok());
        assert!(check_mapping(&m("suspense", false)).is_err());
    }

    #[test]
    fn regimes_without_vat_have_rate_zero() {
        assert!(check_tax(&tax("domestic", dec!(21))).is_ok());
        assert!(check_tax(&tax("intra_eu", dec!(0))).is_ok());
        assert!(check_tax(&tax("intra_eu", dec!(21))).is_err());
        assert!(check_tax(&tax("domestic", dec!(21.005))).is_err());
        assert!(check_tax(&tax("export", dec!(0))).is_err());
        // On a purchase it is the rate of the reverse charge, with an account for the VAT due.
        let purchase = |regime: &str, rate: Decimal| TaxMappingInput {
            direction: "purchase".into(),
            due_account_id: Some(Uuid::nil()),
            ..tax(regime, rate)
        };
        assert!(check_tax(&purchase("intra_eu", dec!(21))).is_ok());
        assert!(check_tax(&purchase("intra_eu", dec!(0))).is_err());
        assert!(check_tax(&purchase("domestic", dec!(21))).is_err());
    }
}
