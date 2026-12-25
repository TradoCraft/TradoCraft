//! Labels to print and stick on locations, lots, serial units and products (ADR 0125): a PDF made
//! with the Typst template `labels`, in a label printer's size or on an A4 sheet.
//!
//! Each label carries a Code 128 symbol. A lot or serial unit of a product with a GTIN gets a
//! GS1-128 symbol with the GTIN and the lot, expiry or serial number, one of a product without a
//! GTIN one with its product code (AI 240); scanned, either names the product and the lot or
//! unit at once (`GET /inventory/scan`).

use axum::extract::State;
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use tradocraft_core::company::user_language;
use tradocraft_core::gs1;
use tradocraft_core::translations::document_labels;
use tradocraft_core::{AppError, AppResult, AppState, CurrentUser, Permission};
use tradocraft_documents::code128;
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The most labels in one PDF.
const MAX_LABELS: u32 = 1000;

#[derive(Debug, Deserialize, ToSchema)]
pub struct LabelRequest {
    /// `62x29`, `57x32`, `100x50` (default) or `100x150` (millimetres, one label per page, for a
    /// label printer), or `a4` (a sheet of 3 x 8 labels of 70 x 37 mm).
    #[serde(default)]
    pub size: Option<String>,
    /// ISO 639-1 code; default: the language of the user.
    #[serde(default)]
    pub lang: Option<String>,
    pub items: Vec<LabelItem>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LabelItem {
    /// location | lot | serial_unit | product
    pub kind: String,
    pub id: Uuid,
    /// How many of this label (1 to 100, default 1).
    #[serde(default)]
    pub copies: Option<u32>,
}

/// A page and label size.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct LabelPage {
    width_mm: f64,
    height_mm: f64,
    margin_x_mm: f64,
    margin_y_mm: f64,
    columns: u32,
    rows: u32,
    label_width_mm: f64,
    label_height_mm: f64,
    padding_mm: f64,
    title_pt: f64,
    text_pt: f64,
    bar_height_mm: f64,
}

/// The sizes a label can be printed in.
pub const SIZES: [&str; 5] = ["62x29", "57x32", "100x50", "100x150", "a4"];

fn single(w: f64, h: f64, padding: f64, title: f64, text: f64, bar: f64) -> LabelPage {
    LabelPage {
        width_mm: w,
        height_mm: h,
        margin_x_mm: 0.0,
        margin_y_mm: 0.0,
        columns: 1,
        rows: 1,
        label_width_mm: w,
        label_height_mm: h,
        padding_mm: padding,
        title_pt: title,
        text_pt: text,
        bar_height_mm: bar,
    }
}

/// The page of a size name.
pub fn page(size: &str) -> Option<LabelPage> {
    Some(match size {
        "62x29" => single(62.0, 29.0, 1.5, 9.0, 6.5, 8.0),
        "57x32" => single(57.0, 32.0, 1.5, 9.0, 6.5, 10.0),
        "100x50" => single(100.0, 50.0, 3.0, 15.0, 8.0, 14.0),
        "100x150" => single(100.0, 150.0, 5.0, 26.0, 11.0, 35.0),
        "a4" => LabelPage {
            width_mm: 210.0,
            height_mm: 297.0,
            margin_x_mm: 0.0,
            margin_y_mm: 0.5,
            columns: 3,
            rows: 8,
            label_width_mm: 70.0,
            label_height_mm: 37.0,
            padding_mm: 3.0,
            title_pt: 10.0,
            text_pt: 7.0,
            bar_height_mm: 11.0,
        },
        _ => return None,
    })
}

/// One label as the template reads it.
#[derive(Debug, Clone, Serialize)]
struct Label {
    kind: String,
    title: String,
    subtitle: String,
    lot: String,
    expiry: String,
    serial: String,
    /// The text under the symbol: the code, or a GS1 code with its AIs in parentheses.
    human: String,
    /// The widths of bars and spaces of the symbol, in modules.
    bars: String,
    /// The width of one module, to fit the symbol in the label.
    module_mm: f64,
}

#[derive(Debug, Serialize)]
struct Doc {
    language: String,
    page: LabelPage,
    labels: Vec<Label>,
}

/// The widest module (a symbol of a few characters would otherwise be stretched over a large
/// label) and the quiet zone on each side, in modules.
const MAX_MODULE_MM: f64 = 0.5;
const QUIET_ZONE: u32 = 10;

