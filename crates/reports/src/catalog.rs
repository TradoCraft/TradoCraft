//! The object catalog: the only place where report object and field names turn into SQL.
//!
//! A report definition names objects and fields as strings. Those strings are looked up here;
//! anything that is not in the catalog is rejected, and nothing a client sends is ever pasted
//! into a query. Values are always bound parameters.

use serde::{Deserialize, Serialize};
use tradocraft_core::Permission;
use utoipa::ToSchema;

/// The type of a report field, which decides the operators and summaries it allows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReportFieldType {
    Text,
    Number,
    Date,
    Datetime,
    Bool,
}

/// One field of a catalog object, with the SQL it stands for.
#[derive(Debug)]
pub struct Field {
    /// Name inside the object, e.g. `total`. In a definition it is written `quotation.total`.
    pub name: &'static str,
    pub label: &'static str,
    pub ty: ReportFieldType,
    /// SQL expression over the object's alias. Numbers are cast to `numeric`.
    pub sql: &'static str,
    /// The row counter: it can only be counted.
    pub count_only: bool,
    pub permission: Option<Permission>,
    /// A unit column that must have one value within any numeric summary.
    pub unit_sql: Option<&'static str>,
}

const fn field(
    name: &'static str,
    label: &'static str,
    ty: ReportFieldType,
    sql: &'static str,
) -> Field {
    Field {
        name,
        label,
        ty,
        sql,
        count_only: false,
        permission: None,
        unit_sql: None,
    }
}

const fn records(sql: &'static str) -> Field {
    Field {
        name: "records",
        label: "Number of records",
        ty: ReportFieldType::Text,
        sql,
        count_only: true,
        permission: None,
        unit_sql: None,
    }
}

/// A catalog object: a table (with its alias) that reports can read.
#[derive(Debug)]
pub struct Object {
    pub name: &'static str,
    pub label: &'static str,
    /// SQL alias used for the object's table.
    pub alias: &'static str,
    /// What a user needs to read this object in a report.
    pub permission: Permission,
    pub fields: &'static [Field],
}

use ReportFieldType::{Bool, Date, Datetime, Number, Text};

const CUSTOMER_FIELDS: &[Field] = &[
    records("c.id"),
    field("code", "Code", Text, "c.code"),
    field("name", "Name", Text, "c.name"),
    field("vat_number", "VAT number", Text, "c.vat_number"),
    field("email", "E-mail", Text, "c.email"),
    field("phone", "Phone", Text, "c.phone"),
    field("street", "Street", Text, "c.street"),
    field("postal_code", "Postal code", Text, "c.postal_code"),
    field("city", "City", Text, "c.city"),
    field("country_code", "Country", Text, "c.country_code::text"),
    field("language", "Language", Text, "c.language::text"),
    field("active", "Active", Bool, "c.active"),
    field("blocked", "Blocked", Bool, "c.blocked"),
    field("blocked_reason", "Blocked reason", Text, "c.blocked_reason"),
    field("website", "Website", Text, "c.website"),
    field("mobile", "Mobile", Text, "c.mobile"),
    field("fax", "Fax", Text, "c.fax"),
    field("peppol_id", "Peppol address", Text, "c.peppol_id"),
    field(
        "invoice_reference",
        "Invoice reference",
        Text,
        "c.invoice_reference",
    ),
    field(
        "delivery_street",
        "Delivery street",
        Text,
        "c.delivery_street",
    ),
    field(
        "delivery_postal_code",
        "Delivery postal code",
        Text,
        "c.delivery_postal_code",
    ),
    field("delivery_city", "Delivery city", Text, "c.delivery_city"),
    field(
        "delivery_country_code",
        "Delivery country",
        Text,
        "c.delivery_country_code::text",
    ),
    field("created_at", "Created", Datetime, "c.created_at"),
    field(
        "discount_percent",
        "General discount %",
        Number,
        "ct.discount_percent::numeric",
    ),
    field(
        "payment_terms_days",
        "Payment terms (days)",
        Number,
        "ct.payment_terms_days::numeric",
    ),
];

const QUOTATION_FIELDS: &[Field] = &[
    records("q.id"),
    field("number", "Number", Text, "q.number"),
    field("revision", "Revision", Number, "q.revision::numeric"),
    field("status", "Status", Text, "q.status"),
    field("customer_name", "Customer", Text, "q.customer_name"),
    field(
        "customer_country_code",
        "Customer country",
        Text,
        "q.customer_country_code::text",
    ),
    field("currency", "Currency", Text, "q.currency::text"),
    field("quote_date", "Quote date", Date, "q.quote_date"),
    field("valid_until", "Valid until", Date, "q.valid_until"),
    amount("subtotal", "Subtotal", "q.subtotal", "q.currency"),
    amount("vat_total", "VAT", "q.vat_total", "q.currency"),
    amount("total", "Total", "q.total", "q.currency"),
    field("created_at", "Created", Datetime, "q.created_at"),
    field("sent_at", "Sent", Datetime, "q.sent_at"),
];

