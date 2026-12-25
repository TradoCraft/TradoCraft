//! Budget lines as an importable entity (ADR 0146): one row per budget, account and combination of
//! analytic accounts, an upsert on that key in the shared engine of ADR 0067. A row gives the
//! amount of the year, which is spread, or the amounts of the periods. Its budget is a draft that
//! exists already.

use std::collections::HashMap;

use rust_decimal::Decimal;
use sqlx::{PgConnection, PgPool};
use tradocraft_core::import::{
    self, AuditEvent, CellValue, Cells, Column, ColumnKind, ExportTable, ImportEntity, Importable,
    Row, Table,
};
use tradocraft_core::{AppError, AppResult, CurrentUser, Permission};
use uuid::Uuid;

use crate::budgets::{
    check_amount, insert_line, lines_changed, lines_of, periods_of, save_amounts, spread,
    BudgetLine, LineKey,
};
use crate::periods::FiscalPeriod;

/// A fiscal year lasts at most 24 months.
const PERIODS: [&str; 24] = [
    "period_1",
    "period_2",
    "period_3",
    "period_4",
    "period_5",
    "period_6",
    "period_7",
    "period_8",
    "period_9",
    "period_10",
    "period_11",
    "period_12",
    "period_13",
    "period_14",
    "period_15",
    "period_16",
    "period_17",
    "period_18",
    "period_19",
    "period_20",
    "period_21",
    "period_22",
    "period_23",
    "period_24",
];

/// The columns before those of the periods.
const FIXED: usize = 6;

const COLUMNS: [Column; FIXED + PERIODS.len()] = {
    let mut columns = [Column::new("", ColumnKind::Decimal, false); FIXED + PERIODS.len()];
    columns[0] = Column::new("fiscal_year", ColumnKind::Code, true);
    columns[1] = Column::new("budget", ColumnKind::Code, true);
    columns[2] = Column::new("account", ColumnKind::Code, true);
    columns[3] = Column::new("analytics", ColumnKind::Code, false);
    columns[4] = Column::new("notes", ColumnKind::Text, false);
    columns[5] = Column::new("year_amount", ColumnKind::Decimal, false);
    let mut i = 0;
    while i < PERIODS.len() {
        columns[FIXED + i] = Column::new(PERIODS[i], ColumnKind::Decimal, false);
        i += 1;
    }
    columns
};

/// The `dimension=code` parts of a cell, with `|` between two. A backslash before a `|`, `=` or
/// backslash makes it part of a code. A part without `=` has no code.
fn parts(cell: &str) -> Vec<(String, Option<String>)> {
    let mut all = Vec::new();
    let mut part = (String::new(), None::<String>);
    let mut chars = cell.chars();
    let mut done = |part: &mut (String, Option<String>)| {
        let (dimension, code) = std::mem::take(part);
        let (dimension, code) = (dimension.trim().to_string(), code.map(|c| c.trim().into()));
        if !dimension.is_empty() || code.is_some() {
            all.push((dimension, code));
        }
    };
    while let Some(c) = chars.next() {
        let c = match c {
            '|' => {
                done(&mut part);
                continue;
            }
            '=' if part.1.is_none() => {
                part.1 = Some(String::new());
                continue;
            }
            '\\' => chars.next().unwrap_or(c),
            c => c,
        };
        part.1.as_mut().unwrap_or(&mut part.0).push(c);
    }
    done(&mut part);
    all
}

/// The parts in one cell, in order, so that a combination is one key.
fn joined(parts: Vec<(String, Option<String>)>) -> String {
    let escaped = |s: &str| {
        let mut out = String::new();
        for c in s.chars() {
            if matches!(c, '|' | '=' | '\\') {
                out.push('\\');
            }
            out.push(c);
        }
        out
    };
    let mut cells: Vec<String> = parts
        .iter()
        .map(|(dimension, code)| match code {
            Some(code) => format!("{}={}", escaped(dimension), escaped(code)),
            None => escaped(dimension),
        })
        .collect();
    cells.sort();
    cells.join("|")
}

fn sorted(analytics: &str) -> String {
    joined(parts(analytics))
}

fn key(year: &str, budget: &str, account: &str, analytics: &str) -> String {
    import::composite_key(&[year, budget, account, &sorted(analytics)])
}