/// The bars and spaces of a Code 128 symbol of `text` (`gs1`: an element string for GS1-128) and
/// the width of one module in millimetres that makes it fit `page`.
pub fn symbol(
    page: &LabelPage,
    text: &str,
    gs1: bool,
) -> Result<(String, f64), code128::Unencodable> {
    let bars = code128::pattern(&code128::encode(text, gs1)?);
    let width = page.label_width_mm - 2.0 * page.padding_mm;
    let module_mm =
        (width / f64::from(code128::modules(&bars) + 2 * QUIET_ZONE)).min(MAX_MODULE_MM);
    Ok((bars, module_mm))
}

/// What a label shows besides its symbol.
#[derive(Debug, Default)]
struct Texts {
    title: String,
    subtitle: String,
    lot: String,
    expiry: String,
    serial: String,
}

/// A label with a symbol of `text` (`gs1`: an element string for GS1-128), fitted to `page`.
fn label(
    page: &LabelPage,
    kind: &str,
    texts: Texts,
    text: &str,
    gs1: bool,
    human: String,
) -> AppResult<Label> {
    let (bars, module_mm) = symbol(page, text, gs1)
        .map_err(|e| AppError::Validation(format!("{}: {e}", texts.title)))?;
    Ok(Label {
        kind: kind.to_string(),
        title: texts.title,
        subtitle: texts.subtitle,
        lot: texts.lot,
        expiry: texts.expiry,
        serial: texts.serial,
        human,
        bars,
        module_mm,
    })
}

/// The product part of a GS1 code: its GTIN (AI 01) when its main barcode is one, else its
/// code (AI 240) when a GS1 code can hold it.
fn product_ai(gtin: Option<&str>, code: &str) -> Option<(&'static str, String)> {
    if let Some(g) = gtin.and_then(gs1::gtin14) {
        return Some(("01", g));
    }
    let fits = code.chars().count() <= 30
        && gs1::build(&[("240", code)], tradocraft_core::today()).is_ok();
    fits.then(|| ("240", code.to_string()))
}

/// A GS1-128 label of a product with a lot or serial number; a plain code when the product or
/// the number cannot go in a GS1 code.
fn tracked_label(
    page: &LabelPage,
    kind: &str,
    texts: Texts,
    product: (&str, Option<&str>),
    extra: &[(&str, String)],
    plain: &str,
) -> AppResult<Label> {
    let (code, gtin) = product;
    if let Some((ai, value)) = product_ai(gtin, code) {
        let mut elements: Vec<(&str, &str)> = vec![(ai, value.as_str())];
        elements.extend(extra.iter().map(|(ai, v)| (*ai, v.as_str())));
        if let Ok(data) = gs1::build(&elements, tradocraft_core::today()) {
            let human = data.human_readable();
            return label(page, kind, texts, &data.encoded(), true, human);
        }
    }
    label(page, kind, texts, plain, false, plain.to_string())
}

/// The main barcode of a product, if it is a GTIN.
async fn product_gtin(
    conn: &mut sqlx::PgConnection,
    product_id: Uuid,
) -> AppResult<(Option<String>, Option<String>)> {
    let main: Option<String> = sqlx::query_scalar(
        "SELECT code FROM inventory.product_barcodes
         WHERE product_id = $1 AND uom_code IS NULL ORDER BY position, code LIMIT 1",
    )
    .bind(product_id)
    .fetch_optional(&mut *conn)
    .await?;
    let gtin = main
        .as_deref()
        .filter(|c| gs1::gtin_kind(c).is_some() && gs1::has_valid_check_digit(c))
        .map(str::to_string);
    Ok((main, gtin))
}

fn date(d: Option<NaiveDate>) -> String {
    d.map(|d| d.format("%d/%m/%Y").to_string())
        .unwrap_or_default()
}

