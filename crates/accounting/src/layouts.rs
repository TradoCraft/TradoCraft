//! Layouts of the profit and loss account, the balance sheet (ADR 0141) and the cash flow
//! statement (ADR 0142): which lines a report
//! has and which accounts each of them adds up. A layout is data, so a country or a company can
//! have its own. The generic ones here go by the kind of an account, so they fit any chart.

use std::collections::{BTreeMap, HashSet};

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection};
use tradocraft_core::translations::{shipped_languages, Catalogue, Domain};
use tradocraft_core::{audit, new_id, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::ToSchema;
use uuid::Uuid;

type ErrorBody = tradocraft_core::error::ErrorBody;

pub const LAYOUT_KINDS: [&str; 3] = ["profit_loss", "balance_sheet", "cash_flow"];
pub(crate) const KINDS_ERROR: &str = "the kind is profit_loss, balance_sheet or cash_flow";
const LINE_TYPES: [&str; 9] = [
    "heading",
    "accounts",
    "total",
    "result_year",
    "result_earlier",
    "cash_opening",
    "cash_closing",
    "disposal_result",
    "disposal_proceeds",
];
const MAX_LINES: usize = 300;

/// Accounts by code, kind and subkind; everything that is given has to match.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AccountSelector {
    /// The first code. `60` starts at 60, 600, 6000.
    #[serde(default)]
    pub from: Option<String>,
    /// The last code, with everything that starts with it: `64` includes 6499.
    #[serde(default)]
    pub to: Option<String>,
    /// asset | liability | equity | income | expense
    #[serde(default)]
    pub kind: Option<String>,
    /// receivable, payable, bank, cash, stock, vat, fixed_asset, ...
    #[serde(default)]
    pub subkind: Option<String>,
    /// Only the accounts that no other line of the layout takes, wherever that line is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub rest: bool,
}

impl AccountSelector {
    pub fn matches(&self, code: &str, kind: &str, subkind: &str) -> bool {
        self.from.as_deref().is_none_or(|from| code >= from)
            && self
                .to
                .as_deref()
                .is_none_or(|to| code <= to || code.starts_with(to))
            && self.kind.as_deref().is_none_or(|k| k == kind)
            && self.subkind.as_deref().is_none_or(|s| s == subkind)
    }
}

/// One line of a report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct LayoutLine {
    /// Lower-case letters, digits and _; unique in the layout. Totals refer to it.
    pub code: String,
    pub label: String,
    /// The label in other languages: `{"nl": "Omzet"}`.
    #[serde(default)]
    pub label_translations: BTreeMap<String, String>,
    /// heading (text only) | accounts | total | result_year and result_earlier (a balance sheet
    /// has both: the profit of this year and of earlier years that is not in an equity account
    /// yet) | cash_opening and cash_closing (a cash flow statement has both, and result_year for
    /// the profit of its periods: the cash before and after them; and, together or not at all,
    /// disposal_result, which takes the profit on sold and disposed assets out of the result, and
    /// disposal_proceeds, what they brought in: the accounts then leave those entries out)
    pub line_type: String,
    /// How far it is indented, 0 to 5.
    #[serde(default)]
    pub level: i32,
    /// The side that shows as a positive amount: debit | credit.
    #[serde(default = "debit")]
    pub sign: String,
    /// `accounts`: an account belongs to the line when one of these matches. An account counts
    /// once, on the first line of the layout that matches. `cash_opening`: which accounts are
    /// cash; no other line takes those.
    #[serde(default)]
    pub accounts: Vec<AccountSelector>,
    /// `total`: the codes of the earlier lines it adds.
    #[serde(default)]
    pub add: Vec<String>,
    /// `total`: the codes of the earlier lines it subtracts.
    #[serde(default)]
    pub subtract: Vec<String>,
}

