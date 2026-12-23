//! Revaluation of open items in a foreign currency (ADR 0140): what customers owe and what is
//! owed to suppliers in another currency, at the rate of a day such as the last of a month. The
//! difference with what the items are booked at goes to the unrealised exchange gain or loss, in
//! an entry of that day that is reversed the day after: the items themselves keep the rate they
//! were booked at, and the payment that settles them books the difference that is realised.

use std::collections::BTreeMap;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Days, NaiveDate, Utc};
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::{
    audit, exchange_rates, new_id, today, AppError, AppResult, AppState, CurrentUser, Permission,
};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::mappings::account_for;
use crate::periods;
use crate::posting::{self, journal_of_kind, LineInput, NewEntry, Source};

type ErrorBody = tradocraft_core::error::ErrorBody;

/// The source kind of a revaluation entry.
pub const REVALUATION_SOURCE: &str = "revaluation";

#[derive(Debug, Deserialize, IntoParams)]
pub struct RevaluationParams {
    /// The day whose rates count, at most today.
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    pub day: NaiveDate,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RevaluationInput {
    #[serde(deserialize_with = "tradocraft_core::serde_util::date")]
    #[schema(value_type = String, format = Date)]
    pub day: NaiveDate,
    /// The gain and the loss of the preview that was seen: when they changed since, nothing is
    /// booked (409).
    #[schema(value_type = String, example = "12.50")]
    pub gain: Decimal,
    #[schema(value_type = String, example = "0.00")]
    pub loss: Decimal,
}

/// The open items of one account in one currency.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct RevaluedBalance {
    pub account_id: Uuid,
    pub account_code: String,
    pub account_name: String,
    pub currency: String,
    /// What is open in `currency`, positive for a debit.
    #[schema(value_type = String)]
    pub open: Decimal,
    /// What it is booked at, in the company currency.
    #[schema(value_type = String)]
    pub booked: Decimal,
    /// Units of the company currency per unit of `currency`.
    #[schema(value_type = String)]
    pub rate: Decimal,
    /// The day the rate was entered for: the latest on or before the day asked.
    #[schema(value_type = String, format = Date)]
    pub rate_date: NaiveDate,
    /// What it is worth at that rate.
    #[schema(value_type = String)]
    pub value: Decimal,
    #[schema(value_type = String)]
    pub gain: Decimal,
    #[schema(value_type = String)]
    pub loss: Decimal,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RevaluationPreview {
    #[schema(value_type = String, format = Date)]
    pub day: NaiveDate,
    /// The company currency, of every amount but `open`.
    pub currency: String,
    pub balances: Vec<RevaluedBalance>,
    #[schema(value_type = String)]
    pub gain: Decimal,
    #[schema(value_type = String)]
    pub loss: Decimal,
    /// The revaluation of that day that is booked already; undo it to book another.
    pub booked_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct Revaluation {
    pub id: Uuid,
    #[schema(value_type = String, format = Date)]
    pub day: NaiveDate,
    pub entry_id: Uuid,
    pub entry_number: Option<String>,
    /// The entry of the day after, which takes it back.
    pub reversal_id: Uuid,
    #[schema(value_type = String)]
    pub gain: Decimal,
    #[schema(value_type = String)]
    pub loss: Decimal,
    /// The rate of each currency.
    #[sqlx(json)]
    #[schema(value_type = HashMap<String, String>)]
    pub rates: BTreeMap<String, String>,
    pub created_at: DateTime<Utc>,
    pub undone_at: Option<DateTime<Utc>>,
}

/// The open items of one account, partner, currency and due date: one line of the entry.
#[derive(Debug, Clone, PartialEq, FromRow)]
struct Group {
    account_id: Uuid,
    account_code: String,
    account_name: String,
    partner_type: Option<String>,
    partner_id: Option<Uuid>,
    due_date: Option<NaiveDate>,
    currency: String,
    open: Decimal,
    booked: Decimal,
}

type Rates = BTreeMap<String, (Decimal, NaiveDate)>;

/// What a group is worth more than it is booked at: a gain when positive, whichever side it is
/// on (a debt that became smaller is a smaller credit).
fn difference(group: &Group, rate: Decimal) -> Decimal {
    (group.open * rate).round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
        - group.booked
}

/// The groups added up per account and currency. Gains and losses are kept apart: an entry books
/// both, and they may go to different accounts.
fn balances(groups: &[Group], rates: &Rates) -> Vec<RevaluedBalance> {
    let mut out: Vec<RevaluedBalance> = Vec::new();
    for g in groups {
        let (rate, rate_date) = rates[&g.currency];
        let difference = difference(g, rate);
        let i = out
            .iter()
            .position(|b| b.account_id == g.account_id && b.currency == g.currency)
            .unwrap_or_else(|| {
                out.push(RevaluedBalance {
                    account_id: g.account_id,
                    account_code: g.account_code.clone(),
                    account_name: g.account_name.clone(),
                    currency: g.currency.clone(),
                    open: Decimal::ZERO,
                    booked: Decimal::ZERO,
                    rate,
                    rate_date,
                    value: Decimal::ZERO,
                    gain: Decimal::ZERO,
                    loss: Decimal::ZERO,
                });
                out.len() - 1
            });
        let b = &mut out[i];
        b.open += g.open;
        b.booked += g.booked;
        b.value += g.booked + difference;
        b.gain += difference.max(Decimal::ZERO);
        b.loss += (-difference).max(Decimal::ZERO);
    }
    out
}

fn totals(balances: &[RevaluedBalance]) -> (Decimal, Decimal) {
    (
        balances.iter().map(|b| b.gain).sum(),
        balances.iter().map(|b| b.loss).sum(),
    )
}

async fn open_groups(
    conn: &mut PgConnection,
    company_id: Uuid,
    day: NaiveDate,
) -> AppResult<(Vec<Group>, Rates)> {
    if day > today() {
        return Err(AppError::Validation(
            "a revaluation is of today or an earlier day".into(),
        ));
    }
    let own = exchange_rates::company_currency(&mut *conn, company_id).await?;
    // An account can be both receivable and payable: UNION takes its lines once.
    let groups: Vec<Group> = sqlx::query_as(
        "SELECT a.id AS account_id, a.code AS account_code, a.name AS account_name,
                l.partner_type, l.partner_id, l.due_date, l.currency::text AS currency,
                sum(o.residual_currency) AS open, sum(o.residual) AS booked
           FROM (SELECT * FROM accounting.open_on($1, 'receivable', $2)
                 UNION SELECT * FROM accounting.open_on($1, 'payable', $2)) o
           JOIN accounting.journal_lines l ON l.company_id = $1 AND l.id = o.line_id
           JOIN accounting.accounts a ON a.company_id = l.company_id AND a.id = l.account_id
          WHERE l.currency IS NOT NULL AND l.currency <> $3 AND l.amount_currency IS NOT NULL
          GROUP BY a.id, a.code, a.name, l.partner_type, l.partner_id, l.due_date, l.currency
          ORDER BY a.code, l.currency, l.partner_type, l.partner_id, l.due_date",
    )
    .bind(company_id)
    .bind(day)
    .bind(&own)
    .fetch_all(&mut *conn)
    .await?;
    let mut rates = Rates::new();
    for g in &groups {
        if !rates.contains_key(&g.currency) {
            let rate =
                exchange_rates::dated_rate_on(&mut *conn, company_id, &g.currency, day).await?;
            rates.insert(g.currency.clone(), rate);
        }
    }
    Ok((groups, rates))
}

/// The lines of the entry: each group's difference on its own account and partner, against one
/// line per currency for the gains and one for the losses.
fn entry_lines(groups: &[Group], rates: &Rates, gain: Uuid, loss: Uuid) -> Vec<LineInput> {
    let line = |account_id: Uuid, currency: &str, amount: Decimal| LineInput {
        account_id,
        label: format!("Revaluation {currency}"),
        debit: amount.max(Decimal::ZERO),
        credit: (-amount).max(Decimal::ZERO),
        ..Default::default()
    };
    let mut lines = Vec::new();
    let mut sums: BTreeMap<&str, (Decimal, Decimal)> = BTreeMap::new();
    for g in groups {
        let d = difference(g, rates[&g.currency].0);
        if d.is_zero() {
            continue;
        }
        let sum = sums.entry(&g.currency).or_default();
        sum.0 += d.max(Decimal::ZERO);
        sum.1 += (-d).max(Decimal::ZERO);
        lines.push(LineInput {
            partner_type: g.partner_type.clone(),
            partner_id: g.partner_id,
            due_date: g.due_date,
            ..line(g.account_id, &g.currency, d)
        });
    }
    for (currency, (gains, losses)) in sums {
        for (account, amount) in [(gain, -gains), (loss, losses)] {
            if !amount.is_zero() {
                lines.push(line(account, currency, amount));
            }
        }
    }
    lines
}

/// Posts an entry on `day` and its reversal on the day after. Returns both.
async fn post_pair(
    conn: &mut PgConnection,
    user: &CurrentUser,
    id: Uuid,
    purpose: &str,
    day: NaiveDate,
    memo: String,
    lines: Vec<LineInput>,
) -> AppResult<(Uuid, Uuid)> {
    let next = day
        .checked_add_days(Days::new(1))
        .ok_or_else(|| AppError::Validation("the day is out of range".into()))?;
    let journal_id = journal_of_kind(&mut *conn, user.company_id, "general").await?;
    let entry = posting::post_entry(
        &mut *conn,
        user,
        NewEntry {
            journal_id,
            entry_date: day,
            reference: String::new(),
            memo,
            source: Some(Source {
                kind: REVALUATION_SOURCE.into(),
                id,
                purpose: purpose.into(),
            }),
            lines,
        },
    )
    .await?;
    let reversal = posting::reverse_entry(&mut *conn, user, entry.id, Some(next), None).await?;
    Ok((entry.id, reversal))
}

/// The booked revaluation of a day, if any.
async fn booked(
    conn: &mut PgConnection,
    company_id: Uuid,
    day: NaiveDate,
) -> AppResult<Option<Uuid>> {
    Ok(sqlx::query_scalar(
        "SELECT id FROM accounting.revaluations
          WHERE company_id = $1 AND day = $2 AND undone_at IS NULL",
    )
    .bind(company_id)
    .bind(day)
    .fetch_optional(conn)
    .await?)
}

const SELECT: &str = "SELECT r.id, r.day, r.entry_id, e.number AS entry_number, r.reversal_id,
        r.gain, r.loss, r.rates, r.created_at, r.undone_at
   FROM accounting.revaluations r
   JOIN accounting.journal_entries e ON e.company_id = r.company_id AND e.id = r.entry_id
  WHERE r.company_id = $1";

async fn load(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<Revaluation> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!("{SELECT} AND r.id = $2")))
        .bind(company_id)
        .bind(id)
        .fetch_optional(conn)
        .await?
        .ok_or(AppError::NotFound("revaluation"))
}

