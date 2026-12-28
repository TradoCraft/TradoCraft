//! Putting away what was received (ADR 0154): the goods that stand in the receiving locations of a
//! warehouse, a proposal where each of them goes, and the move that takes them there.
//!
//! Nothing is kept about the work to do: the list is what stands in receiving at that moment, so it
//! cannot differ from the stock.

use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{audit, new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use tradocraft_products::get_product;
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::ledger::{post_move, NewMove, StockMove};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The reason of a move that puts goods away.
pub const PUT_AWAY: &str = "put_away";

// ---------------------------------------------------------------------------------------------
// What fits where
// ---------------------------------------------------------------------------------------------

/// One stock unit of a product; `None` where the size or weight is not known.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Size {
    pub(crate) weight_kg: Option<Decimal>,
    pub(crate) volume_m3: Option<Decimal>,
}

impl Size {
    pub(crate) fn new(
        weight_g: Option<i32>,
        length_mm: Option<i32>,
        width_mm: Option<i32>,
        height_mm: Option<i32>,
    ) -> Self {
        let volume = |l: i32, w: i32, h: i32| {
            Decimal::from(l) * Decimal::from(w) * Decimal::from(h) / Decimal::from(1_000_000_000)
        };
        Self {
            weight_kg: weight_g.map(|g| Decimal::from(g) / Decimal::ONE_THOUSAND),
            volume_m3: match (length_mm, width_mm, height_mm) {
                (Some(l), Some(w), Some(h)) => Some(volume(l, w, h)),
                _ => None,
            },
        }
    }
}

/// Goods at a location.
#[derive(Debug, Clone)]
pub(crate) struct Content {
    pub(crate) product_id: Uuid,
    pub(crate) lot_id: Option<Uuid>,
    pub(crate) quantity: Decimal,
    pub(crate) size: Size,
}

/// A location goods can be put away in, with what is in it.
#[derive(Debug, Clone)]
pub(crate) struct Place {
    pub(crate) id: Uuid,
    pub(crate) label: String,
    pub(crate) zone: String,
    pub(crate) pick_sequence: i32,
    pub(crate) max_quantity: Option<Decimal>,
    pub(crate) max_weight_kg: Option<Decimal>,
    pub(crate) max_volume_m3: Option<Decimal>,
    pub(crate) mixed_products: bool,
    pub(crate) mixed_lots: bool,
    pub(crate) contents: Vec<Content>,
}

/// Why goods do not go in a location.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum NoRoom {
    OtherProduct,
    OtherLot,
    Full,
}

impl Place {
    fn holds(&self, product_id: Uuid) -> bool {
        self.contents.iter().any(|c| c.product_id == product_id)
    }

    /// How much more of a product fits, `None` without a limit. A weight or size that is not known
    /// does not count.
    pub(crate) fn room(
        &self,
        product_id: Uuid,
        lot_id: Option<Uuid>,
        size: Size,
    ) -> Result<Option<Decimal>, NoRoom> {
        if !self.mixed_products && self.contents.iter().any(|c| c.product_id != product_id) {
            return Err(NoRoom::OtherProduct);
        }
        if !self.mixed_lots
            && self
                .contents
                .iter()
                .any(|c| c.product_id == product_id && c.lot_id != lot_id)
        {
            return Err(NoRoom::OtherLot);
        }
        let used = |per_unit: fn(&Content) -> Option<Decimal>| -> Decimal {
            self.contents
                .iter()
                .map(|c| c.quantity * per_unit(c).unwrap_or_default())
                .sum()
        };
        let limits = [
            (
                self.max_quantity,
                used(|_| Some(Decimal::ONE)),
                Some(Decimal::ONE),
            ),
            (
                self.max_weight_kg,
                used(|c| c.size.weight_kg),
                size.weight_kg,
            ),
            (
                self.max_volume_m3,
                used(|c| c.size.volume_m3),
                size.volume_m3,
            ),
        ];
        let room = limits
            .into_iter()
            .filter_map(|(max, used, one)| {
                let one = one.filter(|o| *o > Decimal::ZERO)?;
                // Rounded down: what is proposed has to fit.
                Some(((max? - used).max(Decimal::ZERO) / one).trunc_with_scale(4))
            })
            .min();
        match room {
            Some(r) if r <= Decimal::ZERO => Err(NoRoom::Full),
            r => Ok(r),
        }
    }
}

#[derive(Debug, Clone, FromRow)]
struct Rule {
    product_id: Option<Uuid>,
    family_id: Option<Uuid>,
    location_id: Option<Uuid>,
    zone: Option<String>,
    position: i32,
}

