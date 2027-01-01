//! Where a lot or serial number came from, what it was used in, and which customers received it
//! (`/stock/lots/:id/trace` and `/stock/serials/:id/trace`, ADR 0161).

use std::collections::HashMap;

use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use tradocraft_api_client::inventory::{
    StockTrace, StockTraceEvent, StockTraceItem, StockTraceLink,
};
use uuid::Uuid;

use super::lot::{list_filter, status_badge};
use super::lots::Filter;
use super::recalls::StartRecall;
use crate::components::chatter::format_timestamp;
use crate::components::inputs::format_decimal_clean;
use crate::pages::phase2 as ui;

#[component]
pub fn TracePage(
    /// Of a serial unit; otherwise of a lot.
    serial: bool,
) -> impl IntoView {
    let params = use_params_map();
    let id = Memo::new(move |_| {
        params
            .with(|p| p.get("id"))
            .and_then(|id| id.parse::<Uuid>().ok())
    });
    let trace = ui::load(RwSignal::new(0), move |client| {
        let id = id.get();
        async move {
            match id {
                Some(id) if serial => client.trace_serial_unit(id).await.map(Some),
                Some(id) => client.trace_lot(id).await.map(Some),
                None => Ok(None),
            }
        }
    });
    view! {
        <div class="tc-stack-md" data-target="trace-page">
            {ui::loaded(trace, |trace| match trace {
                Some(trace) => page(&trace),
                None => view! {
                    <p class="tc-alert-error" role="alert">"There is no such lot or serial number."</p>
                }.into_any(),
            })}
        </div>
    }
}

/// Why the list of customers can be too short. Whoever reads it may call goods back.
pub(super) fn gaps(truncated: bool, open_ends: bool, without_customer: i64) -> Vec<String> {
    let mut warnings = Vec::new();
    if truncated {
        warnings.push(
            "This is not everything: there are too many lots and units to follow.".to_owned(),
        );
    }
    if open_ends {
        warnings.push(
            "Some of it went into products without lots or serial numbers. Who received those is not known."
                .to_owned(),
        );
    }
    if without_customer > 0 {
        let times = match without_customer {
            1 => "once".to_owned(),
            n => format!("{n} times"),
        };
        warnings.push(format!(
            "It went out {times} without a customer being named, for example for a repair."
        ));
    }
    warnings
}

fn warnings(trace: &StockTrace) -> Vec<String> {
    let open_ends = trace.uses.iter().any(|item| item.kind == "untracked");
    let mut warnings = gaps(trace.truncated, open_ends, trace.issues_without_customer);
    if trace.hidden {
        warnings
            .push("Some numbers or names are left out, because you may not see them.".to_owned());
    }
    warnings
}

/// What an item is called: its product with the lot or serial number.
fn name(item: &StockTraceItem) -> String {
    match item.kind.as_str() {
        "lot" => format!("{} · Lot {}", item.product_code, item.number),
        "serial" => format!("{} · Serial number {}", item.product_code, item.number),
        _ => item.product_code.clone(),
    }
}

fn status(item: &StockTraceItem) -> Option<AnyView> {
    let label = match item.status.as_str() {
        _ if item.kind == "lot" => return Some(status_badge(&item.status)),
        "" => return None,
        "in_stock" => "In stock",
        "built_in" => "Built in",
        "delivered" => "Delivered",
        "installed" => "Installed",
        "scrapped" => "Scrapped",
        other => other,
    };
    Some(view! { <span class="tc-badge">{label.to_owned()}</span> }.into_any())
}

fn reason(reason: &str) -> &str {
    match reason {
        "consumption" => "Consumption",
        "correction" => "Correction",
        "count" => "Count",
        "manual_receipt" => "Manual receipt",
        "opening_balance" => "Opening stock",
        "production_output" => "Production output",
        "purchase_receipt" => "Purchase receipt",
        "repair_use" => "Used in repair",
        "return" => "Customer return",
        "scrap" => "Scrap",
        "shipment" => "Shipment",
        "transit_loss" => "Lost on the way",
        "van_replenishment" => "Van replenishment",
        other => other,
    }
}

/// The page of the document that goods came in or went out with.
fn document_path(event: &StockTraceEvent) -> Option<String> {
    let id = event.document_id?;
    let page = match event.document_type.as_deref()? {
        "goods_receipt" => "goods-receipts",
        "production_order" => "production",
        "delivery_note" => "delivery",
        "sales_order" => "orders",
        "stock_count" => "stock/counts",
        _ => return None,
    };
    Some(format!("/{page}/{id}"))
}

