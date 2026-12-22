//! The migrations that match what was posted before reconciliation existed (ADR 0135).

use sqlx::PgPool;
use tradocraft_api::{run_migrations, MIGRATOR};
use uuid::Uuid;

const BEFORE_RECONCILIATION: i64 = 20270416000001;
const BEFORE_PAYMENT_STATE: i64 = 20270416000002;

/// A company with a receivable (reconcilable), a revenue account, a journal and an open period.
struct Ledger {
    db: PgPool,
    company: Uuid,
    user: Uuid,
    journal: Uuid,
    period: Uuid,
    receivable: Uuid,
    revenue: Uuid,
}

impl Ledger {
    async fn new(db: PgPool, migrated_to: i64) -> Ledger {
        MIGRATOR.run_to(migrated_to, &db).await.unwrap();
        let company = Uuid::now_v7();
        sqlx::query("INSERT INTO core.companies (id, name) VALUES ($1, 'Company')")
            .bind(company)
            .execute(&db)
            .await
            .unwrap();
        let user = Uuid::now_v7();
        sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, $2, 'User')")
            .bind(user)
            .bind(format!("{user}@example.test"))
            .execute(&db)
            .await
            .unwrap();
        let mut accounts = Vec::new();
        for (code, kind, reconcilable) in [("1100", "asset", true), ("4000", "income", false)] {
            let id = Uuid::now_v7();
            sqlx::query(
                "INSERT INTO accounting.accounts (id, company_id, code, name, kind, reconcilable)
                 VALUES ($1, $2, $3, $3, $4, $5)",
            )
            .bind(id)
            .bind(company)
            .bind(code)
            .bind(kind)
            .bind(reconcilable)
            .execute(&db)
            .await
            .unwrap();
            accounts.push(id);
        }
        let journal = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO accounting.journals (id, company_id, code, name, kind)
             VALUES ($1, $2, 'SAL', 'Sales', 'sales')",
        )
        .bind(journal)
        .bind(company)
        .execute(&db)
        .await
        .unwrap();
        let year = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO accounting.fiscal_years (id, company_id, name, start_date, end_date)
             VALUES ($1, $2, '2027', '2027-01-01', '2027-12-31')",
        )
        .bind(year)
        .bind(company)
        .execute(&db)
        .await
        .unwrap();
        let period = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO accounting.fiscal_periods (id, company_id, fiscal_year_id, number, start_date, end_date)
             VALUES ($1, $2, $3, 1, '2027-01-01', '2027-01-31')",
        )
        .bind(period)
        .bind(company)
        .bind(year)
        .execute(&db)
        .await
        .unwrap();
        Ledger {
            db,
            company,
            user,
            journal,
            period,
            receivable: accounts[0],
            revenue: accounts[1],
        }
    }

    /// Books a posted entry of `amount` on the receivable (positive for a debit, with a partner)
    /// against revenue, reversing `reverses` or for `source` (kind, id, purpose) if given.
    async fn book(
        &self,
        number: &str,
        amount: i64,
        reverses: Option<Uuid>,
        source: Option<(&str, Uuid, &str)>,
    ) -> Uuid {
        let id = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO accounting.journal_entries
                 (id, company_id, journal_id, entry_date, created_by, reversed_of, source_type,
                  source_id, purpose)
             VALUES ($1, $2, $3, '2027-01-10', $4, $5, $6, $7, COALESCE($8, ''))",
        )
        .bind(id)
        .bind(self.company)
        .bind(self.journal)
        .bind(self.user)
        .bind(reverses)
        .bind(source.map(|s| s.0))
        .bind(source.map(|s| s.1))
        .bind(source.map(|s| s.2))
        .execute(&self.db)
        .await
        .unwrap();
        for (no, account, value) in [(1, self.receivable, amount), (2, self.revenue, -amount)] {
            sqlx::query(
                "INSERT INTO accounting.journal_lines
                     (id, company_id, entry_id, line_no, account_id, debit, credit, partner_type,
                      partner_id)
                 VALUES ($1, $2, $3, $4, $5, GREATEST($6, 0), GREATEST(-$6, 0),
                         CASE WHEN $4 = 1 THEN 'supplier' END, CASE WHEN $4 = 1 THEN $2 END)",
            )
            .bind(Uuid::now_v7())
            .bind(self.company)
            .bind(id)
            .bind(no)
            .bind(account)
            .bind(value)
            .execute(&self.db)
            .await
            .unwrap();
        }
        sqlx::query(
            "UPDATE accounting.journal_entries
                SET status = 'posted', number = $2, period_id = $3, posted_at = now(),
                    posted_by = created_by
              WHERE id = $1",
        )
        .bind(id)
        .bind(number)
        .bind(self.period)
        .execute(&self.db)
        .await
        .unwrap();
        id
    }

    /// What the entry's receivable line leaves open.
    async fn residual(&self, entry: Uuid) -> i64 {
        sqlx::query_scalar::<_, rust_decimal::Decimal>(
            "SELECT r.residual FROM accounting.line_residuals r
               JOIN accounting.journal_lines l ON l.id = r.line_id
              WHERE l.entry_id = $1 AND l.account_id = $2",
        )
        .bind(entry)
        .bind(self.receivable)
        .fetch_one(&self.db)
        .await
        .unwrap()
        .try_into()
        .unwrap()
    }

    async fn reconciliations(&self) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM accounting.reconciliations")
            .fetch_one(&self.db)
            .await
            .unwrap()
    }
}