const ORDER_FIELDS: &[Field] = &[
    records("o.id"),
    field("number", "Number", Text, "o.number"),
    field("status", "Status", Text, "o.status"),
    field("customer_name", "Customer", Text, "o.customer_name"),
    field(
        "customer_reference",
        "Customer reference",
        Text,
        "o.customer_reference",
    ),
    field("currency", "Currency", Text, "o.currency::text"),
    field("order_date", "Order date", Date, "o.order_date"),
    amount("subtotal", "Subtotal", "o.subtotal", "o.currency"),
    amount("vat_total", "VAT", "o.vat_total", "o.currency"),
    amount("total", "Total", "o.total", "o.currency"),
    field("created_at", "Created", Datetime, "o.created_at"),
];

const PRODUCT_FIELDS: &[Field] = &[
    records("p.id"),
    field("code", "Code", Text, "p.code"),
    field("name", "Name", Text, "p.name"),
    field("description", "Description", Text, "p.description"),
    field("unit", "Unit", Text, "p.unit"),
    field("product_type", "Product type", Text, "p.product_type"),
    field("active", "Active", Bool, "p.active"),
    field("created_at", "Created", Datetime, "p.created_at"),
    Field {
        permission: Some(Permission::InventoryCost),
        ..field("standard_cost", "Standard cost", Number, "p.standard_cost")
    },
];

/// An amount in the record's currency: summaries refuse to add up mixed currencies.
const fn amount(
    name: &'static str,
    label: &'static str,
    sql: &'static str,
    currency: &'static str,
) -> Field {
    Field {
        unit_sql: Some(currency),
        ..field(name, label, Number, sql)
    }
}

const fn stock_quantity(name: &'static str, label: &'static str, sql: &'static str) -> Field {
    Field {
        unit_sql: Some("s.unit"),
        ..field(name, label, Number, sql)
    }
}

const STOCK_FIELDS: &[Field] = &[
    records("s.id"),
    field("product_code", "Product code", Text, "s.product_code"),
    field("product_name", "Product", Text, "s.product_name"),
    field("warehouse", "Warehouse or van", Text, "s.warehouse"),
    field("warehouse_kind", "Warehouse type", Text, "s.warehouse_kind"),
    field("location", "Location", Text, "s.location"),
    field("unit", "Unit", Text, "s.unit"),
    stock_quantity("on_hand", "On hand", "s.on_hand"),
    stock_quantity("reserved", "Reserved", "s.reserved"),
    stock_quantity("available", "Available", "s.available"),
];

// Match the inventory stock screen's company and internal-location scope. Aggregate
// reservations at lot level before rolling up to one row per product and location.
const STOCK_FROM: &str =
    "(SELECT ARRAY[b.product_id, l.id] AS id, p.code AS product_code, p.name AS product_name,
    p.unit, w.code AS warehouse, w.kind AS warehouse_kind, w.code || '/' || l.code AS location,
    sum(b.quantity) AS on_hand, sum(COALESCE(r.quantity, 0)) AS reserved,
    COALESCE(sum(b.quantity - COALESCE(r.quantity, 0)) FILTER (WHERE l.purpose <> 'quarantine'
        AND COALESCE(lot.status, 'available') = 'available'), 0) AS available
    FROM inventory.stock_balances b
    JOIN inventory.locations l ON l.id = b.location_id AND l.kind = 'internal'
    JOIN inventory.warehouses w ON w.id = l.warehouse_id
    JOIN products.products p ON p.id = b.product_id
    LEFT JOIN inventory.lots lot ON lot.id = b.lot_id
    LEFT JOIN LATERAL (
        SELECT sum(r.quantity) AS quantity
        FROM inventory.reservations r
        WHERE r.company_id = b.company_id AND r.product_id = b.product_id
          AND r.location_id = b.location_id AND r.lot_id IS NOT DISTINCT FROM b.lot_id
          AND r.status = 'active'
    ) r ON TRUE
    WHERE b.company_id = {company}
    GROUP BY b.product_id, p.id, w.id, l.id) s";

