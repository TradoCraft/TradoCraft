//! Picking a list (`/delivery/pick-lists/:id`), one pick at a time and in walking order: scan the
//! location, then the goods, until the quantity is there (ADR 0144). Every step can be done by hand.

use leptos::prelude::*;
use rust_decimal::Decimal;
use tradocraft_api_client::picking::{
    AssignPickListInput, ConfirmPickInput, PickList, PickListLine,
};
use tradocraft_api_client::ApiError;
use uuid::Uuid;

use super::pick_walk::{Scanned, Walk};
use crate::api::ConnectionMode;
use crate::components::inputs::{format_decimal_clean, parse_decimal_input};
use crate::components::scan::ScanField;
use crate::components::shell::app_href;
use crate::pages::desk::{amount, label_of, options, per_record, Desk};
use crate::pages::phase2::{self as ui, DialogPanel};
use crate::state::AppContext;

const REASONS: &[(&str, &str)] = &[
    ("too_few", "Not enough there"),
    ("not_found", "Not there"),
    ("damaged", "Damaged"),
    ("other", "Other"),
];

#[component]
pub fn PickPage() -> impl IntoView {
    per_record(|id, connection| view! { <Pick id connection /> })
}

/// Why less was picked, and what happens with the rest.
struct Short {
    reason: String,
    note: String,
    action: String,
}

#[derive(Clone, Copy)]
struct Picking {
    id: Uuid,
    desk: Desk,
    walk: RwSignal<Option<Walk>>,
    /// Why the list could not be read.
    failed: RwSignal<Option<String>>,
}

impl Picking {
    async fn load(self) {
        let id = self.id;
        match self
            .desk
            .call(|c| async move { c.get_pick_list(id).await })
            .await
        {
            Some(Ok(list)) => self.show(list),
            Some(Err(err)) => {
                self.failed.try_set(Some(err.user_message()));
            }
            None => {}
        }
    }

    fn show(self, list: PickList) {
        self.failed.try_set(None);
        self.walk.try_update(|walk| match walk {
            Some(walk) => walk.show(list),
            None => *walk = Some(Walk::new(list)),
        });
    }

    /// Shows the answer of a change; false when it was refused, with the reason on the screen.
    async fn changed(self, result: Option<Result<PickList, ApiError>>) -> bool {
        match result {
            Some(Ok(list)) => {
                self.show(list);
                true
            }
            Some(Err(err)) => {
                // Somebody else may have picked, or the answer got lost: show the list as it is.
                // Without a connection, confirming the same again is harmless.
                let id = self.id;
                if let Some(Ok(list)) = self
                    .desk
                    .call(|c| async move { c.get_pick_list(id).await })
                    .await
                {
                    self.show(list);
                }
                self.desk.fail(err.user_message());
                false
            }
            None => false,
        }
    }

    async fn confirm(self, quantity: Decimal, short: Option<Short>) {
        let Some(Some((line, scanned))) = self.walk.try_with_untracked(|walk| {
            let walk = walk.as_ref()?;
            Some((walk.line()?.clone(), walk.scanned()))
        }) else {
            return;
        };
        let look_elsewhere = short.as_ref().is_some_and(|s| s.action == "reallocate");
        let (location_id, lot_id, serial_unit_id) = scanned;
        let mut body = ConfirmPickInput {
            quantity,
            location_id,
            lot_id,
            serial_unit_id,
            ..Default::default()
        };
        if let Some(short) = short {
            body.short_reason = Some(short.reason);
            body.short_note = short.note;
            body.short_action = Some(short.action);
        }
        let (id, line_id) = (self.id, line.id);
        let result = self
            .desk
            .call(|c| async move { c.confirm_pick(id, line_id, &body).await })
            .await;
        if !self.changed(result).await {
            return;
        }
        let found = self
            .walk
            .try_with_untracked(|walk| {
                let lines = &walk.as_ref()?.list.lines;
                lines
                    .iter()
                    .find(|l| l.id == line_id)
                    .map(|l| l.reallocated_quantity)
            })
            .flatten()
            .unwrap_or_default();
        self.desk.ok(if !look_elsewhere {
            format!(
                "{}: {} picked",
                line.product_code,
                amount(quantity, &line.unit)
            )
        } else if found > Decimal::ZERO {
            format!(
                "{} found elsewhere and added to the list",
                amount(found, &line.unit)
            )
        } else {
            "Nothing found elsewhere: it stays open on the order.".into()
        });
    }

