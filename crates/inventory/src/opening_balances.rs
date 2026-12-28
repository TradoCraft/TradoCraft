use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::{FromRow, PgConnection, PgPool};
use tradocraft_core::import::{
    composite_key, key_parts, AuditEvent, CellValue, Cells, Column, ColumnKind, ExportTable,
    ImportEntity, Importable, Row, Table,
};
use tradocraft_core::{AppError, AppResult, CurrentUser, Permission};
use uuid::Uuid;

use crate::ledger::{get_or_create_lot, post_move, virtual_location, NewMove, QUANTITY_SCALE};

const REASON: &str = "opening_balance";
const COLUMNS: &[Column] = &[
    Column::new("product_code", ColumnKind::Code, true),
    Column::new("warehouse_code", ColumnKind::Code, true),
    Column::new("location_code", ColumnKind::Code, true),
    Column::new("quantity", ColumnKind::Decimal, true),
    // Cost per stock unit in the company currency; default: the standard cost of the product.
    Column::new("unit_cost", ColumnKind::Decimal, false),
];

const LOT_COLUMNS: &[Column] = &[
    COLUMNS[0],
    COLUMNS[1],
    COLUMNS[2],
    Column::new("lot_number", ColumnKind::Code, true),
    Column::new("expiry_date", ColumnKind::Date, false),
    COLUMNS[3],
    COLUMNS[4],
];

struct OpeningBalances<const LOT_TRACKED: bool>;

#[derive(FromRow)]
struct Stored {
    id: Uuid,
    product_code: String,
    warehouse_code: String,
    location_code: String,
    lot_number: Option<String>,
    expiry_date: Option<NaiveDate>,
    quantity: Decimal,
    unit_cost: Option<Decimal>,
}

struct Change {
    product_id: Uuid,
    location_id: Uuid,
    lot_number: Option<String>,
    expiry_date: Option<NaiveDate>,
    quantity: Decimal,
    unit_cost: Option<Decimal>,
}

async fn posted(
    conn: &mut PgConnection,
    company_id: Uuid,
    lot_tracked: bool,
) -> AppResult<Vec<Stored>> {
    Ok(sqlx::query_as(
        "SELECT m.id, p.code AS product_code, w.code AS warehouse_code,
                l.code AS location_code, lot.lot_number, lot.expiry_date, m.quantity, m.unit_cost
         FROM inventory.stock_moves m
         JOIN products.products p ON p.id = m.product_id
         JOIN inventory.locations l ON l.id = m.to_location_id AND l.company_id = m.company_id
         JOIN inventory.warehouses w ON w.id = l.warehouse_id AND w.company_id = m.company_id
         LEFT JOIN inventory.lots lot
           ON lot.id = m.lot_id AND lot.company_id = m.company_id AND lot.product_id = m.product_id
         WHERE m.company_id = $1 AND m.kind = 'adjustment' AND m.reason = $2
           AND (m.lot_id IS NOT NULL) = $3
         ORDER BY p.code, w.code, l.code, lot.lot_number",
    )
    .bind(company_id)
    .bind(REASON)
    .bind(lot_tracked)
    .fetch_all(conn)
    .await?)
}

pub(crate) async fn lock_opening_import(
    conn: &mut PgConnection,
    company_id: Uuid,
) -> AppResult<()> {
    // Serialize opening-balance imports for this company before reading posted moves.
    sqlx::query(
            "SELECT pg_advisory_xact_lock(hashtextextended('inventory.opening_balances:' || $1::uuid::text, 0))",
        )
        .bind(company_id)
        .execute(conn)
        .await?;
    Ok(())
}

pub(crate) async fn active_location(
    conn: &mut PgConnection,
    company_id: Uuid,
    warehouse_code: &str,
    location_code: &str,
) -> AppResult<Option<Uuid>> {
    Ok(sqlx::query_scalar(
        "SELECT l.id FROM inventory.locations l
             JOIN inventory.warehouses w ON w.id = l.warehouse_id AND w.company_id = l.company_id
             WHERE l.company_id = $1 AND w.code = $2 AND l.code = $3
               AND w.active AND l.active AND l.kind = 'internal'
             FOR SHARE OF l, w",
    )
    .bind(company_id)
    .bind(warehouse_code)
    .bind(location_code)
    .fetch_optional(conn)
    .await?)
}

impl<const LOT_TRACKED: bool> Importable for OpeningBalances<LOT_TRACKED> {
    type Stored = Stored;
    type Change = Change;
    type Context = HashMap<(String, String), NaiveDate>;

