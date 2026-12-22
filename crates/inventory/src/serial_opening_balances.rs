//! One opening receipt per physical serial unit.
use std::collections::HashSet;

use rust_decimal::Decimal;
use sqlx::{FromRow, PgConnection, PgPool};
use tradocraft_core::import::{
    composite_key, key_parts, AuditEvent, CellValue, Cells, Column, ColumnKind, ExportTable,
    ImportEntity, Importable, Row, Table,
};
use tradocraft_core::{AppError, AppResult, CurrentUser, Permission};
use tradocraft_engineering::serials;
use uuid::Uuid;

use crate::costing;
use crate::ledger::{lock_serial_number, post_move, virtual_location, NewMove};
use crate::opening_balances::{active_location, lock_opening_import};

const REASON: &str = "opening_balance";
const COLUMNS: &[Column] = &[
    Column::new("product_code", ColumnKind::Code, true),
    Column::new("warehouse_code", ColumnKind::Code, true),
    Column::new("location_code", ColumnKind::Code, true),
    Column::new("serial_number", ColumnKind::Code, true),
    // Cost of the unit in the company currency; default: the standard cost of the product.
    Column::new("unit_cost", ColumnKind::Decimal, false),
];

struct SerialOpeningBalances;

#[derive(FromRow)]
struct Stored {
    id: Uuid,
    product_code: String,
    warehouse_code: String,
    location_code: String,
    serial_number: String,
    unit_cost: Option<Decimal>,
}

struct Change {
    product_id: Uuid,
    warehouse_code: String,
    location_code: String,
    location_id: Uuid,
    serial_number: String,
    unit_cost: Option<Decimal>,
}

async fn posted(conn: &mut PgConnection, company_id: Uuid) -> AppResult<Vec<Stored>> {
    Ok(sqlx::query_as(
        "SELECT m.id, p.code AS product_code, w.code AS warehouse_code,
                l.code AS location_code, s.serial_number, m.unit_cost
         FROM inventory.stock_moves m
         JOIN products.products p ON p.id = m.product_id
         JOIN inventory.locations l ON l.id = m.to_location_id AND l.company_id = m.company_id
         JOIN inventory.warehouses w ON w.id = l.warehouse_id AND w.company_id = m.company_id
         JOIN engineering.serial_units s ON s.id = m.serial_unit_id AND s.company_id = m.company_id
         WHERE m.company_id = $1 AND m.kind = 'receipt' AND m.reason = $2
         ORDER BY p.code, s.serial_number",
    )
    .bind(company_id)
    .bind(REASON)
    .fetch_all(conn)
    .await?)
}

async fn available_for_opening(
    conn: &mut PgConnection,
    company_id: Uuid,
    unit_id: Uuid,
) -> AppResult<bool> {
    Ok(sqlx::query_scalar(
        "SELECT s.status = 'in_stock'
           AND NOT EXISTS (SELECT 1 FROM inventory.stock_moves m
                           WHERE m.company_id = s.company_id AND m.serial_unit_id = s.id)
           AND NOT EXISTS (SELECT 1 FROM inventory.serial_stock b
                           WHERE b.company_id = s.company_id AND b.serial_unit_id = s.id)
           AND NOT EXISTS (SELECT 1 FROM engineering.serial_unit_components c
                           WHERE c.child_id = s.id AND c.removed_at IS NULL)
         FROM engineering.serial_units s WHERE s.company_id = $1 AND s.id = $2",
    )
    .bind(company_id)
    .bind(unit_id)
    .fetch_one(conn)
    .await?)
}

impl Importable for SerialOpeningBalances {
    type Stored = Stored;
    type Change = Change;
    type Context = ();

