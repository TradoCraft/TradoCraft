//! The documents of the packages of a delivery note (ADR 0144): a packing slip per package
//! (`templates/packing_slip.typ`) and a label with the address and the code to scan
//! (`templates/package_labels.typ`), in the language of the customer unless another one is asked
//! for.

use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use tradocraft_core::company::{get_company, Company};
use tradocraft_core::{gs1, AppError, AppResult, AppState, CurrentUser, Permission};
use tradocraft_documents::{format_date, format_number};
use tradocraft_inventory::labels::{self, LabelPage};
use utoipa::IntoParams;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::notes::{load_note, DeliveryNote};
use crate::packing::{load_packing, DeliveryPackage, Packing};
use crate::pdf::{document_language, Party};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The sizes a package label can be printed in: the address needs the room.
const LABEL_SIZES: [&str; 2] = ["100x150", "100x50"];

#[derive(Serialize)]
struct SlipLine {
    code: String,
    description: String,
    quantity: String,
    unit: String,
    /// Lot or serial number, when the product is tracked.
    tracking: String,
}

#[derive(Serialize)]
struct Slip {
    /// The number of the package, as on the packing screen and in the symbol of its label.
    number: i32,
    /// Which one it is of how many; another one than its number once a package was removed.
    index: usize,
    package_type: String,
    weight: String,
    size: String,
    sscc: String,
    lines: Vec<SlipLine>,
}

#[derive(Serialize)]
struct SlipDoc {
    language: String,
    number: String,
    order_number: String,
    date: String,
    carrier: String,
    tracking_number: String,
    company: Party,
    ship_to: Party,
    /// How many packages the delivery has, also when only one slip is printed.
    count: usize,
    packages: Vec<Slip>,
}

#[derive(Serialize)]
struct PackageLabel {
    number: i32,
    index: usize,
    weight: String,
    /// The text under the symbol.
    human: String,
    bars: String,
    module_mm: f64,
}

#[derive(Serialize)]
struct LabelDoc {
    language: String,
    page: LabelPage,
    number: String,
    carrier: String,
    tracking_number: String,
    company: Party,
    ship_to: Party,
    count: usize,
    labels: Vec<PackageLabel>,
}

fn weight(p: &DeliveryPackage) -> String {
    p.weight_kg
        .map(|w| format!("{} kg", format_number(w)))
        .unwrap_or_default()
}

/// Length x width x height, when all three are known.
fn size(p: &DeliveryPackage) -> String {
    let all: Option<Vec<Decimal>> = [p.length_cm, p.width_cm, p.height_cm].into_iter().collect();
    all.map(|all| {
        let all: Vec<String> = all.into_iter().map(format_number).collect();
        format!("{} cm", all.join(" × "))
    })
    .unwrap_or_default()
}

fn slip(index: usize, p: &DeliveryPackage, packing: &Packing) -> Slip {
    Slip {
        number: p.position,
        index,
        package_type: p.package_type.clone(),
        weight: weight(p),
        size: size(p),
        sscc: p.sscc.clone().unwrap_or_default(),
        lines: p
            .contents
            .iter()
            .filter_map(|c| {
                let l = packing
                    .lines
                    .iter()
                    .find(|l| l.delivery_note_line_id == c.delivery_note_line_id)?;
                Some(SlipLine {
                    code: l.product_code.clone(),
                    description: l.product_name.clone(),
                    quantity: format_number(c.quantity),
                    unit: l.unit.clone(),
                    tracking: l
                        .serial_number
                        .clone()
                        .or_else(|| l.lot_number.clone())
                        .unwrap_or_default(),
                })
            })
            .collect(),
    }
}

/// The symbol of a package: a GS1-128 one with its SSCC, else its delivery note and number, which
/// the scan endpoint knows as well.
fn package_label(
    page: &LabelPage,
    index: usize,
    p: &DeliveryPackage,
    note_number: &str,
) -> AppResult<PackageLabel> {
    let (text, human, gs1) = match &p.sscc {
        Some(sscc) => {
            let data = gs1::build(&[("00", sscc)], tradocraft_core::today())
                .map_err(|e| AppError::Validation(e.to_string()))?;
            (data.encoded(), data.human_readable(), true)
        }
        None => {
            let code = format!("{note_number}-P{}", p.position);
            (code.clone(), code, false)
        }
    };
    let (bars, module_mm) = labels::symbol(page, &text, gs1)
        .map_err(|e| AppError::Validation(format!("{human}: {e}")))?;
    Ok(PackageLabel {
        number: p.position,
        index,
        weight: weight(p),
        human,
        bars,
        module_mm,
    })
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct PackingDocParams {
    /// Only this package; default: every package of the delivery note.
    pub package_id: Option<Uuid>,
    /// ISO 639-1 code; default: the language of the customer.
    pub lang: Option<String>,
    /// Labels only: `100x150` (default) or `100x50` millimetres, one label per page.
    pub size: Option<String>,
}

/// What both documents are made from.
struct Source {
    note: DeliveryNote,
    packing: Packing,
    company: Company,
    language: String,
}

async fn source(
    state: &AppState,
    user: &CurrentUser,
    id: Uuid,
    lang: Option<&str>,
) -> AppResult<Source> {
    user.require(Permission::DeliveryRead)?;
    // One snapshot: a package that is changed meanwhile is printed as it was before or after.
    let mut conn = state.db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *conn)
        .await?;
    let note = load_note(&mut conn, user.company_id, id).await?;
    let packing = load_packing(&mut conn, user.company_id, id).await?;
    let company = get_company(&mut *conn, user.company_id).await?;
    let language = document_language(&mut conn, user.company_id, note.customer_id, lang).await?;
    conn.commit().await?;
    Ok(Source {
        note,
        packing,
        company,
        language,
    })
}

