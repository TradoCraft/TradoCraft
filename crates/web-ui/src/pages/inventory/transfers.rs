//! Transfers between warehouses (`/stock/transfers`, ADR 0155): what is on its way, and starting
//! a new one.

use chrono::NaiveDate;
use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_query_map};
use tradocraft_api_client::inventory::Warehouse;
use tradocraft_api_client::transfers::{
    ListWarehouseTransfersParams, NewWarehouseTransfer, WarehouseTransfer, WarehouseTransferInput,
};
use uuid::Uuid;

use crate::pages::desk::{label_of, options};
use crate::pages::phase2::{self as ui, DialogPanel, Mutation};
use crate::pages::planning::today_date;
use crate::pages::{last_page, opt_trimmed};

const LIMIT: i64 = 25;
const STATUSES: &[(&str, &str)] = &[
    ("in_transit", "On its way"),
    ("draft", "Draft"),
    ("done", "Done"),
    ("cancelled", "Cancelled"),
    ("all", "All statuses"),
];

pub(super) fn status_badge(status: &str) -> AnyView {
    let class = match status {
        "in_transit" => "tc-badge tc-badge-primary",
        "done" => "tc-badge tc-badge-success",
        _ => "tc-badge",
    };
    view! { <span class=class data-target="transfer-status">{label_of(STATUSES, status)}</span> }
        .into_any()
}

/// Whether the goods should have arrived by now.
pub(super) fn is_late(t: &WarehouseTransfer, today: NaiveDate) -> bool {
    t.status == "in_transit" && t.expected_on.is_some_and(|day| day < today)
}

#[component]
pub fn TransfersPage() -> impl IntoView {
    let query = use_query_map();
    let status = RwSignal::new(
        query
            .with_untracked(|q| q.get("status"))
            .filter(|s| STATUSES.iter().any(|(known, _)| known == s))
            .unwrap_or_else(|| "in_transit".into()),
    );
    let warehouse = RwSignal::new(None::<Uuid>);
    let q = RwSignal::new(String::new());
    let offset = RwSignal::new(0_i64);
    let creating = RwSignal::new(false);
    let warehouses = ui::load(RwSignal::new(0), |client| async move {
        client.list_warehouses().await
    });
    let data = ui::load(RwSignal::new(0), move |client| {
        let params = ListWarehouseTransfersParams {
            status: Some(status.get()).filter(|s| s != "all"),
            warehouse_id: warehouse.get(),
            q: opt_trimmed(&q.get()),
            limit: Some(LIMIT),
            offset: Some(offset.get()),
        };
        async move { client.list_warehouse_transfers(&params).await }
    });
    Effect::new(move |_| {
        if let Some(Ok(page)) = data.get()
            && let Some(last) = last_page(offset.get_untracked(), LIMIT, page.total)
        {
            offset.set(last);
        }
    });
    view! {
        <div class="tc-stack-md" data-target="transfers-page">
            <div class="tc-page-header">
                <div>
                    {ui::link("← Inventory", "/stock")}
                    <h1 class="tc-page-title">"Transfers between warehouses"</h1>
                    <p class="tc-page-subtitle">"Goods are sent from one warehouse and received in the other. In between they are on their way."</p>
                </div>
                <Show when=move || ui::can("inventory.write") && matches!(warehouses.get(), Some(Ok(_)))>
                    <button type="button" class="tc-btn tc-btn-primary" data-target="transfer-new"
                        on:click=move |_| creating.set(true)>"New transfer"</button>
                </Show>
            </div>
            <div class="tc-toolbar tc-wrap">
                <input type="search" class="tc-input tc-maxw-240" placeholder="Search transfers..." aria-label="Search transfers"
                    prop:value=move || q.get()
                    on:input=move |ev| { offset.set(0); q.set(event_target_value(&ev)); } />
                <select class="tc-input tc-maxw-240" aria-label="Status" data-target="transfers-status"
                    on:change=move |ev| { offset.set(0); status.set(event_target_value(&ev)); }>
                    {options(STATUSES, status)}
                </select>
                <select class="tc-input tc-maxw-240" aria-label="Warehouse" data-target="transfers-warehouse"
                    on:change=move |ev| { offset.set(0); warehouse.set(event_target_value(&ev).parse().ok()); }>
                    <option value="">"All warehouses"</option>
                    {move || warehouses.get().and_then(Result::ok).unwrap_or_default().into_iter().map(|w| view! {
                        <option value=w.id.to_string() selected=move || warehouse.get() == Some(w.id)>{warehouse_name(&w)}</option>
                    }).collect_view()}
                </select>
            </div>
            {ui::loaded(data, move |page| {
                let today = today_date();
                let rows = page.items.into_iter().map(|t| row(t, today)).collect();
                view! {
                    {ui::table(&["Number", "Warehouses", "Status", "Lines", "Sent", "Expected on", "Note"], rows, "No transfers.")}
                    {ui::pager(offset, LIMIT, page.total)}
                }.into_any()
            })}
            {move || creating.get().then(|| view! {
                <NewTransfer warehouses=warehouses.get_untracked().and_then(Result::ok).unwrap_or_default() open=creating />
            })}
        </div>
    }
}

fn warehouse_name(w: &Warehouse) -> String {
    format!("{} · {}", w.code, w.name)
}