#[sqlx::test(migrations = false)]
async fn a_chain_of_reversals_is_matched_in_pairs(db: PgPool) {
    let l = Ledger::new(db, BEFORE_RECONCILIATION).await;
    // A, B reversing A, C reversing B (A booked again); and D with its reversal E.
    let a = l.book("SAL/2027/00001", 100, None, None).await;
    let b = l.book("SAL/2027/00002", -100, Some(a), None).await;
    let c = l.book("SAL/2027/00003", 100, Some(b), None).await;
    let d = l.book("SAL/2027/00004", 40, None, None).await;
    let e = l.book("SAL/2027/00005", -40, Some(d), None).await;

    run_migrations(&l.db).await.unwrap();

    assert_eq!(l.residual(a).await, 0);
    assert_eq!(l.residual(b).await, 0);
    // C books the amount again: it is open.
    assert_eq!(l.residual(c).await, 100);
    assert_eq!(l.residual(d).await, 0);
    assert_eq!(l.residual(e).await, 0);
    assert_eq!(l.reconciliations().await, 2);
}

#[sqlx::test(migrations = false)]
async fn a_withdrawn_approval_is_matched_with_its_withdrawal(db: PgPool) {
    let l = Ledger::new(db, BEFORE_PAYMENT_STATE).await;
    let invoice = Uuid::now_v7();
    let source = |purpose: &'static str| Some(("supplier_invoice", invoice, purpose));
    let first = l
        .book("PUR/2027/00001", -121, None, source("approval 1"))
        .await;
    let withdrawal = l
        .book("PUR/2027/00002", 121, None, source("withdrawal 1"))
        .await;
    let second = l
        .book("PUR/2027/00003", -121, None, source("approval 2"))
        .await;

    run_migrations(&l.db).await.unwrap();

    assert_eq!(l.residual(first).await, 0);
    assert_eq!(l.residual(withdrawal).await, 0);
    // The approval that stands is still to be paid.
    assert_eq!(l.residual(second).await, -121);
    assert_eq!(l.reconciliations().await, 1);
    let (total, open): (rust_decimal::Decimal, rust_decimal::Decimal) = sqlx::query_as(
        "SELECT total, open FROM accounting.source_balances
          WHERE source_type = 'supplier_invoice' AND source_id = $1",
    )
    .bind(invoice)
    .fetch_one(&l.db)
    .await
    .unwrap();
    assert_eq!(
        (i64::try_from(total).unwrap(), i64::try_from(open).unwrap()),
        (-121, -121)
    );
}
