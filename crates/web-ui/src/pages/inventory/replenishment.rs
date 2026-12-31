//! Filling the picking locations that are below their minimum (`/stock/replenishment`, ADR 0156):
//! scan the goods in storage, then the picking location. Everything can be done by hand too.

use leptos::prelude::*;
use tradocraft_api_client::inventory::ReplenishmentLine;

use super::guided::Guided;
use super::replenishment_work::{is_short, Task, Work};
use crate::api::ConnectionMode;
use crate::pages::desk::{amount, per_session};
use crate::pages::phase2 as ui;

#[component]
pub fn ReplenishmentPage() -> impl IntoView {
    per_session(|connection| view! { <Replenishment connection /> })
}

#[component]
fn Replenishment(connection: ConnectionMode) -> impl IntoView {
    let filling = Guided::<Work>::new(connection);
    let (desk, work, ready) = (filling.desk, filling.work, filling.ready());
    let can_write = Memo::new(move |_| ui::can("inventory.write"));
    let task = Memo::new(move |_| {
        work.with(|w| w.as_ref().and_then(Work::task))
            .filter(|_| can_write.get())
    });
    let tasks = Memo::new(move |_| work.with(|w| w.as_ref().map(Work::tasks).unwrap_or_default()));
    let short = Memo::new(move |_| {
        work.with(|w| {
            let lines = w.iter().flat_map(|w| &w.list.lines);
            lines.filter(|x| is_short(x)).cloned().collect::<Vec<_>>()
        })
    });
    let empty = Memo::new(move |_| {
        work.with(|w| {
            let list = &w.as_ref()?.list;
            list.lines.is_empty().then_some(if list.has_levels {
                "No location with a minimum needs filling."
            } else {
                "No minimum or maximum is set yet."
            })
        })
    });
    let list = view! {
        {move || empty.get().map(|text| view! { <p data-target="replenishment-empty">{text}</p> })}
        <Show when=move || !tasks.with(Vec::is_empty)>
            <ul class="tc-pick-lines" aria-label="To move" data-target="replenishment-lines">
                {move || tasks.get().into_iter().map(|t| {
                    let key = t.key();
                    let in_hand = Memo::new(move |_| task.with(|h| h.as_ref().map(Task::key)) == Some(key));
                    goods(&t, in_hand, ready, can_write, move || {
                        desk.message.set(None);
                        filling.change(|work| work.select(Some(key)));
                    })
                }).collect_view()}
            </ul>
        </Show>
        <Show when=move || !short.with(Vec::is_empty)>
            <section data-target="replenishment-short">
                <h2>"Cannot be filled completely"</h2>
                <ul class="tc-pick-lines">
                    {move || short.get().iter().map(shortage).collect_view()}
                </ul>
            </section>
        </Show>
    };
    filling.page(
        "Fill picking locations",
        "Locations that hold less than their minimum, and where in storage the goods are",
        ("levels", "Minimum and maximum"),
        Memo::new(move |_| {
            can_write.get() && work.with(|w| w.as_ref().is_some_and(|w| !w.list.lines.is_empty()))
        }),
        move || task.get().map(|task| current(&task, filling, ready)),
        list.into_any(),
    )
}

fn holds(x: &ReplenishmentLine) -> String {
    format!(
        "holds {}, minimum {}",
        amount(x.on_hand, &x.unit),
        amount(x.min_quantity, &x.unit)
    )
}

