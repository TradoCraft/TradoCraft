//! The stock valuation as a file for the accountant: PDF, Excel or CSV, written as the financial
//! reports are.

use axum::extract::{Query, State};
use axum::response::Response;
use rust_decimal::Decimal;
use serde::Deserialize;
use tradocraft_accounting::report_export::{
    list_file, FinancialReportFormat, ListReport, MAX_PDF_ROWS,
};
use tradocraft_accounting::statements::{report_language, snapshot};
use tradocraft_core::import::{BinaryFile, CellValue};
use tradocraft_core::translations::document_labels;
use tradocraft_core::{today, AppError, AppResult, AppState, CurrentUser, Permission};
use tradocraft_documents::{format_date, format_number, format_unit_price};
use utoipa::IntoParams;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::costing::{valuation_at, ValuationLine};
use crate::stock::end_of_day;

type ErrorBody = tradocraft_core::error::ErrorBody;

#[derive(Debug, Deserialize, IntoParams)]
pub struct ValuationFileParams {
    pub format: FinancialReportFormat,
    /// The value at the end of this day (UTC); default: now.
    #[serde(default, deserialize_with = "tradocraft_core::serde_util::opt_date")]
    pub date: Option<chrono::NaiveDate>,
    /// The language of the headings; default: that of the company.
    pub language: Option<String>,
}

/// In stock without a cost: its value is missing in the total. A small value can round to nothing
/// while the average does not.
fn without_cost(l: &ValuationLine) -> bool {
    l.quantity > Decimal::ZERO
        && l.value.is_zero()
        && l.average_cost.is_none_or(|average| average.is_zero())
}

/// The value of the stock per product and in total, at a date or now, as PDF, CSV or Excel file.
#[utoipa::path(get, path = "/inventory/valuation/file", tag = "inventory", params(ValuationFileParams),
    responses((status = 200, content(
                  (inline(BinaryFile) = "application/pdf"),
                  (inline(BinaryFile) = "text/csv"),
                  (inline(BinaryFile) = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"))),
              (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody, description = "Too many products for the format")))]
async fn valuation_file(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<ValuationFileParams>,
) -> AppResult<Response> {
    user.require(Permission::InventoryRead)?;
    user.require(Permission::InventoryCost)?;
    let mut tx = snapshot(&state.db).await?;
    let lines = valuation_at(&mut tx, user.company_id, p.date.map(end_of_day)).await?;
    let pdf = p.format == FinancialReportFormat::Pdf;
    // The total is a row too.
    if pdf && lines.len() as i64 >= MAX_PDF_ROWS {
        return Err(AppError::Validation(format!(
            "a PDF holds fewer than {MAX_PDF_ROWS} products: choose Excel or CSV"
        )));
    }
    let language = report_language(&mut tx, user.company_id, p.language.as_deref()).await?;
    let labels = document_labels(&mut *tx, user.company_id, &language).await?;
    let label = |key: &str| labels.get(&format!("stock_value.{key}")).to_string();
    // On paper amounts have two decimals; a quantity and an average cost can need more.
    let number = |d: Decimal, print: fn(Decimal) -> String| {
        if pdf {
            CellValue::text(print(d))
        } else {
            CellValue::Number(d)
        }
    };
    let missing = lines.iter().filter(|l| without_cost(l)).count();
    let day = p.date.unwrap_or_else(today);
    let list = ListReport {
        code: "stock_value",
        title: label("title"),
        subtitle: format_date(day),
        columns: [
            ("code", false),
            ("name", false),
            ("unit", false),
            ("quantity", true),
            ("average_cost", true),
            ("value", true),
        ]
        .map(|(key, amount)| (label(key), amount))
        .to_vec(),
        rows: lines
            .iter()
            .map(|l| {
                vec![
                    CellValue::text(&l.product_code),
                    CellValue::text(&l.product_name),
                    CellValue::text(&l.unit),
                    number(l.quantity, format_number),
                    match l.average_cost {
                        Some(average) if !without_cost(l) => number(average, format_unit_price),
                        _ => CellValue::Empty,
                    },
                    CellValue::Number(l.value),
                ]
            })
            .collect(),
        total: vec![
            CellValue::Empty,
            CellValue::text(label("total")),
            CellValue::Empty,
            CellValue::Empty,
            CellValue::Empty,
            CellValue::Number(lines.iter().map(|l| l.value).sum()),
        ],
        notes: if missing > 0 {
            vec![format!("{}: {missing}", label("without_cost"))]
        } else {
            vec![]
        },
    };
    let mut file = list_file(
        &mut tx,
        &state.documents,
        user.company_id,
        p.format,
        &language,
        list,
    )
    .await?;
    drop(tx);
    // A CSV or Excel file does not say the day anywhere else.
    file.stem = format!("{}-{day}", file.stem);
    file.response().await
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(valuation_file))
}