    const KEY: &'static str = "serial_opening_balances";
    const AUDIT_ENTITY: &'static str = "stock_move";
    const READ: Permission = Permission::InventoryRead;
    const WRITE: Permission = Permission::InventoryAdmin;
    const FILE_STEM: &'static str = Self::KEY;
    const COLUMNS: &'static [Column] = COLUMNS;
    const KEY_COLUMNS: &'static [&'static str] = &["product_code", "serial_number"];

    async fn context(_: &mut PgConnection, _: &CurrentUser, _: &Table) -> AppResult<()> {
        Ok(())
    }

    async fn load(
        conn: &mut PgConnection,
        user: &CurrentUser,
        keys: &[String],
    ) -> AppResult<Vec<(String, Stored)>> {
        lock_opening_import(conn, user.company_id).await?;
        let keys: HashSet<_> = keys.iter().map(String::as_str).collect();
        Ok(posted(conn, user.company_id)
            .await?
            .into_iter()
            .filter_map(|row| {
                let key = composite_key(&[&row.product_code, &row.serial_number]);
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
        _: &mut (),
        key: &str,
        current: Option<&Stored>,
        _: &Row,
        cells: &mut Cells<'_>,
    ) -> AppResult<Change> {
        let parts = key_parts(key, Self::KEY_COLUMNS.len())
            .ok_or_else(|| AppError::Validation("Invalid serial opening balance key".into()))?;
        let mut change = Change {
            product_id: Uuid::nil(),
            warehouse_code: cells.trimmed("warehouse_code").value().unwrap_or_default(),
            location_code: cells.trimmed("location_code").value().unwrap_or_default(),
            location_id: Uuid::nil(),
            serial_number: parts[1].clone(),
            unit_cost: cells.decimal("unit_cost").value(),
        };
        if let Some(cost) = change.unit_cost {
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
        if let Some(current) = current {
            if change
                .unit_cost
                .is_some_and(|c| current.unit_cost != Some(c))
            {
                cells.error(
                    Some("unit_cost"),
                    "An opening balance has already been posted at another cost.",
                );
            }
            if !Self::unchanged(current, &change) {
                cells.error(
                    Some("location_code"),
                    "An opening balance has already been posted for this serial. Use a stock transfer to move it.",
                );
            }
            return Ok(change);
        }

        let product: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM products.products
             WHERE code = $1 AND active AND product_type <> 'service' AND tracking = 'serial'
             FOR SHARE",
        )
        .bind(&parts[0])
        .fetch_optional(&mut *conn)
        .await?;
        if let Some(product_id) = product {
            change.product_id = product_id;
            if let Some(unit) =
                serials::find_by_serial(conn, user.company_id, product_id, &change.serial_number)
                    .await?
                && !available_for_opening(conn, user.company_id, unit).await?
            {
                cells.error(
                    Some("serial_number"),
                    "This serial is already stocked or is unavailable for opening stock.",
                );
            }
        } else {
            cells.error(
                Some("product_code"),
                "Use an active, serial-tracked stock product.",
            );
        }

        if let Some(location_id) = active_location(
            conn,
            user.company_id,
            &change.warehouse_code,
            &change.location_code,
        )
        .await?
        {
            change.location_id = location_id;
        } else {
            cells.error(
                Some("location_code"),
                "Use an active internal location in an active warehouse.",
            );
        }
        Ok(change)
    }

    fn unchanged(stored: &Stored, change: &Change) -> bool {
        stored.warehouse_code == change.warehouse_code
            && stored.location_code == change.location_code
    }

    async fn create(
        conn: &mut PgConnection,
        user: &CurrentUser,
        id: Uuid,
        change: &Change,
    ) -> AppResult<()> {
        // The cost row before the serial unit, in the order every move takes them
        // (see `costing::lock_product_cost`).
        costing::lock_product_cost(conn, user.company_id, change.product_id).await?;
        lock_serial_number(conn, change.product_id, &change.serial_number).await?;
        let unit = match serials::find_by_serial(
            conn,
            user.company_id,
            change.product_id,
            &change.serial_number,
        )
        .await?
        {
            Some(unit) => {
                serials::lock_for_stock(conn, user.company_id, unit).await?;
                if !available_for_opening(conn, user.company_id, unit).await? {
                    return Err(AppError::Conflict(format!(
                        "Serial {} is no longer available for opening stock.",
                        change.serial_number
                    )));
                }
                unit
            }
            None => {
                serials::register_unit(
                    conn,
                    user,
                    change.product_id,
                    &change.serial_number,
                    None,
                    None,
                    "",
                )
                .await?
            }
        };
        let source = virtual_location(conn, user.company_id, "adjustment").await?;
        let mut movement = NewMove::new(
            id,
            user,
            change.product_id,
            Decimal::ONE,
            source,
            change.location_id,
            "receipt",
            REASON,
        );
        movement.serial_unit_id = Some(unit);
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
        if let crate::ledger::Posted::Created(m) = post_move(conn, &movement).await? {
            crate::posting::post_stock_move(conn, user, m.id, tradocraft_core::today()).await?;
        }
        Ok(())
    }

    async fn update(_: &mut PgConnection, _: &CurrentUser, _: Uuid, _: &Change) -> AppResult<()> {
        Err(AppError::Conflict(
            "Serial opening balances are immutable.".into(),
        ))
    }

    fn audit_event(id: Uuid, _: &str, change: &Change, _: bool) -> AuditEvent {
        AuditEvent {
            entity: Self::AUDIT_ENTITY,
            id,
            action: "received",
            data: [
                ("reason".into(), REASON.into()),
                ("product_id".into(), change.product_id.to_string().into()),
                ("location_id".into(), change.location_id.to_string().into()),
                ("serial_number".into(), change.serial_number.clone().into()),
            ]
            .into_iter()
            .collect(),
        }
    }

    async fn export(pool: &PgPool, user: &CurrentUser) -> AppResult<ExportTable> {
        let mut conn = pool.acquire().await?;
        let rows = posted(&mut conn, user.company_id)
            .await?
            .into_iter()
            .map(|row| {
                vec![
                    CellValue::Text(row.product_code),
                    CellValue::Text(row.warehouse_code),
                    CellValue::Text(row.location_code),
                    CellValue::Text(row.serial_number),
                    match row.unit_cost {
                        Some(cost) if user.can(Permission::InventoryCost) => {
                            CellValue::Number(cost)
                        }
                        _ => CellValue::Empty,
                    },
                ]
            })
            .collect();
        Ok(ExportTable::fixed::<Self>(rows))
    }
}

pub fn serial_opening_balances_import() -> ImportEntity {
    ImportEntity::of::<SerialOpeningBalances>()
}
