//! The migration that matches the entries reversed before reconciliation existed (ADR 0135).

use sqlx::PgPool;
use tradocraft_api::{run_migrations, MIGRATOR};
use uuid::Uuid;

const BEFORE_RECONCILIATION: i64 = 20270416000001;

/// Books a posted entry of `amount` on the receivable (positive for a debit) against revenue,
/// reversing `reverses` if given.
#[allow(clippy::too_many_arguments)]
async fn entry(
    db: &PgPool,
    company: Uuid,
    user: Uuid,
    journal: Uuid,
    period: Uuid,
    (receivable, revenue): (Uuid, Uuid),
    number: &str,
    amount: i64,
    reverses: Option<Uuid>,
) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO accounting.journal_entries (id, company_id, journal_id, entry_date, created_by, reversed_of)
         VALUES ($1, $2, $3, '2027-01-10', $4, $5)",
    )
    .bind(id)
    .bind(company)
    .bind(journal)
    .bind(user)
    .bind(reverses)
    .execute(db)
    .await
    .unwrap();
    for (no, account, value) in [(1, receivable, amount), (2, revenue, -amount)] {
        sqlx::query(
            "INSERT INTO accounting.journal_lines (id, company_id, entry_id, line_no, account_id, debit, credit)
             VALUES ($1, $2, $3, $4, $5, GREATEST($6, 0), GREATEST(-$6, 0))",
        )
        .bind(Uuid::now_v7())
        .bind(company)
        .bind(id)
        .bind(no)
        .bind(account)
        .bind(value)
        .execute(db)
        .await
        .unwrap();
    }
    sqlx::query(
        "UPDATE accounting.journal_entries
            SET status = 'posted', number = $2, period_id = $3, posted_at = now(), posted_by = created_by
          WHERE id = $1",
    )
    .bind(id)
    .bind(number)
    .bind(period)
    .execute(db)
    .await
    .unwrap();
    id
}

async fn residual(db: &PgPool, entry: Uuid, receivable: Uuid) -> i64 {
    sqlx::query_scalar::<_, rust_decimal::Decimal>(
        "SELECT r.residual FROM accounting.line_residuals r
           JOIN accounting.journal_lines l ON l.id = r.line_id
          WHERE l.entry_id = $1 AND l.account_id = $2",
    )
    .bind(entry)
    .bind(receivable)
    .fetch_one(db)
    .await
    .unwrap()
    .try_into()
    .unwrap()
}

#[sqlx::test(migrations = false)]
async fn a_chain_of_reversals_is_matched_in_pairs(db: PgPool) {
    MIGRATOR.run_to(BEFORE_RECONCILIATION, &db).await.unwrap();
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
    let account = |code: &'static str, kind: &'static str, reconcilable: bool| {
        let db = db.clone();
        async move {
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
            id
        }
    };
    let receivable = account("1100", "asset", true).await;
    let revenue = account("4000", "income", false).await;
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
    let accounts = (receivable, revenue);
    let book = |number: &'static str, amount: i64, reverses: Option<Uuid>| {
        let db = db.clone();
        async move {
            entry(
                &db, company, user, journal, period, accounts, number, amount, reverses,
            )
            .await
        }
    };
    // A, B reversing A, C reversing B (A booked again); and D with its reversal E.
    let a = book("SAL/2027/00001", 100, None).await;
    let b = book("SAL/2027/00002", -100, Some(a)).await;
    let c = book("SAL/2027/00003", 100, Some(b)).await;
    let d = book("SAL/2027/00004", 40, None).await;
    let e = book("SAL/2027/00005", -40, Some(d)).await;

    run_migrations(&db).await.unwrap();

    assert_eq!(residual(&db, a, receivable).await, 0);
    assert_eq!(residual(&db, b, receivable).await, 0);
    // C books the amount again: it is open.
    assert_eq!(residual(&db, c, receivable).await, 100);
    assert_eq!(residual(&db, d, receivable).await, 0);
    assert_eq!(residual(&db, e, receivable).await, 0);
    let reconciliations: i64 =
        sqlx::query_scalar("SELECT count(*) FROM accounting.reconciliations")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(reconciliations, 2);
}