const TICKET_FIELDS: &[Field] = &[
    records("t.id"),
    field("number", "Number", Text, "t.number"),
    field("subject", "Subject", Text, "t.subject"),
    field("status", "Status", Text, "t.status"),
    field("priority", "Priority", Text, "t.priority"),
    field("category", "Category", Text, "t.category"),
    field("channel", "Channel", Text, "t.channel"),
    field("internal", "Internal", Bool, "t.internal"),
    field("backlog", "In backlog", Bool, "(t.status <> 'closed')"),
    field("created_at", "Created", Datetime, "t.created_at"),
    field("closed_at", "Closed", Datetime, "t.closed_at"),
    field(
        "age_days",
        "Age in days",
        Number,
        "round(extract(epoch FROM (coalesce(t.closed_at, now()) - t.created_at)) / 86400, 2)",
    ),
    field("sla_state", "SLA status", Text, "t.sla_state"),
];

const LEDGER_LINE_FIELDS: &[Field] = &[
    records("jl.id"),
    field("entry_date", "Date", Date, "jl.entry_date"),
    field("number", "Entry number", Text, "jl.number"),
    field("journal", "Journal", Text, "jl.journal"),
    field("journal_kind", "Journal type", Text, "jl.journal_kind"),
    field("fiscal_year", "Fiscal year", Text, "jl.fiscal_year"),
    field("period", "Period", Number, "jl.period"),
    field("account_code", "Account", Text, "jl.account_code"),
    field("account_name", "Account name", Text, "jl.account_name"),
    field("account_kind", "Account type", Text, "jl.account_kind"),
    field("reference", "Reference", Text, "jl.reference"),
    field("label", "Description", Text, "jl.label"),
    field("partner_type", "Partner type", Text, "jl.partner_type"),
    field("tax_code", "VAT code", Text, "jl.tax_code"),
    field("analytics", "Analytic values", Text, "jl.analytics"),
    field("due_date", "Due date", Date, "jl.due_date"),
    field("debit", "Debit", Number, "jl.debit"),
    field("credit", "Credit", Number, "jl.credit"),
    field("balance", "Debit minus credit", Number, "jl.balance"),
    field("currency", "Currency", Text, "jl.currency"),
    amount(
        "amount_currency",
        "Amount in currency",
        "jl.amount_currency",
        "jl.currency",
    ),
];

// The lines of posted entries. Debit and credit are in the currency of the company; the analytic
// values are written as `cost_centre:ADM, project:P1`.
const LEDGER_LINE_FROM: &str =
    "(SELECT l.id, e.entry_date, e.number, j.code AS journal, j.kind AS journal_kind,
    y.name AS fiscal_year, p.number::numeric AS period, a.code AS account_code,
    a.name AS account_name, a.kind AS account_kind, e.reference, l.label, l.partner_type,
    l.tax_code, l.due_date, l.debit, l.credit, l.debit - l.credit AS balance,
    l.currency::text AS currency, l.amount_currency,
    (SELECT string_agg(d.code || ':' || v.code, ', ' ORDER BY d.code)
       FROM accounting.journal_line_analytics x
       JOIN accounting.analytic_accounts v ON v.id = x.analytic_account_id
       JOIN accounting.analytic_dimensions d ON d.id = x.dimension_id
      WHERE x.line_id = l.id) AS analytics
    FROM accounting.journal_lines l
    JOIN accounting.journal_entries e ON e.id = l.entry_id AND e.status = 'posted'
    JOIN accounting.journals j ON j.id = e.journal_id
    JOIN accounting.accounts a ON a.id = l.account_id
    JOIN accounting.fiscal_periods p ON p.id = e.period_id
    JOIN accounting.fiscal_years y ON y.id = p.fiscal_year_id
    WHERE l.company_id = {company}) jl";

fn ticket_from() -> &'static str {
    static FROM: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    FROM.get_or_init(|| {
        use tradocraft_helpdesk::sla::sql;
        format!(
            "(SELECT t.*, CASE
                WHEN t.internal OR (t.first_response_due_at IS NULL AND t.resolution_due_at IS NULL) THEN 'none'
                WHEN {} THEN 'breached'
                WHEN {} THEN 'at_risk'
                ELSE 'on_time'
             END AS sla_state FROM helpdesk.tickets t
             WHERE t.company_id = {{company}} AND t.merged_into_id IS NULL) t",
            sql::breached(),
            sql::at_risk()
        )
    })
}

/// Every object a report can use.
pub static OBJECTS: [Object; 7] = [
    Object {
        name: "customer",
        label: "Customers",
        alias: "c",
        permission: Permission::CustomersRead,
        fields: CUSTOMER_FIELDS,
    },
    Object {
        name: "quotation",
        label: "Quotations",
        alias: "q",
        permission: Permission::QuotationsRead,
        fields: QUOTATION_FIELDS,
    },
    Object {
        name: "order",
        label: "Orders",
        alias: "o",
        permission: Permission::OrdersRead,
        fields: ORDER_FIELDS,
    },
    Object {
        name: "product",
        label: "Products",
        alias: "p",
        permission: Permission::ProductsRead,
        fields: PRODUCT_FIELDS,
    },
    Object {
        name: "stock",
        label: "Current stock",
        alias: "s",
        permission: Permission::InventoryRead,
        fields: STOCK_FIELDS,
    },
    Object {
        name: "ticket",
        label: "Helpdesk tickets",
        alias: "t",
        permission: Permission::HelpdeskRead,
        fields: TICKET_FIELDS,
    },
    Object {
        name: "ledger_line",
        label: "Ledger entries",
        alias: "jl",
        permission: Permission::AccountingRead,
        fields: LEDGER_LINE_FIELDS,
    },
];

