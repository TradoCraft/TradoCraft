//! Warehouses, locations, units of measure and lots.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use tradocraft_core::{audit, new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

type ErrorBody = tradocraft_core::error::ErrorBody;

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct Location {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub code: String,
    pub name: String,
    /// What a scanner reads on the location label (ADR 0125); unique in the company. Defaults to
    /// `<warehouse code>-<location code>`.
    pub barcode: String,
    /// The place of the location on the walk through the warehouse: a pick list is sorted by it.
    /// 0: no place, such locations come last.
    pub pick_sequence: i32,
    /// The zone of the warehouse the location is in; empty when zones are not used.
    pub zone: String,
    /// What the location is for: receiving | storage | picking | packing | shipping | quarantine.
    /// Goods in `receiving` wait to be put away; stock in `quarantine` cannot be reserved, shipped
    /// or used (ADR 0154).
    pub purpose: String,
    /// The most stock units it takes, of all products together; put-away keeps to it.
    #[schema(value_type = Option<String>)]
    pub max_quantity: Option<Decimal>,
    #[schema(value_type = Option<String>)]
    pub max_weight_kg: Option<Decimal>,
    #[schema(value_type = Option<String>)]
    pub max_volume_m3: Option<Decimal>,
    /// Put-away may add a product to another one.
    pub mixed_products: bool,
    /// Put-away may add a lot to another lot of the same product.
    pub mixed_lots: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, FromRow)]
