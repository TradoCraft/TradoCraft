use crate::supplier_prices;
use crate::suppliers::normalize_currency;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{audit, new_id, AppError, AppResult, CurrentUser};
use utoipa::ToSchema;
use uuid::Uuid;

/// A product as a supplier offers it: the supplier's code and name for it and the terms of
/// buying it (ADR 0110). Its list prices are dated price sets, see [`crate::supplier_prices`].
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct SupplierProduct {
    pub id: Uuid,
    pub company_id: Uuid,
    pub supplier_id: Uuid,
    pub supplier_name: String,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub supplier_product_code: String,
    pub supplier_product_name: String,
    pub currency: String,
    /// The list price in effect today at the minimum order quantity; null when there is none.
    #[schema(value_type = Option<String>)]
    pub unit_price: Option<Decimal>,
    /// `unit_price` less the supplier's discount (not for a non-discountable product).
    #[schema(value_type = Option<String>)]
    pub net_unit_price: Option<Decimal>,
    #[schema(value_type = String)]
    pub moq: Decimal,
    /// Orders are placed in multiples of this quantity; null: none.
    #[schema(value_type = Option<String>)]
    pub order_multiple: Option<Decimal>,
    pub lead_time_days: i32,
    pub is_preferred: bool,
    /// The supplier has no list price for the product.
    pub price_on_request: bool,
    /// The list price is a guide.
    pub price_is_indicative: bool,
    /// The supplier's discount does not apply.
    pub non_discountable: bool,
    /// The supplier's page or datasheet of the product (`https`), or empty.
    pub url: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Payload to create or replace a supplier product. The fields of ADR 0110 (`order_multiple`,
/// the three price flags, `url`) keep their stored value when omitted, so a client that does not
/// know them changes nothing.
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct SetSupplierProductInput {
    pub supplier_product_code: Option<String>,
    pub supplier_product_name: Option<String>,
    pub currency: Option<String>,
    /// A list price at the minimum order quantity. When it differs from the price in effect it is
    /// stored as a price that starts today. Omit it to leave the prices alone.
    #[schema(value_type = Option<String>)]
    pub unit_price: Option<Decimal>,
    #[schema(value_type = Option<String>)]
    pub moq: Option<Decimal>,
    /// Zero removes the order multiple.
    #[schema(value_type = Option<String>)]
    pub order_multiple: Option<Decimal>,
    pub lead_time_days: Option<i32>,
    pub is_preferred: Option<bool>,
    pub price_on_request: Option<bool>,
    pub price_is_indicative: Option<bool>,
    pub non_discountable: Option<bool>,
    pub url: Option<String>,
}

/// The list price in effect today at the minimum order quantity, per supplier product.
const SELECT_QUERY: &str = r#"
    SELECT sp.id, sp.company_id, sp.supplier_id, s.name AS supplier_name,
           sp.product_id, p.code AS product_code, p.name AS product_name,
           sp.supplier_product_code, sp.supplier_product_name, sp.currency,
           cur.unit_price,
           CASE WHEN sp.non_discountable THEN cur.unit_price
                ELSE round(cur.unit_price * (100 - s.discount_percent) / 100, 4)
           END AS net_unit_price,
           sp.moq, sp.order_multiple, sp.lead_time_days, sp.is_preferred,
           sp.price_on_request, sp.price_is_indicative, sp.non_discountable, sp.url,
           sp.created_at, sp.updated_at
    FROM purchasing.supplier_products sp
    JOIN purchasing.suppliers s ON s.id = sp.supplier_id
    JOIN products.products p ON p.id = sp.product_id
    LEFT JOIN LATERAL (
        SELECT pr.unit_price
        FROM purchasing.supplier_prices pr
        WHERE pr.supplier_product_id = sp.id
          AND NOT sp.price_on_request
          AND pr.min_quantity <= sp.moq
          AND pr.valid_from = (
              SELECT max(x.valid_from) FROM purchasing.supplier_prices x
              WHERE x.supplier_product_id = sp.id
                AND x.valid_from <= (now() AT TIME ZONE 'UTC')::date)
        ORDER BY pr.min_quantity DESC
        LIMIT 1
    ) cur ON true
"#;

/// A supplier's page of a product: empty, or an `https` address.
pub fn normalize_url(raw: &str) -> AppResult<String> {
    let url = raw.trim();
    if url.is_empty() {
        return Ok(String::new());
    }
    let rest = url.strip_prefix("https://").unwrap_or_default();
    if rest.is_empty()
        || url.chars().count() > 2000
        || url.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err(AppError::Validation(
            "url must be an https address of at most 2000 characters".into(),
        ));
    }
    Ok(url.to_string())
}

/// Clears the preferred mark of the other suppliers of a product.
pub(crate) async fn unset_preferred(
    conn: &mut PgConnection,
    company_id: Uuid,
    product_id: Uuid,
) -> AppResult<()> {
    sqlx::query(
        "UPDATE purchasing.supplier_products
         SET is_preferred = false, updated_at = now()
         WHERE company_id = $1 AND product_id = $2 AND is_preferred = true",
    )
    .bind(company_id)
    .bind(product_id)
    .execute(conn)
    .await?;
    Ok(())
}

/// Serialises changes of the preferred supplier of a product within the transaction.
pub(crate) async fn lock_product(
    conn: &mut PgConnection,
    company_id: Uuid,
    product_id: Uuid,
) -> AppResult<()> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!("{company_id}{product_id}"))
        .execute(conn)
        .await?;
    Ok(())
}