/// Looks an object up by name.
pub fn object(name: &str) -> Option<&'static Object> {
    OBJECTS.iter().find(|o| o.name == name)
}

impl Object {
    /// Looks a field up by its name inside the object.
    pub fn field(&self, name: &str) -> Option<&'static Field> {
        self.fields.iter().find(|f| f.name == name)
    }
}

/// Resolves `object.field`.
pub fn resolve(qualified: &str) -> Option<(&'static Object, &'static Field)> {
    let (o, f) = qualified.split_once('.')?;
    let obj = object(o)?;
    Some((obj, obj.field(f)?))
}

/// The condition that links two objects (in either direction), or `None` when they are not
/// directly related.
pub fn link(a: &str, b: &str) -> Option<&'static str> {
    match (a.min(b), a.max(b)) {
        ("customer", "quotation") => Some("q.customer_id = c.id"),
        ("customer", "order") => Some("o.customer_id = c.id"),
        ("order", "quotation") => Some("o.quotation_id = q.id"),
        _ => None,
    }
}

/// Every pair of objects that can be joined, for the builder.
pub fn links() -> Vec<(&'static str, &'static str)> {
    let mut out = Vec::new();
    for (i, a) in OBJECTS.iter().enumerate() {
        for b in &OBJECTS[i + 1..] {
            if link(a.name, b.name).is_some() {
                out.push((a.name, b.name));
            }
        }
    }
    out
}

/// The `FROM` fragment that brings `obj` in as the first object. The company is bound by the
/// caller where `{company}` appears.
pub fn base_from(obj: &Object) -> &'static str {
    match obj.name {
        "customer" => {
            "crm.customers c LEFT JOIN crm.customer_terms ct ON ct.customer_id = c.id AND ct.company_id = {company}"
        }
        "quotation" => "sales.quotations q",
        "order" => "sales.orders o",
        "product" => "products.products p",
        "stock" => STOCK_FROM,
        "ticket" => ticket_from(),
        "ledger_line" => LEDGER_LINE_FROM,
        _ => unreachable!("uncatalogued report source"),
    }
}

/// The `JOIN` fragment that adds `obj` on `on`. `{company}` as in [`base_from`].
pub fn join_from(obj: &Object) -> &'static str {
    match obj.name {
        "customer" => {
            " LEFT JOIN crm.customers c ON {on} LEFT JOIN crm.customer_terms ct ON ct.customer_id = c.id AND ct.company_id = {company}"
        }
        "quotation" => " LEFT JOIN sales.quotations q ON {on} AND q.company_id = {company}",
        "order" => " LEFT JOIN sales.orders o ON {on} AND o.company_id = {company}",
        _ => unreachable!("report source does not support joins"),
    }
}

/// The condition that keeps a base object inside the company. Customers are shared master data
/// and carry no company; their per-company terms are joined in [`base_from`].
pub fn base_filter(obj: &Object) -> Option<&'static str> {
    match obj.name {
        "quotation" => Some("q.company_id = {company}"),
        "order" => Some("o.company_id = {company}"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_field_resolves_and_uses_its_objects_alias() {
        for o in &OBJECTS {
            for f in o.fields {
                let (ro, rf) = resolve(&format!("{}.{}", o.name, f.name)).unwrap();
                assert_eq!((ro.name, rf.name), (o.name, f.name));
                assert!(
                    f.sql.contains(&format!("{}.", o.alias)) || f.sql.starts_with("ct."),
                    "{}.{}",
                    o.name,
                    f.name
                );
            }
        }
    }

    #[test]
    fn unknown_names_do_not_resolve() {
        assert!(resolve("quotation.total; drop table x").is_none());
        assert!(resolve("quotation").is_none());
        assert!(resolve("nope.total").is_none());
        assert!(object("sales.quotations").is_none());
    }

    #[test]
    fn links_are_symmetric() {
        assert_eq!(link("quotation", "customer"), link("customer", "quotation"));
        assert!(link("order", "quotation").is_some());
        assert!(link("customer", "customer").is_none());
        assert_eq!(links().len(), 3);
    }
}
