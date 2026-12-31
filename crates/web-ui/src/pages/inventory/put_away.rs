//! Putting away what stands in receiving (`/stock/put-away`, ADR 0154): scan the goods, then the
//! place. Everything can be done by hand too.

use leptos::prelude::*;
use rust_decimal::Decimal;
use tradocraft_api_client::inventory::PutAwayLine;
use uuid::Uuid;

use super::guided::Guided;
use super::lot_note;
use super::put_away_work::{key, Work};
use crate::api::ConnectionMode;
use crate::pages::desk::{amount, per_session};
use crate::pages::phase2 as ui;

#[component]
pub fn PutAwayPage() -> impl IntoView {
    per_session(|connection| view! { <PutAway connection /> })
}

#[component]
fn PutAway(connection: ConnectionMode) -> impl IntoView {
    let putting = Guided::<Work>::new(connection);
    let (desk, work, ready) = (putting.desk, putting.work, putting.ready());
    let can_write = Memo::new(move |_| ui::can("inventory.write"));
    let line = Memo::new(move |_| {
        work.with(|w| w.as_ref().and_then(Work::line).cloned())
            .filter(|_| can_write.get())
    });
    let lines = Memo::new(move |_| {
        work.with(|w| w.as_ref().map(|w| w.list.lines.clone()).unwrap_or_default())
    });
    let empty = Memo::new(move |_| {
        work.with(|w| {
            let list = &w.as_ref()?.list;
            list.lines.is_empty().then_some(if list.has_receiving {
                "Nothing is waiting to be put away."
            } else {
                "This warehouse has no receiving location. Set the type of a location to Receiving under Warehouses."
            })
        })
    });
    let list = view! {
        {move || empty.get().map(|text| view! { <p data-target="put-away-empty">{text}</p> })}
        <Show when=move || !lines.with(Vec::is_empty)>
            <ul class="tc-pick-lines" aria-label="To put away" data-target="put-away-lines">
                {move || lines.get().into_iter().map(|x| {
                    let here = key(&x);
                    let in_hand = Memo::new(move |_| line.with(|l| l.as_ref().map(key)) == Some(here));
                    goods(&x, in_hand, ready, can_write, move || {
                        desk.message.set(None);
                        putting.change(|work| work.select(Some(here)));
                    })
                }).collect_view()}
            </ul>
        </Show>
    };
    putting.page(
        "Put away",
        "What stands in receiving, and where it goes",
        ("rules", "Put-away rules"),
        Memo::new(move |_| can_write.get() && !lines.with(Vec::is_empty)),
        move || line.get().map(|line| current(&line, putting, ready)),
        list.into_any(),
    )
}

/// Goods that wait, with where they go.
fn goods(
    x: &PutAwayLine,
    in_hand: Memo<bool>,
    ready: Memo<bool>,
    can_write: Memo<bool>,
    choose: impl Fn() + Send + Sync + Copy + 'static,
) -> AnyView {
    let of = |quantity: Decimal| amount(quantity, &x.unit);
    let title = format!("{} {}", of(x.quantity), x.product_code);
    let name = x.product_name.clone();
    let lot = x
        .lot_number
        .as_ref()
        .map(|lot| format!(" · Lot {lot}{}", lot_note(x.lot_status.as_deref())));
    let places: Vec<String> = x
        .proposals
        .iter()
        .map(|p| format!("{} ({})", p.location, of(p.quantity)))
        .collect();
    let way = if places.is_empty() {
        x.location.clone()
    } else {
        format!("{} → {}", x.location, places.join(", "))
    };
    let reserved = (x.reserved > Decimal::ZERO)
        .then(|| format!("{} reserved for orders stays here", of(x.reserved)));
    let label = format!("Put away {title}{}", lot.as_deref().unwrap_or_default());
    let free = x.quantity > Decimal::ZERO;
    view! {
        <li class="tc-pick-line" aria-current=move || in_hand.get().then_some("true")>
            <div>
                <strong>{title}</strong>
                <p class="tc-m-0 tc-muted">{name}{lot}</p>
                <p class="tc-m-0">{way}</p>
                {reserved.map(|text| view! { <p class="tc-m-0 tc-muted">{text}</p> })}
            </div>
            <Show when=move || free && can_write.get() && !in_hand.get()>
                <button type="button" class="tc-btn" aria-label=label.clone()
                    disabled=move || !ready.get() on:click=move |_| choose()>"Choose"</button>
            </Show>
        </li>
    }
    .into_any()
}

