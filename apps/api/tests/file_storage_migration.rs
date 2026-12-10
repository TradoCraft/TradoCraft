use sqlx::PgPool;
use tradocraft_api::{run_migrations, MIGRATOR};
use uuid::Uuid;

const BEFORE_FILE_STORAGE: i64 = 20270219000002;
const FILE_STORAGE: i64 = 20270220000001;

async fn company(db: &PgPool) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO core.companies (id, name) VALUES ($1, 'Legacy company')")
        .bind(id)
        .execute(db)
        .await
        .unwrap();
    id
}

async fn completed_import(db: &PgPool, company_id: Uuid) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO core.import_jobs
             (id, company_id, entity, filename, format, dry_run, status, created_count)
         VALUES ($1, $2, 'customers', 'customers.csv', 'csv', false, 'done', 3)",
    )
    .bind(id)
    .bind(company_id)
    .execute(db)
    .await
    .unwrap();
    id
}

async fn cutover_applied(db: &PgPool) -> bool {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM _sqlx_migrations WHERE version = $1 AND success)",
    )
    .bind(FILE_STORAGE)
    .fetch_one(db)
    .await
    .unwrap()
}

#[sqlx::test(migrations = false)]
async fn legacy_fileless_refusal_blocks_the_cutover(db: PgPool) {
    MIGRATOR.run_to(BEFORE_FILE_STORAGE, &db).await.unwrap();
    let company_id = company(&db).await;
    let customer_id = Uuid::now_v7();
    sqlx::query("INSERT INTO crm.customers (id, code, name) VALUES ($1, 'C1', 'Test customer')")
        .bind(customer_id)
        .execute(&db)
        .await
        .unwrap();
    let job_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO field.jobs (id, company_id, number, title, customer_id)
         VALUES ($1, $2, 'J1', 'Maintenance', $3)",
    )
    .bind(job_id)
    .bind(company_id)
    .bind(customer_id)
    .execute(&db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO field.job_signatures (job_id, declined, decline_reason, signed_at)
         VALUES ($1, true, 'Declined to sign', TIMESTAMPTZ '2026-12-01 10:00:00+00')",
    )
    .bind(job_id)
    .execute(&db)
    .await
    .unwrap();

    let error = run_migrations(&db).await.unwrap_err().to_string();

    assert!(error.contains("field.job_signatures"), "{error}");
    assert!(!cutover_applied(&db).await);
    let (reason, signed_at_unchanged): (String, bool) = sqlx::query_as(
        "SELECT decline_reason, signed_at = TIMESTAMPTZ '2026-12-01 10:00:00+00'
         FROM field.job_signatures WHERE job_id = $1 AND declined AND file_id IS NULL",
    )
    .bind(job_id)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(reason, "Declined to sign");
    assert!(signed_at_unchanged);
}

#[sqlx::test(migrations = false)]
async fn legacy_fileless_import_history_blocks_the_cutover(db: PgPool) {
    MIGRATOR.run_to(BEFORE_FILE_STORAGE, &db).await.unwrap();
    let job_id = completed_import(&db, company(&db).await).await;

    let error = run_migrations(&db).await.unwrap_err().to_string();

    assert!(error.contains("core.import_jobs"), "{error}");
    assert!(!cutover_applied(&db).await);
    let created_count: i32 = sqlx::query_scalar(
        "SELECT created_count FROM core.import_jobs
         WHERE id = $1 AND status = 'done' AND file_id IS NULL",
    )
    .bind(job_id)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(created_count, 3);
}

#[sqlx::test(migrations = false)]
async fn empty_legacy_database_can_cross_the_cutover_and_restart(db: PgPool) {
    MIGRATOR.run_to(BEFORE_FILE_STORAGE, &db).await.unwrap();
    let company_id = company(&db).await;

    run_migrations(&db).await.unwrap();
    assert!(cutover_applied(&db).await);

    completed_import(&db, company_id).await;
    run_migrations(&db).await.unwrap();
}
