use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use serde::Deserialize;
use tradocraft_core::vat_check::{self, VatCheck, VatCheckParams};
use tradocraft_core::vies::ViesConfig;
use tradocraft_core::{AppResult, AppState, CurrentUser, Permission};
use utoipa::IntoParams;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::orders::{
    self, NewPurchaseOrderInput, PurchaseOrderDetail, PurchaseOrderSummary,
    UpdatePurchaseOrderInput,
};
use crate::receipts::{self, GoodsReceiptDetail, GoodsReceiptSummary, ReceiveGoodsInput};
use crate::supplier_prices::{self, PriceSet, PriceSetInput, Quote};
use crate::supplier_products::{self, SetSupplierProductInput, SupplierProduct};
use crate::suppliers::{
    self, NewSupplierClosureInput, NewSupplierInput, Supplier, SupplierClosure, UpdateSupplierInput,
};
use crate::zone_markups::{
    self, AppliedProposal, ApplyProposalInput, ZoneMarkups, ZoneMarkupsInput, ZonePriceProposal,
};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// Query filters for listing suppliers.
#[derive(Debug, Deserialize, IntoParams)]
pub struct ListSuppliersParams {
    pub active_only: Option<bool>,
    /// Searches name, code, e-mail address and contact person, ignoring case and accents.
    pub q: Option<String>,
    /// At most this many suppliers (1 to 500); all of them when omitted.
    pub limit: Option<i64>,
}

/// Query filters for listing purchase orders.
#[derive(Debug, Deserialize, IntoParams)]
pub struct ListOrdersParams {
    pub supplier_id: Option<Uuid>,
    pub status: Option<String>,
}

// ---------------- Suppliers ----------------

#[utoipa::path(
    get,
    path = "/suppliers",
    tag = "purchasing",
    params(ListSuppliersParams),
    responses(
        (status = 200, body = Vec<Supplier>),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody)
    )
)]
async fn list_suppliers(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(params): Query<ListSuppliersParams>,
) -> AppResult<Json<Vec<Supplier>>> {
    user.require(Permission::PurchasingRead)?;
    let mut conn = state.db.acquire().await?;
    let list = suppliers::list(
        &mut conn,
        user.company_id,
        params.active_only.unwrap_or(false),
        params.q.as_deref(),
        params.limit.map(|l| l.clamp(1, 500)),
    )
    .await?;
    Ok(Json(list))
}

/// Checks a supplier's VAT number for the supplier form: the format and check digits, other
/// suppliers of the company with the same number, and with `lookup=true` the name and address VIES
/// has for it (ADR 0058). Advice only; nothing is stored. The lookup needs `purchasing.write`.
#[utoipa::path(
    get,
    path = "/suppliers/vat-check",
    tag = "purchasing",
    operation_id = "check_supplier_vat",
    params(VatCheckParams),
    responses(
        (status = 200, body = VatCheck),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody)
    )
)]
async fn check_supplier_vat(
    State(state): State<AppState>,
    user: CurrentUser,
    Extension(vies): Extension<ViesConfig>,
    Query(p): Query<VatCheckParams>,
) -> AppResult<Json<VatCheck>> {
    user.require(Permission::PurchasingRead)?;
    let lookup = p.lookup.unwrap_or(false);
    if lookup {
        user.require(Permission::PurchasingWrite)?;
    }
    let a = vat_check::assess(&p.vat_number, p.country_code.as_deref());
    let duplicates = if a.has_number() {
        let mut conn = state.db.acquire().await?;
        suppliers::vat_duplicates(&mut conn, user.company_id, &a, p.exclude_id).await?
    } else {
        Vec::new()
    };
    Ok(Json(a.build(duplicates, lookup.then_some(&vies)).await))
}

#[utoipa::path(
    post,
    path = "/suppliers",
    tag = "purchasing",
    request_body = NewSupplierInput,
    responses(
        (status = 201, body = Supplier),
        (status = 400, body = ErrorBody),
        (status = 422, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 409, body = ErrorBody)
    )
)]
async fn create_supplier(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<NewSupplierInput>,
) -> AppResult<(StatusCode, Json<Supplier>)> {
    user.require(Permission::PurchasingWrite)?;
    let mut tx = state.db.begin().await?;
    let s = suppliers::create(&mut tx, &user, input).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(s)))
}

