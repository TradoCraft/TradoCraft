//! Goods that are called back (`/stock/recalls`, ADR 0162), and starting a recall from the trace.

use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_query_map};
use leptos_router::NavigateOptions;
use tradocraft_api_client::inventory::{ListRecallsParams, Recall, RecallInput};
use tradocraft_api_client::ApiError;
use uuid::Uuid;

use super::with_query;
use crate::components::chatter::format_timestamp;
use crate::pages::opt_trimmed;
use crate::pages::phase2::{self as ui, DialogPanel, Mutation};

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

/// What the list shows; kept in the address, also in that of a recall opened from it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Filter {
    q: String,
    status: &'static str,
}

impl Filter {
    fn new(get: impl Fn(&str) -> Option<String>) -> Self {
        let status = get("status").unwrap_or_default();
        Self {
            q: get("q").unwrap_or_default(),
            status: known(&status),
        }
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        let status = (self.status != STATUSES[0].0).then(|| self.status.to_owned());
        [("q", opt_trimmed(&self.q)), ("status", status)]
            .into_iter()
            .filter_map(|(key, value)| Some((key, value?)))
            .collect()
    }

    fn params(&self, offset: i64) -> ListRecallsParams {
        ListRecallsParams {
            status: (self.status != "all").then(|| self.status.to_owned()),
            q: opt_trimmed(&self.q),
            limit: Some(LIMIT),
            offset: Some(offset),
        }
    }
}

fn known(status: &str) -> &'static str {
    STATUSES
        .iter()
        .find(|(known, _)| *known == status)
        .unwrap_or(&STATUSES[0])
        .0
}

/// `path` with the filter of the list that the recall was opened from. Tracks the address.
pub(super) fn keep_filter(path: &str) -> String {
    use_query_map().with(|query| with_query(path, &Filter::new(|key| query.get(key)).query()))
}

#[component]
pub fn RecallsPage() -> impl IntoView {
    let navigate = StoredValue::new_local(use_navigate());
    let filter =
        RwSignal::new(use_query_map().with_untracked(|query| Filter::new(|key| query.get(key))));
    let offset = RwSignal::new(0);
    let recalls = ui::load(RwSignal::new(0), move |client| {
        let params = filter.with(|f| f.params(offset.get()));
        async move { client.list_recalls(&params).await }
    });
    let remember = move || {
        let address = filter.with_untracked(|f| with_query(PATH, &f.query()));
        let options = NavigateOptions {
            replace: true,
            scroll: false,
            ..Default::default()
        };
        navigate.with_value(|navigate| navigate(&address, options));
    };
    view! {
        <div class="tc-stack-md" data-target="recalls-page">
            <div>
                {ui::link("← Inventory", "/stock")}
                <h1 class="tc-page-title">"Recalls"</h1>
                <p class="tc-page-subtitle">"Goods that are called back from customers. Start a recall from the trace of a lot or serial number."</p>
            </div>
            <div class="tc-toolbar">
                <input type="search" class="tc-input tc-maxw-240" placeholder="Search recalls..."
                    aria-label="Search recalls" data-target="recalls-search"
                    prop:value=move || filter.with(|f| f.q.clone())
                    on:input=move |ev| { offset.set(0); filter.update(|f| f.q = event_target_value(&ev)); }
                    on:change=move |_| remember() />
                <select class="tc-select tc-maxw-240" aria-label="Status" data-target="recalls-status"
                    on:change=move |ev| {
                        offset.set(0);
                        filter.update(|f| f.status = known(&event_target_value(&ev)));
                        remember();
                    }>
                    {STATUSES.map(|(status, label)| view! {
                        <option value=status selected=move || filter.with(|f| f.status == status)>{label}</option>
                    }).collect_view()}
                </select>
            </div>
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_shows_open_recalls_at_first() {
        let filter = Filter::new(|_| None);
        assert!(filter.query().is_empty());
        assert_eq!(filter.params(50).status.as_deref(), Some("open"));
        assert_eq!(filter.params(50).offset, Some(50));
        // A status there is not is as none.
        assert_eq!(Filter::new(|_| Some("gone".into())).status, "open");
    }

    #[test]
    fn the_address_holds_the_filter() {
        for (status, _) in STATUSES {
            let filter = Filter {
                q: "L 1".into(),
                status,
            };
            let query = filter.query();
            let read = |key: &str| {
                let found = query.iter().find(|(k, _)| *k == key);
                found.map(|(_, value)| value.clone())
            };
            assert_eq!(Filter::new(read), filter);
        }
        let all = Filter::new(|key| (key == "status").then(|| "all".into()));
        assert_eq!(all.params(0).status, None);
    }
}