struct WarehouseRow {
    id: Uuid,
    code: String,
    name: String,
    kind: String,
    assigned_user_id: Option<Uuid>,
    assigned_user_name: Option<String>,
    active: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Warehouse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    /// warehouse | van
    pub kind: String,
    /// The technician a service van belongs to.
    pub assigned_user_id: Option<Uuid>,
    pub assigned_user_name: Option<String>,
    pub active: bool,
    pub locations: Vec<Location>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct WarehouseInput {
    pub code: String,
    pub name: String,
    /// warehouse | van. Cannot be changed afterwards.
    pub kind: Option<String>,
    pub assigned_user_id: Option<Uuid>,
    pub active: Option<bool>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LocationInput {
    /// Required when creating.
    pub warehouse_id: Option<Uuid>,
    pub code: String,
    #[serde(default)]
    pub name: String,
    /// The code to scan. Omitted or blank: the default when creating, unchanged when updating.
    #[serde(default)]
    pub barcode: Option<String>,
    /// The place on the walk through the warehouse, 0 for none. Omitted: 0 when creating,
    /// unchanged when updating.
    #[serde(default)]
    pub pick_sequence: Option<i32>,
    /// At most 40 characters. Omitted: none when creating, unchanged when updating; blank clears it.
    #[serde(default)]
    pub zone: Option<String>,
    /// receiving | storage | picking | packing | shipping | quarantine. Omitted: storage when
    /// creating, unchanged when updating.
    #[serde(default)]
    pub purpose: Option<String>,
    /// The most stock units it takes. Omitted: no limit when creating, unchanged when updating;
    /// 0 takes the limit away. The same goes for the weight and the volume.
    #[serde(default)]
    #[schema(value_type = Option<String>, example = "200")]
    pub max_quantity: Option<Decimal>,
    #[serde(default)]
    #[schema(value_type = Option<String>, example = "500")]
    pub max_weight_kg: Option<Decimal>,
    #[serde(default)]
    #[schema(value_type = Option<String>, example = "1.2")]
    pub max_volume_m3: Option<Decimal>,
    /// Omitted: true when creating, unchanged when updating.
    #[serde(default)]
    pub mixed_products: Option<bool>,
    #[serde(default)]
    pub mixed_lots: Option<bool>,
    pub active: Option<bool>,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct Uom {
    pub code: String,
    pub name: String,
    /// unit | weight | length | area | volume | time
    pub category: String,
    /// Size in the base unit of the category (kg = 1, g = 0.001).
    #[schema(value_type = String, example = "0.001")]
    pub factor: Decimal,
    pub active: bool,
    /// The UN/ECE code of the unit on an electronic invoice (`H87` is a piece, `KGM` a kilogram).
    #[schema(required = false)]
    pub unece_code: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UomInput {
    pub code: String,
    pub name: String,
    pub category: String,
    #[schema(value_type = String, example = "0.001")]
    pub factor: Decimal,
    /// The UN/ECE code of the unit on an electronic invoice.
    #[serde(default)]
    pub unece_code: Option<String>,
}

/// The UN/ECE code as it is stored: `None` when nothing was given, a 422 when it is unknown.
fn unece_code(given: Option<&str>) -> AppResult<Option<String>> {
    match given.map(|c| c.trim().to_uppercase()) {
        Some(code) if code.is_empty() => Ok(None),
        Some(code) if !tradocraft_einvoice::is_unit_code(&code) => Err(AppError::Validation(
            format!("{code} is not a UN/ECE unit code (Recommendation 20 or 21)"),
        )),
        code => Ok(code),
    }
}

/// Every unit, for the screens that need the list without the rest of the inventory.
pub async fn uoms(db: impl sqlx::PgExecutor<'_>) -> AppResult<Vec<Uom>> {
    Ok(sqlx::query_as(
        "SELECT code, name, category, factor, active, unece_code FROM inventory.uoms
         ORDER BY category, factor, code",
    )
    .fetch_all(db)
    .await?)
}

/// Sets or clears the UN/ECE code of a unit (audited). The caller checks the permission. Units are
/// shared by all companies.
pub async fn set_unece_code(
    conn: &mut sqlx::PgConnection,
    user: &CurrentUser,
    code: &str,
    unece: Option<&str>,
) -> AppResult<Uom> {
    let unece = unece_code(unece)?;
    let unit: Option<Uom> = sqlx::query_as(
        "UPDATE inventory.uoms SET unece_code = $2 WHERE code = $1
         RETURNING code, name, category, factor, active, unece_code",
    )
    .bind(code)
    .bind(&unece)
    .fetch_optional(&mut *conn)
    .await?;
    let unit = unit.ok_or(AppError::NotFound("unit"))?;
    audit::record(
        conn,
        user,
        "uom",
        new_id(),
        "updated",
        serde_json::json!({ "code": code, "unece_code": unece }),
    )
    .await?;
    Ok(unit)
}

#[derive(Debug, Serialize, Deserialize, FromRow, ToSchema)]
pub struct ProductUom {
    pub uom_code: String,
    /// Stock units in one of this unit (a box of 12 pieces: 12).
    #[schema(value_type = String, example = "12")]
    pub factor: Decimal,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductUomsInput {
    pub uoms: Vec<ProductUom>,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct Lot {
    pub id: Uuid,
    pub product_id: Uuid,
    pub product_code: String,
    pub lot_number: String,
    pub expiry_date: Option<NaiveDate>,
    pub notes: String,
    #[schema(value_type = String)]
    pub on_hand: Decimal,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct LotParams {
    pub product_id: Option<Uuid>,
    /// Only lots with stock.
    pub in_stock: Option<bool>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LotInput {
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub expiry_date: Option<NaiveDate>,
    #[serde(default)]
    pub notes: String,
}

const SELECT_LOCATION: &str =
    "SELECT id, warehouse_id, code, name, barcode, pick_sequence, zone, purpose, max_quantity, max_weight_kg,
            max_volume_m3, mixed_products, mixed_lots, active FROM inventory.locations";

async fn load_location(
    conn: &mut sqlx::PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<Location> {
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_LOCATION} WHERE id = $1 AND company_id = $2"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_one(conn)
    .await?)
}

async fn load_warehouses(
    state: &AppState,
    company_id: Uuid,
    only: Option<Uuid>,
) -> AppResult<Vec<Warehouse>> {
    let rows: Vec<WarehouseRow> = sqlx::query_as(
        "SELECT w.id, w.code, w.name, w.kind, w.assigned_user_id, u.display_name AS assigned_user_name, w.active
         FROM inventory.warehouses w LEFT JOIN core.users u ON u.id = w.assigned_user_id
         WHERE w.company_id = $1 AND ($2::uuid IS NULL OR w.id = $2) ORDER BY w.kind, w.code",
    )
    .bind(company_id)
    .bind(only)
    .fetch_all(&state.db)
    .await?;
    let locations: Vec<Location> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_LOCATION} WHERE company_id = $1 AND warehouse_id IS NOT NULL ORDER BY code"
    )))
    .bind(company_id)
    .fetch_all(&state.db)
    .await?;
    Ok(rows
        .into_iter()
        .map(|w| Warehouse {
            locations: locations
                .iter()
                .filter(|l| l.warehouse_id == w.id)
                .cloned()
                .collect(),
            id: w.id,
            code: w.code,
            name: w.name,
            kind: w.kind,
            assigned_user_id: w.assigned_user_id,
            assigned_user_name: w.assigned_user_name,
            active: w.active,
        })
        .collect())
}

#[utoipa::path(get, path = "/inventory/warehouses", tag = "inventory",
    responses((status = 200, body = Vec<Warehouse>)))]
async fn list_warehouses(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<Warehouse>>> {
    user.require(Permission::InventoryRead)?;
    Ok(Json(load_warehouses(&state, user.company_id, None).await?))
}

async fn check_assignee(
    state: &AppState,
    company_id: Uuid,
    user_id: Option<Uuid>,
) -> AppResult<()> {
    if let Some(u) = user_id {
        let ok: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM core.user_companies WHERE user_id = $1 AND company_id = $2)",
        )
        .bind(u)
        .bind(company_id)
        .fetch_one(&state.db)
        .await?;
        if !ok {
            return Err(AppError::Validation(
                "the assigned user has no access to this company".into(),
            ));
        }
    }
    Ok(())
}