#[utoipa::path(
    get,
    path = "/suppliers/{id}",
    tag = "purchasing",
    params(("id" = Uuid, Path, description = "Supplier ID")),
    responses(
        (status = 200, body = Supplier),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody)
    )
)]
async fn get_supplier(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Supplier>> {
    user.require(Permission::PurchasingRead)?;
    let mut conn = state.db.acquire().await?;
    let s = suppliers::load(&mut conn, user.company_id, id).await?;
    Ok(Json(s))
}

#[utoipa::path(
    put,
    path = "/suppliers/{id}",
    tag = "purchasing",
    params(("id" = Uuid, Path, description = "Supplier ID")),
    request_body = UpdateSupplierInput,
    responses(
        (status = 200, body = Supplier),
        (status = 400, body = ErrorBody),
        (status = 422, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody)
    )
)]
async fn update_supplier(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateSupplierInput>,
) -> AppResult<Json<Supplier>> {
    user.require(Permission::PurchasingWrite)?;
    let mut tx = state.db.begin().await?;
    let s = suppliers::update(&mut tx, &user, id, input).await?;
    tx.commit().await?;
    state
        .live_events
        .publish_record_change(&user, "supplier", id, s.version, "updated", None);
    Ok(Json(s))
}

// ---------------- Supplier Closures ----------------

#[utoipa::path(
    get,
    path = "/suppliers/{id}/closures",
    tag = "purchasing",
    params(("id" = Uuid, Path, description = "Supplier ID")),
    responses(
        (status = 200, body = Vec<SupplierClosure>),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody)
    )
)]
async fn list_supplier_closures(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Vec<SupplierClosure>>> {
    user.require(Permission::PurchasingRead)?;
    let mut conn = state.db.acquire().await?;
    let list = suppliers::list_closures(&mut conn, user.company_id, id).await?;
    Ok(Json(list))
}

#[utoipa::path(
    post,
    path = "/suppliers/{id}/closures",
    tag = "purchasing",
    params(("id" = Uuid, Path, description = "Supplier ID")),
    request_body = NewSupplierClosureInput,
    responses(
        (status = 201, body = SupplierClosure),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)
    )
)]
async fn add_supplier_closure(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<NewSupplierClosureInput>,
) -> AppResult<(StatusCode, Json<SupplierClosure>)> {
    user.require(Permission::PurchasingWrite)?;
    let mut tx = state.db.begin().await?;
    let row = suppliers::add_closure(&mut tx, &user, id, input).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(row)))
}

#[utoipa::path(
    delete,
    path = "/suppliers/{id}/closures/{closure_id}",
    tag = "purchasing",
    params(
        ("id" = Uuid, Path, description = "Supplier ID"),
        ("closure_id" = Uuid, Path, description = "Closure ID")
    ),
    responses(
        (status = 204),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody)
    )
)]
async fn delete_supplier_closure(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, closure_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    user.require(Permission::PurchasingWrite)?;
    let mut tx = state.db.begin().await?;
    suppliers::delete_closure(&mut tx, &user, id, closure_id).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------- Supplier Products (Price Lists) ----------------

#[utoipa::path(
    get,
    path = "/suppliers/{id}/products",
    tag = "purchasing",
    params(("id" = Uuid, Path, description = "Supplier ID")),
    responses(
        (status = 200, body = Vec<SupplierProduct>),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody)
    )
)]
async fn list_supplier_products(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Vec<SupplierProduct>>> {
    user.require(Permission::PurchasingRead)?;
    let mut conn = state.db.acquire().await?;
    let list = supplier_products::list_for_supplier(&mut conn, user.company_id, id).await?;
    Ok(Json(list))
}

#[utoipa::path(
    post,
    path = "/suppliers/{id}/products/{product_id}",
    tag = "purchasing",
    params(
        ("id" = Uuid, Path, description = "Supplier ID"),
        ("product_id" = Uuid, Path, description = "Product ID")
    ),
    request_body = SetSupplierProductInput,
    responses(
        (status = 200, body = SupplierProduct),
        (status = 400, body = ErrorBody),
        (status = 422, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody)
    )
)]
async fn set_supplier_product(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<SetSupplierProductInput>,
) -> AppResult<Json<SupplierProduct>> {
    user.require(Permission::PurchasingWrite)?;
    let mut tx = state.db.begin().await?;
    let sp = supplier_products::set_supplier_product(&mut tx, &user, id, product_id, input).await?;
    tx.commit().await?;
    Ok(Json(sp))
}

