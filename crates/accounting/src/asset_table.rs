//! The yearly depreciation table (ADR 0145): per asset what it cost and what was depreciated at the
//! start of the periods, what changed in them, and what is left. By the dates of the entries, so
//! that it agrees with the ledger.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::{FromRow, PgConnection};
use tradocraft_core::AppResult;
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub(crate) struct AssetYear {
    pub number: String,
    pub name: String,
    pub category_id: Uuid,
    pub category: String,
    pub asset_account_id: Uuid,
    pub depreciation_account_id: Uuid,
    /// What it cost: at the start, bought, and gone.
    pub cost_opening: Decimal,
    pub cost_added: Decimal,
    pub cost_gone: Decimal,
    /// Depreciated: at the start, in the periods, and gone with the asset.
    pub depreciated_opening: Decimal,
    pub depreciation: Decimal,
    pub depreciated_gone: Decimal,
}

impl AssetYear {
    /// The amounts of the table, left to right.
    pub fn amounts(&self) -> [Decimal; 9] {
        let cost = self.cost_opening + self.cost_added - self.cost_gone;
        let depreciated = self.depreciated_opening + self.depreciation - self.depreciated_gone;
        [
            self.cost_opening,
            self.cost_added,
            self.cost_gone,
            cost,
            self.depreciated_opening,
            self.depreciation,
            self.depreciated_gone,
            depreciated,
            cost - depreciated,
        ]
    }
}

/// The assets with an amount in the periods, by category and number; at most `limit`.
pub(crate) async fn load(
    conn: &mut PgConnection,
    company_id: Uuid,
    from: NaiveDate,
    to: NaiveDate,
    limit: i64,
) -> AppResult<Vec<AssetYear>> {
    Ok(sqlx::query_as(
        "WITH moves AS (
             -- What moved to the account of the asset, each time it was activated, and back when it
             -- went back to draft.
             SELECT o.source_id AS asset_id, e.entry_date AS day,
                    CASE WHEN e.id = o.id THEN t.total ELSE -t.total END AS added,
                    0::numeric AS gone, 0::numeric AS depreciation, 0::numeric AS depreciated_gone
               FROM accounting.journal_entries o
               JOIN accounting.journal_entries e
                 ON e.company_id = o.company_id AND (e.id = o.id OR e.reversed_of = o.id)
               CROSS JOIN LATERAL (SELECT sum(l.debit) AS total FROM accounting.journal_lines l
                                    WHERE l.company_id = o.company_id AND l.entry_id = o.id) t
              WHERE o.company_id = $1 AND o.source_type = 'asset'
                AND o.purpose LIKE 'acquisition %'
             UNION ALL
             -- An asset without such an entry was on its account from the start, or since an earlier
             -- entry was taken back.
             SELECT a.id, GREATEST(a.start_date, (
                        SELECT max(e.entry_date) FROM accounting.journal_entries o
                          JOIN accounting.journal_entries e
                            ON e.company_id = o.company_id AND e.reversed_of = o.id
                         WHERE o.company_id = a.company_id AND o.source_type = 'asset'
                           AND o.source_id = a.id AND o.purpose LIKE 'acquisition %')),
                    a.value, 0, 0, 0
               FROM accounting.assets a
              WHERE a.company_id = $1 AND a.status <> 'draft' AND a.acquisition_entry_id IS NULL
             UNION ALL
             SELECT id, prior_until, 0, 0, prior_depreciation, 0 FROM accounting.assets
              WHERE company_id = $1 AND status <> 'draft' AND prior_until IS NOT NULL
             UNION ALL
             SELECT x.asset_id, e.entry_date, 0, 0, m.sign * x.amount, 0
               FROM accounting.asset_depreciations x
               CROSS JOIN LATERAL (VALUES (x.entry_id, 1), (x.undone_entry_id, -1)) m (entry_id, sign)
               JOIN accounting.journal_entries e ON e.company_id = x.company_id AND e.id = m.entry_id
              WHERE x.company_id = $1
             UNION ALL
             SELECT d.asset_id, e.entry_date, 0, m.sign * d.value, 0, m.sign * d.depreciated
               FROM accounting.asset_disposals d
               CROSS JOIN LATERAL (VALUES (d.entry_id, 1), (d.undone_entry_id, -1)) m (entry_id, sign)
               JOIN accounting.journal_entries e ON e.company_id = d.company_id AND e.id = m.entry_id
              WHERE d.company_id = $1 AND d.asset_id IS NOT NULL
         ), sums AS (
             SELECT asset_id,
                    COALESCE(sum(added - gone) FILTER (WHERE day < $2), 0) AS cost_opening,
                    COALESCE(sum(added) FILTER (WHERE day >= $2), 0) AS cost_added,
                    COALESCE(sum(gone) FILTER (WHERE day >= $2), 0) AS cost_gone,
                    COALESCE(sum(depreciation - depreciated_gone) FILTER (WHERE day < $2), 0)
                        AS depreciated_opening,
                    COALESCE(sum(depreciation) FILTER (WHERE day >= $2), 0) AS depreciation,
                    COALESCE(sum(depreciated_gone) FILTER (WHERE day >= $2), 0) AS depreciated_gone
               FROM moves WHERE day <= $3 GROUP BY asset_id
         )
         SELECT a.number, a.name, a.category_id, c.name AS category, a.asset_account_id,
                a.depreciation_account_id, s.cost_opening, s.cost_added, s.cost_gone,
                s.depreciated_opening, s.depreciation, s.depreciated_gone
           FROM sums s
           JOIN accounting.assets a ON a.company_id = $1 AND a.id = s.asset_id
           JOIN accounting.asset_categories c ON c.company_id = a.company_id AND c.id = a.category_id
          WHERE (s.cost_opening <> 0 OR s.cost_added <> 0 OR s.cost_gone <> 0
                 OR s.depreciated_opening <> 0 OR s.depreciation <> 0 OR s.depreciated_gone <> 0)
          ORDER BY c.name, a.number LIMIT $4",
    )
    .bind(company_id)
    .bind(from)
    .bind(to)
    .bind(limit)
    .fetch_all(conn)
    .await?)
}