fn debit() -> String {
    "debit".into()
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct ReportLayout {
    /// None for a generic layout, which cannot be changed; copy it to a new one.
    pub id: Option<Uuid>,
    /// profit_loss | balance_sheet
    pub kind: String,
    pub name: String,
    #[sqlx(json)]
    pub lines: Vec<LayoutLine>,
    /// Used when a report names no layout.
    pub is_default: bool,
    pub version: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ReportLayoutInput {
    /// profit_loss | balance_sheet. Ignored by `PUT`: the kind is fixed.
    pub kind: String,
    pub name: String,
    pub lines: Vec<LayoutLine>,
    /// Makes it the default of its kind; the one before is no longer.
    #[serde(default)]
    pub is_default: bool,
    /// The version that was read, for `PUT`.
    pub version: Option<i64>,
}

fn check(input: &ReportLayoutInput) -> AppResult<()> {
    let bad = |m: String| Err(AppError::Validation(m));
    if !LAYOUT_KINDS.contains(&input.kind.as_str()) {
        return bad(KINDS_ERROR.into());
    }
    if input.name.trim().is_empty() || input.name.chars().count() > 200 {
        return bad("the name has 1 to 200 characters".into());
    }
    if input.lines.is_empty() || input.lines.len() > MAX_LINES {
        return bad(format!("a layout has 1 to {MAX_LINES} lines"));
    }
    // The lines before this one that have an amount.
    let mut amounts: HashSet<&str> = HashSet::new();
    let mut codes: HashSet<&str> = HashSet::new();
    for l in &input.lines {
        let code = l.code.as_str();
        let at = |m: &str| AppError::Validation(format!("line {code:?}: {m}"));
        if code.is_empty()
            || code.len() > 64
            || !code
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        {
            return Err(at(
                "the code has 1 to 64 lower-case letters, digits and underscores",
            ));
        }
        if !codes.insert(code) {
            return Err(at("the code is used twice"));
        }
        if l.label.trim().is_empty()
            || l.label_translations.len() > 20
            || l.label.chars().count() > 200
            || l.label_translations
                .iter()
                .any(|(k, v)| k.len() > 10 || v.chars().count() > 200)
        {
            return Err(at(
                "it needs a label of at most 200 characters, with at most 20 translations",
            ));
        }
        if !(0..=5).contains(&l.level) {
            return Err(at("the level is 0 to 5"));
        }
        if l.sign != "debit" && l.sign != "credit" {
            return Err(at("the sign is debit or credit"));
        }
        if !LINE_TYPES.contains(&l.line_type.as_str()) {
            return Err(at(
                "the type is heading, accounts, total, result_year, result_earlier, cash_opening or cash_closing",
            ));
        }
        if ["accounts", "cash_opening"].contains(&l.line_type.as_str()) == l.accounts.is_empty() {
            return Err(at(
                "a line of type accounts or cash_opening says which accounts, and no other line does",
            ));
        }
        if l.accounts.len() > 100 || l.accounts.iter().any(|s| *s == AccountSelector::default()) {
            return Err(at(
                "at most 100 account choices, each with a code, kind or subkind",
            ));
        }
        let parts = l.add.iter().chain(&l.subtract);
        if (l.line_type == "total") != (parts.clone().count() > 0) {
            return Err(at(
                "a total adds or subtracts lines, and no other line does",
            ));
        }
        for part in parts {
            if !amounts.contains(part.as_str()) {
                return Err(at(&format!(
                    "{part:?} is not an earlier line with an amount"
                )));
            }
        }
        if l.line_type != "heading" {
            amounts.insert(code);
        }
    }
    let computed: &[&str] = match input.kind.as_str() {
        "balance_sheet" => &["result_year", "result_earlier"],
        "cash_flow" => &["result_year", "cash_opening", "cash_closing"],
        _ => &[],
    };
    let of_type = |t: &str| input.lines.iter().filter(|l| l.line_type == t).count();
    let disposals = (of_type("disposal_result"), of_type("disposal_proceeds"));
    if disposals != (0, 0) && (input.kind != "cash_flow" || disposals != (1, 1)) {
        return bad(
            "disposal_result and disposal_proceeds go together, once each, on a cash flow statement"
                .into(),
        );
    }
    for t in &LINE_TYPES[3..7] {
        let n = of_type(t);
        if n != usize::from(computed.contains(t)) {
            return bad(format!(
                "a balance sheet has one line of type result_year and result_earlier, a cash flow statement \
                 one of result_year, cash_opening and cash_closing, and a profit and loss account none of these \
                 ({t}: {n})"
            ));
        }
    }
    Ok(())
}

/// The text in `language`, or the untranslated one.
pub(crate) fn localized<'a>(
    text: &'a str,
    translations: &'a BTreeMap<String, String>,
    language: &str,
) -> &'a str {
    translations
        .get(language)
        .map(String::as_str)
        .filter(|t| !t.trim().is_empty())
        .unwrap_or(text)
}