#[utoipa::path(
    delete,
    path = "/suppliers/{id}/products/{product_id}",
    tag = "purchasing",
    params(
        ("id" = Uuid, Path, description = "Supplier ID"),
        ("product_id" = Uuid, Path, description = "Product ID")
    ),
    responses(
        (status = 204),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody)
    )
)]
async fn delete_supplier_product(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    user.require(Permission::PurchasingWrite)?;
    let mut tx = state.db.begin().await?;
    supplier_products::delete_supplier_product(&mut tx, &user, id, product_id).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/products/{id}/suppliers",
    tag = "purchasing",
    params(("id" = Uuid, Path, description = "Product ID")),
    responses(
        (status = 200, body = Vec<SupplierProduct>),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody)
    )
)]
async fn list_product_suppliers(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Vec<SupplierProduct>>> {
    user.require(Permission::PurchasingRead)?;
    let mut conn = state.db.acquire().await?;
    let list = supplier_products::list_for_product(&mut conn, user.company_id, id).await?;
    Ok(Json(list))
}

// ---------------- Supplier prices (ADR 0112) ----------------

#[utoipa::path(
    get,
    path = "/suppliers/{id}/products/{product_id}/prices",
    tag = "purchasing",
    params(
        ("id" = Uuid, Path, description = "Supplier ID"),
        ("product_id" = Uuid, Path, description = "Product ID")
    ),
    responses(
        (status = 200, body = Vec<PriceSet>, description = "Every price set, newest first"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody)
    )
)]
async fn list_supplier_prices(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<Vec<PriceSet>>> {
    user.require(Permission::PurchasingRead)?;
    let mut conn = state.db.acquire().await?;
    let sets = supplier_prices::list(&mut conn, user.company_id, id, product_id).await?;
    Ok(Json(sets))
}

/// Stores the prices that start on one date: a new price set, or a replacement of one that has
/// not started. Prices that are or were in effect are history (409).
#[utoipa::path(
    put,
    path = "/suppliers/{id}/products/{product_id}/prices",
    tag = "purchasing",
    params(
        ("id" = Uuid, Path, description = "Supplier ID"),
        ("product_id" = Uuid, Path, description = "Product ID")
    ),
    request_body = PriceSetInput,
    responses(
        (status = 200, body = Vec<PriceSet>, description = "Every price set, newest first"),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody)
    )
)]
async fn put_supplier_prices(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<PriceSetInput>,
) -> AppResult<Json<Vec<PriceSet>>> {
    user.require(Permission::PurchasingWrite)?;
    let mut tx = state.db.begin().await?;
    let sets = supplier_prices::put_set(&mut tx, &user, id, product_id, input).await?;
    tx.commit().await?;
    Ok(Json(sets))
}

