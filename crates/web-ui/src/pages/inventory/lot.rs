//! One lot (`/stock/lots/:id`, ADR 0160): its status and why, where it is, and what was decided
//! about it.

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_params_map, use_query_map};
use rust_decimal::Decimal;
use tradocraft_api_client::inventory::{ListStockParams, Lot, LotDetail, LotStatusInput, StockRow};
use tradocraft_api_client::ApiError;
use uuid::Uuid;

use super::lots::Filter;
use super::{lot_note, EditLotModal};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::inputs::format_decimal_clean;
use crate::components::shell::app_href;
use crate::pages::phase2::{self as ui, DialogPanel, Mutation, Status};

pub(super) const STATUSES: [(&str, &str); 3] = [
    ("available", "Available"),
    ("quarantine", "In quarantine"),
    ("blocked", "Blocked"),
];

/// A decision about a lot: from the status that is shown to another one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Step {
    from: &'static str,
    to: &'static str,
}

impl Step {
    fn title(self) -> &'static str {
        match self.to {
            "available" => "Release",
            "quarantine" => "Put in quarantine",
            _ => "Block",
        }
    }

    fn needs_reason(self) -> bool {
        self.to != "available"
    }
}

/// What may be decided: whoever handles stock can stop a lot, making it freer takes an
/// administrator.
fn steps(status: &str, can_write: bool, can_admin: bool) -> Vec<Step> {
    let place = |status: &str| STATUSES.iter().position(|(s, _)| *s == status);
    let Some(now) = place(status) else {
        return Vec::new();
    };
    STATUSES
        .iter()
        .enumerate()
        .filter(|(to, _)| {
            if *to < now {
                can_admin
            } else {
                *to > now && can_write
            }
        })
        .map(|(_, (to, _))| Step {
            from: STATUSES[now].0,
            to,
        })
        .collect()
}

pub(super) fn status_label(status: &str) -> &str {
    STATUSES
        .iter()
        .find(|(s, _)| *s == status)
        .map_or(status, |(_, label)| label)
}

pub(super) fn status_badge(status: &str) -> AnyView {
    let class = match status {
        "quarantine" => "tc-badge tc-badge-warning",
        "blocked" => "tc-badge tc-badge-error",
        _ => "tc-badge",
    };
    view! { <span class=class>{status_label(status).to_owned()}</span> }.into_any()
}

/// The number of a lot with what is wrong with it, as a link to its page.
pub(super) fn lot_link(id: Option<Uuid>, number: &str, status: Option<&str>) -> AnyView {
    let label = format!("{number}{}", lot_note(status));
    match id {
        Some(id) => ui::link(label, &format!("/stock/lots/{id}")),
        None => ui::text(label),
    }
}

/// Everywhere the lot lies.
async fn places(
    client: tradocraft_api_client::Client,
    lot: Uuid,
) -> Result<Vec<StockRow>, ApiError> {
    let mut rows = Vec::new();
    loop {
        let page = client
            .list_stock(&ListStockParams {
                lot_id: Some(lot),
                limit: Some(1000),
                offset: Some(rows.len() as i64),
                ..Default::default()
            })
            .await?;
        let last = page.items.is_empty();
        rows.extend(page.items);
        if last || rows.len() as i64 >= page.total {
            return Ok(rows);
        }
    }
}

/// The filter of the list that the lot was opened from. Tracks the address.
pub(super) fn list_filter() -> Filter {
    use_query_map().with(|query| Filter::new(|key| query.get(key)))
}