/// Books the revaluation of a day, in the caller's transaction (audited).
pub async fn revalue(
    conn: &mut PgConnection,
    user: &CurrentUser,
    input: &RevaluationInput,
) -> AppResult<Revaluation> {
    // Postings share this row, so what is open cannot change while it is added up, and a second
    // revaluation of the day waits and then finds this one.
    periods::lock_settings(&mut *conn, user.company_id).await?;
    if booked(&mut *conn, user.company_id, input.day)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict(format!(
            "the open items were already revalued on {}: undo that revaluation first",
            input.day
        )));
    }
    let (groups, rates) = open_groups(&mut *conn, user.company_id, input.day).await?;
    let (gain, loss) = totals(&balances(&groups, &rates));
    if (gain, loss) != (input.gain, input.loss) {
        return Err(AppError::Conflict(format!(
            "the open items or the rates changed: the gain is now {gain} and the loss {loss}; \
             look at them again"
        )));
    }
    if gain.is_zero() && loss.is_zero() {
        return Err(AppError::Validation(
            "there is nothing to revalue: no open item is worth more or less at the rates of that day"
                .into(),
        ));
    }
    let gain_account = account_for(
        &mut *conn,
        user.company_id,
        "unrealised_exchange_gain",
        None,
    )
    .await?;
    let loss_account = account_for(
        &mut *conn,
        user.company_id,
        "unrealised_exchange_loss",
        None,
    )
    .await?;
    let id = new_id();
    let (entry, reversal) = post_pair(
        &mut *conn,
        user,
        id,
        "",
        input.day,
        format!("Revaluation of open items on {}", input.day),
        entry_lines(&groups, &rates, gain_account, loss_account),
    )
    .await?;
    let used: BTreeMap<&str, String> = rates
        .iter()
        .map(|(c, (rate, _))| (c.as_str(), rate.normalize().to_string()))
        .collect();
    sqlx::query(
        "INSERT INTO accounting.revaluations
                (id, company_id, day, entry_id, reversal_id, gain, loss, rates, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(input.day)
    .bind(entry)
    .bind(reversal)
    .bind(gain)
    .bind(loss)
    .bind(sqlx::types::Json(&used))
    .bind(user.user_id)
    .execute(&mut *conn)
    .await?;
    audit::record(
        &mut *conn,
        user,
        "revaluation",
        id,
        "booked",
        serde_json::json!({ "day": input.day, "entry_id": entry, "gain": gain.to_string(),
                            "loss": loss.to_string(), "rates": used }),
    )
    .await?;
    load(conn, user.company_id, id).await
}

/// Undoes a revaluation (audited): the opposite entry on its day, reversed the day after, so that
/// both days are as if it had not been booked.
pub async fn undo(conn: &mut PgConnection, user: &CurrentUser, id: Uuid) -> AppResult<()> {
    periods::lock_settings(&mut *conn, user.company_id).await?;
    let r = load(&mut *conn, user.company_id, id).await?;
    if r.undone_at.is_some() {
        return Err(AppError::Conflict(
            "the revaluation is already undone".into(),
        ));
    }
    let entry = posting::load_entry(&mut *conn, user.company_id, r.entry_id).await?;
    let lines = entry
        .lines
        .iter()
        .map(|l| LineInput {
            account_id: l.account_id,
            label: l.label.clone(),
            debit: l.credit,
            credit: l.debit,
            partner_type: l.partner_type.clone(),
            partner_id: l.partner_id,
            due_date: l.due_date,
            analytics: l.analytics.iter().map(|a| a.analytic_account_id).collect(),
            ..Default::default()
        })
        .collect();
    let (undo_entry, _) = post_pair(
        &mut *conn,
        user,
        id,
        "undo",
        r.day,
        format!(
            "Undo of revaluation {}",
            entry.number.as_deref().unwrap_or_default()
        ),
        lines,
    )
    .await?;
    sqlx::query(
        "UPDATE accounting.revaluations SET undo_entry_id = $3, undone_by = $4, undone_at = now()
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(undo_entry)
    .bind(user.user_id)
    .execute(&mut *conn)
    .await?;
    audit::record(
        conn,
        user,
        "revaluation",
        id,
        "undone",
        serde_json::json!({ "day": r.day, "entry_id": undo_entry }),
    )
    .await?;
    Ok(())
}

/// What the open items in a foreign currency are worth at the rates of a day. Books nothing.
#[utoipa::path(get, path = "/accounting/revaluations/preview", tag = "accounting",
    params(RevaluationParams),
    responses((status = 200, body = RevaluationPreview), (status = 403, body = ErrorBody),
              (status = 422, body = ErrorBody, description = "A later day than today, or a missing exchange rate")))]
