//! Order deep-parity extras: edit order, cancel order, revisions + revision PDF,
//! priority updates, priority history, and portal priority requests.

use chrono::NaiveDate;
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use tradocraft_api_client::sales::{
    CancelOrderInput, DismissRequestInput, Order, OrderEditInput, OrderLineEdit, PriorityChange,
    PriorityInput, PriorityRequest,
};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::files::download_api_pdf;
use crate::pages::opt_trimmed;
use crate::state::AppContext;

/// The delivery date of a line in the edit form.
#[derive(Clone)]
struct LineDate {
    position: i32,
    name: String,
    /// What the line had when the form was opened.
    opened: Option<NaiveDate>,
    typed: String,
}

impl LineDate {
    fn new(position: i32, name: &str, opened: Option<NaiveDate>) -> Self {
        Self {
            position,
            name: name.to_owned(),
            opened,
            typed: opened.map(|d| d.to_string()).unwrap_or_default(),
        }
    }

    /// The date to save. One that was not changed here stays as it is `now`: a colleague may have
    /// changed it since the form was opened.
    fn to_save(&self, now: Option<NaiveDate>) -> Option<NaiveDate> {
        let typed = self.typed.parse().ok();
        if typed == self.opened {
            now
        } else {
            typed
        }
    }
}