/// Creates a warehouse or service van with one default location (`MAIN`, for a van `VAN`).
#[utoipa::path(post, path = "/inventory/warehouses", tag = "inventory", request_body = WarehouseInput,
    responses((status = 201, body = Warehouse), (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn create_warehouse(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<WarehouseInput>,
) -> AppResult<(StatusCode, Json<Warehouse>)> {
    user.require(Permission::InventoryAdmin)?;
    let kind = input.kind.as_deref().unwrap_or("warehouse");
    if !matches!(kind, "warehouse" | "van") {
        return Err(AppError::Validation("kind must be warehouse or van".into()));
    }
    if input.code.trim().is_empty() || input.name.trim().is_empty() {
        return Err(AppError::Validation("code and name are required".into()));
    }
    if kind == "warehouse" && input.assigned_user_id.is_some() {
        return Err(AppError::Validation(
            "only a van is assigned to a user".into(),
        ));
    }
    check_assignee(&state, user.company_id, input.assigned_user_id).await?;
    let id = new_id();
    let mut tx = state.db.begin().await?;
    sqlx::query(
        "INSERT INTO inventory.warehouses (id, company_id, code, name, kind, assigned_user_id, active)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(input.code.trim())
    .bind(input.name.trim())
    .bind(kind)
    .bind(input.assigned_user_id)
    .bind(input.active.unwrap_or(true))
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO inventory.locations (id, company_id, warehouse_id, code, name) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(new_id())
    .bind(user.company_id)
    .bind(id)
    .bind(if kind == "van" { "VAN" } else { "MAIN" })
    .bind(input.name.trim())
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "warehouse",
        id,
        "created",
        serde_json::json!({ "code": input.code.trim(), "kind": kind }),
    )
    .await?;
    tx.commit().await?;
    let w = load_warehouses(&state, user.company_id, Some(id)).await?;
    Ok((StatusCode::CREATED, Json(w.into_iter().next().unwrap())))
}

async fn on_hand_in(
    conn: &mut sqlx::PgConnection,
    company_id: Uuid,
    warehouse: Option<Uuid>,
    location: Option<Uuid>,
) -> AppResult<Decimal> {
    Ok(sqlx::query_scalar(
        "SELECT COALESCE(sum(b.quantity), 0) FROM inventory.stock_balances b
         JOIN inventory.locations l ON l.id = b.location_id
         WHERE b.company_id = $1 AND ($2::uuid IS NULL OR l.warehouse_id = $2) AND ($3::uuid IS NULL OR l.id = $3)
           AND b.quantity <> 0",
    )
    .bind(company_id)
    .bind(warehouse)
    .bind(location)
    .fetch_one(conn)
    .await?)
}

#[utoipa::path(put, path = "/inventory/warehouses/{id}", tag = "inventory", params(("id" = Uuid, Path)),
    request_body = WarehouseInput,
    responses((status = 200, body = Warehouse), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
async fn update_warehouse(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<WarehouseInput>,
) -> AppResult<Json<Warehouse>> {
    user.require(Permission::InventoryAdmin)?;
    if input.code.trim().is_empty() || input.name.trim().is_empty() {
        return Err(AppError::Validation("code and name are required".into()));
    }
    check_assignee(&state, user.company_id, input.assigned_user_id).await?;
    let mut tx = state.db.begin().await?;
    let current: Option<(String, bool)> = sqlx::query_as(
        "SELECT kind, active FROM inventory.warehouses WHERE id = $1 AND company_id = $2 FOR UPDATE",
    )
    .bind(id)
    .bind(user.company_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (kind, was_active) = current.ok_or(AppError::NotFound("warehouse"))?;
    if input.kind.as_deref().is_some_and(|k| k != kind) {
        return Err(AppError::Validation(
            "the kind of a warehouse cannot change".into(),
        ));
    }
    if kind == "warehouse" && input.assigned_user_id.is_some() {
        return Err(AppError::Validation(
            "only a van is assigned to a user".into(),
        ));
    }
    let active = input.active.unwrap_or(was_active);
    if was_active
        && !active
        && on_hand_in(&mut tx, user.company_id, Some(id), None).await? != Decimal::ZERO
    {
        return Err(AppError::Conflict(
            "the warehouse still holds stock; move it out first".into(),
        ));
    }
    if was_active
        && !active
        && crate::transfers::in_transit_for(&mut tx, user.company_id, id).await?
    {
        return Err(AppError::Conflict(
            "goods are on their way to or from the warehouse; receive or return them first".into(),
        ));
    }
    sqlx::query(
        "UPDATE inventory.warehouses SET code = $2, name = $3, assigned_user_id = $4, active = $5 WHERE id = $1",
    )
    .bind(id)
    .bind(input.code.trim())
    .bind(input.name.trim())
    .bind(input.assigned_user_id)
    .bind(active)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "warehouse",
        id,
        "updated",
        serde_json::json!({ "active": active }),
    )
    .await?;
    tx.commit().await?;
    let w = load_warehouses(&state, user.company_id, Some(id)).await?;
    Ok(Json(w.into_iter().next().unwrap()))
}

/// A location code as given: trimmed, blank as none; refused with a control character or when
/// longer than a label holds.
fn location_barcode(given: Option<&str>) -> AppResult<Option<String>> {
    let Some(code) = given.map(str::trim).filter(|c| !c.is_empty()) else {
        return Ok(None);
    };
    if code.chars().any(char::is_control) {
        return Err(AppError::Validation(
            "barcode cannot contain control characters".into(),
        ));
    }
    // Labels carry the code as a Code 128 symbol, which holds printable ASCII only.
    if !code.chars().all(|c| (' '..='~').contains(&c)) {
        return Err(AppError::Validation(
            "barcode can only hold printable ASCII characters (letters without accents, digits, signs)"
                .into(),
        ));
    }
    if code.chars().count() > 60 {
        return Err(AppError::Validation(
            "barcode can be at most 60 characters".into(),
        ));
    }
    Ok(Some(code.to_string()))
}

/// The pick sequence and zone as given: trimmed and checked, `None` where nothing was given.
fn location_place(input: &LocationInput) -> AppResult<(Option<i32>, Option<String>)> {
    if input.pick_sequence.is_some_and(|n| n < 0) {
        return Err(AppError::Validation(
            "pick_sequence must be 0 or more".into(),
        ));
    }
    let zone = input.zone.as_deref().map(|z| z.trim().to_string());
    if zone.as_ref().is_some_and(|z| z.chars().count() > 40) {
        return Err(AppError::Validation(
            "zone can be at most 40 characters".into(),
        ));
    }
    if input
        .purpose
        .as_deref()
        .is_some_and(|p| !PURPOSES.contains(&p))
    {
        return Err(AppError::Validation(format!(
            "purpose must be one of {}",
            PURPOSES.join(", ")
        )));
    }
    for (name, limit, decimals, below) in [
        (
            "max_quantity",
            input.max_quantity,
            4,
            100_000_000_000_000_i64,
        ),
        ("max_weight_kg", input.max_weight_kg, 3, 1_000_000_000),
        ("max_volume_m3", input.max_volume_m3, 4, 100_000_000),
    ] {
        let Some(n) = limit else { continue };
        if n < Decimal::ZERO || n >= Decimal::from(below) || n.round_dp(decimals) != n {
            return Err(AppError::Validation(format!(
                "{name} must be 0 (no limit) or more and below {below}, with at most {decimals} decimals"
            )));
        }
    }
    Ok((input.pick_sequence, zone))
}

const PURPOSES: [&str; 6] = [
    "receiving",
    "storage",
    "picking",
    "packing",
    "shipping",
    "quarantine",
];

/// Whether a location can get another purpose: stock that is reserved is not put in quarantine,
/// and a put-away rule needs a place to keep goods in.
async fn check_purpose_change(
    conn: &mut sqlx::PgConnection,
    company_id: Uuid,
    id: Uuid,
    purpose: &str,
) -> AppResult<()> {
    if purpose == "quarantine" {
        let reserved: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM inventory.reservations
              WHERE company_id = $1 AND location_id = $2 AND status = 'active')",
        )
        .bind(company_id)
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
        if reserved {
            return Err(AppError::Conflict(
                "the location holds stock that is reserved for orders; release or move it first"
                    .into(),
            ));
        }
    }
    if !matches!(purpose, "storage" | "picking") {
        let ruled: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM inventory.putaway_rules
              WHERE company_id = $1 AND location_id = $2)",
        )
        .bind(company_id)
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
        if ruled {
            return Err(AppError::Conflict(
                "a put-away rule names this location; change the rule first".into(),
            ));
        }
    }
    if purpose != "picking" {
        let filled: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM inventory.replenishment_levels
              WHERE company_id = $1 AND location_id = $2)",
        )
        .bind(company_id)
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
        if filled {
            return Err(AppError::Conflict(
                "the location has replenishment levels; delete them first".into(),
            ));
        }
    }
    Ok(())
}