fn key_parts(key: &str) -> Option<[String; 4]> {
    import::key_parts(key, 4)?.try_into().ok()
}

/// The analytic accounts of a stored line as a file writes them.
fn written(line: &BudgetLine, dimensions: &HashMap<Uuid, String>) -> String {
    let analytics = line.analytics.iter().map(|a| {
        let dimension = dimensions.get(&a.dimension_id).cloned();
        (dimension.unwrap_or_default(), Some(a.code.clone()))
    });
    joined(analytics.collect())
}

pub struct BudgetOf {
    id: Uuid,
    draft: bool,
    periods: Vec<FiscalPeriod>,
}

/// The lookups of one run.
pub struct BudgetContext {
    /// By fiscal year and name.
    budgets: HashMap<(String, String), BudgetOf>,
    /// By code: id, kind, active.
    accounts: HashMap<String, (Uuid, String, bool)>,
    /// By dimension code and code: dimension, id, active.
    analytics: HashMap<(String, String), (Uuid, Uuid, bool)>,
}

/// What one row writes.
pub struct BudgetLineChange {
    budget_id: Uuid,
    key: LineKey,
    notes: String,
    periods: Vec<FiscalPeriod>,
    amounts: Vec<Decimal>,
}

/// The budgets of the company by fiscal year and name: id, status, fiscal year id.
async fn budgets(
    conn: &mut PgConnection,
    company_id: Uuid,
) -> AppResult<Vec<(String, String, Uuid, String, Uuid)>> {
    Ok(sqlx::query_as(
        "SELECT y.name, b.name, b.id, b.status, b.fiscal_year_id
           FROM accounting.budgets b
           JOIN accounting.fiscal_years y ON y.company_id = b.company_id AND y.id = b.fiscal_year_id
          WHERE b.company_id = $1 ORDER BY y.start_date, b.name",
    )
    .bind(company_id)
    .fetch_all(conn)
    .await?)
}

async fn dimension_codes(
    conn: &mut PgConnection,
    company_id: Uuid,
) -> AppResult<HashMap<Uuid, String>> {
    Ok(
        sqlx::query_as("SELECT id, code FROM accounting.analytic_dimensions WHERE company_id = $1")
            .bind(company_id)
            .fetch_all(conn)
            .await?
            .into_iter()
            .collect(),
    )
}