/// Goods to find a place for.
#[derive(Debug, Clone, Copy)]
struct Goods {
    product_id: Uuid,
    family_id: Option<Uuid>,
    lot_id: Option<Uuid>,
    size: Size,
    quantity: Decimal,
}

/// Where goods go, as `(index of the place, quantity)`: the places of the rules for the product,
/// then of those for its family, then of those for everything, then where the product already is.
/// Empty when nothing fits; less than was asked when only a part does. What is placed counts for
/// the goods that come after it.
fn propose(places: &mut [Place], rules: &[Rule], goods: &Goods) -> Vec<(usize, Decimal)> {
    let mut rules: Vec<(u8, &Rule)> = rules
        .iter()
        .filter_map(|r| match (r.product_id, r.family_id) {
            (Some(p), _) => (p == goods.product_id).then_some((0, r)),
            (None, Some(f)) => (Some(f) == goods.family_id).then_some((1, r)),
            (None, None) => Some((2, r)),
        })
        .collect();
    rules.sort_by_key(|(rank, r)| (*rank, r.position));

    // Next to the same product first, then in walking order.
    let mut walk: Vec<usize> = (0..places.len()).collect();
    walk.sort_by_key(|i| {
        let p = &places[*i];
        (
            !p.holds(goods.product_id),
            p.pick_sequence == 0,
            p.pick_sequence,
            p.label.clone(),
        )
    });
    let mut order: Vec<usize> = Vec::new();
    for (_, rule) in rules {
        order.extend(walk.iter().filter(|i| {
            let p = &places[**i];
            rule.location_id == Some(p.id)
                || rule
                    .zone
                    .as_ref()
                    .is_some_and(|z| z.to_lowercase() == p.zone.to_lowercase())
        }));
    }
    order.extend(walk.iter().filter(|i| places[**i].holds(goods.product_id)));

    let whole = goods.quantity.fract().is_zero();
    let mut left = goods.quantity;
    let mut out: Vec<(usize, Decimal)> = Vec::new();
    for i in order {
        if left <= Decimal::ZERO {
            break;
        }
        if out.iter().any(|(at, _)| *at == i) {
            continue;
        }
        let Ok(room) = places[i].room(goods.product_id, goods.lot_id, goods.size) else {
            continue;
        };
        let mut take = room.map_or(left, |r| r.min(left));
        if whole {
            take = take.trunc();
        }
        if take <= Decimal::ZERO {
            continue;
        }
        places[i].contents.push(Content {
            product_id: goods.product_id,
            lot_id: goods.lot_id,
            quantity: take,
            size: goods.size,
        });
        out.push((i, take));
        left -= take;
    }
    out
}

/// The active locations goods can be put away in, of a warehouse or only the one asked for.
/// `purposes` says which.
pub(crate) async fn places(
    conn: &mut PgConnection,
    company_id: Uuid,
    warehouse_id: Uuid,
    only: Option<Uuid>,
    purposes: &[&str],
) -> AppResult<Vec<Place>> {
    #[derive(FromRow)]
    struct Row {
        id: Uuid,
        label: String,
        zone: String,
        pick_sequence: i32,
        max_quantity: Option<Decimal>,
        max_weight_kg: Option<Decimal>,
        max_volume_m3: Option<Decimal>,
        mixed_products: bool,
        mixed_lots: bool,
    }
    #[derive(FromRow)]
    struct In {
        location_id: Uuid,
        product_id: Uuid,
        lot_id: Option<Uuid>,
        quantity: Decimal,
        weight_g: Option<i32>,
        length_mm: Option<i32>,
        width_mm: Option<i32>,
        height_mm: Option<i32>,
    }
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT l.id, w.code || '/' || l.code AS label, l.zone, l.pick_sequence, l.max_quantity,
                l.max_weight_kg, l.max_volume_m3, l.mixed_products, l.mixed_lots
           FROM inventory.locations l JOIN inventory.warehouses w ON w.id = l.warehouse_id
          WHERE l.company_id = $1 AND l.warehouse_id = $2 AND l.active AND w.active
            AND ($3::uuid IS NULL OR l.id = $3) AND l.purpose = ANY($4)
          ORDER BY l.code",
    )
    .bind(company_id)
    .bind(warehouse_id)
    .bind(only)
    .bind(purposes)
    .fetch_all(&mut *conn)
    .await?;
    let ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let stock: Vec<In> = sqlx::query_as(
        "SELECT b.location_id, b.product_id, b.lot_id, b.quantity, p.weight_g, p.length_mm, p.width_mm, p.height_mm
           FROM inventory.stock_balances b JOIN products.products p ON p.id = b.product_id
          WHERE b.company_id = $1 AND b.location_id = ANY($2) AND b.quantity > 0",
    )
    .bind(company_id)
    .bind(&ids)
    .fetch_all(conn)
    .await?;
    let mut contents: HashMap<Uuid, Vec<Content>> = HashMap::new();
    for s in stock {
        contents.entry(s.location_id).or_default().push(Content {
            product_id: s.product_id,
            lot_id: s.lot_id,
            quantity: s.quantity,
            size: Size::new(s.weight_g, s.length_mm, s.width_mm, s.height_mm),
        });
    }
    Ok(rows
        .into_iter()
        .map(|r| Place {
            contents: contents.remove(&r.id).unwrap_or_default(),
            id: r.id,
            label: r.label,
            zone: r.zone,
            pick_sequence: r.pick_sequence,
            max_quantity: r.max_quantity,
            max_weight_kg: r.max_weight_kg,
            max_volume_m3: r.max_volume_m3,
            mixed_products: r.mixed_products,
            mixed_lots: r.mixed_lots,
        })
        .collect())
}