async fn make_label(
    conn: &mut sqlx::PgConnection,
    user: &CurrentUser,
    page: &LabelPage,
    item: &LabelItem,
) -> AppResult<Label> {
    let company_id = user.company_id;
    match item.kind.as_str() {
        "location" => {
            let (barcode, warehouse, code, name): (String, String, String, String) =
                sqlx::query_as(
                    "SELECT l.barcode, w.name, l.code, l.name FROM inventory.locations l
                     JOIN inventory.warehouses w ON w.id = l.warehouse_id
                     WHERE l.id = $1 AND l.company_id = $2",
                )
                .bind(item.id)
                .bind(company_id)
                .fetch_optional(&mut *conn)
                .await?
                .ok_or(AppError::NotFound("location"))?;
            let subtitle = [warehouse, if name.is_empty() { code } else { name }].join(" · ");
            let texts = Texts {
                title: barcode.clone(),
                subtitle,
                ..Default::default()
            };
            label(page, "location", texts, &barcode, false, barcode.clone())
        }
        "lot" => {
            let (number, expiry, product_id, code, name): (
                String,
                Option<NaiveDate>,
                Uuid,
                String,
                String,
            ) = sqlx::query_as(
                "SELECT lot.lot_number, lot.expiry_date, p.id, p.code, p.name
                 FROM inventory.lots lot JOIN products.products p ON p.id = lot.product_id
                 WHERE lot.id = $1 AND lot.company_id = $2",
            )
            .bind(item.id)
            .bind(company_id)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or(AppError::NotFound("lot"))?;
            let (_, gtin) = product_gtin(conn, product_id).await?;
            let mut extra = Vec::new();
            if let Some(e) = expiry {
                extra.push(("17", gs1::format_gs1_date(e)));
            }
            extra.push(("10", number.clone()));
            let texts = Texts {
                title: code.clone(),
                subtitle: name,
                lot: number.clone(),
                expiry: date(expiry),
                ..Default::default()
            };
            tracked_label(
                page,
                "lot",
                texts,
                (&code, gtin.as_deref()),
                &extra,
                &number,
            )
        }
        "serial_unit" => {
            // Without `serials.read`, only serial units that have been in stock (as the scan).
            let (number, product_id, code, name): (String, Uuid, String, String) = sqlx::query_as(
                "SELECT s.serial_number, p.id, p.code, p.name
                     FROM engineering.serial_units s JOIN products.products p ON p.id = s.product_id
                     WHERE s.id = $1 AND s.company_id = $2
                       AND ($3 OR EXISTS (SELECT 1 FROM inventory.stock_moves m
                                          WHERE m.company_id = s.company_id AND m.serial_unit_id = s.id))",
            )
            .bind(item.id)
            .bind(company_id)
            .bind(user.can(Permission::SerialsRead))
            .fetch_optional(&mut *conn)
            .await?
            .ok_or(AppError::NotFound("serial unit"))?;
            let (_, gtin) = product_gtin(conn, product_id).await?;
            let texts = Texts {
                title: code.clone(),
                subtitle: name,
                serial: number.clone(),
                ..Default::default()
            };
            tracked_label(
                page,
                "serial_unit",
                texts,
                (&code, gtin.as_deref()),
                &[("21", number.clone())],
                &number,
            )
        }
        "product" => {
            let (code, name): (String, String) =
                sqlx::query_as("SELECT code, name FROM products.products WHERE id = $1")
                    .bind(item.id)
                    .fetch_optional(&mut *conn)
                    .await?
                    .ok_or(AppError::NotFound("product"))?;
            let (main, gtin) = product_gtin(conn, item.id).await?;
            let texts = Texts {
                title: code.clone(),
                subtitle: name,
                ..Default::default()
            };
            if let Some(g) = gtin.as_deref().and_then(gs1::gtin14) {
                let data = gs1::build(&[("01", &g)], tradocraft_core::today())
                    .map_err(|e| AppError::Validation(e.to_string()))?;
                let human = data.human_readable();
                return label(page, "product", texts, &data.encoded(), true, human);
            }
            // A main barcode is unique among barcodes, so a scan finds this product by it.
            if let Some(main) = main {
                return label(page, "product", texts, &main, false, main.clone());
            }
            // Without a barcode, the product code goes in a GS1 code (AI 240): a scan looks it up
            // as a product code, not among the barcodes, where it could be another product's.
            if let Some((ai, value)) = product_ai(None, &code)
                && let Ok(data) = gs1::build(&[(ai, &value)], tradocraft_core::today())
            {
                let human = data.human_readable();
                return label(page, "product", texts, &data.encoded(), true, human);
            }
            let other: Option<String> = sqlx::query_scalar(
                "SELECT p.code FROM inventory.product_barcodes b
                 JOIN products.products p ON p.id = b.product_id
                 WHERE upper(b.code) = upper($1) AND b.product_id <> $2 LIMIT 1",
            )
            .bind(&code)
            .bind(item.id)
            .fetch_optional(&mut *conn)
            .await?;
            if let Some(other) = other {
                return Err(AppError::Validation(format!(
                    "{code}: the product code is also a barcode of product {other}, so a label \
                     with it would scan as that product; give {code} a barcode first"
                )));
            }
            label(page, "product", texts, &code, false, code.clone())
        }
        other => Err(AppError::Validation(format!(
            "kind must be location, lot, serial_unit or product, not {other}"
        ))),
    }
}