/// Locks the budget and checks that it is still a draft: one that was renamed or made while the file
/// was read is not among those locked at the start, and can have been approved since.
async fn still_draft(conn: &mut PgConnection, company_id: Uuid, id: Uuid) -> AppResult<()> {
    let status: Option<String> = sqlx::query_scalar(
        "SELECT status FROM accounting.budgets WHERE company_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(company_id)
    .bind(id)
    .fetch_optional(conn)
    .await?;
    match status.as_deref() {
        Some("draft") => Ok(()),
        _ => Err(AppError::Conflict(
            "a budget of the file was approved or deleted meanwhile: run the import again".into(),
        )),
    }
}

/// Budget lines, keyed by fiscal year, budget, account and analytic accounts.
pub struct BudgetLines;

impl Importable for BudgetLines {
    type Stored = BudgetLine;
    type Change = BudgetLineChange;
    type Context = BudgetContext;

    const KEY: &'static str = "budget_lines";
    const AUDIT_ENTITY: &'static str = "budget";
    const READ: Permission = Permission::AccountingRead;
    const WRITE: Permission = Permission::AccountingWrite;
    const FILE_STEM: &'static str = "budget_lines";
    const COLUMNS: &'static [Column] = &COLUMNS;
    const KEY_COLUMN: &'static str = "fiscal_year";
    const KEY_COLUMNS: &'static [&'static str] = &["fiscal_year", "budget", "account"];
    const OPTIONAL_KEY_COLUMNS: &'static [&'static str] = &["analytics"];
    const REQUIRED_ANY: &'static [&'static [&'static str]] = &[&["year_amount", "period_1"]];

    fn normalize_key(k: String) -> String {
        match key_parts(&k) {
            Some([year, budget, account, analytics]) => key(&year, &budget, &account, &analytics),
            None => k,
        }
    }

    async fn context(
        conn: &mut PgConnection,
        user: &CurrentUser,
        table: &Table,
    ) -> AppResult<BudgetContext> {
        let company = user.company_id;
        let mut known = HashMap::new();
        for (year, name, id, status, fiscal_year) in budgets(&mut *conn, company).await? {
            let named = table.rows.iter().any(|r| {
                r.get_trimmed("budget") == Some(&name)
                    && r.get_trimmed("fiscal_year") == Some(&year)
            });
            if named {
                let periods = periods_of(&mut *conn, company, fiscal_year).await?;
                let draft = status == "draft";
                known.insert((year, name), BudgetOf { id, draft, periods });
            }
        }
        let codes: Vec<&str> = table
            .rows
            .iter()
            .filter_map(|r| r.get_trimmed("account"))
            .collect();
        // Locked, so that they keep their kind until the lines are written.
        let accounts: Vec<(String, Uuid, String, bool)> = sqlx::query_as(
            "SELECT code, id, kind, active FROM accounting.accounts
              WHERE company_id = $1 AND code = ANY($2) ORDER BY id FOR SHARE",
        )
        .bind(company)
        .bind(&codes)
        .fetch_all(&mut *conn)
        .await?;
        let analytics: Vec<(String, String, Uuid, Uuid, bool)> = sqlx::query_as(
            "SELECT d.code, v.code, d.id, v.id, v.active AND d.active
               FROM accounting.analytic_accounts v
               JOIN accounting.analytic_dimensions d ON d.company_id = v.company_id AND d.id = v.dimension_id
              WHERE v.company_id = $1",
        )
        .bind(company)
        .fetch_all(conn)
        .await?;
        Ok(BudgetContext {
            budgets: known,
            accounts: accounts
                .into_iter()
                .map(|(code, id, kind, active)| (code, (id, kind, active)))
                .collect(),
            analytics: analytics
                .into_iter()
                .map(|(d, code, dimension, id, active)| ((d, code), (dimension, id, active)))
                .collect(),
        })
    }

    async fn load(
        conn: &mut PgConnection,
        user: &CurrentUser,
        keys: &[String],
    ) -> AppResult<Vec<(String, BudgetLine)>> {
        let wanted: Vec<[String; 4]> = keys.iter().filter_map(|k| key_parts(k)).collect();
        let (years, names): (Vec<&str>, Vec<&str>) = wanted
            .iter()
            .map(|[year, name, ..]| (year.as_str(), name.as_str()))
            .unzip();
        // The lock on the budget covers its lines, as when they are changed by hand.
        sqlx::query(
            "SELECT b.id FROM accounting.budgets b
               JOIN accounting.fiscal_years y ON y.company_id = b.company_id AND y.id = b.fiscal_year_id
              WHERE b.company_id = $1
                AND (y.name, b.name) IN (SELECT * FROM unnest($2::text[], $3::text[]))
              ORDER BY b.id FOR UPDATE OF b",
        )
        .bind(user.company_id)
        .bind(&years)
        .bind(&names)
        .fetch_all(&mut *conn)
        .await?;
        let dimensions = dimension_codes(&mut *conn, user.company_id).await?;
        let mut found = Vec::new();
        for (year, name, id, ..) in budgets(&mut *conn, user.company_id).await? {
            if !wanted.iter().any(|w| w[0] == year && w[1] == name) {
                continue;
            }
            for line in lines_of(&mut *conn, user.company_id, id, None).await? {
                let analytics = written(&line, &dimensions);
                found.push((key(&year, &name, &line.account_code, &analytics), line));
            }
        }
        let keys: std::collections::HashSet<&String> = keys.iter().collect();
        found.retain(|(k, _)| keys.contains(k));
        Ok(found)
    }

    fn stored_id(stored: &BudgetLine) -> Uuid {
        stored.id
    }

    async fn plan_row(
        _conn: &mut PgConnection,
        _user: &CurrentUser,
        context: &mut BudgetContext,
        key: &str,
        current: Option<&BudgetLine>,
        _row: &Row,
        cells: &mut Cells<'_>,
    ) -> AppResult<BudgetLineChange> {
        let [year, name, account, analytics] = key_parts(key).unwrap_or_default();
        let mut change = BudgetLineChange {
            budget_id: Uuid::nil(),
            key: LineKey {
                account_id: Uuid::nil(),
                analytics: Vec::new(),
            },
            notes: current.map(|c| c.notes.clone()).unwrap_or_default(),
            periods: Vec::new(),
            amounts: current.map(|c| c.amounts.clone()).unwrap_or_default(),
        };
        match context.budgets.get(&(year.clone(), name.clone())) {
            None => cells.error(
                Some("budget"),
                format!("fiscal year {year:?} has no budget {name:?}: add it first"),
            ),
            Some(b) if !b.draft => cells.error(
                Some("budget"),
                format!("budget {name} is approved: take it back to draft first"),
            ),
            Some(b) => {
                change.budget_id = b.id;
                change.periods = b.periods.clone();
            }
        }
        match context.accounts.get(&account) {
            None => cells.error(Some("account"), format!("unknown account {account:?}")),
            Some((_, kind, _)) if kind != "income" && kind != "expense" => cells.error(
                Some("account"),
                format!("account {account} is no income or expense account"),
            ),
            Some((_, _, false)) if current.is_none() => {
                cells.error(Some("account"), format!("account {account} is not active"));
            }
            Some((id, ..)) => change.key.account_id = *id,
        }
        for (dimension, code) in parts(&analytics) {
            let part = joined(vec![(dimension.clone(), code.clone())]);
            let found = code.and_then(|code| context.analytics.get(&(dimension, code)));
            match found {
                None => cells.error(
                    Some("analytics"),
                    format!("no analytic account {part:?}: write dimension=code, as in project=P1, with | between two"),
                ),
                Some((_, _, false)) if current.is_none() => {
                    cells.error(Some("analytics"), format!("{part} is not active"));
                }
                Some((dimension, ..))
                    if change.key.analytics.iter().any(|a| a.0 == *dimension) =>
                {
                    cells.error(
                        Some("analytics"),
                        "at most one analytic account per dimension",
                    );
                }
                Some((dimension, id, _)) => change.key.analytics.push((*dimension, *id)),
            }
        }
        cells.trimmed("notes").apply(&mut change.notes);
        if change.notes.chars().count() > 2000 {
            cells.error(Some("notes"), "at most 2000 characters are allowed");
        }

        let amount = |cells: &mut Cells<'_>, column: &'static str| {
            let value = cells.decimal(column).value()?;
            if let Err(problem) = check_amount(value) {
                cells.error(Some(column), problem);
            }
            Some(value)
        };
        let whole = amount(cells, "year_amount");
        let parts: Vec<Option<Decimal>> = PERIODS.iter().map(|c| amount(cells, c)).collect();
        // Without its budget there is no telling which periods there are.
        if change.periods.is_empty() {
            return Ok(change);
        }
        let count = change.periods.len();
        if let Some(i) = parts.iter().skip(count).position(Option::is_some) {
            cells.error(
                Some(PERIODS[count + i]),
                format!("fiscal year {year} has {count} periods"),
            );
        }
        if parts.iter().any(Option::is_some) {
            change.amounts = parts[..count]
                .iter()
                .map(|p| p.unwrap_or_default())
                .collect();
            let sum: Decimal = change.amounts.iter().sum();
            if whole.is_some_and(|w| w != sum) {
                cells.error(
                    Some("year_amount"),
                    format!(
                        "the periods add up to {}: leave one of the two out",
                        sum.normalize()
                    ),
                );
            }
        } else if let Some(whole) = whole {
            // The same amount keeps the way it was divided.
            if current.is_none_or(|c| c.total != whole) {
                change.amounts = spread(whole, count);
            }
        } else if current.is_none() {
            cells.error(
                Some("year_amount"),
                "give the amount of the year or the amounts per period",
            );
        }
        Ok(change)
    }

    fn unchanged(stored: &BudgetLine, change: &BudgetLineChange) -> bool {
        stored.notes == change.notes && stored.amounts == change.amounts
    }

    async fn create(
        conn: &mut PgConnection,
        user: &CurrentUser,
        id: Uuid,
        change: &BudgetLineChange,
    ) -> AppResult<()> {
        still_draft(&mut *conn, user.company_id, change.budget_id).await?;
        insert_line(
            &mut *conn,
            user.company_id,
            change.budget_id,
            id,
            &change.key,
            &change.notes,
        )
        .await?;
        save_amounts(
            &mut *conn,
            user.company_id,
            id,
            &change.periods,
            &change.amounts,
        )
        .await?;
        lines_changed(conn, user.company_id, change.budget_id).await
    }

    async fn update(
        conn: &mut PgConnection,
        user: &CurrentUser,
        id: Uuid,
        change: &BudgetLineChange,
    ) -> AppResult<()> {
        still_draft(&mut *conn, user.company_id, change.budget_id).await?;
        sqlx::query(
            "UPDATE accounting.budget_lines SET notes = $3, updated_at = now()
              WHERE company_id = $1 AND id = $2",
        )
        .bind(user.company_id)
        .bind(id)
        .bind(&change.notes)
        .execute(&mut *conn)
        .await?;
        save_amounts(
            &mut *conn,
            user.company_id,
            id,
            &change.periods,
            &change.amounts,
        )
        .await?;
        lines_changed(conn, user.company_id, change.budget_id).await
    }

    /// On the budget, as for a line that is changed by hand.
    fn audit_event(id: Uuid, key: &str, change: &BudgetLineChange, created: bool) -> AuditEvent {
        let [_, _, account, analytics] = key_parts(key).unwrap_or_default();
        let data = serde_json::json!({
            "line_id": id, "account_code": account, "analytics": analytics,
            "notes": change.notes, "amounts": change.amounts,
        });
        AuditEvent {
            entity: "budget",
            id: change.budget_id,
            action: if created {
                "line_added"
            } else {
                "line_changed"
            },
            data: match data {
                serde_json::Value::Object(map) => map,
                _ => serde_json::Map::new(),
            },
        }
    }

    /// The lines of every budget, with the amount of the year and of each period.
    async fn export(pool: &PgPool, user: &CurrentUser) -> AppResult<ExportTable> {
        let mut tx = crate::statements::snapshot(pool).await?;
        let dimensions = dimension_codes(&mut tx, user.company_id).await?;
        let mut rows = Vec::new();
        for (year, name, id, ..) in budgets(&mut tx, user.company_id).await? {
            for line in lines_of(&mut tx, user.company_id, id, None).await? {
                let mut row = vec![
                    CellValue::text(&year),
                    CellValue::text(&name),
                    CellValue::text(&line.account_code),
                    CellValue::text(written(&line, &dimensions)),
                    CellValue::text(&line.notes),
                    // The periods can add up to more than one amount may be.
                    match check_amount(line.total) {
                        Ok(()) => CellValue::Number(line.total.normalize()),
                        Err(_) => CellValue::Empty,
                    },
                ];
                row.extend(
                    line.amounts
                        .iter()
                        .map(|a| CellValue::Number(a.normalize())),
                );
                row.resize(COLUMNS.len(), CellValue::Empty);
                rows.push(row);
            }
        }
        Ok(ExportTable::fixed::<Self>(rows))
    }
}