/// A location code is unique in the company (whatever the case of its letters).
async fn check_location_barcode(
    conn: &mut sqlx::PgConnection,
    company_id: Uuid,
    id: Uuid,
    barcode: Option<&str>,
) -> AppResult<()> {
    let Some(barcode) = barcode else {
        return Ok(());
    };
    let taken: Option<String> = sqlx::query_scalar(
        "SELECT w.code || '/' || l.code FROM inventory.locations l
         JOIN inventory.warehouses w ON w.id = l.warehouse_id
         WHERE l.company_id = $1 AND upper(l.barcode) = upper($2) AND l.id <> $3",
    )
    .bind(company_id)
    .bind(barcode)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    match taken {
        Some(other) => Err(AppError::Conflict(format!(
            "barcode {barcode} is used by location {other}"
        ))),
        None => Ok(()),
    }
}

#[utoipa::path(post, path = "/inventory/locations", tag = "inventory", request_body = LocationInput,
    responses((status = 201, body = Location), (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn create_location(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<LocationInput>,
) -> AppResult<(StatusCode, Json<Location>)> {
    user.require(Permission::InventoryAdmin)?;
    let warehouse_id = input
        .warehouse_id
        .ok_or_else(|| AppError::Validation("warehouse_id is required".into()))?;
    if input.code.trim().is_empty() {
        return Err(AppError::Validation("code is required".into()));
    }
    let ok: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM inventory.warehouses WHERE id = $1 AND company_id = $2 AND active)",
    )
    .bind(warehouse_id)
    .bind(user.company_id)
    .fetch_one(&state.db)
    .await?;
    if !ok {
        return Err(AppError::NotFound("warehouse"));
    }
    let barcode = location_barcode(input.barcode.as_deref())?;
    let (pick_sequence, zone) = location_place(&input)?;
    let id = new_id();
    let mut tx = state.db.begin().await?;
    check_location_barcode(&mut tx, user.company_id, id, barcode.as_deref()).await?;
    sqlx::query(
        "INSERT INTO inventory.locations (id, company_id, warehouse_id, code, name, active, barcode,
                                          pick_sequence, zone, purpose, max_quantity, max_weight_kg,
                                          max_volume_m3, mixed_products, mixed_lots)
         VALUES ($1, $2, $3, $4, $5, $6, $7, COALESCE($8, 0), COALESCE($9, ''), COALESCE($10, 'storage'),
                 NULLIF($11, 0), NULLIF($12, 0), NULLIF($13, 0), COALESCE($14, true), COALESCE($15, true))",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(warehouse_id)
    .bind(input.code.trim())
    .bind(input.name.trim())
    .bind(input.active.unwrap_or(true))
    .bind(&barcode)
    .bind(pick_sequence)
    .bind(&zone)
    .bind(&input.purpose)
    .bind(input.max_quantity)
    .bind(input.max_weight_kg)
    .bind(input.max_volume_m3)
    .bind(input.mixed_products)
    .bind(input.mixed_lots)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "location",
        id,
        "created",
        serde_json::json!({ "code": input.code.trim() }),
    )
    .await?;
    let l = load_location(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(l)))
}

