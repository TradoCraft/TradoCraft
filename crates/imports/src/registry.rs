//! The entities that can be imported. A new entity is one `Importable` implementation in its own
//! crate and one line here; the admin screen and the jobs pick it up from this list.

use tradocraft_core::import::ImportEntity;

/// Every importable entity.
pub fn entities() -> Vec<ImportEntity> {
    vec![
        tradocraft_crm::customers_import(),
        tradocraft_products::products_import(),
        tradocraft_products::zone_prices_import(),
        tradocraft_products::price_list_items_import(),
        tradocraft_crm::contacts::contacts_import(),
        tradocraft_purchasing::suppliers::suppliers_import(),
        tradocraft_purchasing::catalogue_import::supplier_products_import(),
        tradocraft_purchasing::catalogue_import::supplier_prices_import(),
        tradocraft_inventory::opening_balances::opening_balances_import(),
        tradocraft_inventory::opening_balances::lot_opening_balances_import(),
        tradocraft_inventory::serial_opening_balances::serial_opening_balances_import(),
        tradocraft_inventory::exchange_rates::exchange_rates_import(),
        tradocraft_sales::order_import::open_sales_orders_import(),
        tradocraft_sales::quotation_import::open_quotations_import(),
        tradocraft_helpdesk::ticket_import::open_helpdesk_tickets_import(),
        tradocraft_accounting::budget_import::budget_lines_import(),
    ]
}

/// The entity with this key.
pub fn entity(key: &str) -> Option<ImportEntity> {
    entities().into_iter().find(|e| e.describe().key == key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_registry_lists_the_entities_and_finds_them_by_key() {
        let keys: Vec<String> = entities()
            .iter()
            .map(|e| e.describe().key.clone())
            .collect();
        assert_eq!(
            keys,
            [
                "customers",
                "products",
                "zone_prices",
                "price_list_items",
                "contacts",
                "suppliers",
                "supplier_products",
                "supplier_prices",
                "stock_opening_balances",
                "lot_opening_balances",
                "serial_opening_balances",
                "exchange_rates",
                "open_sales_orders",
                "open_quotations",
                "open_helpdesk_tickets",
                "budget_lines"
            ]
        );
        assert_eq!(
            entity("products").map(|e| e.describe().key_columns.clone()),
            Some(vec!["code".to_string()])
        );
        assert_eq!(
            entity("zone_prices").map(|e| e.describe().key_columns.clone()),
            Some(vec![
                "product_code".to_string(),
                "zone".to_string(),
                "valid_from".to_string()
            ])
        );
        let items = entity("price_list_items").unwrap();
        assert_eq!(items.describe().key_column, "price_list");
        assert!(items.header().contains(&"group_title_*".to_string()));
        assert!(entity("nope").is_none());
    }

    #[test]
    fn no_column_of_an_entity_can_be_taken_for_a_custom_field() {
        // `cf_<key>` is the column of a custom field (ADR 0118): an entity's own column or family
        // with that prefix would be shadowed by it.
        for e in entities() {
            for column in &e.describe().columns {
                assert!(
                    !column.name.starts_with("cf_"),
                    "{}: {}",
                    e.describe().key,
                    column.name
                );
                assert!(
                    !tradocraft_core::custom_fields::COLUMN_PREFIX.starts_with(column.name),
                    "{}: {}",
                    e.describe().key,
                    column.name
                );
            }
            // Only the entities with custom fields accept the column.
            let fields = e.fields();
            let known: Vec<&str> = fields.iter().map(String::as_str).collect();
            assert_eq!(
                tradocraft_core::import::is_known_field(&known, "cf_service_region"),
                e.describe().custom_fields.is_some(),
                "{}",
                e.describe().key
            );
        }
        assert_eq!(
            entities().iter().filter(|e| e.has_custom_fields()).count(),
            4
        );
        assert!(entity("").is_none());
    }
}
