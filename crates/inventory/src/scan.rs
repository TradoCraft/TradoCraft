//! What a scanned code is (ADR 0125): one endpoint for every screen that scans.
//!
//! A code may be a product barcode (possibly for a unit such as a box), a product code, a
//! location code, a lot or serial number, the number of a delivery note, pick list, purchase order
//! or goods receipt, a package of a delivery note (by its SSCC or its label), or a GS1 element string that names a product with its lot, expiry, serial
//! number or count. The answer lists every match; a screen takes the kind it expects and says
//! so clearly when the code is something else.

use axum::extract::{Query, State};
use axum::Json;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use tradocraft_core::gs1::{self, Gs1Data};
use tradocraft_core::{AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The longest code that is looked up.
const MAX_CODE_LEN: usize = 200;
/// The most matches of one kind (lot and serial numbers can repeat across products).
const MAX_PER_KIND: i64 = 20;

#[derive(Debug, Deserialize, IntoParams)]
pub struct ScanParams {
    /// The code as the scanner sent it; a GS1 code with its group separators (ASCII 29) or in
    /// the form with parentheses.
    pub code: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ScanResult {
    /// The code that was looked up.
    pub code: String,
    /// The parts of a GS1 code, when the code is one.
    pub gs1: Option<Gs1Data>,
    /// What the code is. Empty when nothing is known by it; more than one when it is ambiguous
    /// (a lot number of two products, a code that is also a document number).
    pub matches: Vec<ScanMatch>,
    /// Why the code was not understood completely (a GS1 code with a wrong check digit, a GTIN
    /// no product has), for the user.
    pub problem: Option<String>,
}

/// One thing a code stands for. `kind` says which fields are filled in.
#[derive(Debug, Clone, Default, Serialize, ToSchema)]
pub struct ScanMatch {
    /// product | location | lot | serial_unit | delivery_note | package | pick_list |
    /// purchase_order | goods_receipt
    pub kind: String,
    /// The id of the record of this kind.
    pub id: Uuid,
    /// What to show: a code with a name, or a document number.
    pub label: String,
    pub product_id: Option<Uuid>,
    pub product_code: Option<String>,
    pub product_name: Option<String>,
    /// none | serial | lot
    pub tracking: Option<String>,
    /// The stock unit of the product.
    pub unit: Option<String>,
    /// The unit the barcode is for (a box), when it is not the stock unit.
    pub uom_code: Option<String>,
    /// Stock units one scan stands for: the factor of the barcode's unit, times the count of a
    /// GS1 code (AI 37). Set for products.
    #[schema(value_type = Option<String>, example = "12")]
    pub quantity: Option<Decimal>,
    pub warehouse_id: Option<Uuid>,
    /// The location: the scanned one, or where a serial unit is.
    pub location_id: Option<Uuid>,
    /// The lot, when it exists. A GS1 code can name a lot that is not known yet (then only
    /// `lot_number` is set, and a receipt creates it).
    pub lot_id: Option<Uuid>,
    pub lot_number: Option<String>,
    pub expiry_date: Option<NaiveDate>,
    pub serial_unit_id: Option<Uuid>,
    pub serial_number: Option<String>,
    /// The number of a delivery note, pick list, purchase order or goods receipt; of a package,
    /// the number of its delivery note.
    pub number: Option<String>,
    /// The status of a serial unit, delivery note, pick list or purchase order; of a package, of
    /// its delivery note.
    pub status: Option<String>,
    /// The delivery note a package belongs to.
    pub delivery_note_id: Option<Uuid>,
}

#[derive(FromRow)]
struct ProductHit {
    id: Uuid,
    code: String,
    name: String,
    unit: String,
    tracking: String,
    uom_code: Option<String>,
    factor: Option<Decimal>,
}

impl ProductHit {
    fn into_match(self, count: Option<u64>) -> ScanMatch {
        let quantity =
            (self.factor.unwrap_or(Decimal::ONE) * Decimal::from(count.unwrap_or(1))).normalize();
        ScanMatch {
            kind: "product".into(),
            id: self.id,
            label: format!("{} {}", self.code, self.name),
            product_id: Some(self.id),
            product_code: Some(self.code),
            product_name: Some(self.name),
            tracking: Some(self.tracking),
            unit: Some(self.unit),
            uom_code: self.uom_code,
            quantity: Some(quantity),
            ..Default::default()
        }
    }
}

const PRODUCT_BY_BARCODE: &str =
    "SELECT p.id, p.code, p.name, p.unit, p.tracking, b.uom_code, pu.factor
     FROM inventory.product_barcodes b
     JOIN products.products p ON p.id = b.product_id
     LEFT JOIN inventory.product_uoms pu ON pu.product_id = b.product_id AND pu.uom_code = b.uom_code
     WHERE b.code = $1 OR ($2::text IS NOT NULL AND b.gtin14 = $2) OR upper(b.code) = upper($1)
     ORDER BY (b.code = $1) DESC, p.code
     LIMIT 5";

const PRODUCT_BY_CODE: &str =
    "SELECT p.id, p.code, p.name, p.unit, p.tracking, NULL::text AS uom_code, NULL::numeric AS factor
     FROM products.products p
     WHERE upper(p.code) = upper($1)
     ORDER BY (p.code = $1) DESC, p.code
     LIMIT 5";

/// The products whose code is `code`: the one written exactly so when there is one, else every
/// product whose code differs only in case (more than one is ambiguous, never a guess).
async fn products_by_code(conn: &mut sqlx::PgConnection, code: &str) -> AppResult<Vec<ProductHit>> {
    let mut hits: Vec<ProductHit> = sqlx::query_as(PRODUCT_BY_CODE)
        .bind(code)
        .fetch_all(&mut *conn)
        .await?;
    if hits.first().is_some_and(|h| h.code == code) {
        hits.truncate(1);
    }
    Ok(hits)
}

/// Who may find a serial unit by its number: with `serials.read` every serial unit of the
/// company; with only the inventory permissions those that have been in stock (a stock move).
const SERIAL_VISIBLE: &str = "($4 OR EXISTS (SELECT 1 FROM inventory.stock_moves m
                                   WHERE m.company_id = s.company_id AND m.serial_unit_id = s.id))";

