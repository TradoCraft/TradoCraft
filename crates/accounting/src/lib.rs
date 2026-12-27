//! General ledger (ADR 0123, phases L1 and L2): the chart of accounts, fiscal years and periods,
//! journals, double-entry journal entries with analytic dimensions, the balance projections, and
//! the account and tax mappings that automatic posting uses.
//!
//! The crate owns the `accounting` schema and reads no other module's tables. Modules with
//! documents post through [`posting::post_entry`] in their own transaction, so a document and
//! its entry commit together or not at all.

pub mod accounts;
pub mod analytics;
mod asset_table;
pub mod assets;
pub mod balances;
pub mod belgian_vat;
pub mod budget_import;
pub mod budget_report;
pub mod budgets;
pub mod depreciation;
pub mod disposals;
pub mod entries;
/// Files for Intervat, the Belgian VAT portal.
pub mod intervat;
pub mod journals;
pub mod layouts;
pub mod mappings;
pub mod periods;
pub mod posting;
pub mod reconcile;
pub mod report_export;
pub mod revaluation;
pub mod scheduled;
pub mod setup;
pub mod statements;
pub mod tags;
pub mod vat_details;
pub mod vat_report;
pub mod year_end;

use tradocraft_core::AppState;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

pub use mappings::{account_for, posting_active, tax_for, ProductRef, TaxMapping};
pub use posting::{journal_of_kind, post_entry, JournalEntry, LineInput, NewEntry, Source};
pub use reconcile::{reconcile, Reconciliation};
pub use vat_details::{record_vat, take_vat_back, VatDetail};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(accounts::list_accounts, accounts::create_account))
        .routes(routes!(accounts::get_account, accounts::update_account))
        .routes(routes!(balances::account_ledger))
        .routes(routes!(journals::list_journals, journals::create_journal))
        .routes(routes!(journals::update_journal))
        .routes(routes!(periods::list_years, periods::create_year))
        .routes(routes!(year_end::preview_year_close))
        .routes(routes!(year_end::close_year))
        .routes(routes!(year_end::reopen_year))
        .routes(routes!(year_end::lock_year))
        .routes(routes!(periods::close_period))
        .routes(routes!(periods::reopen_period))
        .routes(routes!(periods::lock_period))
        .routes(routes!(periods::get_settings, periods::put_settings))
        .routes(routes!(
            analytics::list_dimensions,
            analytics::create_dimension
        ))
        .routes(routes!(analytics::update_dimension))
        .routes(routes!(
            analytics::list_analytic_accounts,
            analytics::create_analytic_account
        ))
        .routes(routes!(analytics::update_analytic_account))
        .routes(routes!(
            analytics::list_requirements,
            analytics::create_requirement
        ))
        .routes(routes!(analytics::delete_requirement))
        .routes(routes!(entries::list_entries, entries::create_entry))
        .routes(routes!(
            entries::get_entry,
            entries::update_entry,
            entries::delete_entry
        ))
        .routes(routes!(entries::post_entry))
        .routes(routes!(entries::reverse_entry))
        .routes(routes!(balances::trial_balance))
        .routes(routes!(balances::analytic_balance))
        .routes(routes!(statements::financial_statement))
        .routes(routes!(vat_report::vat_report))
        .routes(routes!(vat_report::vat_report_lines))
        .routes(routes!(belgian_vat::belgian_vat_return))
        .routes(routes!(belgian_vat::belgian_vat_return_lines))
        .routes(routes!(intervat::belgian_vat_return_intervat))
        .routes(routes!(report_export::export_financial_report))
        .routes(routes!(
            layouts::list_report_layouts,
            layouts::create_report_layout
        ))
        .routes(routes!(
            layouts::update_report_layout,
            layouts::delete_report_layout
        ))
        .routes(routes!(balances::integrity))
        .routes(routes!(balances::rebuild_route))
        .routes(routes!(mappings::list_roles))
        .routes(routes!(mappings::list_mappings, mappings::create_mapping))
        .routes(routes!(mappings::update_mapping, mappings::delete_mapping))
        .routes(routes!(
            mappings::list_tax_mappings,
            mappings::create_tax_mapping
        ))
        .routes(routes!(
            mappings::update_tax_mapping,
            mappings::delete_tax_mapping
        ))
        .routes(routes!(setup::setup))
        .routes(routes!(
            reconcile::list_reconciliations,
            reconcile::create_reconciliation
        ))
        .routes(routes!(reconcile::delete_reconciliation))
        .routes(routes!(
            revaluation::list_revaluations,
            revaluation::create_revaluation
        ))
        .routes(routes!(revaluation::preview_revaluation))
        .routes(routes!(revaluation::undo_revaluation))
        .routes(routes!(
            assets::list_asset_categories,
            assets::create_asset_category
        ))
        .routes(routes!(
            assets::update_asset_category,
            assets::delete_asset_category
        ))
        .routes(routes!(assets::list_assets, assets::create_asset))
        .routes(routes!(
            assets::get_asset,
            assets::update_asset,
            assets::delete_asset
        ))
        .routes(routes!(assets::activate_asset))
        .routes(routes!(assets::asset_to_draft))
        .routes(routes!(assets::undo_asset_depreciation))
        .routes(routes!(
            disposals::preview_asset_disposal,
            disposals::dispose_asset
        ))
        .routes(routes!(disposals::undo_asset_disposal))
        .routes(routes!(
            assets::preview_depreciation,
            assets::post_depreciation
        ))
        .routes(routes!(budgets::list_budgets, budgets::create_budget))
        .routes(routes!(
            budgets::get_budget,
            budgets::update_budget,
            budgets::delete_budget
        ))
        .routes(routes!(budgets::approve_budget))
        .routes(routes!(budgets::budget_to_draft))
        .routes(routes!(budgets::create_budget_line))
        .routes(routes!(
            budgets::update_budget_line,
            budgets::delete_budget_line
        ))
        .routes(routes!(budget_report::budget_report))
}