// ---------------------------------------------------------------------------------------------
// The list
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Deserialize, IntoParams)]
pub struct PutAwayParams {
    pub warehouse_id: Uuid,
}

/// A part of the goods and the place it goes to.
#[derive(Debug, Serialize, ToSchema)]
pub struct PutAwayProposal {
    pub location_id: Uuid,
    /// `WAREHOUSE/LOCATION`
    pub location: String,
    #[schema(value_type = String)]
    pub quantity: Decimal,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct PutAwayUnit {
    pub id: Uuid,
    pub serial_number: String,
}

/// Goods that stand in a receiving location.
#[derive(Debug, Serialize, ToSchema)]
pub struct PutAwayLine {
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub unit: String,
    /// none | serial | lot
    pub tracking: String,
    pub location_id: Uuid,
    /// Where the goods stand, `WAREHOUSE/LOCATION`.
    pub location: String,
    pub lot_id: Option<Uuid>,
    pub lot_number: Option<String>,
    /// available | quarantine | blocked; empty without a lot.
    pub lot_status: Option<String>,
    /// The units that stand there, of a product with serial numbers.
    pub serial_units: Vec<PutAwayUnit>,
    /// Reserved for orders: it stays where it is and is picked from there.
    #[schema(value_type = String)]
    pub reserved: Decimal,
    /// What can be put away: on hand without what is reserved.
    #[schema(value_type = String)]
    pub quantity: Decimal,
    /// Where it goes. Less than `quantity`, or nothing, when no rule names a place with room.
    pub proposals: Vec<PutAwayProposal>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PutAwayList {
    pub warehouse_id: Uuid,
    /// Whether the warehouse has a receiving location at all.
    pub has_receiving: bool,
    pub lines: Vec<PutAwayLine>,
}

pub(crate) async fn require_warehouse(
    conn: &mut PgConnection,
    company_id: Uuid,
    warehouse_id: Uuid,
) -> AppResult<()> {
    sqlx::query_scalar::<_, bool>(
        "SELECT active FROM inventory.warehouses WHERE id = $1 AND company_id = $2",
    )
    .bind(warehouse_id)
    .bind(company_id)
    .fetch_optional(conn)
    .await?
    .map(|_| ())
    .ok_or(AppError::NotFound("warehouse"))
}

/// What stands in the receiving locations of a warehouse, and where it goes.
#[utoipa::path(get, path = "/inventory/put-away", tag = "inventory", params(PutAwayParams),
    responses((status = 200, body = PutAwayList), (status = 404, body = ErrorBody)))]