/// Creates or updates a supplier product, keeping at most one preferred supplier per product.
pub async fn set_supplier_product(
    conn: &mut PgConnection,
    user: &CurrentUser,
    supplier_id: Uuid,
    product_id: Uuid,
    input: SetSupplierProductInput,
) -> AppResult<SupplierProduct> {
    if let Some(problem) = input.unit_price.and_then(supplier_prices::price_problem) {
        return Err(AppError::Validation(format!("unit price {problem}")));
    }
    let moq = input.moq.unwrap_or(Decimal::ONE);
    if let Some(problem) = supplier_prices::quantity_problem(moq) {
        return Err(AppError::Validation(format!("moq {problem}")));
    }
    // Zero removes the multiple; absent keeps the stored one.
    let clear_multiple = input.order_multiple.is_some_and(|m| m.is_zero());
    let order_multiple = input.order_multiple.filter(|m| !m.is_zero());
    if let Some(problem) = order_multiple.and_then(supplier_prices::quantity_problem) {
        return Err(AppError::Validation(format!("order multiple {problem}")));
    }
    let lead_time_days = input.lead_time_days.unwrap_or(0);
    if lead_time_days < 0 {
        return Err(AppError::Validation(
            "lead time days cannot be negative".into(),
        ));
    }
    let currency = normalize_currency(input.currency.as_deref().unwrap_or("EUR"))?;
    let url = input.url.as_deref().map(normalize_url).transpose()?;
    let supplier_product_code = input
        .supplier_product_code
        .unwrap_or_default()
        .trim()
        .to_string();
    let supplier_product_name = input
        .supplier_product_name
        .unwrap_or_default()
        .trim()
        .to_string();
    let is_preferred = input.is_preferred.unwrap_or(false);

    // Verify supplier belongs to company
    let supplier_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM purchasing.suppliers WHERE company_id = $1 AND id = $2)",
    )
    .bind(user.company_id)
    .bind(supplier_id)
    .fetch_one(&mut *conn)
    .await?;

    if !supplier_exists {
        return Err(AppError::NotFound("supplier"));
    }

    // Verify product exists
    let product_exists: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM products.products WHERE id = $1)")
            .bind(product_id)
            .fetch_one(&mut *conn)
            .await?;

    if !product_exists {
        return Err(AppError::NotFound("product"));
    }

    let id = new_id();

    // Serialize concurrent preferred changes for this product
    lock_product(conn, user.company_id, product_id).await?;

    // If setting as preferred, unset previous preferred supplier for this product in company
    if is_preferred {
        unset_preferred(conn, user.company_id, product_id).await?;
    }

    let item_id: Uuid = sqlx::query_scalar(
        "INSERT INTO purchasing.supplier_products (
            id, company_id, supplier_id, product_id, supplier_product_code, supplier_product_name,
            currency, moq, lead_time_days, is_preferred, order_multiple, price_on_request,
            price_is_indicative, non_discountable, url, created_at, updated_at
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, COALESCE($12, false),
                 COALESCE($13, false), COALESCE($14, false), COALESCE($15, ''), now(), now())
         ON CONFLICT (company_id, supplier_id, product_id)
         DO UPDATE SET
            supplier_product_code = EXCLUDED.supplier_product_code,
            supplier_product_name = EXCLUDED.supplier_product_name,
            currency = EXCLUDED.currency,
            moq = EXCLUDED.moq,
            lead_time_days = EXCLUDED.lead_time_days,
            is_preferred = EXCLUDED.is_preferred,
            order_multiple = CASE WHEN $16 THEN NULL
                                  ELSE COALESCE($11, supplier_products.order_multiple) END,
            price_on_request = COALESCE($12, supplier_products.price_on_request),
            price_is_indicative = COALESCE($13, supplier_products.price_is_indicative),
            non_discountable = COALESCE($14, supplier_products.non_discountable),
            url = COALESCE($15, supplier_products.url),
            updated_at = now()
         RETURNING id",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(supplier_id)
    .bind(product_id)
    .bind(&supplier_product_code)
    .bind(&supplier_product_name)
    .bind(&currency)
    .bind(moq)
    .bind(lead_time_days)
    .bind(is_preferred)
    .bind(order_multiple)
    .bind(input.price_on_request)
    .bind(input.price_is_indicative)
    .bind(input.non_discountable)
    .bind(&url)
    .bind(clear_multiple)
    .fetch_one(&mut *conn)
    .await?;

    // A list price that differs from the one in effect starts today (ADR 0110 section 1).
    if let Some(unit_price) = input.unit_price {
        set_price_from_today(conn, user, item_id, moq, unit_price).await?;
    }

    audit::record(
        conn,
        user,
        "supplier_product",
        item_id,
        "set",
        serde_json::json!({
            "supplier_id": supplier_id,
            "product_id": product_id,
            "unit_price": input.unit_price.map(|p| p.to_string()),
        }),
    )
    .await?;

    let sp = sqlx::query_as::<_, SupplierProduct>(sqlx::AssertSqlSafe(format!(
        "{SELECT_QUERY} WHERE sp.id = $1"
    )))
    .bind(item_id)
    .fetch_one(conn)
    .await?;

    Ok(sp)
}

