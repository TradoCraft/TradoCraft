//! Packing (ADR 0144): the packages a delivery note leaves in, with their type, weight, size and
//! SSCC, and what is in each of them.
//!
//! Packing is optional: a note without packages ships as before. Once a note has packages,
//! everything on it has to be in one before it ships, so that the packing slips are complete.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{
    audit, gs1, new_id, numbering, AppError, AppResult, AppState, CurrentUser, Permission,
};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::notes::{load_note, lock_note, NoteRow};
use crate::settings::load_settings;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The kinds of package, as stored.
const PACKAGE_TYPES: [&str; 5] = ["box", "pallet", "crate", "envelope", "other"];

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct DeliveryPackage {
    pub id: Uuid,
    /// The number of the package within the delivery note, from 1.
    pub position: i32,
    /// box | pallet | crate | envelope | other
    pub package_type: String,
    /// Gross weight.
    #[schema(value_type = Option<String>, example = "12.5")]
    pub weight_kg: Option<Decimal>,
    #[schema(value_type = Option<String>, example = "60")]
    pub length_cm: Option<Decimal>,
    #[schema(value_type = Option<String>, example = "40")]
    pub width_cm: Option<Decimal>,
    #[schema(value_type = Option<String>, example = "30")]
    pub height_cm: Option<Decimal>,
    /// Serial Shipping Container Code: 18 digits.
    pub sscc: Option<String>,
    pub contents: Vec<DeliveryPackageContent>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct DeliveryPackageContent {
    pub delivery_note_line_id: Uuid,
    /// In the stock unit of the product.
    #[schema(value_type = String, example = "2")]
    pub quantity: Decimal,
}

/// A line of the delivery note with how much of it is packed.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PackingLine {
    pub delivery_note_line_id: Uuid,
    pub order_position: i32,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    /// none | serial | lot
    pub tracking: String,
    pub unit: String,
    #[schema(value_type = String, example = "2")]
    pub quantity: Decimal,
    /// What is in the packages together.
    #[schema(value_type = String, example = "1")]
    pub packed: Decimal,
    pub lot_id: Option<Uuid>,
    pub lot_number: Option<String>,
    pub serial_unit_id: Option<Uuid>,
    pub serial_number: Option<String>,
    /// Still to be picked on an open pick list: it cannot be packed yet.
    pub to_pick: bool,
}