#[utoipa::path(put, path = "/inventory/locations/{id}", tag = "inventory", params(("id" = Uuid, Path)),
    request_body = LocationInput,
    responses((status = 200, body = Location), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
async fn update_location(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<LocationInput>,
) -> AppResult<Json<Location>> {
    user.require(Permission::InventoryAdmin)?;
    if input.code.trim().is_empty() {
        return Err(AppError::Validation("code is required".into()));
    }
    let mut tx = state.db.begin().await?;
    let current: Option<(bool, String)> = sqlx::query_as(
        "SELECT active, purpose FROM inventory.locations
          WHERE id = $1 AND company_id = $2 AND warehouse_id IS NOT NULL FOR UPDATE",
    )
    .bind(id)
    .bind(user.company_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (was_active, old_purpose) = current.ok_or(AppError::NotFound("location"))?;
    let active = input.active.unwrap_or(was_active);
    if was_active
        && !active
        && on_hand_in(&mut tx, user.company_id, None, Some(id)).await? != Decimal::ZERO
    {
        return Err(AppError::Conflict(
            "the location still holds stock; move it out first".into(),
        ));
    }
    if was_active
        && !active
        && crate::transfers::in_transit_from(&mut tx, user.company_id, id).await?
    {
        return Err(AppError::Conflict(
            "goods taken from the location are still on their way to another warehouse; receive or return them first"
                .into(),
        ));
    }
    let barcode = location_barcode(input.barcode.as_deref())?;
    let (pick_sequence, zone) = location_place(&input)?;
    let purpose = input.purpose.as_deref().unwrap_or(&old_purpose);
    if purpose != old_purpose {
        check_purpose_change(&mut tx, user.company_id, id, purpose).await?;
    }
    check_location_barcode(&mut tx, user.company_id, id, barcode.as_deref()).await?;
    sqlx::query(
        "UPDATE inventory.locations SET code = $2, name = $3, active = $4, barcode = COALESCE($5, barcode),
             pick_sequence = COALESCE($6, pick_sequence), zone = COALESCE($7, zone),
             purpose = COALESCE($8, purpose),
             max_quantity = CASE WHEN $9::numeric IS NULL THEN max_quantity ELSE NULLIF($9, 0) END,
             max_weight_kg = CASE WHEN $10::numeric IS NULL THEN max_weight_kg ELSE NULLIF($10, 0) END,
             max_volume_m3 = CASE WHEN $11::numeric IS NULL THEN max_volume_m3 ELSE NULLIF($11, 0) END,
             mixed_products = COALESCE($12, mixed_products), mixed_lots = COALESCE($13, mixed_lots)
         WHERE id = $1 AND company_id = $14",
    )
        .bind(id)
        .bind(input.code.trim())
        .bind(input.name.trim())
        .bind(active)
        .bind(&barcode)
        .bind(pick_sequence)
        .bind(&zone)
    .bind(&input.purpose)
    .bind(input.max_quantity)
    .bind(input.max_weight_kg)
    .bind(input.max_volume_m3)
    .bind(input.mixed_products)
    .bind(input.mixed_lots)
    .bind(user.company_id)
    .execute(&mut *tx)
        .await?;
    audit::record(
        &mut tx,
        &user,
        "location",
        id,
        "updated",
        serde_json::json!({ "active": active, "purpose": purpose }),
    )
    .await?;
    let l = load_location(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(l))
}

#[utoipa::path(get, path = "/inventory/uoms", tag = "inventory", responses((status = 200, body = Vec<Uom>)))]
async fn list_uoms(State(state): State<AppState>, user: CurrentUser) -> AppResult<Json<Vec<Uom>>> {
    user.require(Permission::InventoryRead)?;
    Ok(Json(uoms(&state.db).await?))
}

#[utoipa::path(post, path = "/inventory/uoms", tag = "inventory", request_body = UomInput,
    responses((status = 201, body = Uom), (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn create_uom(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<UomInput>,
) -> AppResult<(StatusCode, Json<Uom>)> {
    user.require(Permission::InventoryAdmin)?;
    let code = input.code.trim();
    if code.is_empty() || input.name.trim().is_empty() {
        return Err(AppError::Validation("code and name are required".into()));
    }
    if input.factor <= Decimal::ZERO {
        return Err(AppError::Validation("factor must be greater than 0".into()));
    }
    let unece = unece_code(input.unece_code.as_deref())?;
    let mut tx = state.db.begin().await?;
    sqlx::query(
        "INSERT INTO inventory.uoms (code, name, category, factor, unece_code)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(code)
    .bind(input.name.trim())
    .bind(&input.category)
    .bind(input.factor)
    .bind(unece)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "uom",
        new_id(),
        "created",
        serde_json::json!({ "code": code }),
    )
    .await?;
    let u = sqlx::query_as(
        "SELECT code, name, category, factor, active, unece_code FROM inventory.uoms WHERE code = $1",
    )
    .bind(code)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(u)))
}

#[utoipa::path(get, path = "/inventory/products/{id}/uoms", tag = "inventory", params(("id" = Uuid, Path)),
    responses((status = 200, body = Vec<ProductUom>)))]