/// Deep-parity controls for an open order drawer.
#[component]
pub fn OrderDetailExtras(
    order: Signal<Option<Order>>,
    on_updated: Callback<Order>,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let busy = RwSignal::new(0_u32);

    // Edit form state
    let show_edit = RwSignal::new(false);
    let edit_ref = RwSignal::new(String::new());
    let edit_notes = RwSignal::new(String::new());
    let edit_country = RwSignal::new(String::new());
    let edit_lines = RwSignal::new(Vec::<LineDate>::new());

    // Cancel form state
    let show_cancel = RwSignal::new(false);
    let cancel_reason = RwSignal::new(String::new());

    // Priority & requests state
    let priority_val = RwSignal::new("normal".to_string());
    let priority_reason = RwSignal::new(String::new());
    let priority_history = RwSignal::new(Vec::<PriorityChange>::new());
    let priority_requests = RwSignal::new(Vec::<PriorityRequest>::new());
    let loaded_for = RwSignal::new(Option::<Uuid>::None);
    let aux_guard = RequestGuard::new();
    let viewed_rev = RwSignal::new(Option::<Order>::None);

    let load_aux = move |oid: Uuid| {
        let token = aux_guard.bump();
        spawn_api(
            ctx,
            move |c| async move {
                let hist = c.list_order_priority_history(oid).await?;
                let reqs = c.list_order_priority_requests(oid).await?;
                Ok::<_, tradocraft_api_client::ApiError>((hist, reqs))
            },
            move |res| {
                if !aux_guard.is_current(token) {
                    return;
                }
                if let Ok((h, r)) = res {
                    set_alive(priority_history, h);
                    set_alive(priority_requests, r);
                    set_alive(loaded_for, Some(oid));
                }
            },
        );
    };

    Effect::new(move |_| {
        let Some(o) = order.get() else {
            return;
        };
        let oid = o.order.id;
        if loaded_for.get_untracked() != Some(oid) {
            set_alive(edit_ref, o.order.customer_reference.clone());
            set_alive(edit_notes, o.notes.clone());
            set_alive(
                edit_country,
                o.order.delivery_country_code.clone().unwrap_or_default(),
            );
            set_alive(priority_val, o.order.priority.clone());
            set_alive(viewed_rev, None);
            load_aux(oid);
        }
    });

    let on_save_edit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(o) = order.get_untracked() else {
            return;
        };
        let oid = o.order.id;
        let lines = o
            .lines
            .iter()
            .map(|l| {
                let delivery_date = edit_lines.with_untracked(|lines| {
                    lines
                        .iter()
                        .find(|line| line.position == l.position)
                        .map_or(l.delivery_date, |line| line.to_save(l.delivery_date))
                });
                OrderLineEdit {
                    position: l.position,
                    quantity: l.quantity,
                    line_discount_percent: l.line_discount_percent,
                    description: Some(l.description.clone()),
                    delivery_date,
                    clear_delivery_date: delivery_date.is_none(),
                }
            })
            .collect();
        let req = OrderEditInput {
            expected_version: Some(o.version),
            customer_reference: opt_trimmed(&edit_ref.get_untracked()),
            notes: edit_notes.get_untracked().trim().to_string(),
            delivery_country_code: opt_trimmed(&edit_country.get_untracked()),
            power_grid_id: o.order.power_grid_id,
            clear_power_grid: None,
            purpose: opt_trimmed(&o.order.purpose),
            lines,
        };
        busy.update(|b| *b += 1);
        spawn_api(
            ctx,
            move |c| async move { c.update_order(oid, &req).await },
            move |res| {
                busy.try_update(|b| *b = b.saturating_sub(1));
                match res {
                    Ok(updated) => {
                        set_alive(show_edit, false);
                        fb.ok("Order updated.");
                        on_updated.run(updated);
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    let on_cancel_order = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(o) = order.get_untracked() else {
            return;
        };
        let reason = cancel_reason.get_untracked().trim().to_string();
        if reason.is_empty() {
            fb.fail("Cancellation reason is required.");
            return;
        }
        let oid = o.order.id;
        busy.update(|b| *b += 1);
        spawn_api(
            ctx,
            move |c| async move { c.cancel_order(oid, &CancelOrderInput { reason }).await },
            move |res| {
                busy.try_update(|b| *b = b.saturating_sub(1));
                match res {
                    Ok(updated) => {
                        set_alive(show_cancel, false);
                        set_alive(cancel_reason, String::new());
                        fb.ok("Order cancelled.");
                        on_updated.run(updated);
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    let on_set_priority = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(o) = order.get_untracked() else {
            return;
        };
        let reason = priority_reason.get_untracked().trim().to_string();
        if reason.is_empty() {
            fb.fail("Priority change reason is required.");
            return;
        }
        let oid = o.order.id;
        let req = PriorityInput {
            priority: priority_val.get_untracked(),
            reason,
            request_id: None,
        };
        busy.update(|b| *b += 1);
        spawn_api(
            ctx,
            move |c| async move { c.set_order_priority(oid, &req).await },
            move |res| {
                busy.try_update(|b| *b = b.saturating_sub(1));
                match res {
                    Ok(updated) => {
                        set_alive(priority_reason, String::new());
                        fb.ok("Priority updated.");
                        on_updated.run(updated);
                        load_aux(oid);
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    view! {
        <Show when=move || order.with(Option::is_some)>
            {move || order.get().map(|o| {
                let oid = o.order.id;
                let rev_status = o.revision_status.clone();
                let is_cancelled = o.order.status == "cancelled";
                let num = o.order.number.clone();
                let revisions = o.revisions.clone();

                view! {
                    <div class="tc-card" style="padding: var(--space-sm); display: flex; flex-direction: column; gap: var(--space-sm);" data-target="order-extras">
                        <div class="tc-toolbar tc-wrap">
                            {(rev_status == "draft" && !is_cancelled).then(|| view! {
                                <button type="button" class="tc-btn tc-btn-sm" data-target="order-edit-toggle"
                                    on:click=move |_| {
                                        // Opened again: from what is stored now.
                                        edit_lines.set(order.with_untracked(|o| o.iter().flat_map(|o| &o.lines)
                                            .map(|l| LineDate::new(l.position, &l.description, l.delivery_date))
                                            .collect()));
                                        show_edit.update(|v| *v = !*v);
                                    }>
                                    "Edit Order"
                                </button>
                            })}
                            {(!is_cancelled).then(|| view! {
                                <button type="button" class="tc-btn tc-btn-sm" data-target="order-create-revision"
                                    disabled={move || busy.get() > 0}
                                    on:click=move |_| {
                                        busy.update(|b| *b += 1);
                                        spawn_api(
                                            ctx,
                                            move |c| async move { c.create_order_revision(oid).await },
                                            move |res| {
                                                busy.try_update(|b| *b = b.saturating_sub(1));
                                                match res {
                                                    Ok(updated) => {
                                                        fb.ok(format!("Created order revision r{}.", updated.revision));
                                                        on_updated.run(updated);
                                                    }
                                                    Err(e) => { fb.fail(e.user_message()); }
                                                }
                                            },
                                        );
                                    }>
                                    "New Revision"
                                </button>
                            })}
                            {(!is_cancelled).then(|| view! {
                                <button type="button" class="tc-btn tc-btn-sm tc-btn-danger" data-target="order-cancel-toggle"
                                    on:click=move |_| show_cancel.update(|v| *v = !*v)>
                                    "Cancel Order"
                                </button>
                            })}
                        </div>

                        <FeedbackView fb prefix="order-extras" />

                        <Show when=move || show_edit.get()>
                            <form class="tc-form" data-target="order-edit-form" on:submit=on_save_edit>
                                <div class="tc-form-row">
                                    <label class="tc-field"><span>"Customer reference"</span>
                                        <input class="tc-input" data-target="order-edit-ref" prop:value=move || edit_ref.get()
                                            on:input=move |ev| edit_ref.set(event_target_value(&ev)) /></label>
                                    <label class="tc-field"><span>"Delivery country"</span>
                                        <input class="tc-input" data-target="order-edit-country" prop:value=move || edit_country.get()
                                            on:input=move |ev| edit_country.set(event_target_value(&ev)) /></label>
                                </div>
                                <label class="tc-field"><span>"Notes"</span>
                                    <input class="tc-input" data-target="order-edit-notes" prop:value=move || edit_notes.get()
                                        on:input=move |ev| edit_notes.set(event_target_value(&ev)) /></label>
                                <fieldset class="tc-phase-fieldset">
                                    <legend>"Delivery dates per line"</legend>
                                    <p class="tc-text-xs">"A line without a date follows the order."</p>
                                    <For each=move || edit_lines.get().into_iter().map(|line| (line.position, line.name))
                                        key=Clone::clone children=move |(position, name)| view! {
                                        <label class="tc-field"><span>{format!("{position}. {name}")}</span>
                                            <input class="tc-input" type="date" data-target=format!("order-edit-line-date-{position}")
                                                prop:value=move || edit_lines.with(|lines| lines.iter()
                                                    .find(|line| line.position == position).map(|line| line.typed.clone()).unwrap_or_default())
                                                on:input=move |ev| {
                                                    let typed = event_target_value(&ev);
                                                    edit_lines.update(|lines| {
                                                        if let Some(line) = lines.iter_mut().find(|line| line.position == position) {
                                                            line.typed = typed;
                                                        }
                                                    });
                                                } /></label>
                                    } />
                                </fieldset>
                                <div class="tc-form-actions">
                                    <button type="submit" class="tc-btn tc-btn-primary tc-btn-sm" data-target="order-edit-save"
                                        disabled={move || busy.get() > 0}>"Save Order"</button>
                                </div>
                            </form>
                        </Show>

                        <Show when=move || show_cancel.get()>
                            <form class="tc-form" data-target="order-cancel-form" on:submit=on_cancel_order>
                                <label class="tc-field"><span>"Cancellation reason *"</span>
                                    <input class="tc-input" data-target="order-cancel-reason" prop:value=move || cancel_reason.get()
                                        on:input=move |ev| cancel_reason.set(event_target_value(&ev)) /></label>
                                <div class="tc-form-actions">
                                    <button type="submit" class="tc-btn tc-btn-danger tc-btn-sm" data-target="order-cancel-submit"
                                        disabled={move || busy.get() > 0}>"Confirm Cancel"</button>
                                </div>
                            </form>
                        </Show>

                        {(!revisions.is_empty()).then(|| view! {
                            <div class="tc-fs-12" data-target="order-revisions-actions">
                                <div class="tc-label tc-mb-xs">"Revisions & PDFs"</div>
                                <div class="tc-stack-xs">
                                    {revisions.into_iter().map(|rev| {
                                        let rnum = rev.revision;
                                        let pdf_name = format!("{}-r{}.pdf", num, rnum);
                                        view! {
                                            <div class="tc-between">
                                                <span class="tc-mono">{format!("r{} ({}) · {}", rev.revision, rev.status, rev.total)}</span>
                                                <div class="tc-flex-gap-xs">
                                                    <button type="button" class="tc-btn tc-btn-sm"
                                                        data-target=format!("order-rev-view-{rnum}")
                                                        on:click=move |_| {
                                                            spawn_api(
                                                                ctx,
                                                                move |c| async move { c.get_order_revision(oid, rnum).await },
                                                                move |res| match res {
                                                                    Ok(r) => { set_alive(viewed_rev, Some(r)); }
                                                                    Err(e) => { fb.fail(e.user_message()); }
                                                                },
                                                            );
                                                        }>"View"</button>
                                                    <button type="button" class="tc-btn tc-btn-sm"
                                                        data-target=format!("order-rev-pdf-{rnum}")
                                                        on:click=move |_| {
                                                            download_api_pdf(ctx, fb, pdf_name.clone(), move |c| async move {
                                                                c.download_order_revision_pdf(oid, rnum).await
                                                            });
                                                        }>"PDF"</button>
                                                </div>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        })}

                        {move || viewed_rev.get().map(|vr| view! {
                            <div class="tc-card" style="padding: var(--space-xs); font-size: 12px;" data-target="order-viewed-revision">
                                <strong>{format!("Revision r{} ({}) — {} lines · Total {}", vr.revision, vr.revision_status, vr.lines.len(), vr.order.total)}</strong>
                            </div>
                        })}

                        <form class="tc-form" data-target="order-priority-form" on:submit=on_set_priority>
                            <div class="tc-form-row">
                                <label class="tc-field"><span>"Priority"</span>
                                    <select class="tc-select" data-target="order-priority-select"
                                        prop:value=move || priority_val.get()
                                        on:change=move |ev| priority_val.set(event_target_value(&ev))>
                                        <option value="low">"Low"</option>
                                        <option value="normal">"Normal"</option>
                                        <option value="expedite">"Expedite"</option>
                                    </select></label>
                                <label class="tc-field"><span>"Reason *"</span>
                                    <input class="tc-input" data-target="order-priority-reason" prop:value=move || priority_reason.get()
                                        on:input=move |ev| priority_reason.set(event_target_value(&ev)) /></label>
                                <div class="tc-form-actions tc-self-end">
                                    <button type="submit" class="tc-btn tc-btn-sm" data-target="order-priority-save"
                                        disabled={move || busy.get() > 0}>"Set Priority"</button>
                                </div>
                            </div>
                        </form>

                        {move || (!priority_requests.get().is_empty()).then(|| view! {
                            <div class="tc-fs-12" data-target="order-priority-requests">
                                <div class="tc-label">"Priority requests"</div>
                                <table class="tc-table">
                                    <thead><tr><th>"Requested"</th><th>"By"</th><th>"Message"</th><th>"Status"</th><th>"Actions"</th></tr></thead>
                                    <tbody>
                                        {priority_requests.get().into_iter().map(|pr| {
                                            let rid = pr.id;
                                            let pending = pr.status == "open";
                                            view! {
                                                <tr>
                                                    <td>{pr.requested_priority}</td>
                                                    <td>{pr.requested_by_name}</td>
                                                    <td>{pr.message}</td>
                                                    <td>{pr.status}</td>
                                                    <td>
                                                        {pending.then(|| view! {
                                                            <button type="button" class="tc-btn tc-btn-sm"
                                                                data-target=format!("order-pr-dismiss-{rid}")
                                                                on:click=move |_| {
                                                                    busy.update(|b| *b += 1);
                                                                    spawn_api(
                                                                        ctx,
                                                                        move |c| async move {
                                                                            c.dismiss_order_priority_request(
                                                                                oid,
                                                                                rid,
                                                                                &DismissRequestInput::default(),
                                                                            )
                                                                            .await
                                                                        },
                                                                        move |res| {
                                                                            busy.try_update(|b| *b = b.saturating_sub(1));
                                                                            match res {
                                                                                Ok(_) => {
                                                                                    fb.ok("Priority request dismissed.");
                                                                                    load_aux(oid);
                                                                                }
                                                                                Err(e) => { fb.fail(e.user_message()); }
                                                                            }
                                                                        },
                                                                    );
                                                                }>"Dismiss"</button>
                                                        })}
                                                    </td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        })}

                        {move || (!priority_history.get().is_empty()).then(|| view! {
                            <div class="tc-fs-12" data-target="order-priority-history">
                                <div class="tc-label">"Priority history"</div>
                                <table class="tc-table">
                                    <thead><tr><th>"When"</th><th>"Change"</th><th>"By"</th><th>"Reason"</th></tr></thead>
                                    <tbody>
                                        {priority_history.get().into_iter().map(|ch| view! {
                                            <tr>
                                                <td>{format_timestamp(ch.changed_at)}</td>
                                                <td>{format!("{} → {}", ch.old_priority, ch.new_priority)}</td>
                                                <td>{ch.changed_by_name}</td>
                                                <td>{ch.reason}</td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        })}
                    </div>
                }
            })}
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_date_changed_in_the_form_is_saved() {
        let [old, new]: [NaiveDate; 2] = ["2027-01-04", "2027-02-01"].map(|d| d.parse().unwrap());
        let mut line = LineDate::new(1, "Pump", None);
        // A colleague entered a date meanwhile.
        assert_eq!(line.to_save(Some(new)), Some(new));
        line.typed = old.to_string();
        assert_eq!(line.to_save(Some(new)), Some(old));
        let mut line = LineDate::new(1, "Pump", Some(old));
        assert_eq!(line.to_save(Some(old)), Some(old));
        line.typed = String::new();
        assert_eq!(line.to_save(Some(old)), None);
    }
}