/// The packages of a delivery note and what is still to pack.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Packing {
    pub delivery_note_id: Uuid,
    pub delivery_note_number: String,
    /// planned | shipped | cancelled
    pub status: String,
    pub customer_name: String,
    pub carrier: String,
    pub tracking_number: String,
    pub packages: Vec<DeliveryPackage>,
    pub lines: Vec<PackingLine>,
    /// Everything on the note is in a package.
    pub complete: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct DeliveryPackageInput {
    /// Chosen by the client when creating, so that sending the request again is harmless.
    pub id: Option<Uuid>,
    /// box (default) | pallet | crate | envelope | other
    pub package_type: Option<String>,
    #[schema(value_type = Option<String>, example = "12.5")]
    pub weight_kg: Option<Decimal>,
    #[schema(value_type = Option<String>, example = "60")]
    pub length_cm: Option<Decimal>,
    #[schema(value_type = Option<String>, example = "40")]
    pub width_cm: Option<Decimal>,
    #[schema(value_type = Option<String>, example = "30")]
    pub height_cm: Option<Decimal>,
    /// The SSCC of a label that is already on the package: 18 digits, also as scanned with its AI
    /// (00).
    pub sscc: Option<String>,
    /// Gives a package without an SSCC the next one of the company (needs its GS1 company prefix
    /// in the delivery settings).
    #[serde(default)]
    pub generate_sscc: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PackQuantityInput {
    /// How much of the line is in the package, in the stock unit; 0 takes it out.
    #[schema(value_type = String, example = "2")]
    pub quantity: Decimal,
    /// How much of the line the client believes is in the package now. When it holds something
    /// else, because somebody else packed too, the request is refused with `package_changed`
    /// instead of overwriting that. Omitted: not checked.
    #[schema(value_type = Option<String>, example = "1")]
    pub expected_quantity: Option<Decimal>,
}

#[derive(FromRow)]
struct PackageRow {
    id: Uuid,
    position: i32,
    package_type: String,
    weight_kg: Option<Decimal>,
    length_cm: Option<Decimal>,
    width_cm: Option<Decimal>,
    height_cm: Option<Decimal>,
    sscc: Option<String>,
}

/// The packages of a note, in order, and what is in them.
pub(crate) async fn load_packing(
    conn: &mut PgConnection,
    company_id: Uuid,
    note_id: Uuid,
) -> AppResult<Packing> {
    let note = load_note(conn, company_id, note_id).await?;
    let packages: Vec<PackageRow> = sqlx::query_as(
        "SELECT id, position, package_type, weight_kg, length_cm, width_cm, height_cm, sscc
         FROM delivery.packages WHERE company_id = $1 AND delivery_note_id = $2 ORDER BY position",
    )
    .bind(company_id)
    .bind(note_id)
    .fetch_all(&mut *conn)
    .await?;
    let contents: Vec<(Uuid, Uuid, Decimal)> = sqlx::query_as(
        "SELECT c.package_id, c.delivery_note_line_id, c.quantity
         FROM delivery.package_lines c
         JOIN delivery.packages k ON k.id = c.package_id
         JOIN delivery.delivery_note_lines l ON l.id = c.delivery_note_line_id
         WHERE c.company_id = $1 AND k.delivery_note_id = $2 ORDER BY l.position",
    )
    .bind(company_id)
    .bind(note_id)
    .fetch_all(&mut *conn)
    .await?;
    let to_pick: Vec<Uuid> = sqlx::query_scalar(
        "SELECT delivery_note_line_id FROM delivery.pick_list_lines
         WHERE company_id = $1 AND delivery_note_id = $2 AND status = 'open'
           AND delivery_note_line_id IS NOT NULL",
    )
    .bind(company_id)
    .bind(note_id)
    .fetch_all(&mut *conn)
    .await?;
    let lines: Vec<PackingLine> = note
        .lines
        .into_iter()
        .map(|l| PackingLine {
            packed: contents
                .iter()
                .filter(|(_, line, _)| *line == l.id)
                .map(|(_, _, q)| *q)
                .sum(),
            to_pick: to_pick.contains(&l.id),
            delivery_note_line_id: l.id,
            order_position: l.order_position,
            product_id: l.product_id,
            product_code: l.product_code,
            product_name: l.product_name,
            tracking: l.tracking,
            unit: l.unit,
            quantity: l.quantity,
            lot_id: l.lot_id,
            lot_number: l.lot_number,
            serial_unit_id: l.serial_unit_id,
            serial_number: l.serial_number,
        })
        .collect();
    Ok(Packing {
        delivery_note_id: note.id,
        delivery_note_number: note.number,
        status: note.status,
        customer_name: note.customer_name,
        carrier: note.carrier,
        tracking_number: note.tracking_number,
        complete: !lines.is_empty() && lines.iter().all(|l| l.packed == l.quantity),
        packages: packages
            .into_iter()
            .map(|p| DeliveryPackage {
                contents: contents
                    .iter()
                    .filter(|(package, _, _)| *package == p.id)
                    .map(|(_, line, quantity)| DeliveryPackageContent {
                        delivery_note_line_id: *line,
                        quantity: *quantity,
                    })
                    .collect(),
                id: p.id,
                position: p.position,
                package_type: p.package_type,
                weight_kg: p.weight_kg,
                length_cm: p.length_cm,
                width_cm: p.width_cm,
                height_cm: p.height_cm,
                sscc: p.sscc,
            })
            .collect(),
        lines,
    })
}

/// Whether a note has packages, empty ones included.
pub(crate) async fn has_packages(
    conn: &mut PgConnection,
    company_id: Uuid,
    note_id: Uuid,
) -> AppResult<bool> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM delivery.packages
                        WHERE company_id = $1 AND delivery_note_id = $2)",
    )
    .bind(company_id)
    .bind(note_id)
    .fetch_one(conn)
    .await?)
}