    async fn scan(self, code: String) {
        // Scans that came in before the last pick was done.
        if !self
            .walk
            .try_with_untracked(|w| w.as_ref().is_some_and(|w| w.line().is_some()))
            .unwrap_or(false)
        {
            return;
        }
        let result = match self.desk.call(|c| async move { c.scan(&code).await }).await {
            Some(Ok(result)) => result,
            Some(Err(err)) => return self.desk.fail(err.user_message()),
            None => return,
        };
        let Some(Some(scanned)) = self
            .walk
            .try_update(|walk| walk.as_mut().map(|walk| walk.scan(&result)))
        else {
            return;
        };
        match scanned {
            Ok(Scanned::Counted(text)) => self.desk.ok(text),
            Ok(Scanned::Complete(quantity)) => self.confirm(quantity, None).await,
            Err(text) => self.desk.fail(text),
        }
    }

    fn run(self, work: impl std::future::Future<Output = ()> + 'static) {
        self.desk.run(work, move |code| self.scan(code));
    }

    /// Whether the pick can be confirmed by hand; says what is missing when it cannot.
    fn complete_enough(self) -> bool {
        let missing = self
            .walk
            .with_untracked(|walk| walk.as_ref().and_then(Walk::missing));
        if let Some(missing) = missing {
            self.desk.fail(format!("{missing} first."));
        }
        missing.is_none()
    }

    fn pick_all(self) {
        let quantity = self
            .walk
            .with_untracked(|w| w.as_ref().and_then(Walk::line).map(|l| l.quantity));
        if let Some(quantity) = quantity
            && self.complete_enough()
        {
            self.run(self.confirm(quantity, None));
        }
    }

    fn choose(self, change: impl FnOnce(&mut Walk)) {
        self.desk.message.set(None);
        self.walk.update(|walk| {
            if let Some(walk) = walk {
                change(walk);
            }
        });
    }
}