/// Deletes the prices that start on a date, as long as that date has not come (409 otherwise).
#[utoipa::path(
    delete,
    path = "/suppliers/{id}/products/{product_id}/prices/{valid_from}",
    tag = "purchasing",
    params(
        ("id" = Uuid, Path, description = "Supplier ID"),
        ("product_id" = Uuid, Path, description = "Product ID"),
        ("valid_from" = String, Path, description = "Start date of the price set, YYYY-MM-DD")
    ),
    responses(
        (status = 204),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody)
    )
)]
async fn delete_supplier_prices(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id, valid_from)): Path<(Uuid, Uuid, chrono::NaiveDate)>,
) -> AppResult<StatusCode> {
    user.require(Permission::PurchasingWrite)?;
    let mut tx = state.db.begin().await?;
    supplier_prices::delete_set(&mut tx, &user, id, product_id, valid_from).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Which quantity on which date a price is asked for.
#[derive(Debug, Deserialize, IntoParams)]
struct QuoteParams {
    /// Default: the minimum order quantity.
    #[param(value_type = Option<String>)]
    quantity: Option<rust_decimal::Decimal>,
    /// YYYY-MM-DD. Default: today.
    #[param(value_type = Option<String>)]
    date: Option<chrono::NaiveDate>,
}

/// What a quantity costs on a date: the list price of the price set in effect and the price
/// after the supplier's discount. 404 when no list price applies (none has started, the quantity
/// is below every break, or the product is priced on request).
#[utoipa::path(
    get,
    path = "/suppliers/{id}/products/{product_id}/price",
    tag = "purchasing",
    params(
        ("id" = Uuid, Path, description = "Supplier ID"),
        ("product_id" = Uuid, Path, description = "Product ID"),
        QuoteParams
    ),
    responses(
        (status = 200, body = Quote),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody)
    )
)]
async fn quote_supplier_price(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
    Query(params): Query<QuoteParams>,
) -> AppResult<Json<Quote>> {
    user.require(Permission::PurchasingRead)?;
    let mut conn = state.db.acquire().await?;
    let date = params.date.unwrap_or_else(tradocraft_core::today);
    let quote = supplier_prices::quote(
        &mut conn,
        user.company_id,
        id,
        product_id,
        params.quantity,
        date,
    )
    .await?
    .ok_or(tradocraft_core::AppError::NotFound("price"))?;
    Ok(Json(quote))
}

// ---------------- Zone prices from supplier prices ----------------

/// Both sides are involved: the purchase prices are read and sales prices are written.
fn require_markups(user: &CurrentUser) -> AppResult<()> {
    user.require(Permission::PurchasingRead)?;
    user.require(Permission::PricesWrite)
}

/// The percentages a price zone adds to supplier prices: one for every supplier and others for
/// single suppliers.
#[utoipa::path(
    get,
    path = "/price-zones/{id}/supplier-markups",
    tag = "purchasing",
    params(("id" = Uuid, Path, description = "Price zone ID")),
    responses(
        (status = 200, body = ZoneMarkups),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody)
    )
)]
async fn get_zone_markups(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ZoneMarkups>> {
    require_markups(&user)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(
        zone_markups::get(&mut conn, user.company_id, id).await?,
    ))
}

/// Replaces the markups of a price zone. No price changes until a proposal is applied.
#[utoipa::path(
    put,
    path = "/price-zones/{id}/supplier-markups",
    tag = "purchasing",
    params(("id" = Uuid, Path, description = "Price zone ID")),
    request_body = ZoneMarkupsInput,
    responses(
        (status = 200, body = ZoneMarkups),
        (status = 422, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody)
    )
)]
async fn put_zone_markups(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ZoneMarkupsInput>,
) -> AppResult<Json<ZoneMarkups>> {
    require_markups(&user)?;
    let mut tx = state.db.begin().await?;
    let markups = zone_markups::put(&mut tx, &user, id, input).await?;
    tx.commit().await?;
    Ok(Json(markups))
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ProposalParams {
    /// The date the prices would start, YYYY-MM-DD. Default: today; not before today.
    #[param(value_type = Option<String>)]
    valid_from: Option<chrono::NaiveDate>,
}

/// The zone prices the markups give: per product the net price of its preferred supplier at the
/// minimum order quantity plus the markup, rounded with the zone's rounding. Nothing is stored.
#[utoipa::path(
    get,
    path = "/price-zones/{id}/supplier-price-proposal",
    tag = "purchasing",
    params(("id" = Uuid, Path, description = "Price zone ID"), ProposalParams),
    responses(
        (status = 200, body = ZonePriceProposal),
        (status = 422, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody)
    )
)]
async fn get_zone_price_proposal(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(params): Query<ProposalParams>,
) -> AppResult<Json<ZonePriceProposal>> {
    require_markups(&user)?;
    let mut conn = state.db.acquire().await?;
    Ok(Json(
        zone_markups::propose(&mut conn, user.company_id, id, params.valid_from).await?,
    ))
}