/// A note with packages ships once everything on it is packed and no package is empty. Fails
/// otherwise, naming what is missing.
pub(crate) async fn refuse_half_packed(
    conn: &mut PgConnection,
    company_id: Uuid,
    note: &NoteRow,
) -> AppResult<()> {
    let packing = load_packing(conn, company_id, note.id).await?;
    if packing.packages.is_empty() {
        return Ok(());
    }
    let problem = if let Some(p) = packing.packages.iter().find(|p| p.contents.is_empty()) {
        format!("package {} is empty", p.position)
    } else if let Some(l) = packing.lines.iter().find(|l| l.packed != l.quantity) {
        format!(
            "{} of {} {} {} is packed",
            l.packed.normalize(),
            l.quantity.normalize(),
            l.unit,
            l.product_code
        )
    } else {
        return Ok(());
    };
    Err(AppError::ConflictCode(
        "delivery_note_not_packed",
        format!(
            "delivery note {} is not packed completely: {problem}; pack everything, or remove its packages",
            note.number
        ),
    ))
}

/// Locks a note whose packages can be changed.
async fn lock_packable(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<NoteRow> {
    let note = lock_note(conn, company_id, id).await?;
    if note.status == "planned" {
        Ok(note)
    } else {
        Err(AppError::Conflict(format!(
            "delivery note {} is {}; its packages can no longer be changed",
            note.number, note.status
        )))
    }
}

/// Fails unless the package belongs to the note.
async fn require_package(
    conn: &mut PgConnection,
    company_id: Uuid,
    note_id: Uuid,
    package_id: Uuid,
) -> AppResult<()> {
    let ok: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM delivery.packages
                        WHERE id = $1 AND company_id = $2 AND delivery_note_id = $3)",
    )
    .bind(package_id)
    .bind(company_id)
    .bind(note_id)
    .fetch_one(conn)
    .await?;
    if ok {
        Ok(())
    } else {
        Err(AppError::NotFound("package"))
    }
}

/// An SSCC as entered or scanned: its 18 digits, without the AI (00) a GS1-128 label puts before
/// them.
fn entered_sscc(text: &str) -> AppResult<Option<String>> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let read = if gs1::looks_like_element_string(text) {
        gs1::parse(text, tradocraft_core::today())
            .ok()
            .and_then(|d| d.sscc)
    } else {
        Some(text.to_string())
    };
    match read {
        Some(s)
            if s.len() == 18
                && s.bytes().all(|b| b.is_ascii_digit())
                && gs1::has_valid_check_digit(&s) =>
        {
            Ok(Some(s))
        }
        _ => Err(AppError::Validation(
            "an SSCC has 18 digits, of which the last is a check digit; this is not one".into(),
        )),
    }
}

/// The `n`th SSCC (from 1) of a GS1 company prefix: extension digit, prefix, serial reference and
/// check digit. The extension digit is the first digit of the running number, so it is used up last.
fn sscc_of(prefix: &str, n: i64) -> Option<String> {
    let digits = 17usize.checked_sub(prefix.len())?;
    let running = format!("{n:0digits$}");
    if running.len() > digits {
        return None;
    }
    let (extension, serial) = running.split_at(1);
    let body = format!("{extension}{prefix}{serial}");
    Some(format!("{body}{}", gs1::check_digit(&body)?))
}

async fn next_sscc(conn: &mut PgConnection, company_id: Uuid) -> AppResult<String> {
    let Some(prefix) = load_settings(conn, company_id).await?.gs1_company_prefix else {
        return Err(AppError::Validation(
            "enter the GS1 company prefix in the delivery settings before making SSCCs".into(),
        ));
    };
    loop {
        // Year 0: an SSCC may not come back within a year, so its number does not start again.
        let n = numbering::next_number(conn, company_id, "SSCC", 0).await?;
        let sscc = sscc_of(&prefix, n).ok_or_else(|| {
            AppError::Conflict(format!(
                "the SSCCs of GS1 company prefix {prefix} are used up"
            ))
        })?;
        if !sscc_taken(conn, company_id, &sscc, None).await? {
            return Ok(sscc);
        }
    }
}

async fn sscc_taken(
    conn: &mut PgConnection,
    company_id: Uuid,
    sscc: &str,
    except: Option<Uuid>,
) -> AppResult<bool> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM delivery.packages
                        WHERE company_id = $1 AND sscc = $2 AND id IS DISTINCT FROM $3)",
    )
    .bind(company_id)
    .bind(sscc)
    .bind(except)
    .fetch_one(conn)
    .await?)
}