/// Resolves a scanned code.
#[utoipa::path(get, path = "/inventory/scan", tag = "inventory", params(ScanParams),
    responses((status = 200, body = ScanResult), (status = 422, body = ErrorBody)))]
async fn scan(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<ScanParams>,
) -> AppResult<Json<ScanResult>> {
    user.require_any(&[
        Permission::InventoryRead,
        Permission::DeliveryRead,
        Permission::PurchasingRead,
    ])?;
    let code = clean(&p.code);
    if code.is_empty() {
        return Err(AppError::Validation("code is required".into()));
    }
    if code.chars().count() > MAX_CODE_LEN {
        return Err(AppError::Validation(format!(
            "code can be at most {MAX_CODE_LEN} characters"
        )));
    }
    let mut conn = state.db.acquire().await?;
    let result = resolve(&mut conn, &user, &code, tradocraft_core::today()).await?;
    Ok(Json(result))
}

/// The code without what a keyboard-wedge scanner adds around it: line ends and spaces. Group
/// separators stay, they are part of a GS1 code.
fn clean(code: &str) -> String {
    code.trim_matches(|c: char| c == '\r' || c == '\n' || c == ' ' || c == '\t')
        .to_string()
}

/// What `code` is for `user` in their company.
pub async fn resolve(
    conn: &mut sqlx::PgConnection,
    user: &CurrentUser,
    code: &str,
    today: NaiveDate,
) -> AppResult<ScanResult> {
    let mut result = ScanResult {
        code: code.to_string(),
        gs1: None,
        matches: Vec::new(),
        problem: None,
    };
    let inventory = user.can(Permission::InventoryRead);
    if gs1::looks_like_element_string(code) {
        match gs1::parse(code, today) {
            Ok(data) => {
                if inventory {
                    resolve_gs1(
                        conn,
                        user.company_id,
                        user.can(Permission::SerialsRead),
                        &data,
                        &mut result,
                    )
                    .await?;
                }
                if user.can(Permission::DeliveryRead)
                    && let Some(sscc) = &data.sscc
                {
                    packages(conn, user.company_id, sscc, &mut result.matches).await?;
                }
                result.gs1 = Some(data);
                return Ok(result);
            }
            // Not a readable GS1 code: it may still be a code of our own.
            Err(e) => result.problem = Some(e.to_string()),
        }
    }
    let plain = code.replace(gs1::GS, "");
    let code = plain.as_str();
    if inventory {
        let gtin = gs1::gtin14(code);
        let mut products: Vec<ProductHit> = sqlx::query_as(PRODUCT_BY_BARCODE)
            .bind(code)
            .bind(&gtin)
            .fetch_all(&mut *conn)
            .await?;
        if products.is_empty() {
            products = products_by_code(conn, code).await?;
        }
        result
            .matches
            .extend(products.into_iter().map(|p| p.into_match(None)));
        locations(conn, user.company_id, code, &mut result.matches).await?;
        lots(conn, user.company_id, code, &mut result.matches).await?;
        serial_units(
            conn,
            user.company_id,
            user.can(Permission::SerialsRead),
            code,
            &mut result.matches,
        )
        .await?;
    }
    if user.can(Permission::DeliveryRead) {
        documents(
            conn,
            "delivery_note",
            "SELECT id, number, status FROM delivery.delivery_notes
             WHERE company_id = $1 AND upper(number) = upper($2) LIMIT 5",
            user.company_id,
            code,
            &mut result.matches,
        )
        .await?;
        documents(
            conn,
            "pick_list",
            "SELECT id, number, status FROM delivery.pick_lists
             WHERE company_id = $1 AND upper(number) = upper($2) LIMIT 5",
            user.company_id,
            code,
            &mut result.matches,
        )
        .await?;
        packages(conn, user.company_id, code, &mut result.matches).await?;
    }
    if user.can(Permission::PurchasingRead) {
        documents(
            conn,
            "purchase_order",
            "SELECT id, number, status FROM purchasing.purchase_orders
             WHERE company_id = $1 AND upper(number) = upper($2) LIMIT 5",
            user.company_id,
            code,
            &mut result.matches,
        )
        .await?;
        documents(
            conn,
            "goods_receipt",
            "SELECT id, number, NULL::text AS status FROM purchasing.goods_receipts
             WHERE company_id = $1 AND upper(number) = upper($2) LIMIT 5",
            user.company_id,
            code,
            &mut result.matches,
        )
        .await?;
    }
    Ok(result)
}