fn page(trace: &StockTrace) -> AnyView {
    let item = &trace.item;
    let filter = untrack(list_filter);
    let back = if item.kind == "serial" {
        let product = format!("/products/{}", item.product_id);
        ui::link(format!("← {}", item.product_code), &product)
    } else {
        let label = format!("← Lot {}", item.number);
        let lot = format!("/stock/lots/{}", item.id);
        ui::link(label, &filter.on(&lot))
    };
    let warnings = warnings(trace);
    let nobody = trace.customers.is_empty() && warnings.is_empty();
    let near: HashMap<Uuid, &StockTraceItem> = std::iter::once(item)
        .chain(&trace.sources)
        .chain(&trace.uses)
        .map(|item| (item.id, item))
        .collect();
    let list = |items: &[StockTraceItem], uses: bool, empty: &'static str| {
        if items.is_empty() {
            return view! { <p>{empty}</p> }.into_any();
        }
        items
            .iter()
            .map(|item| card(item, uses, &near, &filter))
            .collect_view()
            .into_any()
    };
    view! {
        <div>
            {back}
            <h1 class="tc-page-title">{format!("Trace: {} ", name(item))}{status(item)}</h1>
            <p class="tc-page-subtitle">{item.product_name.clone()}</p>
        </div>
        {warnings.into_iter().map(|text| view! {
            <p class="tc-alert-error tc-m-0" data-target="trace-warning">{text}</p>
        }).collect_view()}
        <StartRecall serial={item.kind == "serial"} id=item.id />
        <section data-target="trace-customers">
            <h2>"Customers who received it"</h2>
            {nobody.then(|| view! { <p>"No customer received it."</p> })}
            <ul>
                {trace.customers.iter().map(|customer| view! {
                    <li>{ui::link(&customer.name, &format!("/customers/{}", customer.id))}</li>
                }).collect_view()}
            </ul>
        </section>
        <section data-target="trace-moves">
            <h2>"In and out of stock"</h2>
            {events(&item.events, &item.unit, "Nothing came in or went out.")}
        </section>
        <section class="tc-stack-sm" data-target="trace-sources">
            <h2>"What it was made of"</h2>
            {list(&trace.sources, false, "No parts with a lot or serial number are known.")}
        </section>
        <section class="tc-stack-sm" data-target="trace-uses">
            <h2>"What it was used in"</h2>
            {list(&trace.uses, true, "It was not used in anything.")}
        </section>
    }
    .into_any()
}

fn events(events: &[StockTraceEvent], unit: &str, empty: &str) -> AnyView {
    let rows = events
        .iter()
        .map(|event| {
            let number = event.document_number.clone().unwrap_or_default();
            let party = event
                .supplier_name
                .as_ref()
                .or(event.customer_name.as_ref());
            vec![
                ui::text(if event.outgoing { "Out" } else { "In" }),
                ui::text(reason(&event.reason)),
                match document_path(event) {
                    Some(path) if !number.is_empty() => ui::link(number, &path),
                    _ => ui::text(number),
                },
                ui::text(party.cloned().unwrap_or_default()),
                ui::text(format!("{} {unit}", format_decimal_clean(event.quantity))),
                ui::text(format_timestamp(event.at)),
                ui::text(&event.note),
            ]
        })
        .collect();
    let headers = [
        "In or out",
        "Reason",
        "Document",
        "Supplier or customer",
        "Quantity",
        "When (UTC)",
        "Note",
    ];
    ui::table(&headers, rows, empty)
}

/// One thing that the lot or unit was made of or used in. A step further is further to the right.
/// Its own trace keeps the filter of the list of lots, for the way back.
fn card(
    item: &StockTraceItem,
    uses: bool,
    near: &HashMap<Uuid, &StockTraceItem>,
    filter: &Filter,
) -> AnyView {
    let trace = |page: &str| {
        let path = format!("/stock/{page}/{}/trace", item.id);
        ui::link(name(item), &filter.on(&path))
    };
    let heading = match item.kind.as_str() {
        "lot" => trace("lots"),
        "serial" => trace("serials"),
        _ => ui::text(name(item)),
    };
    let indent = 16 * (item.level - 1).clamp(0, 6);
    view! {
        <article class="tc-card" data-target="trace-item" style=format!("margin-left: {indent}px")>
            <p class="tc-m-0">
                {heading} {format!(" · {} ", item.product_name)} {status(item)}
            </p>
            {item.links.iter().map(|link| connection(item, link, uses, near)).collect_view()}
            {(item.kind == "untracked").then(|| view! {
                <p class="tc-m-0 tc-muted">"Has no lots or serial numbers, so it cannot be followed further."</p>
            })}
            {item.on_hand.filter(|_| item.kind == "lot").map(|on_hand| view! {
                <p class="tc-m-0 tc-muted">{format!("On hand: {} {}", format_decimal_clean(on_hand), item.unit)}</p>
            })}
            {item.customer_id.zip(item.customer_name.as_ref()).map(|(id, name)| view! {
                <p class="tc-m-0">"Customer: " {ui::link(name, &format!("/customers/{id}"))}</p>
            })}
            {(!item.events.is_empty()).then(|| events(&item.events, &item.unit, ""))}
        </article>
    }
    .into_any()
}