/// The budget lines' handle for the import registry and the background worker.
pub fn budget_lines_import() -> ImportEntity {
    ImportEntity::of::<BudgetLines>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analytic_accounts_are_one_key_in_any_order() {
        let a = key("2027", "First", "6100", "project = P1 | cost_centre=C1");
        assert_eq!(a, key("2027", "First", "6100", "cost_centre=C1|project=P1"));
        assert_eq!(BudgetLines::normalize_key(a.clone()), a);
        assert_eq!(key_parts(&a).unwrap()[3], "cost_centre=C1|project=P1");
        assert_eq!(sorted(" "), "");
    }

    #[test]
    fn a_code_keeps_its_own_signs() {
        let of = |code: &str| joined(vec![("project".into(), Some(code.into()))]);
        assert_ne!(of("P1"), of("P1|"));
        for code in ["P1|", "a=b", r"a\b", r"\|=", "P1"] {
            assert_eq!(
                parts(&of(code)),
                [("project".to_string(), Some(code.to_string()))]
            );
            assert_eq!(sorted(&of(code)), of(code));
        }
        assert_eq!(parts("project"), [("project".to_string(), None)]);
    }

    #[test]
    fn the_columns_of_the_periods_follow_the_others() {
        assert_eq!(COLUMNS[FIXED].name, "period_1");
        assert_eq!(COLUMNS.last().unwrap().name, "period_24");
        assert!(COLUMNS.iter().all(|c| !c.name.is_empty()));
    }
}