async fn product_uoms(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Vec<ProductUom>>> {
    user.require(Permission::InventoryRead)?;
    tradocraft_products::get_product(&state.db, id).await?;
    Ok(Json(
        sqlx::query_as("SELECT uom_code, factor FROM inventory.product_uoms WHERE product_id = $1 ORDER BY uom_code")
            .bind(id)
            .fetch_all(&state.db)
            .await?,
    ))
}

/// Replaces the product-specific units (for example a box of 12 pieces).
#[utoipa::path(put, path = "/inventory/products/{id}/uoms", tag = "inventory", params(("id" = Uuid, Path)),
    request_body = ProductUomsInput,
    responses((status = 200, body = Vec<ProductUom>), (status = 422, body = ErrorBody)))]
async fn set_product_uoms(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ProductUomsInput>,
) -> AppResult<Json<Vec<ProductUom>>> {
    user.require(Permission::InventoryAdmin)?;
    let product = tradocraft_products::get_product(&state.db, id).await?;
    let mut seen = std::collections::HashSet::new();
    for u in &input.uoms {
        if u.factor <= Decimal::ZERO {
            return Err(AppError::Validation("factor must be greater than 0".into()));
        }
        if u.uom_code == product.unit {
            return Err(AppError::Validation(
                "the stock unit needs no conversion".into(),
            ));
        }
        if !seen.insert(u.uom_code.clone()) {
            return Err(AppError::Validation(format!(
                "{} is listed twice",
                u.uom_code
            )));
        }
    }
    let mut tx = state.db.begin().await?;
    let locked: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM products.products WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
    if locked.is_none() {
        return Err(AppError::NotFound("product"));
    }
    let existing_uoms: Vec<(String, Decimal)> = sqlx::query_as(
        "SELECT uom_code, factor FROM inventory.product_uoms WHERE product_id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_all(&mut *tx)
    .await?;
    let next_uoms: std::collections::HashMap<&str, Decimal> = input
        .uoms
        .iter()
        .map(|u| (u.uom_code.as_str(), u.factor))
        .collect();
    for (uom_code, old_factor) in &existing_uoms {
        if next_uoms.get(uom_code.as_str()) != Some(old_factor) {
            let in_use: bool = sqlx::query_scalar(
                "SELECT EXISTS (
                     SELECT 1
                     FROM sales.order_lines ol
                     JOIN sales.orders o ON o.id = ol.order_id
                     JOIN delivery.delivery_note_lines dl ON dl.order_line_id = ol.id
                     JOIN delivery.delivery_notes dn ON dn.id = dl.delivery_note_id
                     WHERE ol.product_id = $1
                       AND ol.unit = $2
                       AND ol.revision = o.current_revision
                       AND o.status <> 'cancelled'
                       AND dn.status = 'shipped'
                 )",
            )
            .bind(id)
            .bind(uom_code)
            .fetch_one(&mut *tx)
            .await?;
            // Open production for a line in this unit: completing it needs the line's quantity in
            // the stock unit to tell whether the sales order is ready to ship.
            let in_production: bool = sqlx::query_scalar(
                "SELECT EXISTS (
                     SELECT 1
                     FROM production.production_orders po
                     JOIN sales.order_lines ol ON ol.id = po.order_line_id
                     WHERE ol.product_id = $1
                       AND btrim(ol.unit) = $2
                       AND po.status NOT IN ('completed', 'cancelled')
                 )",
            )
            .bind(id)
            .bind(uom_code)
            .fetch_one(&mut *tx)
            .await?;
            if in_use || in_production {
                return Err(AppError::Conflict(format!(
                    "cannot change or remove unit {uom_code} while open or shipped order lines depend on it"
                )));
            }
        }
    }
    let kept: Vec<&str> = input.uoms.iter().map(|u| u.uom_code.as_str()).collect();
    let used: Option<(String, String)> = sqlx::query_as(
        "SELECT code, uom_code FROM inventory.product_barcodes
         WHERE product_id = $1 AND uom_code IS NOT NULL AND NOT (uom_code = ANY($2))
         ORDER BY position LIMIT 1",
    )
    .bind(id)
    .bind(&kept)
    .fetch_optional(&mut *tx)
    .await?;
    if let Some((code, uom)) = used {
        return Err(AppError::Conflict(format!(
            "unit {uom} is used by barcode {code}; change or remove the barcode first"
        )));
    }
    sqlx::query("DELETE FROM inventory.product_uoms WHERE product_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    for u in &input.uoms {
        sqlx::query(
            "INSERT INTO inventory.product_uoms (product_id, uom_code, factor) VALUES ($1, $2, $3)",
        )
        .bind(id)
        .bind(&u.uom_code)
        .bind(u.factor)
        .execute(&mut *tx)
        .await?;
    }
    audit::record(
        &mut tx,
        &user,
        "product",
        id,
        "uoms_changed",
        serde_json::json!({ "count": input.uoms.len() }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(
        sqlx::query_as("SELECT uom_code, factor FROM inventory.product_uoms WHERE product_id = $1 ORDER BY uom_code")
            .bind(id)
            .fetch_all(&state.db)
            .await?,
    ))
}

