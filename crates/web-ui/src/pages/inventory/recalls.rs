//! Goods that are called back (`/stock/recalls`, ADR 0162), and starting a recall from the trace.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use tradocraft_api_client::inventory::{ListRecallsParams, Recall, RecallInput};
use tradocraft_api_client::ApiError;
use uuid::Uuid;

use super::list_filter::{Filter, FilterBar};
use super::with_query;
use crate::components::chatter::format_timestamp;
use crate::pages::phase2::{self as ui, DialogPanel, Mutation};
use crate::pages::{last_page, opt_trimmed};

const PATH: &str = "/stock/recalls";
const LIMIT: i64 = 50;

/// What the list can show. The first is what it shows at first.
const STATUSES: [(&str, &str); 3] = [("open", "Open"), ("closed", "Closed"), ("all", "All")];

/// The list of customers is part of a recall.
pub(super) fn may_read() -> bool {
    ui::can("customers.read")
}

pub(super) fn may_write() -> bool {
    ui::can("inventory.write") && ui::can("customers.read")
}

pub(super) fn status_badge(status: &str) -> AnyView {
    let (class, label) = match status {
        "open" => ("tc-badge tc-badge-warning", "Open"),
        "closed" => ("tc-badge", "Closed"),
        other => ("tc-badge", other),
    };
    view! { <span class=class>{label.to_owned()}</span> }.into_any()
}

/// `path` with the filter of the list that the recall was opened from. Tracks the address.
pub(super) fn keep_filter(path: &str) -> String {
    with_query(path, &Filter::in_address(&STATUSES).query())
}

#[component]
pub fn RecallsPage() -> impl IntoView {
    let filter = RwSignal::new(untrack(|| Filter::in_address(&STATUSES)));
    let offset = RwSignal::new(0);
    let recalls = ui::load(RwSignal::new(0), move |client| {
        let params = filter.with(|f| ListRecallsParams {
            status: f.status(),
            q: opt_trimmed(&f.q),
            limit: Some(LIMIT),
            offset: Some(offset.get()),
        });
        async move { client.list_recalls(&params).await }
    });
    Effect::new(move |_| {
        if let Some(Ok(page)) = recalls.get()
            && let Some(last) = last_page(offset.get_untracked(), LIMIT, page.total)
        {
            offset.set(last);
        }
    });
    view! {
        <div class="tc-stack-md" data-target="recalls-page">
            <div>
                {ui::link("← Inventory", "/stock")}
                <h1 class="tc-page-title">"Recalls"</h1>
                <p class="tc-page-subtitle">"Goods that are called back from customers. Start a recall from the trace of a lot or serial number."</p>
            </div>
            <FilterBar filter offset path=PATH target="recalls" search="Search recalls..." />
            {ui::loaded(recalls, move |page| view! {
                {ui::table(
                    &["Recall", "Product", "Lot or serial number", "Reason", "Dealt with", "Status", "Started (UTC)"],
                    filter.with_untracked(|f| page.items.iter().map(|recall| row(recall, f)).collect()),
                    "No recalls match.",
                )}
                {(page.total > LIMIT).then(|| ui::pager(offset, LIMIT, page.total))}
            }.into_any())}
        </div>
    }
}

fn row(recall: &Recall, filter: &Filter) -> Vec<AnyView> {
    vec![
        ui::link(
            &recall.number,
            &with_query(&format!("{PATH}/{}", recall.id), &filter.query()),
        ),
        ui::text(format!("{} · {}", recall.product_code, recall.product_name)),
        ui::text(&recall.item_number),
        ui::text(&recall.reason),
        ui::text(format!(
            "{} of {}",
            recall.handled_count, recall.customer_count
        )),
        status_badge(&recall.status),
        ui::text(format_timestamp(recall.created_at)),
    ]
}

/// Asks why, starts a recall of a lot or serial unit and opens it.
#[component]
pub(super) fn StartRecall(serial: bool, id: Uuid) -> impl IntoView {
    let navigate = StoredValue::new_local(use_navigate());
    let mutation = Mutation::new(RwSignal::new(0));
    let asking = RwSignal::new(false);
    let reason = RwSignal::new(String::new());
    let refusal = RwSignal::new(None::<String>);
    // There is one open recall of a lot or unit: the list has it.
    let taken = RwSignal::new(false);
    let start = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let reason = reason.with_untracked(|r| r.trim().to_owned());
        taken.set(false);
        if reason.is_empty() {
            return refusal.set(Some("Give a reason.".into()));
        }
        refusal.set(None);
        let body = RecallInput {
            lot_id: (!serial).then_some(id),
            serial_unit_id: serial.then_some(id),
            reason,
        };
        mutation.run(
            move |c| async move { Ok(c.create_recall(&body).await) },
            move |result| {
                match result {
                    Ok(made) => navigate.with_value(|navigate| {
                        navigate(&format!("{PATH}/{}", made.recall.id), Default::default());
                    }),
                    Err(err) => {
                        taken.set(matches!(err, ApiError::Http { status: 409, .. }));
                        refusal.set(Some(err.user_message()));
                    }
                }
                Ok(())
            },
        );
    };
    let close = move || {
        if !mutation.pending.get_untracked() {
            asking.set(false);
        }
    };
    view! {
        <Show when=may_write>
            <div>
                <button type="button" class="tc-btn" data-target="recall-start"
                    on:click=move |_| { refusal.set(None); taken.set(false); asking.set(true); }>"Call back"</button>
            </div>
        </Show>
        {move || asking.get().then(|| view! {
            <DialogPanel title="Call back" on_close=Callback::new(move |()| close())>
                <form on:submit=start novalidate=true>
                    <h2>"Call back"</h2>
                    <p class="tc-muted">"This starts a list of the customers who received these goods, to reach each of them."</p>
                    {move || refusal.get().map(|text| view! { <p class="tc-alert-error" role="alert">{text}</p> })}
                    {move || taken.get().then(|| ui::link("See the open recalls", PATH))}
                    <label class="tc-phase-field">
                        <span>"Reason"</span>
                        <input class="tc-input" type="text" autofocus=true data-target="recall-reason"
                            prop:value=move || reason.get() on:input=move |ev| reason.set(event_target_value(&ev)) />
                    </label>
                    <div class="tc-phase-actions">
                        <button type="submit" class="tc-btn tc-btn-primary" data-target="recall-start-confirm"
                            disabled=move || mutation.pending.get()>"Call back"</button>
                        <button type="button" class="tc-btn" on:click=move |_| close()>"Cancel"</button>
                    </div>
                </form>
            </DialogPanel>
        })}
    }
}