fn row(t: WarehouseTransfer, today: NaiveDate) -> Vec<AnyView> {
    let late = is_late(&t, today);
    // A draft has nothing on its way yet.
    let progress = if matches!(t.status.as_str(), "in_transit" | "done") {
        format!("{} / {}", t.line_count - t.open_line_count, t.line_count)
    } else {
        t.line_count.to_string()
    };
    let expected = t.expected_on.map(|d| d.to_string()).unwrap_or_default();
    let expected = if late {
        view! { <strong class="tc-text-error">{format!("{expected} (late)")}</strong> }.into_any()
    } else {
        ui::text(expected)
    };
    vec![
        ui::link(t.number, &format!("/stock/transfers/{}", t.id)),
        ui::text(format!(
            "{} → {}",
            t.from_warehouse_code, t.to_warehouse_code
        )),
        status_badge(&t.status),
        ui::text(progress),
        ui::text(
            t.sent_at
                .map(|at| at.date_naive().to_string())
                .unwrap_or_default(),
        ),
        expected,
        ui::text(t.note),
    ]
}

/// From where to where; the goods are added on the page of the transfer.
#[component]
fn NewTransfer(warehouses: Vec<Warehouse>, open: RwSignal<bool>) -> impl IntoView {
    let mutation = Mutation::new(RwSignal::new(0));
    let navigate = use_navigate();
    let navigate = StoredValue::new_local(navigate);
    let from = RwSignal::new(None::<Uuid>);
    let to = RwSignal::new(None::<Uuid>);
    let expected = RwSignal::new(None::<NaiveDate>);
    let note = RwSignal::new(String::new());
    let refusal = RwSignal::new(None::<String>);
    // Trying the same again makes no second transfer; other content is another transfer.
    let last = StoredValue::new(None::<NewWarehouseTransfer>);
    let active: Vec<(Uuid, String)> = warehouses
        .iter()
        .filter(|w| w.active)
        .map(|w| (w.id, warehouse_name(w)))
        .collect();
    let choice = move |label: &'static str,
                       target: &'static str,
                       value: RwSignal<Option<Uuid>>,
                       all: Vec<(Uuid, String)>| {
        view! {
            <label class="tc-phase-field"><span>{label}</span>
                <select class="tc-input" data-target=target
                    on:change=move |ev| value.set(event_target_value(&ev).parse().ok())>
                    <option value="" selected=move || value.get().is_none()>"Choose…"</option>
                    {all.into_iter().map(|(id, name)| view! {
                        <option value=id.to_string() selected=move || value.get() == Some(id)>{name}</option>
                    }).collect_view()}
                </select>
            </label>
        }
    };
    let create = move |_| {
        let (Some(from_warehouse_id), Some(to_warehouse_id)) =
            (from.get_untracked(), to.get_untracked())
        else {
            return refusal.set(Some("Choose two different warehouses.".into()));
        };
        if from_warehouse_id == to_warehouse_id {
            return refusal.set(Some("Choose two different warehouses.".into()));
        }
        let transfer = WarehouseTransferInput {
            from_warehouse_id,
            to_warehouse_id,
            expected_on: expected.get_untracked(),
            note: note.get_untracked().trim().to_owned(),
            lines: Vec::new(),
        };
        let body = last
            .get_value()
            .filter(|l| l.transfer == transfer)
            .unwrap_or_else(|| NewWarehouseTransfer {
                id: Uuid::new_v4(),
                transfer,
            });
        last.set_value(Some(body.clone()));
        refusal.set(None);
        mutation.run(
            // The dialog stays open with the reason when it is refused.
            move |c| async move {
                Ok(c.create_warehouse_transfer(&body)
                    .await
                    .map_err(|err| err.user_message()))
            },
            move |made| {
                match made {
                    Ok(d) => {
                        let path = format!("/stock/transfers/{}", d.transfer.id);
                        navigate.try_with_value(|go| go(&path, Default::default()));
                    }
                    Err(text) => {
                        refusal.try_set(Some(text));
                    }
                }
                Ok(())
            },
        );
    };
    let close = move || {
        if !mutation.pending.get_untracked() {
            open.set(false);
        }
    };
    view! {
        <DialogPanel title="New transfer" on_close=Callback::new(move |()| close())>
            <h2>"New transfer"</h2>
            {move || refusal.get().map(|text| view! { <p class="tc-alert-error" role="alert">{text}</p> })}
            {choice("From", "transfer-from", from, active.clone())}
            {choice("To", "transfer-to", to, active)}
            <label class="tc-phase-field"><span>"Expected on"</span>
                <input class="tc-input" type="date" data-target="transfer-expected"
                    prop:value=move || expected.get().map(|d| d.to_string()).unwrap_or_default()
                    on:change=move |ev| expected.set(event_target_value(&ev).parse().ok()) />
            </label>
            <label class="tc-phase-field"><span>"Note"</span>
                <input class="tc-input" type="text" data-target="transfer-note"
                    prop:value=move || note.get() on:input=move |ev| note.set(event_target_value(&ev)) />
            </label>
            <div class="tc-phase-actions">
                <button type="button" class="tc-btn tc-btn-primary" data-target="transfer-create"
                    disabled=move || mutation.pending.get() on:click=create>"Create"</button>
                <button type="button" class="tc-btn" on:click=move |_| close()>"Cancel"</button>
            </div>
        </DialogPanel>
    }
}