/// The accounts of the assets and their categories whose balance at the end of a day is not what the
/// assets add up to: (code and name, by the assets, in the ledger), debit less credit.
pub(crate) async fn differences(
    conn: &mut PgConnection,
    company_id: Uuid,
    assets: &[AssetYear],
    to: NaiveDate,
) -> AppResult<Vec<(String, Decimal, Decimal)>> {
    let mut expected: std::collections::HashMap<Uuid, Decimal> = Default::default();
    for a in assets {
        let amounts = a.amounts();
        *expected.entry(a.asset_account_id).or_default() += amounts[3];
        *expected.entry(a.depreciation_account_id).or_default() -= amounts[7];
    }
    // Also the accounts without an asset in the table: something can be booked on them.
    let rows: Vec<(Uuid, String, Decimal)> = sqlx::query_as(
        "SELECT a.id, a.code || ' ' || a.name, COALESCE(sum(b.debit - b.credit), 0)
           FROM accounting.accounts a
           LEFT JOIN (accounting.account_balances b
                      JOIN accounting.fiscal_periods p
                        ON p.company_id = b.company_id AND p.id = b.period_id AND p.end_date <= $2)
             ON b.company_id = a.company_id AND b.account_id = a.id
          WHERE a.company_id = $1 AND a.id IN (
                SELECT asset_account_id FROM accounting.assets WHERE company_id = $1
                UNION SELECT depreciation_account_id FROM accounting.assets WHERE company_id = $1
                UNION SELECT asset_account_id FROM accounting.asset_categories WHERE company_id = $1
                UNION SELECT depreciation_account_id FROM accounting.asset_categories
                       WHERE company_id = $1)
          GROUP BY a.id, a.code, a.name ORDER BY a.code",
    )
    .bind(company_id)
    .bind(to)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, name, ledger)| {
            let register = expected.get(&id).copied().unwrap_or_default();
            (name, register, ledger)
        })
        .filter(|(_, register, ledger)| register != ledger)
        .collect())
}