const SELECT_LOT: &str =
    "SELECT l.id, l.product_id, p.code AS product_code, l.lot_number, l.expiry_date, l.notes,
        COALESCE((SELECT sum(b.quantity) FROM inventory.stock_balances b
                  JOIN inventory.locations loc ON loc.id = b.location_id AND loc.kind = 'internal'
                  WHERE b.lot_id = l.id), 0) AS on_hand
     FROM inventory.lots l JOIN products.products p ON p.id = l.product_id";

#[utoipa::path(get, path = "/inventory/lots", tag = "inventory", params(LotParams),
    responses((status = 200, body = Vec<Lot>)))]
async fn list_lots(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<LotParams>,
) -> AppResult<Json<Vec<Lot>>> {
    user.require(Permission::InventoryRead)?;
    // `in_stock` is applied before the limit, so later lots with stock are not cut off by
    // earlier ones without.
    let lots: Vec<Lot> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_LOT} WHERE l.company_id = $1 AND ($2::uuid IS NULL OR l.product_id = $2)
           AND (NOT $3 OR COALESCE((SELECT sum(b.quantity) FROM inventory.stock_balances b
                                    JOIN inventory.locations loc ON loc.id = b.location_id AND loc.kind = 'internal'
                                    WHERE b.lot_id = l.id), 0) > 0)
         ORDER BY l.expiry_date NULLS LAST, l.lot_number LIMIT 500"
    )))
    .bind(user.company_id)
    .bind(p.product_id)
    .bind(p.in_stock.unwrap_or(false))
    .fetch_all(&state.db)
    .await?;
    Ok(Json(lots))
}