/// The generic layout of a kind.
pub fn generic(kind: &str) -> ReportLayout {
    let sel = |from: &str, to: &str, kind: &str, subkind: &str| {
        let some = |t: &str| (!t.is_empty()).then(|| t.to_string());
        AccountSelector {
            from: some(from),
            to: some(to),
            kind: some(kind),
            subkind: some(subkind),
            rest: false,
        }
    };
    let catalogues: Vec<(&str, Catalogue)> = shipped_languages(Domain::Documents)
        .into_iter()
        .map(|l| (l, Catalogue::shipped(Domain::Documents, l)))
        .collect();
    let line = |line_type: &str, code: &str, level: i32, sign: &str| {
        let key = format!("financial_report.lines.{code}");
        let label_translations: BTreeMap<String, String> = catalogues
            .iter()
            .map(|(l, c)| (l.to_string(), c.get(&key).to_string()))
            .collect();
        LayoutLine {
            code: code.into(),
            label: label_translations.get("en").cloned().unwrap_or_default(),
            label_translations,
            line_type: line_type.into(),
            level,
            sign: sign.into(),
            accounts: vec![],
            add: vec![],
            subtract: vec![],
        }
    };
    let accounts = |code: &str, sign: &str, accounts: Vec<AccountSelector>| LayoutLine {
        accounts,
        ..line("accounts", code, 1, sign)
    };
    let total = |code: &str, sign: &str, add: &[&str], subtract: &[&str]| LayoutLine {
        add: add.iter().map(|c| c.to_string()).collect(),
        subtract: subtract.iter().map(|c| c.to_string()).collect(),
        ..line("total", code, 0, sign)
    };
    let lines = if kind == "balance_sheet" {
        vec![
            line("heading", "assets", 0, "debit"),
            accounts(
                "fixed_assets",
                "debit",
                vec![sel("", "", "asset", "fixed_asset")],
            ),
            accounts("stock", "debit", vec![sel("", "", "asset", "stock")]),
            accounts(
                "receivables",
                "debit",
                vec![sel("", "", "asset", "receivable")],
            ),
            accounts("vat_assets", "debit", vec![sel("", "", "asset", "vat")]),
            accounts(
                "cash_and_bank",
                "debit",
                vec![sel("", "", "asset", "bank"), sel("", "", "asset", "cash")],
            ),
            accounts("other_assets", "debit", vec![sel("", "", "asset", "")]),
            total(
                "total_assets",
                "debit",
                &[
                    "fixed_assets",
                    "stock",
                    "receivables",
                    "vat_assets",
                    "cash_and_bank",
                    "other_assets",
                ],
                &[],
            ),
            line("heading", "equity_and_liabilities", 0, "credit"),
            accounts("equity", "credit", vec![sel("", "", "equity", "")]),
            line("result_earlier", "result_earlier", 1, "credit"),
            line("result_year", "result_year", 1, "credit"),
            total(
                "total_equity",
                "credit",
                &["equity", "result_earlier", "result_year"],
                &[],
            ),
            accounts(
                "payables",
                "credit",
                vec![sel("", "", "liability", "payable")],
            ),
            accounts(
                "vat_liabilities",
                "credit",
                vec![sel("", "", "liability", "vat")],
            ),
            accounts(
                "other_liabilities",
                "credit",
                vec![sel("", "", "liability", "")],
            ),
            total(
                "total_liabilities",
                "credit",
                &["payables", "vat_liabilities", "other_liabilities"],
                &[],
            ),
            total(
                "total_equity_and_liabilities",
                "credit",
                &["total_equity", "total_liabilities"],
                &[],
            ),
        ]
    } else if kind == "cash_flow" {
        // A credit on another account than cash is cash that came in. The codes are those of the
        // generic chart: with another chart, the depreciation is part of the fixed assets.
        let change = |code: &str, a: Vec<AccountSelector>| accounts(code, "credit", a);
        let rest = |kind: &str| AccountSelector {
            rest: true,
            ..sel("", "", kind, "")
        };
        vec![
            line("heading", "operating", 0, "credit"),
            LayoutLine {
                line_type: "result_year".into(),
                level: 1,
                ..line("total", "result", 1, "credit")
            },
            change(
                "depreciation",
                vec![sel("151", "151", "asset", "fixed_asset")],
            ),
            line("disposal_result", "disposal_result", 1, "credit"),
            change("change_stock", vec![sel("", "", "asset", "stock")]),
            change(
                "change_receivables",
                vec![sel("", "", "asset", "receivable")],
            ),
            change("change_payables", vec![sel("", "", "liability", "payable")]),
            change(
                "change_vat",
                vec![sel("", "", "asset", "vat"), sel("", "", "liability", "vat")],
            ),
            change("change_other", vec![rest("asset"), rest("liability")]),
            total(
                "total_operating",
                "credit",
                &[
                    "result",
                    "depreciation",
                    "disposal_result",
                    "change_stock",
                    "change_receivables",
                    "change_payables",
                    "change_vat",
                    "change_other",
                ],
                &[],
            ),
            line("heading", "investing", 0, "credit"),
            change(
                "change_fixed_assets",
                vec![sel("", "", "asset", "fixed_asset")],
            ),
            line("disposal_proceeds", "disposal_proceeds", 1, "credit"),
            total(
                "total_investing",
                "credit",
                &["change_fixed_assets", "disposal_proceeds"],
                &[],
            ),
            line("heading", "financing", 0, "credit"),
            change(
                "change_loans",
                vec![
                    sel("23", "23", "liability", ""),
                    sel("", "", "liability", "loan"),
                ],
            ),
            change("change_equity", vec![sel("", "", "equity", "")]),
            total(
                "total_financing",
                "credit",
                &["change_loans", "change_equity"],
                &[],
            ),
            total(
                "cash_change",
                "credit",
                &["total_operating", "total_investing", "total_financing"],
                &[],
            ),
            LayoutLine {
                accounts: vec![sel("", "", "asset", "bank"), sel("", "", "asset", "cash")],
                ..line("cash_opening", "cash_opening", 0, "debit")
            },
            line("cash_closing", "cash_closing", 0, "debit"),
        ]
    } else {
        // The ranges are those of the generic chart; what another chart has outside them goes
        // to the other income and the other costs.
        vec![
            accounts("revenue", "credit", vec![sel("40", "48", "income", "")]),
            accounts(
                "cost_of_sales",
                "debit",
                vec![sel("50", "59", "expense", "")],
            ),
            total("gross_margin", "credit", &["revenue"], &["cost_of_sales"]),
            accounts("other_income", "credit", vec![sel("", "", "income", "")]),
            accounts("other_costs", "debit", vec![sel("", "", "expense", "")]),
            total(
                "result",
                "credit",
                &["gross_margin", "other_income"],
                &["other_costs"],
            ),
        ]
    };
    ReportLayout {
        id: None,
        kind: kind.into(),
        name: "Generic".into(),
        lines,
        is_default: false,
        version: 1,
    }
}