#[component]
fn Pick(id: Uuid, connection: ConnectionMode) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let picking = Picking {
        id,
        desk: Desk::new(connection),
        walk: RwSignal::new(None),
        failed: RwSignal::new(None),
    };
    let (desk, walk) = (picking.desk, picking.walk);
    picking.run(picking.load());

    let less = RwSignal::new(false);
    let closing = RwSignal::new(false);
    let line = Memo::new(move |_| walk.with(|w| w.as_ref().and_then(Walk::line).cloned()));
    let summary = Memo::new(move |_| walk.with(|w| w.as_ref().map(|w| w.list.summary.clone())));
    let lines = Memo::new(move |_| {
        walk.with(|w| w.as_ref().map(|w| w.list.lines.clone()).unwrap_or_default())
    });
    let me = move || ctx.session.with(|s| s.as_ref().map(|s| s.me.user_id));
    let can_pick = Memo::new(move |_| ui::can("delivery.ship"));
    let can_manage = Memo::new(move |_| can_pick.get() || ui::can("delivery.write"));
    let is_open =
        Memo::new(move |_| summary.with(|s| s.as_ref().is_some_and(|s| s.status == "open")));
    let picks = Memo::new(move |_| can_pick.get() && line.with(Option::is_some));
    let take = move |_| {
        let Some(user) = me() else { return };
        picking.run(async move {
            let body = AssignPickListInput {
                user_id: Some(user),
            };
            let result = desk
                .call(|c| async move { c.assign_pick_list(id, &body).await })
                .await;
            picking.changed(result).await;
        });
    };
    let close = move |_| {
        closing.set(false);
        picking.run(async move {
            let result = desk
                .call(|c| async move { c.close_pick_list(id).await })
                .await;
            if picking.changed(result).await {
                desk.message.try_set(None);
            }
        });
    };

    view! {
        <div class="tc-stack-md" data-target="pick-page">
            <div class="tc-page-header">
                <div>
                    {ui::link("← Pick lists", "/delivery/pick-lists")}
                    <h1 class="tc-page-title">{move || summary.get().map_or_else(|| "Pick list".into(), |s| s.number)}</h1>
                    {move || summary.get().map(|s| {
                        let done = s.line_count - s.open_count;
                        let place = if s.zone.is_empty() {s.warehouse_code} else {format!("{} · {}", s.warehouse_code, s.zone)};
                        let who = s.assigned_to_name.unwrap_or_else(|| "anybody".into());
                        view! {
                            <p class="tc-page-subtitle" data-target="pick-progress">
                                {format!("{done} of {} done · {place} · picked by {who}", s.line_count)}
                            </p>
                        }
                    })}
                </div>
                <Show when=move || is_open.get() && can_manage.get()>
                    <div class="tc-header-actions tc-wrap">
                        <Show when=move || me().is_some() && summary.with(|s| s.as_ref().and_then(|s| s.assigned_to)) != me()>
                            <button type="button" class="tc-btn" data-target="pick-take"
                                disabled=move || desk.busy.get() on:click=take>"I pick this list"</button>
                        </Show>
                        <button type="button" class="tc-btn" data-target="pick-close"
                            disabled=move || desk.busy.get() on:click=move |_| closing.set(true)>"Close list"</button>
                    </div>
                </Show>
            </div>

            {move || picking.failed.get().map(|text| view! {
                <p class="tc-alert-error" role="alert">{text}</p>
                <button type="button" class="tc-btn" disabled=move || desk.busy.get()
                    on:click=move |_| picking.run(picking.load())>"Try again"</button>
            })}
            <Show when=move || walk.with(Option::is_none) && picking.failed.with(Option::is_none)>
                <p role="status">"Loading…"</p>
            </Show>

            <div class="tc-scan-columns">
                <div class="tc-stack-md">
                    <Show when=move || picks.get()>
                        <ScanField message=desk.message
                            label=Signal::derive(move || walk.with(|w| w.as_ref().map(Walk::prompt).unwrap_or_default()))
                            on_scan=Callback::new(move |code| desk.scanned(code, move |code| picking.scan(code))) />
                    </Show>
                    // The scan field shows it while there is one.
                    <Show when=move || !picks.get()>
                        {move || desk.message.get().map(|message| match message {
                            Ok(text) => view! { <p class="tc-alert-success" role="status">{text}</p> }.into_any(),
                            Err(text) => view! { <p class="tc-alert-error" role="alert">{text}</p> }.into_any(),
                        })}
                    </Show>
                    {move || line.get().map(|line| current(&line, walk))}
                    <Show when=move || picks.get()>
                        <div class="tc-scan-buttons">
                            <button type="button" class="tc-btn tc-btn-primary" data-target="pick-all"
                                disabled=move || desk.busy.get() on:click=move |_| picking.pick_all()>
                                {move || line.get().map(|l| format!("{} picked", amount(l.quantity, &l.unit)))}
                            </button>
                            <button type="button" class="tc-btn" data-target="pick-less"
                                disabled=move || desk.busy.get() on:click=move |_| less.set(true)>"Less found"</button>
                            <Show when=move || summary.with(|s| s.as_ref().is_some_and(|s| s.open_count > 1))>
                                <button type="button" class="tc-btn" data-target="pick-skip"
                                    disabled=move || desk.busy.get() on:click=move |_| picking.choose(Walk::skip)>"Later"</button>
                            </Show>
                        </div>
                    </Show>
                    {move || summary.get().filter(|s| s.status != "open").map(|s| done(&s.status, &lines.get()))}
                </div>
                <div class="tc-stack-md">
                    <ol class="tc-pick-lines" aria-label="Picks">
                        {move || lines.get().into_iter().map(|l| pick_line(&l, line, picking)).collect_view()}
                    </ol>
                    {move || summary.get().filter(|s| !s.notes.is_empty()).map(|s| view! { <p>{format!("Notes: {}", s.notes)}</p> })}
                </div>
            </div>

            {move || less.get().then(|| untrack(move || {
                line.get().map(|line| view! { <LessFound picking line open=less /> })
            }))}
            {move || closing.get().then(|| view! {
                <DialogPanel title="Close list" on_close=Callback::new(move |()| closing.set(false))>
                    <h2>"Close list"</h2>
                    <p>"The lines that are not picked yet are released, so that they can go on another list."</p>
                    <div class="tc-phase-actions">
                        <button type="button" class="tc-btn tc-btn-primary" data-target="pick-close-confirm" on:click=close>"Close list"</button>
                        <button type="button" class="tc-btn" on:click=move |_| closing.set(false)>"Cancel"</button>
                    </div>
                </DialogPanel>
            })}
        </div>
    }
}