pub(crate) async fn preview_revaluation(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(params): Query<RevaluationParams>,
) -> AppResult<Json<RevaluationPreview>> {
    user.require(Permission::AccountingRead)?;
    let mut conn = state.db.acquire().await?;
    let (groups, rates) = open_groups(&mut conn, user.company_id, params.day).await?;
    let balances = balances(&groups, &rates);
    let (gain, loss) = totals(&balances);
    Ok(Json(RevaluationPreview {
        day: params.day,
        currency: exchange_rates::company_currency(&mut conn, user.company_id).await?,
        balances,
        gain,
        loss,
        booked_id: booked(&mut conn, user.company_id, params.day).await?,
    }))
}

/// The revaluations, the latest day first.
#[utoipa::path(get, path = "/accounting/revaluations", tag = "accounting",
    responses((status = 200, body = Vec<Revaluation>), (status = 403, body = ErrorBody)))]
pub(crate) async fn list_revaluations(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<Revaluation>>> {
    user.require(Permission::AccountingRead)?;
    Ok(Json(
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{SELECT} ORDER BY r.day DESC, r.created_at DESC LIMIT 200"
        )))
        .bind(user.company_id)
        .fetch_all(&state.db)
        .await?,
    ))
}

/// Books the unrealised exchange differences of the open items on a day, and takes them back the
/// day after.
#[utoipa::path(post, path = "/accounting/revaluations", tag = "accounting",
    request_body = RevaluationInput,
    responses((status = 201, body = Revaluation), (status = 403, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Already revalued, changed since the preview, or a closed period"),
              (status = 422, body = ErrorBody)))]