const SELECT: &str = "SELECT id, kind, name, lines, is_default, version
   FROM accounting.report_layouts WHERE company_id = $1";

async fn load(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<ReportLayout> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!("{SELECT} AND id = $2")))
        .bind(company_id)
        .bind(id)
        .fetch_optional(conn)
        .await?
        .ok_or(AppError::NotFound("report layout"))
}

/// A layout as it is once no other transaction is changing it. Its row stays locked.
async fn load_locked(
    conn: &mut PgConnection,
    company_id: Uuid,
    id: Uuid,
) -> AppResult<ReportLayout> {
    sqlx::query(
        "SELECT 1 FROM accounting.report_layouts WHERE company_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(company_id)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(AppError::NotFound("report layout"))?;
    load(conn, company_id, id).await
}

/// The layout a report is made with: the one asked, else the company's default, else the
/// generic one.
pub(crate) async fn choose(
    conn: &mut PgConnection,
    company_id: Uuid,
    kind: &str,
    id: Option<Uuid>,
) -> AppResult<ReportLayout> {
    if let Some(id) = id {
        let layout = load(conn, company_id, id).await?;
        if layout.kind != kind {
            return Err(AppError::Validation(
                "the layout is of another report".into(),
            ));
        }
        return Ok(layout);
    }
    let own: Option<ReportLayout> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT} AND kind = $2 AND is_default"
    )))
    .bind(company_id)
    .bind(kind)
    .fetch_optional(conn)
    .await?;
    Ok(own.unwrap_or_else(|| generic(kind)))
}