/// Goods to bring, with where they come from and where they go.
fn goods(
    t: &Task,
    in_hand: Memo<bool>,
    ready: Memo<bool>,
    can_write: Memo<bool>,
    choose: impl Fn() + Send + Sync + Copy + 'static,
) -> AnyView {
    let title = format!(
        "{} {}",
        amount(t.from.quantity, &t.line.unit),
        t.line.product_code
    );
    let mut about = t.line.product_name.clone();
    let mut label = format!("Move {title}");
    if let Some(lot) = &t.from.lot_number {
        about += &format!(" · Lot {lot}");
        label += &format!(" · Lot {lot}");
    }
    if let Some(day) = t.from.expiry_date {
        about += &format!(" · Expires {day}");
    }
    let way = format!("{} → {}", t.from.location, t.line.location);
    label += &format!(", {way}");
    view! {
        <li class="tc-pick-line" aria-current=move || in_hand.get().then_some("true")>
            <div>
                <strong>{title}</strong>
                <p class="tc-m-0 tc-muted">{about}</p>
                <p class="tc-m-0">{way}</p>
            </div>
            <Show when=move || can_write.get() && !in_hand.get()>
                <button type="button" class="tc-btn" aria-label=label.clone()
                    disabled=move || !ready.get() on:click=move |_| choose()>"Choose"</button>
            </Show>
        </li>
    }
    .into_any()
}

/// A location that storage cannot fill, or not completely, and why.
fn shortage(x: &ReplenishmentLine) -> AnyView {
    let why = if x.no_room {
        "there is more in storage, but it does not fit here"
    } else {
        "storage does not have enough free"
    };
    view! {
        <li class="tc-pick-line">
            <div>
                <strong>{format!("{}: {}", x.location, x.product_code)}</strong>
                <p class="tc-m-0 tc-muted">{x.product_name.clone()}</p>
                <p class="tc-m-0">{format!("{} · {why}", holds(x))}</p>
            </div>
        </li>
    }
    .into_any()
}

/// The goods in hand: how much of them, and from where to where.
fn current(t: &Task, filling: Guided<Work>, ready: Memo<bool>) -> AnyView {
    let work = filling.work;
    let x = &t.line;
    let lot = t.from.lot_number.as_ref().map(|lot| format!("Lot {lot}"));
    let how_much = if x.tracking == "serial" {
        let unit = move || work.with(|w| w.as_ref().and_then(|w| w.unit));
        let units = t.from.serial_units.clone();
        view! {
            <label class="tc-phase-field"><span>"Serial number"</span>
                <select class="tc-input" data-target="replenishment-unit"
                    on:change=move |ev| { let id = event_target_value(&ev).parse().ok(); filling.change(|w| w.unit = id); }>
                    <option value="" selected=move || unit().is_none()>"Choose…"</option>
                    {units.into_iter().map(|u| view! {
                        <option value=u.id.to_string() selected=move || unit() == Some(u.id)>{u.serial_number}</option>
                    }).collect_view()}
                </select>
            </label>
        }
        .into_any()
    } else {
        view! {
            <label class="tc-phase-field"><span>{format!("Quantity ({})", x.unit)}</span>
                <input class="tc-input" type="text" inputmode="decimal" data-target="replenishment-quantity"
                    prop:value=move || work.with(|w| w.as_ref().map(|w| w.quantity.clone()).unwrap_or_default())
                    on:input=move |ev| { let typed = event_target_value(&ev); filling.change(|w| w.quantity = typed); } />
            </label>
        }
        .into_any()
    };
    view! {
        <section class="tc-card tc-pick" data-target="replenishment-current" aria-label="Goods in hand">
            <p class="tc-pick-place">{x.product_code.clone()}</p>
            <p class="tc-pick-goods">{x.product_name.clone()}</p>
            {lot.map(|text| view! { <p class="tc-pick-goods"><strong>{text}</strong></p> })}
            <p class="tc-pick-goods"><strong>{format!("{} → {}", t.from.location, x.location)}</strong></p>
            <p class="tc-m-0 tc-muted">{format!("{} {}", x.location, holds(x))}</p>
            {how_much}
        </section>
        <div class="tc-scan-buttons">
            <button type="button" class="tc-btn tc-btn-primary" data-target="replenishment-confirm"
                disabled=move || !ready.get() on:click=move |_| filling.confirm()>"Move"</button>
        </div>
    }
    .into_any()
}