/// Labels as a PDF, in the order of the items, each as many times as asked.
#[utoipa::path(post, path = "/inventory/labels", tag = "inventory", request_body = LabelRequest,
    responses((status = 200, content_type = "application/pdf"), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn labels_pdf(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<LabelRequest>,
) -> AppResult<Response> {
    user.require(Permission::InventoryRead)?;
    let size = input.size.as_deref().unwrap_or("100x50");
    let page = page(size)
        .ok_or_else(|| AppError::Validation(format!("size must be one of {}", SIZES.join(", "))))?;
    if input.items.is_empty() {
        return Err(AppError::Validation("items cannot be empty".into()));
    }
    let mut total = 0u32;
    for item in &input.items {
        let copies = item.copies.unwrap_or(1);
        if !(1..=100).contains(&copies) {
            return Err(AppError::Validation("copies must be 1 to 100".into()));
        }
        total += copies;
    }
    if total > MAX_LABELS {
        return Err(AppError::Validation(format!(
            "at most {MAX_LABELS} labels at a time"
        )));
    }
    let language = match input.lang.as_deref().map(str::to_lowercase) {
        Some(l) if tradocraft_core::is_language(&l) => Some(l),
        Some(_) => {
            return Err(AppError::Validation(
                "lang must be an ISO 639-1 language code".to_string(),
            ))
        }
        None => None,
    };
    let mut conn = state.db.acquire().await?;
    let mut labels = Vec::new();
    for item in &input.items {
        let l = make_label(&mut conn, &user, &page, item).await?;
        for _ in 0..item.copies.unwrap_or(1) {
            labels.push(l.clone());
        }
    }
    let language = match language {
        Some(l) => l,
        None => user_language(&mut *conn, user.company_id, user.user_id).await?,
    };
    let words = document_labels(&mut *conn, user.company_id, &language).await?;
    drop(conn);
    let doc = Doc {
        language,
        page,
        labels,
    };
    let templates =
        tradocraft_documents::Templates::for_company(&state.db, &state.documents, user.company_id)
            .await?;
    let bytes = tradocraft_documents::render_pdf(&templates, "labels", &doc, &words).await?;
    Ok((
        [
            (header::CONTENT_TYPE, "application/pdf".to_string()),
            (
                header::CONTENT_DISPOSITION,
                "inline; filename=\"labels.pdf\"".to_string(),
            ),
        ],
        bytes,
    )
        .into_response())
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(labels_pdf))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_size_has_a_page() {
        for s in SIZES {
            assert!(page(s).is_some(), "{s}");
        }
        assert!(page("a5").is_none());
    }

    #[test]
    fn a_symbol_fits_its_label() {
        let p = page("62x29").unwrap();
        let l = label(
            &p,
            "location",
            Texts::default(),
            "0105412345678908\u{1d}10LOT-2027-0001",
            true,
            String::new(),
        )
        .unwrap();
        let width = f64::from(code128::modules(&l.bars) + 2 * QUIET_ZONE) * l.module_mm;
        assert!(width <= 62.0 - 3.0 + 1e-9, "{width}");
        // A short code is not stretched.
        let l = label(&p, "location", Texts::default(), "A1", false, "A1".into()).unwrap();
        assert_eq!(l.module_mm, MAX_MODULE_MM);
    }

    #[test]
    fn tracked_labels_name_the_product_by_gtin_or_code() {
        assert_eq!(
            product_ai(Some("5412345678908"), "P1"),
            Some(("01", "05412345678908".to_string()))
        );
        assert_eq!(
            product_ai(None, "PUMP-05"),
            Some(("240", "PUMP-05".to_string()))
        );
        assert_eq!(
            product_ai(None, "PUMP 05"),
            None,
            "a space cannot be in a GS1 code"
        );
        let p = page("100x50").unwrap();
        let l = tracked_label(
            &p,
            "lot",
            Texts::default(),
            ("PUMP-05", None),
            &[("10", "L1".into())],
            "L1",
        )
        .unwrap();
        assert_eq!(l.human, "(240)PUMP-05(10)L1");
        let l = tracked_label(
            &p,
            "lot",
            Texts::default(),
            ("PUMP 05", None),
            &[("10", "L1".into())],
            "L1",
        )
        .unwrap();
        assert_eq!(l.human, "L1");
    }
}