pub(crate) async fn create_revaluation(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<RevaluationInput>,
) -> AppResult<(StatusCode, Json<Revaluation>)> {
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    let made = revalue(&mut tx, &user, &input).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(made)))
}

/// Undoes a revaluation with the opposite entries.
#[utoipa::path(delete, path = "/accounting/revaluations/{id}", tag = "accounting",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody, description = "Already undone, or a closed period")))]
pub(crate) async fn undo_revaluation(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    user.require(Permission::AccountingPost)?;
    let mut tx = state.db.begin().await?;
    undo(&mut tx, &user, id).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn group(account: u128, partner: u128, open: Decimal, booked: Decimal) -> Group {
        Group {
            account_id: Uuid::from_u128(account),
            account_code: account.to_string(),
            account_name: String::new(),
            partner_type: Some("customer".into()),
            partner_id: Some(Uuid::from_u128(partner)),
            due_date: None,
            currency: "USD".into(),
            open,
            booked,
        }
    }

    fn rates(rate: Decimal) -> Rates {
        Rates::from([("USD".to_string(), (rate, NaiveDate::default()))])
    }

    #[test]
    fn a_dearer_currency_is_a_gain_on_a_claim_and_a_loss_on_a_debt() {
        let groups = [
            group(1100, 1, dec!(100), dec!(90)),
            group(2000, 2, dec!(-200), dec!(-180)),
        ];
        let b = balances(&groups, &rates(dec!(0.95)));
        assert_eq!(
            (b[0].value, b[0].gain, b[0].loss),
            (dec!(95), dec!(5), dec!(0))
        );
        assert_eq!(
            (b[1].value, b[1].gain, b[1].loss),
            (dec!(-190), dec!(0), dec!(10))
        );
        assert_eq!(totals(&b), (dec!(5), dec!(10)));
    }

    #[test]
    fn the_entry_balances_and_keeps_gains_and_losses_apart() {
        // One customer was invoiced at 0.90 and another at 0.99.
        let groups = [
            group(1100, 1, dec!(100), dec!(90)),
            group(1100, 2, dec!(100), dec!(99)),
            group(1100, 3, dec!(100), dec!(95)),
        ];
        let (gain, loss) = (Uuid::from_u128(4950), Uuid::from_u128(6900));
        let lines = entry_lines(&groups, &rates(dec!(0.95)), gain, loss);
        // The third is worth what it is booked at.
        assert_eq!(lines.len(), 4);
        let debit: Decimal = lines.iter().map(|l| l.debit).sum();
        let credit: Decimal = lines.iter().map(|l| l.credit).sum();
        assert_eq!((debit, credit), (dec!(9), dec!(9)));
        let on = |account| lines.iter().find(|l| l.account_id == account).unwrap();
        assert_eq!(on(gain).credit, dec!(5));
        assert_eq!(on(loss).debit, dec!(4));
        assert!(lines.iter().all(|l| l.currency.is_none()));
    }
}