/// The generic layouts, then the company's own.
#[utoipa::path(get, path = "/accounting/report-layouts", tag = "accounting",
    responses((status = 200, body = Vec<ReportLayout>), (status = 403, body = ErrorBody)))]
pub(crate) async fn list_report_layouts(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<ReportLayout>>> {
    user.require(Permission::AccountingRead)?;
    let own: Vec<ReportLayout> =
        sqlx::query_as(sqlx::AssertSqlSafe(format!("{SELECT} ORDER BY kind, name")))
            .bind(user.company_id)
            .fetch_all(&state.db)
            .await?;
    let mut all: Vec<ReportLayout> = LAYOUT_KINDS.iter().map(|k| generic(k)).collect();
    for g in &mut all {
        g.is_default = !own.iter().any(|l| l.kind == g.kind && l.is_default);
    }
    all.extend(own);
    Ok(Json(all))
}

/// Makes room for a new default of a kind; the one before is audited too. Changes of the defaults of a company wait for each
/// other, so that the last one wins instead of failing.
async fn clear_default(conn: &mut PgConnection, user: &CurrentUser, kind: &str) -> AppResult<()> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!("accounting.report_layouts:{}", user.company_id))
        .execute(&mut *conn)
        .await?;
    let demoted: Option<Uuid> = sqlx::query_scalar(
        "UPDATE accounting.report_layouts SET is_default = false, updated_at = now()
          WHERE company_id = $1 AND kind = $2 AND is_default RETURNING id",
    )
    .bind(user.company_id)
    .bind(kind)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(id) = demoted {
        audit::record(
            &mut *conn,
            user,
            "report_layout",
            id,
            "updated",
            serde_json::json!({ "old": { "is_default": true }, "new": { "is_default": false } }),
        )
        .await?;
    }
    Ok(())
}