/// The type and SSCC of a package as given, with its measures checked.
async fn check_package(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
    input: &DeliveryPackageInput,
) -> AppResult<(String, Option<String>)> {
    let kind = input.package_type.as_deref().unwrap_or("box");
    if !PACKAGE_TYPES.contains(&kind) {
        return Err(AppError::Validation(format!(
            "package_type must be one of {}",
            PACKAGE_TYPES.join(", ")
        )));
    }
    for (name, value, scale, max) in [
        ("weight_kg", input.weight_kg, 3, 1_000_000),
        ("length_cm", input.length_cm, 1, 100_000),
        ("width_cm", input.width_cm, 1, 100_000),
        ("height_cm", input.height_cm, 1, 100_000),
    ] {
        if value.is_some_and(|v| {
            v <= Decimal::ZERO || v.round_dp(scale) != v || v >= Decimal::from(max)
        }) {
            return Err(AppError::Validation(format!(
                "{name} must be more than 0 and less than {max}, with at most {scale} decimals"
            )));
        }
    }
    let sscc = match entered_sscc(input.sscc.as_deref().unwrap_or_default())? {
        Some(sscc) => {
            if sscc_taken(conn, company_id, &sscc, Some(id)).await? {
                return Err(AppError::Conflict(format!(
                    "SSCC {sscc} is already on another package"
                )));
            }
            Some(sscc)
        }
        // The one it has stays: sending the request again does not use up another number.
        None if input.generate_sscc => {
            let has: Option<String> = sqlx::query_scalar(
                "SELECT sscc FROM delivery.packages WHERE id = $1 AND company_id = $2",
            )
            .bind(id)
            .bind(company_id)
            .fetch_optional(&mut *conn)
            .await?
            .flatten();
            match has {
                Some(sscc) => Some(sscc),
                None => Some(next_sscc(conn, company_id).await?),
            }
        }
        None => None,
    };
    Ok((kind.to_string(), sscc))
}

/// The packages of a delivery note and what is still to pack.
#[utoipa::path(get, path = "/deliveries/{id}/packing", tag = "delivery", params(("id" = Uuid, Path)),
    responses((status = 200, body = Packing), (status = 404, body = ErrorBody)))]
async fn get_packing(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Packing>> {
    user.require(Permission::DeliveryRead)?;
    // One snapshot: packages and their contents belong together.
    let mut tx = state.db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *tx)
        .await?;
    let packing = load_packing(&mut tx, user.company_id, id).await?;
    tx.commit().await?;
    Ok(Json(packing))
}

/// Adds an empty package to a planned delivery note.
#[utoipa::path(post, path = "/deliveries/{id}/packages", tag = "delivery", params(("id" = Uuid, Path)),
    request_body = DeliveryPackageInput,
    responses((status = 201, body = Packing), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn create_package(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(note_id): Path<Uuid>,
    Json(input): Json<DeliveryPackageInput>,
) -> AppResult<(StatusCode, Json<Packing>)> {
    user.require(Permission::DeliveryShip)?;
    let mut tx = state.db.begin().await?;
    let note = lock_packable(&mut tx, user.company_id, note_id).await?;
    let id = input.id.unwrap_or_else(new_id);
    if input.id.is_some()
        && require_package(&mut tx, user.company_id, note_id, id)
            .await
            .is_ok()
    {
        // The same request again.
        let out = load_packing(&mut tx, user.company_id, note_id).await?;
        return Ok((StatusCode::CREATED, Json(out)));
    }
    let (kind, sscc) = check_package(&mut tx, user.company_id, id, &input).await?;
    // Numbers are not used again: the label of a removed package may still be on a box.
    let position: i32 = sqlx::query_scalar(
        "UPDATE delivery.delivery_notes SET last_package = last_package + 1
         WHERE id = $1 AND company_id = $2 RETURNING last_package",
    )
    .bind(note_id)
    .bind(user.company_id)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO delivery.packages (id, company_id, delivery_note_id, position, package_type,
             weight_kg, length_cm, width_cm, height_cm, sscc, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(note_id)
    .bind(position)
    .bind(&kind)
    .bind(input.weight_kg)
    .bind(input.length_cm)
    .bind(input.width_cm)
    .bind(input.height_cm)
    .bind(&sscc)
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut tx,
        &user,
        "delivery_note",
        note_id,
        "package_added",
        serde_json::json!({ "number": note.number, "package": position, "type": kind, "sscc": sscc }),
    )
    .await?;
    let out = load_packing(&mut tx, user.company_id, note_id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(out)))
}