    const KEY: &'static str = if LOT_TRACKED {
        "lot_opening_balances"
    } else {
        "stock_opening_balances"
    };
    const AUDIT_ENTITY: &'static str = "stock_move";
    const READ: Permission = Permission::InventoryRead;
    const WRITE: Permission = Permission::InventoryAdmin;
    const FILE_STEM: &'static str = Self::KEY;
    const COLUMNS: &'static [Column] = if LOT_TRACKED { LOT_COLUMNS } else { COLUMNS };
    const KEY_COLUMNS: &'static [&'static str] = if LOT_TRACKED {
        &[
            "product_code",
            "warehouse_code",
            "location_code",
            "lot_number",
        ]
    } else {
        &["product_code", "warehouse_code", "location_code"]
    };

    async fn context(_: &mut PgConnection, _: &CurrentUser, _: &Table) -> AppResult<Self::Context> {
        Ok(HashMap::new())
    }

    async fn load(
        conn: &mut PgConnection,
        user: &CurrentUser,
        keys: &[String],
    ) -> AppResult<Vec<(String, Stored)>> {
        lock_opening_import(conn, user.company_id).await?;
        let keys: HashSet<_> = keys.iter().map(String::as_str).collect();
        Ok(posted(conn, user.company_id, LOT_TRACKED)
            .await?
            .into_iter()
            .filter_map(|row| {
                let parts = [
                    row.product_code.as_str(),
                    &row.warehouse_code,
                    &row.location_code,
                ];
                let key = match &row.lot_number {
                    Some(lot) => composite_key(&[parts[0], parts[1], parts[2], lot]),
                    None => composite_key(&parts),
                };
                keys.contains(key.as_str()).then_some((key, row))
            })
            .collect())
    }

    fn stored_id(stored: &Stored) -> Uuid {
        stored.id
    }

    async fn plan_row(
        conn: &mut PgConnection,
        user: &CurrentUser,
        expiries: &mut Self::Context,
        key: &str,
        current: Option<&Stored>,
        _: &Row,
        cells: &mut Cells<'_>,
    ) -> AppResult<Change> {
        let quantity = cells.decimal("quantity").value().unwrap_or_default();
        let unit_cost = cells.decimal("unit_cost").value();
        if let Some(cost) = unit_cost {
            if !user.can(Permission::InventoryCost) {
                cells.error(
                    Some("unit_cost"),
                    "Importing a cost needs the inventory.cost permission.",
                );
            } else if cost < Decimal::ZERO
                || cost.round_dp(4) != cost
                || cost >= Decimal::from(100_000_000_000_000_i64)
            {
                cells.error(
                    Some("unit_cost"),
                    "Enter a cost of 0 or more with up to 14 integer digits and four decimals.",
                );
            }
        }
        let parts = key_parts(key, Self::KEY_COLUMNS.len())
            .ok_or_else(|| AppError::Validation("Invalid opening balance key".into()))?;
        let lot_number = parts.get(3).cloned();
        let expiry_date =
            cells
                .trimmed("expiry_date")
                .value()
                .and_then(
                    |value| match NaiveDate::parse_from_str(&value, "%Y-%m-%d") {
                        Ok(date) => Some(date),
                        Err(_) => {
                            cells.error(Some("expiry_date"), "Use a date in YYYY-MM-DD format.");
                            None
                        }
                    },
                );
        if let (Some(lot), Some(expiry)) = (&lot_number, expiry_date) {
            let first = expiries
                .entry((parts[0].clone(), lot.clone()))
                .or_insert(expiry);
            if *first != expiry {
                cells.error(
                    Some("expiry_date"),
                    "This lot has conflicting expiry dates in the file.",
                );
            }
        }
        let mut change = Change {
            product_id: Uuid::nil(),
            location_id: Uuid::nil(),
            lot_number,
            expiry_date,
            quantity,
            unit_cost,
        };
        if quantity <= Decimal::ZERO
            || quantity.round_dp(QUANTITY_SCALE) != quantity
            || quantity >= Decimal::from(100_000_000_000_000_i64)
        {
            cells.error(
                Some("quantity"),
                "Enter a positive stock quantity with up to 14 integer digits and four decimals.",
            );
        }
        if let Some(current) = current {
            if current.quantity != quantity {
                cells.error(Some("quantity"), "An opening balance has already been posted. Use a stock adjustment to correct it.");
            }
            if unit_cost.is_some_and(|c| current.unit_cost != Some(c)) {
                cells.error(
                    Some("unit_cost"),
                    "An opening balance has already been posted at another cost.",
                );
            }
            if expiry_date.is_some() && current.expiry_date != expiry_date {
                cells.error(
                    Some("expiry_date"),
                    "The posted lot has a different expiry date.",
                );
            }
            return Ok(change);
        }

        let tracking = if LOT_TRACKED { "lot" } else { "none" };
        let product: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM products.products
             WHERE code = $1 AND active AND product_type <> 'service' AND tracking = $2
             FOR SHARE",
        )
        .bind(&parts[0])
        .bind(tracking)
        .fetch_optional(&mut *conn)
        .await?;
        let location = active_location(conn, user.company_id, &parts[1], &parts[2]).await?;
        if product.is_none() {
            cells.error(
                Some("product_code"),
                if LOT_TRACKED {
                    "Use an active, lot-tracked stock product."
                } else {
                    "Use an active, untracked stock product."
                },
            );
        }
        if location.is_none() {
            cells.error(
                Some("location_code"),
                "Use an active internal location in an active warehouse.",
            );
        }
        if let (Some(product_id), Some(location_id)) = (product, location) {
            let lot_id = if let Some(lot_number) = &change.lot_number {
                let lot: Option<(Uuid, Option<NaiveDate>)> = sqlx::query_as(
                    "SELECT id, expiry_date FROM inventory.lots
                     WHERE company_id = $1 AND product_id = $2 AND lot_number = $3",
                )
                .bind(user.company_id)
                .bind(product_id)
                .bind(lot_number)
                .fetch_optional(&mut *conn)
                .await?;
                if let Some((id, existing_expiry)) = lot {
                    if expiry_date
                        .zip(existing_expiry)
                        .is_some_and(|(a, b)| a != b)
                    {
                        cells.error(
                            Some("expiry_date"),
                            "The existing lot has a different expiry date.",
                        );
                    }
                    Some(id)
                } else {
                    // A new lot has no balance to check.
                    change.product_id = product_id;
                    change.location_id = location_id;
                    return Ok(change);
                }
            } else {
                None
            };
            let balance: Option<Decimal> = sqlx::query_scalar(
                "SELECT quantity FROM inventory.stock_balances
                 WHERE company_id = $1 AND product_id = $2 AND location_id = $3 AND lot_id IS NOT DISTINCT FROM $4",
            )
            .bind(user.company_id)
            .bind(product_id)
            .bind(location_id)
            .bind(lot_id)
            .fetch_optional(conn)
            .await?;
            if balance.is_some_and(|quantity| !quantity.is_zero()) {
                cells.error(
                    Some("quantity"),
                    "This location already holds stock for this product and lot.",
                );
            }
            change.product_id = product_id;
            change.location_id = location_id;
        }
        Ok(change)
    }

    fn unchanged(stored: &Stored, change: &Change) -> bool {
        stored.quantity == change.quantity
    }

    async fn create(
        conn: &mut PgConnection,
        user: &CurrentUser,
        id: Uuid,
        change: &Change,
    ) -> AppResult<()> {
        let source = virtual_location(conn, user.company_id, "adjustment").await?;
        let mut movement = NewMove::new(
            id,
            user,
            change.product_id,
            change.quantity,
            source,
            change.location_id,
            "adjustment",
            REASON,
        );
        if let Some(lot) = &change.lot_number {
            movement.lot_id = Some(
                get_or_create_lot(
                    conn,
                    user.company_id,
                    change.product_id,
                    lot,
                    change.expiry_date,
                )
                .await?
                .0,
            );
        }
        // The cost from the file, else the standard cost (else the average cost of the product).
        movement.unit_cost = match change.unit_cost {
            Some(cost) => Some(cost),
            None => {
                sqlx::query_scalar("SELECT standard_cost FROM products.products WHERE id = $1")
                    .bind(change.product_id)
                    .fetch_one(&mut *conn)
                    .await?
            }
        };
        movement.require_empty_destination = true;
        if let crate::ledger::Posted::Created(m) = post_move(conn, &movement).await? {
            crate::posting::post_stock_move(conn, user, m.id, tradocraft_core::today()).await?;
        }
        Ok(())
    }

    async fn update(_: &mut PgConnection, _: &CurrentUser, _: Uuid, _: &Change) -> AppResult<()> {
        Err(AppError::Conflict("Opening balances are immutable.".into()))
    }

    fn audit_event(id: Uuid, _: &str, change: &Change, _: bool) -> AuditEvent {
        AuditEvent {
            entity: Self::AUDIT_ENTITY,
            id,
            action: "adjusted",
            data: [
                ("reason".into(), REASON.into()),
                ("product_id".into(), change.product_id.to_string().into()),
                ("location_id".into(), change.location_id.to_string().into()),
                ("quantity".into(), change.quantity.to_string().into()),
            ]
            .into_iter()
            .collect(),
        }
    }

    async fn export(pool: &PgPool, user: &CurrentUser) -> AppResult<ExportTable> {
        let mut conn = pool.acquire().await?;
        let rows = posted(&mut conn, user.company_id, LOT_TRACKED)
            .await?
            .into_iter()
            .map(|row| {
                let mut cells = vec![
                    CellValue::Text(row.product_code),
                    CellValue::Text(row.warehouse_code),
                    CellValue::Text(row.location_code),
                ];
                if LOT_TRACKED {
                    cells.push(row.lot_number.map_or(CellValue::Empty, CellValue::Text));
                    cells.push(row.expiry_date.map_or(CellValue::Empty, CellValue::Date));
                }
                cells.push(CellValue::Number(row.quantity));
                cells.push(match row.unit_cost {
                    Some(cost) if user.can(Permission::InventoryCost) => CellValue::Number(cost),
                    _ => CellValue::Empty,
                });
                cells
            })
            .collect();
        Ok(ExportTable::fixed::<Self>(rows))
    }
}

pub fn opening_balances_import() -> ImportEntity {
    ImportEntity::of::<OpeningBalances<false>>()
}

pub fn lot_opening_balances_import() -> ImportEntity {
    ImportEntity::of::<OpeningBalances<true>>()
}