/// The pick to do now, readable from a distance.
fn current(line: &PickListLine, walk: RwSignal<Option<Walk>>) -> AnyView {
    let place = if line.zone.is_empty() {
        line.location.clone()
    } else {
        format!("{} · {}", line.location, line.zone)
    };
    let asked = amount(line.quantity, &line.unit);
    let counted = move || walk.with(|w| w.as_ref().map(|w| w.counted).unwrap_or_default());
    let here = move || walk.with(|w| w.as_ref().is_some_and(Walk::at_location));
    view! {
        <section class="tc-card tc-pick" data-target="pick-current" aria-label="This pick">
            <p class="tc-pick-place">{place} <Show when=here><span class="tc-badge tc-badge-success">"You are here"</span></Show></p>
            <p class="tc-pick-goods"><strong>{line.product_code.clone()}</strong>" "{line.product_name.clone()}</p>
            {line.lot_number.clone().map(|lot| view! { <p class="tc-pick-goods">{format!("Lot {lot}")}</p> })}
            {line.serial_number.clone().map(|serial| view! { <p class="tc-pick-goods">{format!("Serial number {serial}")}</p> })}
            <p class="tc-pick-amount">{asked.clone()}</p>
            {move || (counted() > Decimal::ZERO).then(|| view! {
                <p class="tc-pick-goods" data-target="pick-counted">{format!("{} of {asked} scanned", format_decimal_clean(counted()))}</p>
            })}
            <p class="tc-muted">{format!("{} · {}", line.delivery_note_number, line.customer_name)}</p>
        </section>
    }
    .into_any()
}

fn line_status(line: &PickListLine) -> String {
    match line.status.as_str() {
        "open" => String::new(),
        "short" => {
            let mut text = format!(
                "short: {} of {} picked · {}",
                format_decimal_clean(line.picked_quantity.unwrap_or_default()),
                format_decimal_clean(line.quantity),
                label_of(REASONS, line.short_reason.as_deref().unwrap_or_default())
            );
            if !line.short_note.is_empty() {
                text = format!("{text} · {}", line.short_note);
            }
            text
        }
        status => status.to_owned(),
    }
}

fn pick_line(
    line: &PickListLine,
    current: Memo<Option<PickListLine>>,
    picking: Picking,
) -> AnyView {
    let id = line.id;
    let title = format!(
        "{} · {} {}",
        line.location,
        amount(line.quantity, &line.unit),
        line.product_code
    );
    let detail = [
        Some(line.delivery_note_number.clone()),
        line.lot_number.as_ref().map(|l| format!("Lot {l}")),
        line.serial_number.clone(),
        Some(line_status(line)).filter(|s| !s.is_empty()),
    ];
    let detail = detail.into_iter().flatten().collect::<Vec<_>>().join(" · ");
    let is_current = move || current.with(|c| c.as_ref().is_some_and(|c| c.id == id));
    let status = line.status.clone();
    view! {
        <li class=format!("tc-pick-line tc-pick-{status}") aria-current=move || is_current().then_some("step")>
            {if status == "open" {
                view! {
                    <button type="button" class="tc-btn tc-btn-ghost" disabled=move || picking.desk.busy.get()
                        on:click=move |_| picking.choose(|walk| walk.select(id))>{title}</button>
                }.into_any()
            } else {
                view! { <span>{title}</span> }.into_any()
            }}
            <small class="tc-muted">{detail}</small>
        </li>
    }
    .into_any()
}