async fn put_away_list(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<PutAwayParams>,
) -> AppResult<Json<PutAwayList>> {
    user.require(Permission::InventoryRead)?;
    #[derive(FromRow)]
    struct Row {
        product_id: Uuid,
        product_code: String,
        product_name: String,
        unit: String,
        tracking: String,
        family_id: Option<Uuid>,
        weight_g: Option<i32>,
        length_mm: Option<i32>,
        width_mm: Option<i32>,
        height_mm: Option<i32>,
        location_id: Uuid,
        location: String,
        lot_id: Option<Uuid>,
        lot_number: Option<String>,
        lot_status: Option<String>,
        on_hand: Decimal,
        reserved: Decimal,
    }
    // One moment for the stock and the units in it.
    let mut tx = state.db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *tx)
        .await?;
    require_warehouse(&mut tx, user.company_id, p.warehouse_id).await?;
    let has_receiving: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM inventory.locations
          WHERE company_id = $1 AND warehouse_id = $2 AND active AND purpose = 'receiving')",
    )
    .bind(user.company_id)
    .bind(p.warehouse_id)
    .fetch_one(&mut *tx)
    .await?;
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT b.product_id, p.code AS product_code, p.name AS product_name, p.unit, p.tracking, p.family_id,
                p.weight_g, p.length_mm, p.width_mm, p.height_mm, b.location_id,
                w.code || '/' || l.code AS location, b.lot_id, lot.lot_number, lot.status AS lot_status, b.quantity AS on_hand,
                COALESCE((SELECT sum(r.quantity) FROM inventory.reservations r
                           WHERE r.company_id = b.company_id AND r.product_id = b.product_id
                             AND r.location_id = b.location_id AND r.lot_id IS NOT DISTINCT FROM b.lot_id
                             AND r.status = 'active'), 0) AS reserved
           FROM inventory.stock_balances b
           JOIN inventory.locations l ON l.id = b.location_id AND l.purpose = 'receiving'
           JOIN inventory.warehouses w ON w.id = l.warehouse_id
           JOIN products.products p ON p.id = b.product_id
           LEFT JOIN inventory.lots lot ON lot.id = b.lot_id
          WHERE b.company_id = $1 AND l.warehouse_id = $2 AND b.quantity > 0
          ORDER BY l.code, p.code, lot.lot_number, b.lot_id",
    )
    .bind(user.company_id)
    .bind(p.warehouse_id)
    .fetch_all(&mut *tx)
    .await?;
    let serial: Vec<(Uuid, Uuid, Uuid, String)> = sqlx::query_as(
        "SELECT s.location_id, u.product_id, u.id, u.serial_number
           FROM inventory.serial_stock s
           JOIN inventory.locations l ON l.id = s.location_id AND l.purpose = 'receiving'
           JOIN engineering.serial_units u ON u.id = s.serial_unit_id
          WHERE s.company_id = $1 AND l.warehouse_id = $2
          ORDER BY u.serial_number",
    )
    .bind(user.company_id)
    .bind(p.warehouse_id)
    .fetch_all(&mut *tx)
    .await?;
    let mut units: HashMap<(Uuid, Uuid), Vec<PutAwayUnit>> = HashMap::new();
    for (location, product, id, serial_number) in serial {
        units
            .entry((location, product))
            .or_default()
            .push(PutAwayUnit { id, serial_number });
    }
    let rules: Vec<Rule> = sqlx::query_as(
        "SELECT product_id, family_id, location_id, zone, position FROM inventory.putaway_rules
          WHERE company_id = $1 AND warehouse_id = $2 ORDER BY position, created_at, id",
    )
    .bind(user.company_id)
    .bind(p.warehouse_id)
    .fetch_all(&mut *tx)
    .await?;
    let mut places = places(
        &mut tx,
        user.company_id,
        p.warehouse_id,
        None,
        &["storage", "picking"],
    )
    .await?;
    tx.commit().await?;

    let mut lines = Vec::with_capacity(rows.len());
    for r in rows {
        let quantity = (r.on_hand - r.reserved).max(Decimal::ZERO);
        let goods = Goods {
            product_id: r.product_id,
            family_id: r.family_id,
            lot_id: r.lot_id,
            size: Size::new(r.weight_g, r.length_mm, r.width_mm, r.height_mm),
            quantity,
        };
        let proposals = propose(&mut places, &rules, &goods)
            .into_iter()
            .map(|(i, quantity)| PutAwayProposal {
                location_id: places[i].id,
                location: places[i].label.clone(),
                quantity,
            })
            .collect();
        lines.push(PutAwayLine {
            serial_units: units
                .remove(&(r.location_id, r.product_id))
                .unwrap_or_default(),
            product_id: r.product_id,
            product_code: r.product_code,
            product_name: r.product_name,
            unit: r.unit,
            tracking: r.tracking,
            location_id: r.location_id,
            location: r.location,
            lot_id: r.lot_id,
            lot_number: r.lot_number,
            lot_status: r.lot_status,
            reserved: r.reserved,
            quantity,
            proposals,
        });
    }
    Ok(Json(PutAwayList {
        warehouse_id: p.warehouse_id,
        has_receiving,
        lines,
    }))
}