/// A GS1 code: the product of its GTIN (AI 01 or 02) or of its product code (AI 240), with the
/// lot, expiry, serial number and count of the code.
async fn resolve_gs1(
    conn: &mut sqlx::PgConnection,
    company_id: Uuid,
    all_serials: bool,
    data: &Gs1Data,
    result: &mut ScanResult,
) -> AppResult<()> {
    let mut product: Option<ProductHit> = None;
    if let Some(gtin) = &data.gtin {
        product = sqlx::query_as(PRODUCT_BY_BARCODE)
            .bind(gtin)
            .bind(gtin)
            .fetch_optional(&mut *conn)
            .await?;
        if product.is_none() {
            result.problem = Some(format!("no product has the GTIN {gtin}"));
        }
    } else if let Some(code) = data.get("240") {
        let mut hits = products_by_code(conn, code).await?;
        match hits.len() {
            0 => result.problem = Some(format!("no product has the code {code}")),
            1 => product = hits.pop(),
            _ => {
                result.problem = Some(format!(
                    "the code {code} names several products that differ only in case"
                ))
            }
        }
    }
    let Some(product) = product else {
        return Ok(());
    };
    let product_id = product.id;
    let mut m = product.into_match(data.count);
    if let Some(lot) = &data.lot {
        let found: Option<(Uuid, String, Option<NaiveDate>)> = sqlx::query_as(
            "SELECT id, lot_number, expiry_date FROM inventory.lots
             WHERE company_id = $1 AND product_id = $2 AND upper(lot_number) = upper($3)
             ORDER BY (lot_number = $3) DESC LIMIT 1",
        )
        .bind(company_id)
        .bind(product_id)
        .bind(lot)
        .fetch_optional(&mut *conn)
        .await?;
        match found {
            Some((id, number, expiry)) => {
                m.lot_id = Some(id);
                m.lot_number = Some(number);
                m.expiry_date = expiry.or(data.expiry);
            }
            None => {
                m.lot_number = Some(lot.clone());
                m.expiry_date = data.expiry;
            }
        }
    } else {
        m.expiry_date = data.expiry;
    }
    if let Some(serial) = &data.serial {
        let found: Option<(Uuid, String, String, Option<Uuid>)> =
            sqlx::query_as(sqlx::AssertSqlSafe(format!(
                "SELECT s.id, s.serial_number, s.status,
                    (SELECT l.id FROM inventory.locations l WHERE l.id = ss.location_id AND l.kind = 'internal') AS location_id
                 FROM engineering.serial_units s
                 LEFT JOIN inventory.serial_stock ss ON ss.serial_unit_id = s.id
                 WHERE s.company_id = $1 AND s.product_id = $2 AND upper(s.serial_number) = upper($3)
                   AND {SERIAL_VISIBLE}
                 ORDER BY (s.serial_number = $3) DESC LIMIT 1"
            )))
            .bind(company_id)
            .bind(product_id)
            .bind(serial)
            .bind(all_serials)
            .fetch_optional(&mut *conn)
        .await?;
        match found {
            Some((id, number, status, location)) => {
                m.serial_unit_id = Some(id);
                m.serial_number = Some(number);
                m.status = Some(status);
                m.location_id = location;
            }
            None => m.serial_number = Some(serial.clone()),
        }
    }
    result.matches.push(m);
    Ok(())
}