/// After the last pick: the delivery notes of the list, to pack or ship.
fn done(status: &str, lines: &[PickListLine]) -> AnyView {
    let mut notes: Vec<(Uuid, String)> = Vec::new();
    for l in lines {
        if matches!(l.status.as_str(), "picked" | "short")
            && !notes.iter().any(|(id, _)| *id == l.delivery_note_id)
        {
            notes.push((l.delivery_note_id, l.delivery_note_number.clone()));
        }
    }
    let text = if status == "cancelled" {
        "This list is cancelled."
    } else {
        "Everything on this list is done."
    };
    view! {
        <section class="tc-card" data-target="pick-done">
            <h2 class="tc-m-0 tc-fs-16">{text}</h2>
            <div class="tc-phase-actions">
                {notes.into_iter().map(|(id, number)| view! {
                    <leptos_router::components::A href=app_href(&format!("/delivery/{id}/pack")) attr:class="tc-btn">
                        {format!("Pack {number}")}
                    </leptos_router::components::A>
                }).collect_view()}
            </div>
        </section>
    }
    .into_any()
}

/// A pick of less than asked: how much, why, and what to do with the rest.
#[component]
fn LessFound(picking: Picking, line: PickListLine, open: RwSignal<bool>) -> impl IntoView {
    let counted = picking
        .walk
        .with_untracked(|w| w.as_ref().map(|w| w.counted).unwrap_or_default());
    let quantity = RwSignal::new(format_decimal_clean(counted));
    let reason = RwSignal::new("too_few".to_owned());
    let note = RwSignal::new(String::new());
    let action = RwSignal::new("back_order".to_owned());
    let error = RwSignal::new(None::<String>);
    let asked = line.quantity;
    let asked_text = amount(line.quantity, &line.unit);
    let title = format!("{} · Less found", line.product_code);
    let save = {
        let asked_text = asked_text.clone();
        move |_| {
            let Some(found) =
                parse_decimal_input(&quantity.get_untracked()).filter(|q| *q >= Decimal::ZERO)
            else {
                error.set(Some("Enter a number of 0 or more.".into()));
                return;
            };
            if found > asked {
                error.set(Some(format!("More than asked: only {asked_text} to pick.")));
                return;
            }
            open.set(false);
            if found > Decimal::ZERO && !picking.complete_enough() {
                return;
            }
            let short = (found != asked).then(|| Short {
                reason: reason.get_untracked(),
                note: note.get_untracked().trim().to_owned(),
                action: action.get_untracked(),
            });
            picking.run(picking.confirm(found, short));
        }
    };
    let rest = move |value: &'static str, label: &'static str, help: &'static str| {
        view! {
            <label class="tc-checkbox-row">
                <input type="radio" name="short-action" data-target=format!("short-{value}")
                    prop:checked=move || action.with(|a| a == value) on:change=move |_| action.set(value.into()) />
                <span><strong>{label}</strong><br /><small class="tc-muted">{help}</small></span>
            </label>
        }
    };
    view! {
        <DialogPanel title=title.clone() on_close=Callback::new(move |()| open.set(false))>
            <h2>{title.clone()}</h2>
            {move || error.get().map(|text| view! { <p class="tc-alert-error" role="alert">{text}</p> })}
            <label class="tc-phase-field"><span>{format!("How much did you pick? (of {asked_text})")}</span>
                <input class="tc-input" type="text" inputmode="decimal" autofocus data-target="short-quantity"
                    prop:value=move || quantity.get() on:input=move |ev| quantity.set(event_target_value(&ev)) />
            </label>
            <label class="tc-phase-field"><span>"Why is it less?"</span>
                <select class="tc-input" data-target="short-reason" on:change=move |ev| reason.set(event_target_value(&ev))>
                    {options(REASONS, reason)}
                </select>
            </label>
            <label class="tc-phase-field"><span>"Notes"</span>
                <input class="tc-input" type="text" maxlength="500" data-target="short-note"
                    prop:value=move || note.get() on:input=move |ev| note.set(event_target_value(&ev)) />
            </label>
            <fieldset class="tc-phase-fieldset">
                <legend>"And the rest?"</legend>
                {rest("back_order", "Deliver it later", "It stays open on the order for a next delivery.")}
                {rest("reallocate", "Look for it elsewhere", "What is in stock at other places is added to this list.")}
            </fieldset>
            <div class="tc-phase-actions">
                <button type="button" class="tc-btn tc-btn-primary" data-target="short-save" on:click=save>"Confirm"</button>
                <button type="button" class="tc-btn" on:click=move |_| open.set(false)>"Cancel"</button>
            </div>
        </DialogPanel>
    }
}