#[component]
pub fn LotPage() -> impl IntoView {
    let id = use_params_map();
    let id = Memo::new(move |_| {
        id.with(|p| p.get("id"))
            .and_then(|id| id.parse::<Uuid>().ok())
    });
    let revision = RwSignal::new(0);
    let mutation = Mutation::new(revision);
    let fb = Feedback::new();
    let edit = RwSignal::new(None::<Lot>);
    let asking = RwSignal::new(None::<(Uuid, Step)>);
    let detail = ui::load(revision, move |client| {
        let id = id.get();
        async move {
            match id {
                Some(id) => client.get_lot(id).await.map(Some),
                None => Ok(None),
            }
        }
    });
    // Apart from the lot: the status matters, also when the places cannot be read.
    let stock = ui::load(revision, move |client| {
        let id = id.get();
        async move {
            match id {
                Some(id) => places(client, id).await,
                None => Ok(Vec::new()),
            }
        }
    });
    view! {
        <div class="tc-stack-md" data-target="lot-page">
            {move || ui::link("← Lots", &list_filter().on("/stock/lots"))}
            <FeedbackView fb=fb prefix="lot" />
            <Status mutation />
            {ui::loaded(detail, move |detail| match detail {
                Some(detail) => view! {
                    {head(&detail.lot, asking, edit, mutation)}
                    <section data-target="lot-places">
                        <h2>"Stock by location"</h2>
                        {ui::loaded(stock, |rows| ui::table(
                            &["Location", "On hand", "Reserved"],
                            rows.iter().map(|r| vec![
                                ui::text(&r.location),
                                ui::text(quantity(r.on_hand, &r.unit)),
                                ui::text(format_decimal_clean(r.reserved)),
                            ]).collect(),
                            "Nothing in stock.",
                        ))}
                    </section>
                    {history(&detail)}
                }.into_any(),
                None => view! { <p class="tc-alert-error" role="alert">"There is no such lot."</p> }.into_any(),
            })}
            {move || asking.get().map(|(lot, step)| view! { <StepDialog lot step asking mutation /> })}
            <EditLotModal target_lot=edit fb=fb
                on_done=Callback::new(move |()| revision.update(|n| *n += 1)) />
        </div>
    }
}

fn quantity(value: Decimal, unit: &str) -> String {
    format!("{} {unit}", format_decimal_clean(value))
}

fn head(
    lot: &Lot,
    asking: RwSignal<Option<(Uuid, Step)>>,
    edit: RwSignal<Option<Lot>>,
    mutation: Mutation,
) -> AnyView {
    let can_write = ui::can("inventory.write");
    let can_admin = ui::can("inventory.admin");
    let stopped = lot.status != "available";
    let id = lot.id;
    let buttons = steps(&lot.status, can_write, can_admin)
        .into_iter()
        .map(|step| {
            view! {
                <button type="button" class="tc-btn" class:tc-btn-primary=!step.needs_reason()
                    data-target=format!("lot-to-{}", step.to)
                    disabled=move || mutation.pending.get()
                    on:click=move |_| { mutation.message.set(None); asking.set(Some((id, step))); }>
                    {step.title()}
                </button>
            }
        })
        .collect_view();
    let own = lot.clone();
    let fact = |label: &'static str, value: String| {
        (!value.is_empty())
            .then(|| view! { <div><dt class="tc-label">{label}</dt><dd class="tc-m-0">{value}</dd></div> })
    };
    view! {
        <div class="tc-page-header">
            <div>
                <h1 class="tc-page-title">
                    {format!("Lot {} ", lot.lot_number)}
                    <span data-target="lot-status">{status_badge(&lot.status)}</span>
                </h1>
                <p class="tc-page-subtitle">{ui::link(
                    format!("{} · {}", lot.product_code, lot.product_name),
                    &format!("/stock/products/{}", lot.product_id),
                )}</p>
            </div>
            <div class="tc-header-actions tc-wrap">
                {buttons}
                {move || view! {
                    <A href=app_href(&list_filter().on(&format!("/stock/lots/{id}/trace")))
                        attr:class="tc-btn" attr:data-target="lot-trace">"Trace"</A>
                }}
                {can_write.then(|| view! {
                    <button type="button" class="tc-btn" data-target="lot-edit"
                        on:click=move |_| edit.set(Some(own.clone()))>"Expiry date and notes"</button>
                })}
            </div>
        </div>
        <dl class="tc-detail-grid" data-target="lot-facts">
            {fact("On hand", quantity(lot.on_hand, &lot.unit))}
            {fact("Reserved", quantity(lot.reserved, &lot.unit))}
            {fact("Expiry date", lot.expiry_date.map(|d| d.to_string()).unwrap_or_default())}
            {fact("Reason", lot.status_reason.clone())}
            {fact("Notes", lot.notes.clone())}
        </dl>
        {stopped.then(|| view! {
            <p class="tc-m-0">"This lot counts as stock, but it cannot be reserved, shipped or used. It can be moved, counted and scrapped."</p>
            {(lot.reserved > Decimal::ZERO).then(|| view! {
                <p class="tc-alert-error" data-target="lot-reserved">{format!(
                    "{} is reserved in this lot and covers nothing. Reserve again on the orders to take other stock.",
                    quantity(lot.reserved, &lot.unit),
                )}</p>
            })}
            {(can_write && !can_admin).then(|| view! {
                <p class="tc-muted tc-m-0" data-target="lot-release-help">"An inventory administrator can release it."</p>
            })}
        })}
    }
    .into_any()
}