/// The words before and after the number of the production order, if there is one.
fn connection_text(
    item: &StockTraceItem,
    link: &StockTraceLink,
    uses: bool,
    near: Option<&StockTraceItem>,
) -> (String, String) {
    let what = near.map(name).unwrap_or_default();
    // The quantity is of the component, whichever of the two that is.
    let unit = if uses {
        near.map_or("", |near| &near.unit)
    } else {
        &item.unit
    };
    let verb = if uses { "Made with" } else { "Used for" };
    let quantity = format!("{} {unit}", format_decimal_clean(link.quantity));
    let mut after = format!(" · {}", link.at.date_naive());
    if let Some(removed) = link.removed_at {
        after.push_str(&format!(" · taken out on {}", removed.date_naive()));
    }
    (format!("{verb} {what} · {}", quantity.trim_end()), after)
}

/// How `item` is connected to what is a step closer to the start.
fn connection(
    item: &StockTraceItem,
    link: &StockTraceLink,
    uses: bool,
    near: &HashMap<Uuid, &StockTraceItem>,
) -> AnyView {
    let (before, after) = connection_text(item, link, uses, near.get(&link.item_id).copied());
    let order = link
        .production_order_id
        .zip(link.production_order_number.as_ref())
        .map(|(id, number)| {
            view! { " · Production order " {ui::link(number, &format!("/production/{id}"))} }
        });
    view! { <p class="tc-m-0">{before}{order}{after}</p> }.into_any()
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use super::*;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn item(n: u128, kind: &str, unit: &str) -> StockTraceItem {
        serde_json::from_value(json!({
            "id": id(n), "kind": kind, "product_id": id(99), "product_code": format!("CODE-{n}"),
            "product_name": "Name", "unit": unit, "number": format!("N-{n}"), "status": "",
            "on_hand": null, "customer_id": null, "customer_name": null, "level": 1,
            "links": [], "events": [],
        }))
        .unwrap()
    }

    fn trace(uses: Vec<StockTraceItem>, without: i64, truncated: bool, hidden: bool) -> StockTrace {
        StockTrace {
            item: item(1, "lot", "pcs"),
            sources: Vec::new(),
            uses,
            customers: Vec::new(),
            issues_without_customer: without,
            truncated,
            hidden,
        }
    }

    fn event(kind: Value, document: Value) -> StockTraceEvent {
        serde_json::from_value(json!({
            "outgoing": true, "reason": "shipment", "quantity": "5", "at": "2026-12-21T10:00:00Z",
            "document_type": kind, "document_id": document, "note": "",
        }))
        .unwrap()
    }

    #[test]
    fn it_says_when_customers_may_be_missing() {
        let complete = trace(vec![item(2, "serial", "pcs")], 0, false, false);
        assert!(warnings(&complete).is_empty());
        let unsure = trace(vec![item(2, "untracked", "pcs")], 2, true, true);
        assert_eq!(warnings(&unsure).len(), 4);
        assert!(warnings(&trace(vec![], 1, false, false))[0].contains("went out once"));
        assert!(warnings(&unsure)[2].contains("went out 2 times"));
    }

    #[test]
    fn a_connection_gives_the_quantity_of_the_component() {
        let (bolts, cable) = (item(1, "lot", "pcs"), item(2, "lot", "m"));
        let mut link: StockTraceLink = serde_json::from_value(json!({
            "item_id": id(1), "quantity": "48.000", "at": "2026-12-20T10:00:00Z",
        }))
        .unwrap();
        let (before, after) = connection_text(&cable, &link, true, Some(&bolts));
        assert_eq!(before, "Made with CODE-1 · Lot N-1 · 48 pcs");
        assert_eq!(after, " · 2026-12-20");
        link.removed_at = "2026-12-22T10:00:00Z".parse().ok();
        let (before, after) = connection_text(&cable, &link, false, Some(&bolts));
        assert_eq!(before, "Used for CODE-1 · Lot N-1 · 48 m");
        assert_eq!(after, " · 2026-12-20 · taken out on 2026-12-22");
    }

    #[test]
    fn only_documents_with_a_page_are_links() {
        let path = |kind: &str| document_path(&event(json!(kind), json!(id(7))));
        assert_eq!(path("sales_order"), Some(format!("/orders/{}", id(7))));
        assert_eq!(
            path("stock_count"),
            Some(format!("/stock/counts/{}", id(7)))
        );
        assert_eq!(path("repair"), None);
        assert_eq!(
            document_path(&event(json!("sales_order"), json!(null))),
            None
        );
    }
}