/// Stores the proposed prices as dated zone prices. Prices in effect are never edited: a price
/// that already started on the start date stays, one planned for it is corrected.
#[utoipa::path(
    post,
    path = "/price-zones/{id}/supplier-price-proposal",
    tag = "purchasing",
    params(("id" = Uuid, Path, description = "Price zone ID")),
    request_body = ApplyProposalInput,
    responses(
        (status = 200, body = AppliedProposal),
        (status = 422, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody)
    )
)]
async fn apply_zone_price_proposal(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ApplyProposalInput>,
) -> AppResult<Json<AppliedProposal>> {
    require_markups(&user)?;
    let mut tx = state.db.begin().await?;
    let applied = zone_markups::apply(&mut tx, &user, id, input).await?;
    tx.commit().await?;
    Ok(Json(applied))
}

// ---------------- Purchase Orders ----------------

#[utoipa::path(
    get,
    path = "/purchase-orders",
    tag = "purchasing",
    params(ListOrdersParams),
    responses(
        (status = 200, body = Vec<PurchaseOrderSummary>),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody)
    )
)]
async fn list_orders(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(params): Query<ListOrdersParams>,
) -> AppResult<Json<Vec<PurchaseOrderSummary>>> {
    user.require(Permission::PurchasingRead)?;
    let mut conn = state.db.acquire().await?;
    let list = orders::list(
        &mut conn,
        user.company_id,
        params.supplier_id,
        params.status,
    )
    .await?;
    Ok(Json(list))
}

#[utoipa::path(
    post,
    path = "/purchase-orders",
    tag = "purchasing",
    request_body = NewPurchaseOrderInput,
    responses(
        (status = 201, body = PurchaseOrderDetail),
        (status = 400, body = ErrorBody),
        (status = 422, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody)
    )
)]
async fn create_order(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<NewPurchaseOrderInput>,
) -> AppResult<(StatusCode, Json<PurchaseOrderDetail>)> {
    user.require(Permission::PurchasingWrite)?;
    let mut tx = state.db.begin().await?;
    let po = orders::create(&mut tx, &user, input).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(po)))
}

#[utoipa::path(
    get,
    path = "/purchase-orders/{id}",
    tag = "purchasing",
    params(("id" = Uuid, Path, description = "Purchase Order ID")),
    responses(
        (status = 200, body = PurchaseOrderDetail),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody)
    )
)]
async fn get_order(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PurchaseOrderDetail>> {
    user.require(Permission::PurchasingRead)?;
    let mut conn = state.db.acquire().await?;
    let po = orders::load(&mut conn, user.company_id, id).await?;
    Ok(Json(po))
}

#[utoipa::path(
    put,
    path = "/purchase-orders/{id}",
    tag = "purchasing",
    params(("id" = Uuid, Path, description = "Purchase Order ID")),
    request_body = UpdatePurchaseOrderInput,
    responses(
        (status = 200, body = PurchaseOrderDetail),
        (status = 400, body = ErrorBody),
        (status = 422, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody)
    )
)]
async fn update_order(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdatePurchaseOrderInput>,
) -> AppResult<Json<PurchaseOrderDetail>> {
    user.require(Permission::PurchasingWrite)?;
    let mut tx = state.db.begin().await?;
    let po = orders::update(&mut tx, &user, id, input).await?;
    tx.commit().await?;
    Ok(Json(po))
}

