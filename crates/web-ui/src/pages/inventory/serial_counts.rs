//! Counts of units with a serial number, one location at a time (`/stock/serial-counts`, ADR 0159).

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use tradocraft_api_client::inventory::{
    ListSerialCountsParams, SerialCount, SerialCountInput, Warehouse,
};
use tradocraft_api_client::products::{ListProductsParams, Product};
use uuid::Uuid;

use super::counts::count_status_badge_class;
use super::list_filter::{Filter, FilterBar};
use super::with_query;
use crate::components::chatter::format_timestamp;
use crate::components::inputs::{api_picker_search, SearchPicker};
use crate::pages::desk::label_of;
use crate::pages::opt_trimmed;
use crate::pages::phase2::{self as ui, DialogPanel, Mutation};
use crate::state::AppContext;

const PATH: &str = "/stock/serial-counts";
const LIMIT: i64 = 50;
const STATUSES: [(&str, &str); 4] = [
    ("all", "All statuses"),
    ("counting", "Counting"),
    ("posted", "Posted"),
    ("cancelled", "Cancelled"),
];

pub(super) fn status_badge(status: &str) -> AnyView {
    view! { <span class=count_status_badge_class(status)>{label_of(&STATUSES, status)}</span> }
        .into_any()
}

/// `path` with the filter of the list that the count was opened from. Tracks the address.
pub(super) fn keep_filter(path: &str) -> String {
    with_query(path, &Filter::in_address(&STATUSES).query())
}

/// The locations where units can be, with the code of their warehouse.
pub(super) fn places(warehouses: &[Warehouse]) -> Vec<(Uuid, String)> {
    warehouses
        .iter()
        .filter(|w| w.active)
        .flat_map(|w| {
            let active = w.locations.iter().filter(|l| l.active);
            active.map(move |l| (l.id, format!("{}/{}", w.code, l.code)))
        })
        .collect()
}

#[component]
pub fn SerialCountsPage() -> impl IntoView {
    let filter = RwSignal::new(untrack(|| Filter::in_address(&STATUSES)));
    let offset = RwSignal::new(0);
    let creating = RwSignal::new(false);
    let counts = ui::load(RwSignal::new(0), move |client| {
        let params = filter.with(|f| ListSerialCountsParams {
            status: f.status(),
            q: opt_trimmed(&f.q),
            limit: Some(LIMIT),
            offset: Some(offset.get()),
        });
        async move { client.list_serial_counts(&params).await }
    });
    view! {
        <div class="tc-stack-md" data-target="serial-counts-page">
            <div class="tc-page-header">
                <div>
                    {ui::link("← Cycle counts", "/stock/counts")}
                    <h1 class="tc-page-title">"Serial number counts"</h1>
                    <p class="tc-page-subtitle">"Scan every unit with a serial number at one location. The count then shows what is missing and what belongs somewhere else."</p>
                </div>
                <Show when=|| ui::can("inventory.write")>
                    <button type="button" class="tc-btn tc-btn-primary" data-target="serial-count-new"
                        on:click=move |_| creating.set(true)>"New serial number count"</button>
                </Show>
            </div>
            <FilterBar filter offset path=PATH target="serial-counts" search="Search counts..." />
            {ui::loaded(counts, move |page| view! {
                {ui::table(
                    &["Count", "Location", "Product", "Status", "Scanned", "Started (UTC)", "Started by"],
                    filter.with_untracked(|f| page.items.iter().map(|count| row(count, f)).collect()),
                    "No serial number counts match.",
                )}
                {(page.total > LIMIT).then(|| ui::pager(offset, LIMIT, page.total))}
            }.into_any())}
            {move || creating.get().then(|| view! { <NewCount creating /> })}
        </div>
    }
}

fn row(count: &SerialCount, filter: &Filter) -> Vec<AnyView> {
    let address = with_query(&format!("{PATH}/{}", count.id), &filter.query());
    vec![
        ui::link(&count.number, &address),
        ui::text(&count.location),
        ui::text(count.product_code.as_deref().unwrap_or_default()),
        status_badge(&count.status),
        ui::text(match count.expected_count {
            Some(expected) => format!("{} of {expected}", count.found_count),
            None => count.found_count.to_string(),
        }),
        ui::text(format_timestamp(count.created_at)),
        ui::text(&count.created_by_name),
    ]
}

#[component]
fn NewCount(creating: RwSignal<bool>) -> impl IntoView {
    let navigate = StoredValue::new_local(use_navigate());
    let mutation = Mutation::new(RwSignal::new(0));
    let warehouses = ui::load(RwSignal::new(0), |client| async move {
        client.list_warehouses().await
    });
    let location = RwSignal::new(None::<Uuid>);
    let product = RwSignal::new(None::<Product>);
    let note = RwSignal::new(String::new());
    let search = api_picker_search(expect_context::<AppContext>(), |client, q| async move {
        let params = ListProductsParams::new().q(q).active(true).limit(50);
        let mut found = client.list_products(&params).await?.items;
        found.retain(|p| p.tracking == "serial");
        Ok(found)
    });
    let start = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let Some(location_id) = location.get_untracked() else {
            return mutation.message.set(Some(Err("Choose a location.".into())));
        };
        let body = SerialCountInput {
            location_id,
            product_id: product.with_untracked(|p| p.as_ref().map(|p| p.id)),
            note: note.with_untracked(|n| n.trim().to_owned()),
        };
        mutation.run(
            move |c| async move { c.create_serial_count(&body).await },
            move |made| {
                navigate.with_value(|navigate| {
                    navigate(&format!("{PATH}/{}", made.count.id), Default::default());
                });
                Ok(())
            },
        );
    };
    let close = move || {
        if !mutation.pending.get_untracked() {
            creating.set(false);
        }
    };
    view! {
        <DialogPanel title="New serial number count" on_close=Callback::new(move |()| close())>
            <form on:submit=start novalidate=true>
                <h2>"New serial number count"</h2>
                <ui::Status mutation />
                <div class="tc-phase-form">
                    {ui::loaded(warehouses, move |all| view! {
                        <label class="tc-phase-field">
                            <span>"Location"</span>
                            <select class="tc-input" data-target="serial-count-location"
                                on:change=move |ev| location.set(event_target_value(&ev).parse().ok())>
                                <option value="">"Choose…"</option>
                                {places(&all).into_iter().map(|(id, name)| view! {
                                    <option value=id.to_string() selected=move || location.get() == Some(id)>{name}</option>
                                }).collect_view()}
                            </select>
                        </label>
                    }.into_any())}
                    <SearchPicker search selected=product label="Only one product (optional)" target="serial-count-product"
                        display=Callback::new(|p: Product| format!("{} · {}", p.code, p.name)) />
                    <label class="tc-phase-field">
                        <span>"Note"</span>
                        <input class="tc-input" type="text" data-target="serial-count-note"
                            prop:value=move || note.get() on:input=move |ev| note.set(event_target_value(&ev)) />
                    </label>
                </div>
                <div class="tc-phase-actions">
                    <button type="submit" class="tc-btn tc-btn-primary" data-target="serial-count-start"
                        disabled=move || mutation.pending.get()>"Start count"</button>
                    <button type="button" class="tc-btn" on:click=move |_| close()>"Cancel"</button>
                </div>
            </form>
        </DialogPanel>
    }
}