/// Adds a layout (audited).
#[utoipa::path(post, path = "/accounting/report-layouts", tag = "accounting", request_body = ReportLayoutInput,
    responses((status = 201, body = ReportLayout), (status = 403, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn create_report_layout(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(input): Json<ReportLayoutInput>,
) -> AppResult<(StatusCode, Json<ReportLayout>)> {
    user.require(Permission::AccountingAdmin)?;
    check(&input)?;
    let mut tx = state.db.begin().await?;
    if input.is_default {
        clear_default(&mut tx, &user, &input.kind).await?;
    }
    let id = new_id();
    sqlx::query(
        "INSERT INTO accounting.report_layouts (id, company_id, kind, name, lines, is_default)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(user.company_id)
    .bind(&input.kind)
    .bind(input.name.trim())
    .bind(sqlx::types::Json(&input.lines))
    .bind(input.is_default)
    .execute(&mut *tx)
    .await?;
    let made = load(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "report_layout",
        id,
        "created",
        serde_json::to_value(&made).unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(made)))
}

/// Changes a layout (audited).
#[utoipa::path(put, path = "/accounting/report-layouts/{id}", tag = "accounting", params(("id" = Uuid, Path)),
    request_body = ReportLayoutInput,
    responses((status = 200, body = ReportLayout), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub(crate) async fn update_report_layout(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(mut input): Json<ReportLayoutInput>,
) -> AppResult<Json<ReportLayout>> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    input.kind = load(&mut tx, user.company_id, id).await?.kind;
    check(&input)?;
    // Before the row lock: another change of the default takes them in this order too.
    if input.is_default {
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(format!("accounting.report_layouts:{}", user.company_id))
            .execute(&mut *tx)
            .await?;
    }
    let old = load_locked(&mut tx, user.company_id, id).await?;
    tradocraft_core::concurrency::check_version(input.version, old.version, "the layout")?;
    if input.is_default && !old.is_default {
        clear_default(&mut tx, &user, &input.kind).await?;
    }
    sqlx::query(
        "UPDATE accounting.report_layouts SET name = $3, lines = $4, is_default = $5, updated_at = now()
          WHERE company_id = $1 AND id = $2",
    )
    .bind(user.company_id)
    .bind(id)
    .bind(input.name.trim())
    .bind(sqlx::types::Json(&input.lines))
    .bind(input.is_default)
    .execute(&mut *tx)
    .await?;
    let new = load(&mut tx, user.company_id, id).await?;
    audit::record(
        &mut tx,
        &user,
        "report_layout",
        id,
        "updated",
        serde_json::json!({ "old": old, "new": new }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(new))
}

/// Deletes a layout (audited). Reports then use the generic one again if it was the default.
#[utoipa::path(delete, path = "/accounting/report-layouts/{id}", tag = "accounting", params(("id" = Uuid, Path)),
    responses((status = 204), (status = 403, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub(crate) async fn delete_report_layout(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    user.require(Permission::AccountingAdmin)?;
    let mut tx = state.db.begin().await?;
    // Locked, so that the audit event holds what is really deleted.
    let old = load_locked(&mut tx, user.company_id, id).await?;
    sqlx::query("DELETE FROM accounting.report_layouts WHERE company_id = $1 AND id = $2")
        .bind(user.company_id)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    audit::record(
        &mut tx,
        &user,
        "report_layout",
        id,
        "deleted",
        serde_json::to_value(&old).unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(kind: &str, lines: Vec<LayoutLine>) -> ReportLayoutInput {
        ReportLayoutInput {
            kind: kind.into(),
            name: "Mine".into(),
            lines,
            is_default: false,
            version: None,
        }
    }

    #[test]
    fn a_range_takes_everything_that_starts_with_its_last_code() {
        let s = AccountSelector {
            from: Some("60".into()),
            to: Some("64".into()),
            ..Default::default()
        };
        for code in ["60", "6000", "610", "64", "6499"] {
            assert!(s.matches(code, "expense", ""), "{code}");
        }
        for code in ["5999", "65", "6", "70"] {
            assert!(!s.matches(code, "expense", ""), "{code}");
        }
        let kind = AccountSelector {
            kind: Some("asset".into()),
            subkind: Some("bank".into()),
            ..Default::default()
        };
        assert!(kind.matches("550", "asset", "bank"));
        assert!(!kind.matches("550", "asset", "cash"));
    }

    #[test]
    fn the_generic_layouts_follow_the_rules_and_are_translated() {
        for kind in LAYOUT_KINDS {
            let g = generic(kind);
            check(&input(kind, g.lines.clone())).unwrap();
            for l in &g.lines {
                for lang in ["en", "nl", "fr", "de", "es"] {
                    let text = &l.label_translations[lang];
                    assert!(!text.contains('.') && !text.is_empty(), "{lang} {}", l.code);
                }
            }
        }
    }

    #[test]
    fn a_layout_that_cannot_be_added_up_is_refused() {
        let good = generic("profit_loss").lines;
        let broken = |change: &dyn Fn(&mut Vec<LayoutLine>)| {
            let mut lines = good.clone();
            change(&mut lines);
            check(&input("profit_loss", lines)).unwrap_err()
        };
        broken(&|l| l[1].code = "revenue".into());
        broken(&|l| l[0].accounts.clear());
        broken(&|l| l[0].accounts.push(AccountSelector::default()));
        // A total of a later line, or of itself.
        broken(&|l| l[2].add.push("result".into()));
        broken(&|l| l[2].add.push("gross_margin".into()));
        broken(&|l| l[2].sign = "left".into());
        broken(&|l| l[2].line_type = "sum".into());
        broken(&|l| l[0].label = " ".into());
        broken(&|l| l.clear());
        // The results belong to a balance sheet only, which needs both.
        assert!(check(&input("balance_sheet", good.clone())).is_err());
        let sheet = generic("balance_sheet").lines;
        assert!(check(&input("profit_loss", sheet)).is_err());
    }
}