async fn locations(
    conn: &mut sqlx::PgConnection,
    company_id: Uuid,
    code: &str,
    out: &mut Vec<ScanMatch>,
) -> AppResult<()> {
    let rows: Vec<(Uuid, Uuid, String, String)> = sqlx::query_as(
        "SELECT l.id, l.warehouse_id, w.code || '/' || l.code, l.name
         FROM inventory.locations l JOIN inventory.warehouses w ON w.id = l.warehouse_id
         WHERE l.company_id = $1 AND upper(l.barcode) = upper($2) AND l.active AND w.active",
    )
    .bind(company_id)
    .bind(code)
    .fetch_all(&mut *conn)
    .await?;
    out.extend(
        rows.into_iter()
            .map(|(id, warehouse, path, name)| ScanMatch {
                kind: "location".into(),
                id,
                label: if name.is_empty() {
                    path
                } else {
                    format!("{path} {name}")
                },
                warehouse_id: Some(warehouse),
                location_id: Some(id),
                ..Default::default()
            }),
    );
    Ok(())
}

async fn lots(
    conn: &mut sqlx::PgConnection,
    company_id: Uuid,
    code: &str,
    out: &mut Vec<ScanMatch>,
) -> AppResult<()> {
    #[derive(FromRow)]
    struct Row {
        id: Uuid,
        lot_number: String,
        expiry_date: Option<NaiveDate>,
        product_id: Uuid,
        code: String,
        name: String,
        unit: String,
    }
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT lot.id, lot.lot_number, lot.expiry_date, p.id AS product_id, p.code, p.name, p.unit
         FROM inventory.lots lot JOIN products.products p ON p.id = lot.product_id
         WHERE lot.company_id = $1 AND upper(lot.lot_number) = upper($2)
         ORDER BY p.code LIMIT $3",
    )
    .bind(company_id)
    .bind(code)
    .bind(MAX_PER_KIND)
    .fetch_all(&mut *conn)
    .await?;
    out.extend(rows.into_iter().map(|r| ScanMatch {
        kind: "lot".into(),
        id: r.id,
        label: format!("{} {}", r.lot_number, r.code),
        product_id: Some(r.product_id),
        product_code: Some(r.code),
        product_name: Some(r.name),
        tracking: Some("lot".into()),
        unit: Some(r.unit),
        lot_id: Some(r.id),
        lot_number: Some(r.lot_number),
        expiry_date: r.expiry_date,
        ..Default::default()
    }));
    Ok(())
}