#[utoipa::path(put, path = "/inventory/lots/{id}", tag = "inventory", params(("id" = Uuid, Path)),
    request_body = LotInput, responses((status = 200, body = Lot), (status = 404, body = ErrorBody)))]
async fn update_lot(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<LotInput>,
) -> AppResult<Json<Lot>> {
    user.require(Permission::InventoryWrite)?;
    let mut tx = state.db.begin().await?;
    let n = sqlx::query(
        "UPDATE inventory.lots SET expiry_date = $3, notes = $4 WHERE id = $1 AND company_id = $2",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(input.expiry_date)
    .bind(&input.notes)
    .execute(&mut *tx)
    .await?;
    if n.rows_affected() == 0 {
        return Err(AppError::NotFound("lot"));
    }
    audit::record(
        &mut tx,
        &user,
        "lot",
        id,
        "updated",
        serde_json::json!({ "expiry_date": input.expiry_date }),
    )
    .await?;
    let lot = sqlx::query_as(sqlx::AssertSqlSafe(format!("{SELECT_LOT} WHERE l.id = $1")))
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(lot))
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_warehouses, create_warehouse))
        .routes(routes!(update_warehouse))
        .routes(routes!(create_location))
        .routes(routes!(update_location))
        .routes(routes!(list_uoms, create_uom))
        .routes(routes!(product_uoms, set_product_uoms))
        .routes(routes!(list_lots))
        .routes(routes!(update_lot))
}