impl Source {
    /// The packages to print, each with its place among all of them.
    fn chosen(&self, only: Option<Uuid>) -> AppResult<Vec<(usize, &DeliveryPackage)>> {
        let chosen: Vec<_> = self
            .packing
            .packages
            .iter()
            .enumerate()
            .filter(|(_, p)| only.is_none_or(|id| p.id == id))
            .map(|(i, p)| (i + 1, p))
            .collect();
        match (chosen.is_empty(), only) {
            (false, _) => Ok(chosen),
            (true, Some(_)) => Err(AppError::NotFound("package")),
            (true, None) => Err(AppError::Validation(format!(
                "delivery note {} has no packages",
                self.note.number
            ))),
        }
    }
}

async fn render(
    state: &AppState,
    user: &CurrentUser,
    template: &str,
    language: &str,
    doc: &impl Serialize,
    file_name: String,
) -> AppResult<Response> {
    let words =
        tradocraft_core::translations::document_labels(&state.db, user.company_id, language)
            .await?;
    let templates =
        tradocraft_documents::Templates::for_company(&state.db, &state.documents, user.company_id)
            .await?;
    let bytes = tradocraft_documents::render_pdf(&templates, template, doc, &words).await?;
    Ok((
        [
            (header::CONTENT_TYPE, "application/pdf".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("inline; filename=\"{file_name}\""),
            ),
        ],
        bytes,
    )
        .into_response())
}

/// The packing slips of a delivery note as a PDF: what is in each package, one per page.
#[utoipa::path(get, path = "/deliveries/{id}/packing-slips", tag = "delivery",
    params(("id" = Uuid, Path), PackingDocParams),
    responses((status = 200, content_type = "application/pdf"), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn packing_slips(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(p): Query<PackingDocParams>,
) -> AppResult<Response> {
    let s = source(&state, &user, id, p.lang.as_deref()).await?;
    let packages = s
        .chosen(p.package_id)?
        .into_iter()
        .map(|(i, p)| slip(i, p, &s.packing))
        .collect();
    let doc = SlipDoc {
        language: s.language.clone(),
        number: s.note.number.clone(),
        order_number: s.note.order_number.clone(),
        date: s
            .note
            .shipped_at
            .map(|t| t.date_naive())
            .or(s.note.planned_date)
            .map(format_date)
            .unwrap_or_default(),
        carrier: s.note.carrier.clone(),
        tracking_number: s.note.tracking_number.clone(),
        company: Party::of_company(&s.company),
        ship_to: Party::ship_to(&s.note.ship_to),
        count: s.packing.packages.len(),
        packages,
    };
    let name = format!("{}-packing.pdf", s.note.number);
    render(&state, &user, "packing_slip", &s.language, &doc, name).await
}

/// The labels of the packages of a delivery note as a PDF, one per page: the address, which
/// package it is, and its SSCC (or its number) to scan.
#[utoipa::path(get, path = "/deliveries/{id}/package-labels", tag = "delivery",
    params(("id" = Uuid, Path), PackingDocParams),
    responses((status = 200, content_type = "application/pdf"), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
async fn package_labels(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(p): Query<PackingDocParams>,
) -> AppResult<Response> {
    let page = p
        .size
        .as_deref()
        .or(Some(LABEL_SIZES[0]))
        .filter(|s| LABEL_SIZES.contains(s))
        .and_then(labels::page)
        .ok_or_else(|| {
            AppError::Validation(format!("size must be one of {}", LABEL_SIZES.join(", ")))
        })?;
    let s = source(&state, &user, id, p.lang.as_deref()).await?;
    let labels = s
        .chosen(p.package_id)?
        .into_iter()
        .map(|(i, p)| package_label(&page, i, p, &s.note.number))
        .collect::<AppResult<Vec<_>>>()?;
    let doc = LabelDoc {
        language: s.language.clone(),
        page,
        number: s.note.number.clone(),
        carrier: s.note.carrier.clone(),
        tracking_number: s.note.tracking_number.clone(),
        company: Party::of_company(&s.company),
        ship_to: Party::ship_to(&s.note.ship_to),
        count: s.packing.packages.len(),
        labels,
    };
    let name = format!("{}-labels.pdf", s.note.number);
    render(&state, &user, "package_labels", &s.language, &doc, name).await
}

/// The document routes.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(packing_slips))
        .routes(routes!(package_labels))
}