/// Changes the type, weight, size and SSCC of a package; what is omitted is cleared.
#[utoipa::path(put, path = "/deliveries/{id}/packages/{package_id}", tag = "delivery",
    params(("id" = Uuid, Path), ("package_id" = Uuid, Path)), request_body = DeliveryPackageInput,
    responses((status = 200, body = Packing), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn update_package(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((note_id, id)): Path<(Uuid, Uuid)>,
    Json(input): Json<DeliveryPackageInput>,
) -> AppResult<Json<Packing>> {
    user.require(Permission::DeliveryShip)?;
    let mut tx = state.db.begin().await?;
    lock_packable(&mut tx, user.company_id, note_id).await?;
    require_package(&mut tx, user.company_id, note_id, id).await?;
    let (kind, sscc) = check_package(&mut tx, user.company_id, id, &input).await?;
    sqlx::query(
        "UPDATE delivery.packages SET package_type = $3, weight_kg = $4, length_cm = $5, width_cm = $6,
             height_cm = $7, sscc = $8, updated_at = now()
         WHERE id = $1 AND company_id = $2",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(&kind)
    .bind(input.weight_kg)
    .bind(input.length_cm)
    .bind(input.width_cm)
    .bind(input.height_cm)
    .bind(&sscc)
    .execute(&mut *tx)
    .await?;
    let out = load_packing(&mut tx, user.company_id, note_id).await?;
    tx.commit().await?;
    Ok(Json(out))
}

/// Removes a package; what was in it is to be packed again.
#[utoipa::path(delete, path = "/deliveries/{id}/packages/{package_id}", tag = "delivery",
    params(("id" = Uuid, Path), ("package_id" = Uuid, Path)),
    responses((status = 200, body = Packing), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
async fn delete_package(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((note_id, id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<Packing>> {
    user.require(Permission::DeliveryShip)?;
    let mut tx = state.db.begin().await?;
    let note = lock_packable(&mut tx, user.company_id, note_id).await?;
    let position: i32 = sqlx::query_scalar(
        "DELETE FROM delivery.packages WHERE id = $1 AND company_id = $2 AND delivery_note_id = $3
         RETURNING position",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(note_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(AppError::NotFound("package"))?;
    audit::record(
        &mut tx,
        &user,
        "delivery_note",
        note_id,
        "package_removed",
        serde_json::json!({ "number": note.number, "package": position }),
    )
    .await?;
    let out = load_packing(&mut tx, user.company_id, note_id).await?;
    tx.commit().await?;
    Ok(Json(out))
}

/// Sets how much of a line of the delivery note is in a package. It sets, and does not add; with
/// `expected_quantity` it does not overwrite what somebody else packed meanwhile. The packages together never hold more than the line.
#[utoipa::path(put, path = "/deliveries/{id}/packages/{package_id}/lines/{line_id}", tag = "delivery",
    params(("id" = Uuid, Path), ("package_id" = Uuid, Path),
           ("line_id" = Uuid, Path, description = "The line of the delivery note")),
    request_body = PackQuantityInput,
    responses((status = 200, body = Packing), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn pack_line(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((note_id, package_id, line_id)): Path<(Uuid, Uuid, Uuid)>,
    Json(input): Json<PackQuantityInput>,
) -> AppResult<Json<Packing>> {
    user.require(Permission::DeliveryShip)?;
    let q = input.quantity;
    if q < Decimal::ZERO || q.round_dp(4) != q {
        return Err(AppError::Validation(
            "quantity must be 0 or more, with at most 4 decimals".into(),
        ));
    }
    let mut tx = state.db.begin().await?;
    lock_packable(&mut tx, user.company_id, note_id).await?;
    require_package(&mut tx, user.company_id, note_id, package_id).await?;
    let now = load_packing(&mut tx, user.company_id, note_id).await?;
    let line = now
        .lines
        .iter()
        .find(|l| l.delivery_note_line_id == line_id)
        .ok_or(AppError::NotFound("delivery note line"))?;
    let here: Decimal = now
        .packages
        .iter()
        .filter(|p| p.id == package_id)
        .flat_map(|p| &p.contents)
        .filter(|c| c.delivery_note_line_id == line_id)
        .map(|c| c.quantity)
        .sum();
    if input.expected_quantity.is_some_and(|e| e != here) {
        return Err(AppError::ConflictCode(
            "package_changed",
            format!(
                "the package holds {} {} of {} by now; check it and pack again",
                here.normalize(),
                line.unit,
                line.product_code
            ),
        ));
    }
    if q.is_zero() {
        sqlx::query(
            "DELETE FROM delivery.package_lines
             WHERE company_id = $1 AND package_id = $2 AND delivery_note_line_id = $3",
        )
        .bind(user.company_id)
        .bind(package_id)
        .bind(line_id)
        .execute(&mut *tx)
        .await?;
    } else {
        if line.to_pick {
            return Err(AppError::Conflict(format!(
                "{} still has to be picked before it can be packed",
                line.product_code
            )));
        }
        // It could not ship, and a packed line cannot be changed any more.
        let missing = match line.tracking.as_str() {
            "lot" if line.lot_id.is_none() => Some("lot"),
            "serial" if line.serial_unit_id.is_none() => Some("serial number"),
            _ => None,
        };
        if let Some(missing) = missing {
            return Err(AppError::Conflict(format!(
                "choose the {missing} of {} on the delivery note, or pick it with a pick list, before packing it",
                line.product_code
            )));
        }
        if line.tracking == "serial" && q != Decimal::ONE {
            return Err(AppError::Validation(format!(
                "{} is packed one unit at a time",
                line.product_code
            )));
        }
        let left = line.quantity - (line.packed - here);
        if q > left {
            return Err(AppError::Conflict(format!(
                "only {} {} of {} can go in this package; the rest of the {} is packed already",
                left.normalize(),
                line.unit,
                line.product_code,
                line.quantity.normalize()
            )));
        }
        sqlx::query(
            "INSERT INTO delivery.package_lines (package_id, delivery_note_line_id, company_id, quantity)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (package_id, delivery_note_line_id) DO UPDATE SET quantity = EXCLUDED.quantity",
        )
        .bind(package_id)
        .bind(line_id)
        .bind(user.company_id)
        .bind(q)
        .execute(&mut *tx)
        .await?;
    }
    let out = load_packing(&mut tx, user.company_id, note_id).await?;
    tx.commit().await?;
    Ok(Json(out))
}

/// The packing routes.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_packing))
        .routes(routes!(create_package))
        .routes(routes!(update_package, delete_package))
        .routes(routes!(pack_line))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_ssccs_have_18_digits_and_a_check_digit() {
        let s = sscc_of("541234567", 1).unwrap();
        assert_eq!(&s[..17], "05412345670000001");
        assert!(gs1::has_valid_check_digit(&s), "{s}");
        // The extension digit takes over when the serial references are used up.
        let s = sscc_of("541234567890", 10_000).unwrap();
        assert_eq!(&s[..17], "15412345678900000");
        assert_eq!(sscc_of("541234567890", 100_000), None, "used up");
        for len in 4..=12 {
            assert_eq!(sscc_of(&"5".repeat(len), 7).unwrap().len(), 18);
        }
    }

    #[test]
    fn an_sscc_is_read_with_or_without_its_ai() {
        let s = sscc_of("541234567", 42).unwrap();
        for text in [
            s.clone(),
            format!(" {s} "),
            format!("(00){s}"),
            format!("00{s}"),
            format!("]C100{s}"),
        ] {
            assert_eq!(entered_sscc(&text).unwrap(), Some(s.clone()), "{text}");
        }
        assert_eq!(entered_sscc("  ").unwrap(), None);
        let wrong = format!("{}{}", &s[..17], (s[17..].parse::<u8>().unwrap() + 1) % 10);
        for text in [wrong.as_str(), "123", "ABC", "5412345678908"] {
            assert!(entered_sscc(text).is_err(), "{text}");
        }
    }
}