// ---------------------------------------------------------------------------------------------
// The move
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Deserialize, ToSchema)]
pub struct PutAwayInput {
    /// Chosen by the client; a retry with the same id changes nothing.
    pub id: Uuid,
    pub product_id: Uuid,
    /// The receiving location the goods stand in.
    pub from_location_id: Uuid,
    /// Where they go: any storage, picking or quarantine location of the same warehouse, also
    /// another one than was proposed.
    pub to_location_id: Uuid,
    /// In the stock unit of the product.
    #[schema(value_type = String, example = "10")]
    pub quantity: Decimal,
    pub lot_id: Option<Uuid>,
    pub serial_unit_id: Option<Uuid>,
}

/// Puts goods from receiving in their place.
#[utoipa::path(post, path = "/inventory/put-away", tag = "inventory", request_body = PutAwayInput,
    responses((status = 201, body = StockMove), (status = 200, body = StockMove, description = "Retry of a move that was already posted"),
              (status = 404, body = ErrorBody), (status = 409, body = ErrorBody, description = "Not enough stock, or it does not fit in the location"),
              (status = 422, body = ErrorBody)))]
async fn put_away(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<PutAwayInput>,
) -> AppResult<(StatusCode, Json<StockMove>)> {
    user.require(Permission::InventoryWrite)?;
    let mut tx = state.db.begin().await?;
    lock_target(&mut tx, input.to_location_id).await?;
    let known: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM inventory.stock_moves WHERE id = $1 AND company_id = $2)",
    )
    .bind(input.id)
    .bind(user.company_id)
    .fetch_one(&mut *tx)
    .await?;
    // A retry gets the move that was posted, however the locations are now.
    if !known {
        check_put_away(&mut tx, user.company_id, &input).await?;
    }
    let mut m = NewMove::new(
        input.id,
        &user,
        input.product_id,
        input.quantity,
        input.from_location_id,
        input.to_location_id,
        "transfer",
        PUT_AWAY,
    );
    m.lot_id = input.lot_id;
    m.serial_unit_id = input.serial_unit_id;
    m.respect_reservations = true;
    let (status, posted) = match post_move(&mut tx, &m).await? {
        crate::Posted::Created(m) => (StatusCode::CREATED, m),
        crate::Posted::Replayed(m) => (StatusCode::OK, m),
    };
    tx.commit().await?;
    Ok((status, Json(posted.for_user(&user))))
}

/// Two people filling the same location take turns, so that both see what is in it. Only put-away
/// and replenishment take this lock, and before any other one.
pub(crate) async fn lock_target(conn: &mut PgConnection, location_id: Uuid) -> AppResult<()> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('put_away:' || $1::text, 0))")
        .bind(location_id)
        .execute(conn)
        .await?;
    Ok(())
}

