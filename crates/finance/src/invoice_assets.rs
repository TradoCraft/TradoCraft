//! Fixed assets from a line of a supplier invoice (ADR 0143): a draft asset with what the line
//! cost. Its approval booked the line as an expense; activating the asset moves it to the asset
//! account.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::Deserialize;
use sqlx::PgConnection;
use tradocraft_accounting::assets::{self, AssetCategory, AssetDetail, AssetInput, AssetSource};
use tradocraft_core::{AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::invoices;

type ErrorBody = tradocraft_core::error::ErrorBody;

/// Assets one line can be split into at most.
const MAX_PIECES: u32 = 100;

/// Which asset to make of an invoice line.
#[derive(Debug, Deserialize, ToSchema)]
pub struct InvoiceLineAssetInput {
    /// Gives the asset its accounts, method and useful life.
    pub category_id: Uuid,
    /// One asset per unit in place of one for the whole line; needs a whole quantity of at most
    /// 100.
    #[serde(default)]
    pub per_unit: bool,
}

/// Divides an amount over a number of pieces, to the cent; the first ones take what is over.
fn split(amount: Decimal, pieces: u32) -> Vec<Decimal> {
    let cent = Decimal::new(1, 2);
    let each = (amount / Decimal::from(pieces)).round_dp_with_strategy(2, RoundingStrategy::ToZero);
    let over = ((amount - each * Decimal::from(pieces)) / cent)
        .to_u32()
        .unwrap_or(0);
    (0..pieces)
        .map(|i| if i < over { each + cent } else { each })
        .collect()
}

/// Makes the draft assets of an invoice line, in the caller's transaction. Returns their ids.
async fn create(
    conn: &mut PgConnection,
    user: &CurrentUser,
    invoice_id: Uuid,
    line_id: Uuid,
    input: &InvoiceLineAssetInput,
) -> AppResult<Vec<Uuid>> {
    let company_id = user.company_id;
    // Locked, so that a dispute or a second request waits and then finds these assets.
    let inv = invoices::lock(&mut *conn, company_id, invoice_id).await?;
    let lines = invoices::load_lines(&mut *conn, invoice_id).await?;
    let line = lines
        .iter()
        .find(|l| l.id == line_id)
        .ok_or(AppError::NotFound("invoice line"))?;
    if inv.kind != "invoice" || inv.status != "approved" {
        return Err(AppError::Conflict(format!(
            "{} is not an approved invoice: an asset is made once it is approved",
            inv.number
        )));
    }
    if line.purchase_order_line_id.is_some() {
        return Err(AppError::Validation(
            "the line bills goods that were received in stock: add the asset by hand".into(),
        ));
    }
    let known = assets::of_source(
        &mut *conn,
        company_id,
        invoices::source_of(&inv.kind),
        invoice_id,
        Some(line_id),
    )
    .await?;
    if !known.is_empty() {
        return Err(AppError::Conflict(format!(
            "the line has an asset already: {}",
            known.join(", ")
        )));
    }
    let (from_account_id, rate) =
        crate::ledger::expense_of_line(&mut *conn, company_id, &inv, line).await?;
    let credited: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(sum(l.line_net), 0) FROM finance.supplier_invoice_lines l
           JOIN finance.supplier_invoices i ON i.id = l.invoice_id
          WHERE i.company_id = $1 AND i.kind = 'credit_note' AND i.status = 'approved'
            AND l.credited_line_id = $2",
    )
    .bind(company_id)
    .bind(line_id)
    .fetch_one(&mut *conn)
    .await?;
    let value = ((line.line_net - credited) * rate)
        .round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero);
    if value <= Decimal::ZERO {
        return Err(AppError::Validation(
            "nothing is left of the line after its credit notes".into(),
        ));
    }
    let pieces = if input.per_unit {
        line.quantity
            .normalize()
            .is_integer()
            .then(|| line.quantity.to_u32())
            .flatten()
            .filter(|n| (1..=MAX_PIECES).contains(n))
            .ok_or_else(|| {
                AppError::Validation(format!(
                    "an asset per unit needs a whole quantity of at most {MAX_PIECES}"
                ))
            })?
    } else {
        1
    };
    let values = split(value, pieces);
    if values.iter().any(|v| v.is_zero()) {
        return Err(AppError::Validation(
            "the line is too small for an asset per unit".into(),
        ));
    }
    let category: AssetCategory =
        assets::load_category(&mut *conn, company_id, input.category_id).await?;
    let analytics = tradocraft_accounting::tags::tag_ids(&line.analytics);
    let mut made = Vec::new();
    for (i, value) in values.into_iter().enumerate() {
        let suffix = if pieces > 1 {
            format!(" ({}/{pieces})", i + 1)
        } else {
            String::new()
        };
        let base: String = line
            .description
            .trim()
            .chars()
            .take(200 - suffix.len())
            .collect();
        let asset = AssetInput {
            name: format!("{base}{suffix}"),
            notes: format!("{} {}", inv.supplier_name, inv.invoice_number),
            category_id: category.id,
            value,
            salvage_value: Decimal::ZERO,
            start_date: inv.invoice_date,
            method: category.method,
            life_months: category.life_months,
            declining_rate: category.declining_rate,
            proration: category.proration,
            prior_depreciation: Decimal::ZERO,
            prior_until: None,
            // Already on the asset account when the purchases are mapped to it.
            from_account_id: Some(from_account_id).filter(|a| *a != category.asset_account_id),
            analytics: analytics.clone(),
            version: None,
        };
        let source = AssetSource {
            kind: invoices::source_of(&inv.kind),
            id: invoice_id,
            line_id,
            analytics: &analytics,
        };
        made.push(assets::create(&mut *conn, user, &asset, Some(source)).await?);
    }
    Ok(made)
}

/// Makes a draft asset of a free line of an approved supplier invoice, or one per unit.
#[utoipa::path(post, path = "/supplier-invoices/{id}/lines/{line_id}/assets", tag = "finance",
    params(("id" = Uuid, Path), ("line_id" = Uuid, Path)), request_body = InvoiceLineAssetInput,
    responses((status = 201, body = Vec<AssetDetail>), (status = 403, body = ErrorBody),
              (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Not approved, not in the ledger, or the line has an asset"),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn create_invoice_line_assets(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, line_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<InvoiceLineAssetInput>,
) -> AppResult<(StatusCode, Json<Vec<AssetDetail>>)> {
    user.require(Permission::FinanceRead)?;
    user.require(Permission::AccountingWrite)?;
    let mut tx = state.db.begin().await?;
    let mut made = Vec::new();
    for asset in create(&mut tx, &user, id, line_id, &input).await? {
        made.push(assets::detail(&mut tx, user.company_id, asset).await?);
    }
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(made)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn an_amount_is_divided_to_the_cent() {
        assert_eq!(
            split(dec!(100), 3),
            vec![dec!(33.34), dec!(33.33), dec!(33.33)]
        );
        assert_eq!(split(dec!(100), 1), vec![dec!(100)]);
        assert_eq!(split(dec!(0.02), 3)[2], dec!(0));
    }
}