#[utoipa::path(
    post,
    path = "/purchase-orders/{id}/approve",
    tag = "purchasing",
    params(("id" = Uuid, Path, description = "Purchase Order ID")),
    responses(
        (status = 200, body = PurchaseOrderDetail),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody)
    )
)]
async fn approve_order(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PurchaseOrderDetail>> {
    user.require(Permission::PurchasingApprove)?;
    let mut tx = state.db.begin().await?;
    let po = orders::approve(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok(Json(po))
}

#[utoipa::path(
    post,
    path = "/purchase-orders/{id}/send",
    tag = "purchasing",
    params(("id" = Uuid, Path, description = "Purchase Order ID")),
    responses(
        (status = 200, body = PurchaseOrderDetail),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody)
    )
)]
async fn send_order(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PurchaseOrderDetail>> {
    user.require(Permission::PurchasingWrite)?;
    let mut tx = state.db.begin().await?;
    let po = orders::send(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok(Json(po))
}

#[utoipa::path(
    post,
    path = "/purchase-orders/{id}/cancel",
    tag = "purchasing",
    params(("id" = Uuid, Path, description = "Purchase Order ID")),
    responses(
        (status = 200, body = PurchaseOrderDetail),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody)
    )
)]
async fn cancel_order(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PurchaseOrderDetail>> {
    user.require(Permission::PurchasingWrite)?;
    let mut tx = state.db.begin().await?;
    let po = orders::cancel(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok(Json(po))
}

// ---------------- Goods Receipts ----------------

#[utoipa::path(
    post,
    path = "/purchase-orders/{id}/receipts",
    tag = "purchasing",
    params(("id" = Uuid, Path, description = "Purchase Order ID")),
    request_body = ReceiveGoodsInput,
    responses(
        (status = 201, body = GoodsReceiptDetail),
        (status = 200, body = GoodsReceiptDetail, description = "Retry of a receipt that was already booked"),
        (status = 400, body = ErrorBody),
        (status = 422, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody)
    )
)]
async fn receive_goods(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ReceiveGoodsInput>,
) -> AppResult<(StatusCode, Json<GoodsReceiptDetail>)> {
    user.require(Permission::GoodsReceipt)?;
    let mut tx = state.db.begin().await?;
    let (gr, booked) = receipts::receive(&mut tx, &user, id, input).await?;
    tx.commit().await?;
    let status = if booked {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(gr)))
}

#[utoipa::path(
    get,
    path = "/purchase-orders/{id}/receipts",
    tag = "purchasing",
    params(("id" = Uuid, Path, description = "Purchase Order ID")),
    responses(
        (status = 200, body = Vec<GoodsReceiptSummary>),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody)
    )
)]
async fn list_order_receipts(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Vec<GoodsReceiptSummary>>> {
    user.require(Permission::PurchasingRead)?;
    let mut conn = state.db.acquire().await?;
    let list = receipts::list_for_po(&mut conn, user.company_id, id).await?;
    Ok(Json(list))
}

#[utoipa::path(
    get,
    path = "/goods-receipts/{id}",
    tag = "purchasing",
    params(("id" = Uuid, Path, description = "Goods Receipt ID")),
    responses(
        (status = 200, body = GoodsReceiptDetail),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody)
    )
)]
async fn get_receipt(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<GoodsReceiptDetail>> {
    user.require(Permission::PurchasingRead)?;
    let mut conn = state.db.acquire().await?;
    let gr = receipts::load(&mut conn, user.company_id, id).await?;
    Ok(Json(gr))
}

/// Registers all purchasing routes with their OpenAPI declarations.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(check_supplier_vat))
        .routes(routes!(list_suppliers, create_supplier))
        .routes(routes!(get_supplier, update_supplier))
        .routes(routes!(list_supplier_closures, add_supplier_closure))
        .routes(routes!(delete_supplier_closure))
        .routes(routes!(list_supplier_products))
        .routes(routes!(set_supplier_product, delete_supplier_product))
        .routes(routes!(list_product_suppliers))
        .routes(routes!(list_supplier_prices, put_supplier_prices))
        .routes(routes!(delete_supplier_prices))
        .routes(routes!(quote_supplier_price))
        .routes(routes!(get_zone_markups, put_zone_markups))
        .routes(routes!(get_zone_price_proposal, apply_zone_price_proposal))
        .routes(routes!(list_orders, create_order))
        .routes(routes!(crate::commitments::order_budget_report))
        .routes(routes!(crate::commitments::order_budget_check))
        .routes(routes!(get_order, update_order))
        .routes(routes!(approve_order))
        .routes(routes!(send_order))
        .routes(routes!(cancel_order))
        .routes(routes!(receive_goods, list_order_receipts))
        .routes(routes!(get_receipt))
}