async fn check_put_away(
    conn: &mut PgConnection,
    company_id: Uuid,
    input: &PutAwayInput,
) -> AppResult<()> {
    let from: Option<(Uuid, String, String)> = sqlx::query_as(
        "SELECT l.warehouse_id, l.purpose, w.code || '/' || l.code
           FROM inventory.locations l JOIN inventory.warehouses w ON w.id = l.warehouse_id
          WHERE l.id = $1 AND l.company_id = $2",
    )
    .bind(input.from_location_id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await?;
    let (warehouse_id, purpose, label) = from.ok_or(AppError::NotFound("location"))?;
    if purpose != "receiving" {
        return Err(AppError::Validation(format!(
            "{label} is not a receiving location"
        )));
    }
    let place = places(
        &mut *conn,
        company_id,
        warehouse_id,
        Some(input.to_location_id),
        &["storage", "picking", "quarantine"],
    )
    .await?
    .pop()
    .ok_or_else(|| {
        AppError::Validation(
            "goods are put away in an active storage, picking or quarantine location of the same warehouse"
                .into(),
        )
    })?;
    check_room(conn, &place, input.product_id, input.lot_id, input.quantity).await
}

/// Refuses goods that do not fit in a location.
pub(crate) async fn check_room(
    conn: &mut PgConnection,
    place: &Place,
    product_id: Uuid,
    lot_id: Option<Uuid>,
    quantity: Decimal,
) -> AppResult<()> {
    let product = get_product(conn, product_id).await?;
    let size = Size::new(
        product.weight_g,
        product.length_mm,
        product.width_mm,
        product.height_mm,
    );
    let at = &place.label;
    let why = match place.room(product.id, lot_id, size) {
        Ok(None) => return Ok(()),
        Ok(Some(room)) if quantity <= room => return Ok(()),
        Ok(Some(room)) => format!(
            "only {} {} of {} still fits in {at}",
            room.normalize(),
            product.unit,
            product.code
        ),
        Err(NoRoom::Full) => format!("{at} is full"),
        Err(NoRoom::OtherProduct) => format!("{at} holds another product and takes only one"),
        Err(NoRoom::OtherLot) => {
            format!(
                "{at} holds another lot of {} and takes only one",
                product.code
            )
        }
    };
    Err(AppError::Conflict(why))
}

// ---------------------------------------------------------------------------------------------
// Rules
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct PutAwayRule {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub product_id: Option<Uuid>,
    pub product_code: Option<String>,
    pub product_name: Option<String>,
    pub family_id: Option<Uuid>,
    pub family_name: Option<String>,
    pub location_id: Option<Uuid>,
    /// `WAREHOUSE/LOCATION`
    pub location: Option<String>,
    pub zone: Option<String>,
    pub position: i32,
}

/// A rule is for a product, for a family, or (without either) for everything; it names a location
/// or a zone.
#[derive(Debug, Deserialize, ToSchema)]
pub struct PutAwayRuleInput {
    pub warehouse_id: Uuid,
    pub product_id: Option<Uuid>,
    pub family_id: Option<Uuid>,
    pub location_id: Option<Uuid>,
    /// Any storage or picking location of this zone.
    pub zone: Option<String>,
    /// The order among rules for the same goods; the lowest comes first.
    #[serde(default)]
    pub position: i32,
}

const SELECT_RULE: &str =
    "SELECT r.id, r.warehouse_id, r.product_id, p.code AS product_code, p.name AS product_name, r.family_id,
            f.name AS family_name, r.location_id, w.code || '/' || l.code AS location, r.zone, r.position
       FROM inventory.putaway_rules r
       JOIN inventory.warehouses w ON w.id = r.warehouse_id
       LEFT JOIN products.products p ON p.id = r.product_id
       LEFT JOIN products.product_families f ON f.id = r.family_id
       LEFT JOIN inventory.locations l ON l.id = r.location_id
      WHERE r.company_id = $1";

async fn load_rule(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<PutAwayRule> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!("{SELECT_RULE} AND r.id = $2")))
        .bind(company_id)
        .bind(id)
        .fetch_optional(conn)
        .await?
        .ok_or(AppError::NotFound("put-away rule"))
}

/// The rules of a warehouse, in the order they are tried.
#[utoipa::path(get, path = "/inventory/put-away/rules", tag = "inventory", params(PutAwayParams),
    responses((status = 200, body = Vec<PutAwayRule>), (status = 404, body = ErrorBody)))]
async fn list_put_away_rules(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<PutAwayParams>,
) -> AppResult<Json<Vec<PutAwayRule>>> {
    user.require(Permission::InventoryRead)?;
    let mut conn = state.db.acquire().await?;
    require_warehouse(&mut conn, user.company_id, p.warehouse_id).await?;
    let rules = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT_RULE} AND r.warehouse_id = $2
         ORDER BY r.product_id IS NULL, r.family_id IS NULL, p.code, f.name, r.position, r.created_at, r.id"
    )))
    .bind(user.company_id)
    .bind(p.warehouse_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(Json(rules))
}

/// The zone of a rule as it is kept, when the rule makes sense.
async fn check_rule(
    conn: &mut PgConnection,
    company_id: Uuid,
    input: &PutAwayRuleInput,
) -> AppResult<Option<String>> {
    let invalid = |m: &str| Err(AppError::Validation(m.into()));
    require_warehouse(&mut *conn, company_id, input.warehouse_id).await?;
    let zone = input
        .zone
        .as_deref()
        .map(str::trim)
        .filter(|z| !z.is_empty())
        .map(str::to_string);
    if input.product_id.is_some() && input.family_id.is_some() {
        return invalid("a rule is for a product or for a family, not both");
    }
    if input.location_id.is_some() == zone.is_some() {
        return invalid("a rule names a location or a zone");
    }
    if input.position < 0 {
        return invalid("position must be 0 or more");
    }
    if zone.as_ref().is_some_and(|z| z.chars().count() > 40) {
        return invalid("zone can be at most 40 characters");
    }
    if let Some(id) = input.product_id
        && get_product(&mut *conn, id).await?.product_type == "service"
    {
        return invalid("a service is not stocked");
    }
    if let Some(id) = input.family_id {
        let known: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM products.product_families WHERE id = $1)",
        )
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
        if !known {
            return Err(AppError::NotFound("product family"));
        }
    }
    // Locked, so that the location cannot get another purpose meanwhile.
    if let Some(id) = input.location_id {
        let purpose: Option<String> = sqlx::query_scalar(
            "SELECT purpose FROM inventory.locations
              WHERE id = $1 AND company_id = $2 AND warehouse_id = $3 FOR SHARE",
        )
        .bind(id)
        .bind(company_id)
        .bind(input.warehouse_id)
        .fetch_optional(&mut *conn)
        .await?;
        match purpose.as_deref() {
            None => return Err(AppError::NotFound("location")),
            Some("storage" | "picking") => {}
            Some(_) => return invalid("a rule puts goods in a storage or picking location"),
        }
    }
    Ok(zone)
}