fn history(detail: &LotDetail) -> Option<AnyView> {
    let rows: Vec<_> = detail
        .history
        .iter()
        .map(|h| {
            vec![
                ui::text(match h.from_status {
                    Some(_) => status_label(&h.to_status),
                    None => "Arrived in quarantine",
                }),
                ui::text(&h.reason),
                ui::text(&h.changed_by_name),
                ui::text(format_timestamp(h.changed_at)),
            ]
        })
        .collect();
    (!rows.is_empty()).then(|| {
        view! {
            <section data-target="lot-history">
                <h2>"What was decided"</h2>
                {ui::table(&["Status", "Reason", "By", "When (UTC)"], rows, "")}
            </section>
        }
        .into_any()
    })
}

#[component]
fn StepDialog(
    lot: Uuid,
    step: Step,
    asking: RwSignal<Option<(Uuid, Step)>>,
    mutation: Mutation,
) -> impl IntoView {
    let reason = RwSignal::new(String::new());
    let refusal = RwSignal::new(None::<String>);
    let title = step.title();
    let save = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let reason = reason.with_untracked(|r| r.trim().to_owned());
        if step.needs_reason() && reason.is_empty() {
            return refusal.set(Some("Give a reason.".into()));
        }
        refusal.set(None);
        // What was shown: someone else may have decided meanwhile.
        let body = LotStatusInput {
            from: step.from.into(),
            to: step.to.into(),
            reason,
        };
        mutation.run(
            move |c| async move { Ok(c.set_lot_status(lot, &body).await) },
            move |result| {
                match result {
                    Ok(_) => {
                        asking.set(None);
                        mutation.saved(match step.to {
                            "available" => "The lot is released.",
                            "quarantine" => "The lot is in quarantine.",
                            _ => "The lot is blocked.",
                        });
                    }
                    // The step is not possible any more: show what the lot is now.
                    Err(err @ ApiError::Http { status: 409, .. }) => {
                        asking.set(None);
                        mutation.revision.update(|n| *n += 1);
                        return Err(err.user_message());
                    }
                    // The dialog stays open with the reason.
                    Err(err) => {
                        refusal.try_set(Some(err.user_message()));
                    }
                }
                Ok(())
            },
        );
    };
    let close = move || {
        if !mutation.pending.get_untracked() {
            asking.set(None);
        }
    };
    view! {
        <DialogPanel title on_close=Callback::new(move |()| close())>
            <form on:submit=save novalidate=true>
                <h2>{title}</h2>
                {move || refusal.get().map(|text| view! { <p class="tc-alert-error" role="alert">{text}</p> })}
                <label class="tc-phase-field">
                    <span>{if step.needs_reason() { "Reason" } else { "Reason (optional)" }}</span>
                    <input class="tc-input" type="text" autofocus=true data-target="lot-reason"
                        prop:value=move || reason.get() on:input=move |ev| reason.set(event_target_value(&ev)) />
                </label>
                <div class="tc-phase-actions">
                    <button type="submit" class="tc-btn tc-btn-primary" data-target="lot-confirm"
                        disabled=move || mutation.pending.get()>{title}</button>
                    <button type="button" class="tc-btn" on:click=move |_| close()>"Cancel"</button>
                </div>
            </form>
        </DialogPanel>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stopping_is_easy_and_releasing_is_not() {
        let to = |status, write, admin| -> Vec<&str> {
            steps(status, write, admin).iter().map(|s| s.to).collect()
        };
        assert_eq!(to("available", true, false), ["quarantine", "blocked"]);
        assert_eq!(to("quarantine", true, false), ["blocked"]);
        assert!(to("blocked", true, false).is_empty());
        assert_eq!(to("quarantine", true, true), ["available", "blocked"]);
        assert_eq!(to("blocked", true, true), ["available", "quarantine"]);
        assert!(to("available", false, false).is_empty());
        // A status this page does not know is only shown.
        assert!(to("lost", true, true).is_empty());
        assert_eq!(status_label("lost"), "lost");
    }

    #[test]
    fn only_a_release_goes_without_a_reason() {
        for step in steps("quarantine", true, true) {
            assert_eq!(step.from, "quarantine");
            assert_eq!(step.needs_reason(), step.to == "blocked");
        }
    }
}
