//! The portal server's database role: what the staff API grants it, and nothing more (ADR 0050).

mod common;

use common::{as_portal_role, PORTAL_ROLE};
use sqlx::PgPool;
use tradocraft_core::portal_role::{apply_if_present, rights_of_current_role, Outcome, Rights};

/// Whether the portal role can run `sql`; any other database error fails the test.
async fn allowed(portal: &PgPool, sql: &'static str) -> bool {
    match sqlx::query(sql).execute(portal).await {
        Ok(_) => true,
        Err(sqlx::Error::Database(e)) if e.code().as_deref() == Some("42501") => false,
        Err(e) => panic!("{sql}: {e}"),
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_portal_role_reaches_portal_data_and_no_staff_data(db: PgPool) {
    let portal = as_portal_role(&db).await;

    assert!(allowed(&portal, "SELECT 1 FROM portal.sessions LIMIT 1").await);
    assert!(allowed(&portal, "SELECT 1 FROM helpdesk.tickets LIMIT 1").await);
    assert!(allowed(&portal, "SELECT 1 FROM kb.entries LIMIT 1").await);

    for sql in [
        "SELECT 1 FROM finance.customer_documents LIMIT 1",
        "SELECT 1 FROM purchasing.purchase_orders LIMIT 1",
        "SELECT 1 FROM pricing.price_lists LIMIT 1",
        "SELECT 1 FROM core.identity_providers LIMIT 1",
        "SELECT customer_id FROM sales.quotations LIMIT 1",
        "SELECT 1 FROM sales.quotation_lines LIMIT 1",
        "SELECT 1 FROM crm.opportunities LIMIT 1",
        "SELECT body FROM core.mail_outbox",
        "UPDATE core.mail_outbox SET to_address = to_address",
        "UPDATE crm.contacts SET customer_id = customer_id",
        "UPDATE kb.entries SET visibility = visibility",
        "DELETE FROM helpdesk.tickets",
        "UPDATE helpdesk.checklist_templates SET name = name",
        "DELETE FROM audit.events",
        "UPDATE audit.events SET action = action",
        "TRUNCATE portal.sessions",
        "CREATE TABLE portal.extra (id int)",
    ] {
        assert!(
            !allowed(&portal, sql).await,
            "the portal role may not: {sql}"
        );
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn granting_again_takes_away_what_was_added_by_hand(db: PgPool) {
    let portal = as_portal_role(&db).await;
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "GRANT USAGE ON SCHEMA finance TO {PORTAL_ROLE};
         GRANT SELECT ON finance.customer_documents TO {PORTAL_ROLE}"
    )))
    .execute(&db)
    .await
    .unwrap();
    assert!(allowed(&portal, "SELECT 1 FROM finance.customer_documents LIMIT 1").await);

    assert_eq!(
        apply_if_present(&db, PORTAL_ROLE).await.unwrap(),
        Outcome::Granted
    );
    assert!(!allowed(&portal, "SELECT 1 FROM finance.customer_documents LIMIT 1").await);
    assert!(allowed(&portal, "SELECT 1 FROM portal.sessions LIMIT 1").await);
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_portal_server_knows_which_rights_it_signed_in_with(db: PgPool) {
    assert_eq!(rights_of_current_role(&db).await.unwrap(), Rights::Full);
    let portal = as_portal_role(&db).await;
    assert_eq!(
        rights_of_current_role(&portal).await.unwrap(),
        Rights::Granted
    );

    // A role nobody granted anything: the server refuses to start with it.
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "REVOKE ALL ON ALL TABLES IN SCHEMA portal FROM {PORTAL_ROLE}"
    )))
    .execute(&db)
    .await
    .unwrap();
    assert_eq!(
        rights_of_current_role(&portal).await.unwrap(),
        Rights::Missing {
            role: PORTAL_ROLE.into()
        }
    );

    // A brand-new role cannot even look into the schema; it gets the same answer.
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "REVOKE ALL ON SCHEMA portal FROM {PORTAL_ROLE}"
    )))
    .execute(&db)
    .await
    .unwrap();
    assert_eq!(
        rights_of_current_role(&portal).await.unwrap(),
        Rights::Missing {
            role: PORTAL_ROLE.into()
        }
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn nothing_is_granted_to_a_role_that_does_not_exist(db: PgPool) {
    assert_eq!(
        apply_if_present(&db, "tradocraft_portal_absent")
            .await
            .unwrap(),
        Outcome::NoSuchRole
    );
}