async fn serial_units(
    conn: &mut sqlx::PgConnection,
    company_id: Uuid,
    all_serials: bool,
    code: &str,
    out: &mut Vec<ScanMatch>,
) -> AppResult<()> {
    #[derive(FromRow)]
    struct Row {
        id: Uuid,
        serial_number: String,
        status: String,
        location_id: Option<Uuid>,
        product_id: Uuid,
        code: String,
        name: String,
        unit: String,
    }
    let rows: Vec<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT s.id, s.serial_number, s.status,
                    (SELECT l.id FROM inventory.locations l WHERE l.id = ss.location_id AND l.kind = 'internal') AS location_id, p.id AS product_id, p.code, p.name, p.unit
         FROM engineering.serial_units s
         JOIN products.products p ON p.id = s.product_id
         LEFT JOIN inventory.serial_stock ss ON ss.serial_unit_id = s.id
         WHERE s.company_id = $1 AND upper(s.serial_number) = upper($2) AND {SERIAL_VISIBLE}
         ORDER BY p.code LIMIT $3"
    )))
    .bind(company_id)
    .bind(code)
    .bind(MAX_PER_KIND)
    .bind(all_serials)
    .fetch_all(&mut *conn)
    .await?;
    out.extend(rows.into_iter().map(|r| ScanMatch {
        kind: "serial_unit".into(),
        id: r.id,
        label: format!("{} {}", r.serial_number, r.code),
        product_id: Some(r.product_id),
        product_code: Some(r.code),
        product_name: Some(r.name),
        tracking: Some("serial".into()),
        unit: Some(r.unit),
        quantity: Some(Decimal::ONE),
        location_id: r.location_id,
        serial_unit_id: Some(r.id),
        serial_number: Some(r.serial_number),
        status: Some(r.status),
        ..Default::default()
    }));
    Ok(())
}

async fn documents(
    conn: &mut sqlx::PgConnection,
    kind: &str,
    sql: &'static str,
    company_id: Uuid,
    code: &str,
    out: &mut Vec<ScanMatch>,
) -> AppResult<()> {
    let rows: Vec<(Uuid, String, Option<String>)> = sqlx::query_as(sql)
        .bind(company_id)
        .bind(code)
        .fetch_all(&mut *conn)
        .await?;
    out.extend(rows.into_iter().map(|(id, number, status)| ScanMatch {
        kind: kind.to_string(),
        id,
        label: number.clone(),
        number: Some(number),
        status,
        ..Default::default()
    }));
    Ok(())
}

/// The delivery note number and package number of a package label without an SSCC
/// (`DN2027-00001-P2`).
fn package_code(code: &str) -> Option<(&str, i32)> {
    let at = code.rfind(['p', 'P'])?;
    let (number, position) = (code[..at].strip_suffix('-')?, &code[at + 1..]);
    if number.is_empty() || !position.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((number, position.parse().ok()?))
}

/// The package with this SSCC, or with this delivery note and package number.
async fn packages(
    conn: &mut sqlx::PgConnection,
    company_id: Uuid,
    code: &str,
    out: &mut Vec<ScanMatch>,
) -> AppResult<()> {
    let (number, position) = package_code(code).unzip();
    let rows: Vec<(Uuid, i32, Uuid, String, String)> = sqlx::query_as(
        "SELECT k.id, k.position, n.id, n.number, n.status
         FROM delivery.packages k JOIN delivery.delivery_notes n ON n.id = k.delivery_note_id
         WHERE k.company_id = $1 AND k.sscc = $2
         UNION
         SELECT k.id, k.position, n.id, n.number, n.status
         FROM delivery.delivery_notes n JOIN delivery.packages k ON k.delivery_note_id = n.id
         WHERE n.company_id = $1 AND upper(n.number) = upper($3) AND k.position = $4",
    )
    .bind(company_id)
    .bind(code)
    .bind(number)
    .bind(position)
    .fetch_all(&mut *conn)
    .await?;
    out.extend(
        rows.into_iter()
            .map(|(id, position, note, number, status)| ScanMatch {
                kind: "package".into(),
                id,
                label: format!("{number}-P{position}"),
                number: Some(number),
                status: Some(status),
                delivery_note_id: Some(note),
                ..Default::default()
            }),
    );
    Ok(())
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(scan))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_package_label_names_its_delivery_note_and_number() {
        assert_eq!(package_code("DN2027-00001-P2"), Some(("DN2027-00001", 2)));
        assert_eq!(package_code("dn2027-00001-p12"), Some(("dn2027-00001", 12)));
        for other in [
            "DN2027-00001",
            "PUMP-05",
            "-P1",
            "X-P",
            "XP1",
            "X-P1A",
            "é-Pé",
            "",
        ] {
            assert_eq!(package_code(other), None, "{other}");
        }
    }

    #[test]
    fn what_a_wedge_scanner_adds_is_removed_and_separators_stay() {
        assert_eq!(clean("5412345678908\r\n"), "5412345678908");
        assert_eq!(clean(" WH1-MAIN\t"), "WH1-MAIN");
        assert_eq!(
            clean("0105412345678908\u{1d}10A"),
            "0105412345678908\u{1d}10A"
        );
    }
}