#[utoipa::path(post, path = "/inventory/put-away/rules", tag = "inventory", request_body = PutAwayRuleInput,
    responses((status = 201, body = PutAwayRule), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn create_put_away_rule(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<PutAwayRuleInput>,
) -> AppResult<(StatusCode, Json<PutAwayRule>)> {
    user.require(Permission::InventoryAdmin)?;
    let mut tx = state.db.begin().await?;
    let zone = check_rule(&mut tx, user.company_id, &input).await?;
    let id = new_id();
    sqlx::query(
        "INSERT INTO inventory.putaway_rules (id, company_id, warehouse_id, product_id, family_id, location_id, zone, position)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(input.warehouse_id)
    .bind(input.product_id)
    .bind(input.family_id)
    .bind(input.location_id)
    .bind(&zone)
    .bind(input.position)
    .execute(&mut *tx)
    .await?;
    let rule = load_rule(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "putaway_rule",
        id,
        "created",
        serde_json::json!(rule),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(rule)))
}

#[utoipa::path(put, path = "/inventory/put-away/rules/{id}", tag = "inventory", params(("id" = Uuid, Path)),
    request_body = PutAwayRuleInput,
    responses((status = 200, body = PutAwayRule), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn update_put_away_rule(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<PutAwayRuleInput>,
) -> AppResult<Json<PutAwayRule>> {
    user.require(Permission::InventoryAdmin)?;
    let mut tx = state.db.begin().await?;
    let before = load_rule(&mut tx, user.company_id, id).await?;
    let zone = check_rule(&mut tx, user.company_id, &input).await?;
    sqlx::query(
        "UPDATE inventory.putaway_rules
            SET warehouse_id = $3, product_id = $4, family_id = $5, location_id = $6, zone = $7, position = $8
          WHERE id = $1 AND company_id = $2",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(input.warehouse_id)
    .bind(input.product_id)
    .bind(input.family_id)
    .bind(input.location_id)
    .bind(&zone)
    .bind(input.position)
    .execute(&mut *tx)
    .await?;
    let rule = load_rule(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "putaway_rule",
        id,
        "updated",
        serde_json::json!({ "before": before, "after": rule }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(rule))
}

#[utoipa::path(delete, path = "/inventory/put-away/rules/{id}", tag = "inventory", params(("id" = Uuid, Path)),
    responses((status = 204), (status = 404, body = ErrorBody)))]
async fn delete_put_away_rule(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    user.require(Permission::InventoryAdmin)?;
    let mut tx = state.db.begin().await?;
    let rule = load_rule(&mut tx, user.company_id, id).await?;
    sqlx::query("DELETE FROM inventory.putaway_rules WHERE id = $1 AND company_id = $2")
        .bind(id)
        .bind(user.company_id)
        .execute(&mut *tx)
        .await?;
    audit::record(
        &mut tx,
        &user,
        "putaway_rule",
        id,
        "deleted",
        serde_json::json!(rule),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(put_away_list, put_away))
        .routes(routes!(list_put_away_rules, create_put_away_rule))
        .routes(routes!(update_put_away_rule, delete_put_away_rule))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    const PUMP: Uuid = Uuid::from_u128(1);
    const BOLT: Uuid = Uuid::from_u128(2);
    const FAMILY: Uuid = Uuid::from_u128(3);
    const LOT: Uuid = Uuid::from_u128(4);

    fn place(n: u128, zone: &str) -> Place {
        Place {
            id: Uuid::from_u128(100 + n),
            label: format!("WH/{n}"),
            zone: zone.into(),
            pick_sequence: 0,
            max_quantity: None,
            max_weight_kg: None,
            max_volume_m3: None,
            mixed_products: true,
            mixed_lots: true,
            contents: Vec::new(),
        }
    }

    fn holding(mut p: Place, product_id: Uuid, quantity: Decimal) -> Place {
        p.contents.push(Content {
            product_id,
            lot_id: None,
            quantity,
            size: Size::default(),
        });
        p
    }

    fn goods(quantity: Decimal) -> Goods {
        Goods {
            product_id: PUMP,
            family_id: Some(FAMILY),
            lot_id: None,
            size: Size::default(),
            quantity,
        }
    }

    fn rule(product: Option<Uuid>, family: Option<Uuid>, zone: &str, position: i32) -> Rule {
        Rule {
            product_id: product,
            family_id: family,
            location_id: None,
            zone: Some(zone.into()),
            position,
        }
    }

    #[test]
    fn the_closest_rule_comes_first_and_what_does_not_fit_goes_on() {
        let mut places = vec![place(1, "ALL"), place(2, "Family"), place(3, "own")];
        places[2].max_quantity = Some(dec!(4));
        places[1].max_quantity = Some(dec!(5));
        let rules = [
            rule(None, None, "all", 0),
            rule(None, Some(FAMILY), "family", 0),
            rule(Some(PUMP), None, "OWN", 9),
            rule(Some(BOLT), None, "all", 0),
        ];
        let out = propose(&mut places, &rules, &goods(dec!(12)));
        assert_eq!(out, [(2, dec!(4)), (1, dec!(5)), (0, dec!(3))]);
        // The next goods find what the first ones left.
        let out = propose(&mut places, &rules, &goods(dec!(2)));
        assert_eq!(out, [(0, dec!(2))]);
    }

    #[test]
    fn in_a_zone_goods_go_next_to_the_same_product_and_then_along_the_walk() {
        let mut places = vec![place(1, "A"), place(2, "A"), place(3, "A")];
        places[0].pick_sequence = 0;
        places[1].pick_sequence = 7;
        let rules = [rule(None, None, "A", 0)];
        assert_eq!(
            propose(&mut places.clone(), &rules, &goods(dec!(1))),
            [(1, dec!(1))]
        );
        places[2] = holding(place(3, "A"), PUMP, dec!(1));
        assert_eq!(
            propose(&mut places, &rules, &goods(dec!(1))),
            [(2, dec!(1))]
        );
    }

    #[test]
    fn without_a_rule_goods_go_where_the_product_is_or_nowhere() {
        let mut places = vec![place(1, ""), holding(place(2, ""), PUMP, dec!(3))];
        assert_eq!(
            propose(&mut places, &[], &goods(dec!(2.5))),
            [(1, dec!(2.5))]
        );
        assert!(propose(&mut [place(1, "")], &[], &goods(dec!(1))).is_empty());
    }

    #[test]
    fn a_location_limits_what_it_takes() {
        let size = Size::new(Some(1500), Some(100), Some(200), Some(500));
        assert_eq!(size.volume_m3, Some(dec!(0.01)));
        let mut p = place(1, "");
        assert_eq!(p.room(PUMP, None, size), Ok(None));
        p.max_weight_kg = Some(dec!(10));
        assert_eq!(p.room(PUMP, None, size), Ok(Some(dec!(6.6666))));
        p.max_volume_m3 = Some(dec!(0.05));
        assert_eq!(p.room(PUMP, None, size), Ok(Some(dec!(5))));
        // Goods without a known weight and size are not limited by them.
        assert_eq!(p.room(PUMP, None, Size::default()), Ok(None));
        p.max_quantity = Some(dec!(3));
        let mut p = holding(p, BOLT, dec!(3));
        assert_eq!(p.room(PUMP, None, size), Err(NoRoom::Full));
        p.mixed_products = false;
        assert_eq!(p.room(PUMP, None, size), Err(NoRoom::OtherProduct));
        p.max_quantity = None;
        p.mixed_lots = false;
        assert_eq!(p.room(BOLT, Some(LOT), size), Err(NoRoom::OtherLot));
        assert_eq!(p.room(BOLT, None, Size::default()), Ok(None));
    }

    #[test]
    fn whole_pieces_stay_whole() {
        let mut p = place(1, "A");
        p.max_weight_kg = Some(dec!(10));
        let mut g = goods(dec!(8));
        g.size = Size::new(Some(1500), None, None, None);
        let rules = [rule(None, None, "A", 0)];
        assert_eq!(propose(&mut [p], &rules, &g), [(0, dec!(6))]);
    }
}