/// Stores `unit_price` as the list price at `moq` from today on, unless that is already the
/// price in effect. A price written earlier today for the same quantity is replaced.
async fn set_price_from_today(
    conn: &mut PgConnection,
    user: &CurrentUser,
    supplier_product_id: Uuid,
    moq: Decimal,
    unit_price: Decimal,
) -> AppResult<()> {
    let today = tradocraft_core::today();
    let rows: Vec<supplier_prices::PriceRow> = sqlx::query_as(
        "SELECT valid_from, min_quantity, unit_price FROM purchasing.supplier_prices
         WHERE company_id = $1 AND supplier_product_id = $2 AND valid_from <= $3",
    )
    .bind(user.company_id)
    .bind(supplier_product_id)
    .bind(today)
    .fetch_all(&mut *conn)
    .await?;
    if supplier_prices::list_price(&rows, moq, today).is_some_and(|r| r.unit_price == unit_price) {
        return Ok(());
    }
    sqlx::query(
        "INSERT INTO purchasing.supplier_prices
            (id, company_id, supplier_product_id, valid_from, min_quantity, unit_price, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         ON CONFLICT (supplier_product_id, valid_from, min_quantity)
         DO UPDATE SET unit_price = EXCLUDED.unit_price, created_by = EXCLUDED.created_by",
    )
    .bind(new_id())
    .bind(user.company_id)
    .bind(supplier_product_id)
    .bind(today)
    .bind(moq)
    .bind(unit_price)
    .bind(user.user_id)
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes a supplier price list entry and records an audit event.
pub async fn delete_supplier_product(
    conn: &mut PgConnection,
    user: &CurrentUser,
    supplier_id: Uuid,
    product_id: Uuid,
) -> AppResult<()> {
    lock_product(conn, user.company_id, product_id).await?;

    let item_id: Uuid = sqlx::query_scalar(
        "DELETE FROM purchasing.supplier_products
         WHERE company_id = $1 AND supplier_id = $2 AND product_id = $3
         RETURNING id",
    )
    .bind(user.company_id)
    .bind(supplier_id)
    .bind(product_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(AppError::NotFound("supplier_product"))?;

    audit::record(
        conn,
        user,
        "supplier_product",
        item_id,
        "deleted",
        serde_json::json!({ "supplier_id": supplier_id, "product_id": product_id }),
    )
    .await?;

    Ok(())
}

/// Lists the price list entries of a supplier.
pub async fn list_for_supplier(
    conn: &mut PgConnection,
    company_id: Uuid,
    supplier_id: Uuid,
) -> AppResult<Vec<SupplierProduct>> {
    sqlx::query_as::<_, SupplierProduct>(sqlx::AssertSqlSafe(format!(
        "{SELECT_QUERY} WHERE sp.company_id = $1 AND sp.supplier_id = $2 ORDER BY p.code ASC"
    )))
    .bind(company_id)
    .bind(supplier_id)
    .fetch_all(conn)
    .await
    .map_err(Into::into)
}

/// Lists the suppliers offering a product, preferred first then cheapest.
pub async fn list_for_product(
    conn: &mut PgConnection,
    company_id: Uuid,
    product_id: Uuid,
) -> AppResult<Vec<SupplierProduct>> {
    sqlx::query_as::<_, SupplierProduct>(sqlx::AssertSqlSafe(format!(
        "{SELECT_QUERY} WHERE sp.company_id = $1 AND sp.product_id = $2 ORDER BY sp.is_preferred DESC, cur.unit_price ASC NULLS LAST, s.name ASC"
    )))
    .bind(company_id)
    .bind(product_id)
    .fetch_all(conn)
    .await
    .map_err(Into::into)
}

/// Returns the preferred supplier entry for a product, if any.
pub async fn get_preferred_supplier_for_product(
    conn: &mut PgConnection,
    company_id: Uuid,
    product_id: Uuid,
) -> AppResult<Option<SupplierProduct>> {
    sqlx::query_as::<_, SupplierProduct>(sqlx::AssertSqlSafe(format!(
        "{SELECT_QUERY} WHERE sp.company_id = $1 AND sp.product_id = $2 AND sp.is_preferred = true LIMIT 1"
    )))
    .bind(company_id)
    .bind(product_id)
    .fetch_optional(conn)
    .await
    .map_err(Into::into)
}