/// The goods in hand: how much of them, and where to.
fn current(x: &PutAwayLine, putting: Guided<Work>, ready: Memo<bool>) -> AnyView {
    let work = putting.work;
    let with = move |read: fn(&Work) -> Option<Uuid>| work.with(|w| w.as_ref().and_then(read));
    let places =
        Memo::new(move |_| work.with(|w| w.as_ref().map(|w| w.places.clone()).unwrap_or_default()));
    let stands = format!("{}: {}", x.location, amount(x.quantity, &x.unit));
    let lot = x
        .lot_number
        .as_ref()
        .map(|lot| format!("Lot {lot}{}", lot_note(x.lot_status.as_deref())));
    let no_proposal = x.proposals.is_empty();
    let unit = x.unit.clone();
    let how_much = if x.tracking == "serial" {
        let units = x.serial_units.clone();
        view! {
            <label class="tc-phase-field"><span>"Serial number"</span>
                <select class="tc-input" data-target="put-away-unit"
                    on:change=move |ev| { let id = event_target_value(&ev).parse().ok(); putting.change(|w| w.unit = id); }>
                    <option value="" selected=move || with(|w| w.unit).is_none()>"Choose…"</option>
                    {units.into_iter().map(|u| view! {
                        <option value=u.id.to_string() selected=move || with(|w| w.unit) == Some(u.id)>{u.serial_number}</option>
                    }).collect_view()}
                </select>
            </label>
        }
        .into_any()
    } else {
        view! {
            <label class="tc-phase-field"><span>{format!("Quantity ({unit})")}</span>
                <input class="tc-input" type="text" inputmode="decimal" data-target="put-away-quantity"
                    prop:value=move || work.with(|w| w.as_ref().map(|w| w.quantity.clone()).unwrap_or_default())
                    on:input=move |ev| { let typed = event_target_value(&ev); putting.change(|w| w.quantity = typed); } />
            </label>
        }
        .into_any()
    };
    view! {
        <section class="tc-card tc-pick" data-target="put-away-current" aria-label="Goods in hand">
            <p class="tc-pick-place">{x.product_code.clone()}</p>
            <p class="tc-pick-goods">{x.product_name.clone()}</p>
            {lot.map(|text| view! { <p class="tc-pick-goods"><strong>{text}</strong></p> })}
            <p class="tc-pick-goods">{stands}</p>
            {how_much}
            <label class="tc-phase-field"><span>"To"</span>
                <select class="tc-input" data-target="put-away-place"
                    on:change=move |ev| { let id = event_target_value(&ev).parse().ok(); putting.change(|w| w.place = id); }>
                    <option value="" selected=move || with(|w| w.place).is_none()>"Choose…"</option>
                    {move || places.get().into_iter().map(|p| {
                        let name = if p.purpose == "quarantine" { format!("{} · Quarantine", p.code) } else { p.code };
                        view! { <option value=p.id.to_string() selected=move || with(|w| w.place) == Some(p.id)>{name}</option> }
                    }).collect_view()}
                </select>
            </label>
            {no_proposal.then(|| view! {
                <p class="tc-m-0 tc-muted" data-target="put-away-no-proposal">"No rule names a place with room. Choose one yourself."</p>
            })}
        </section>
        <div class="tc-scan-buttons">
            <button type="button" class="tc-btn tc-btn-primary" data-target="put-away-confirm"
                disabled=move || !ready.get() on:click=move |_| putting.confirm()>"Put away"</button>
        </div>
    }
    .into_any()
}
