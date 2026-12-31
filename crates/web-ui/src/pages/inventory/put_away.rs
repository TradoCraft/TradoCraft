//! Putting away what stands in receiving (`/stock/put-away`, ADR 0154): scan the goods, then the
//! place. Everything can be done by hand too.

use leptos::prelude::*;
use leptos_router::components::A;
use rust_decimal::Decimal;
use tradocraft_api_client::inventory::{PutAwayInput, PutAwayLine, PutAwayList, Warehouse};
use uuid::Uuid;

use super::lot_note;
use super::put_away_work::{key, Scanned, Work};
use crate::api::ConnectionMode;
use crate::components::scan::ScanField;
use crate::components::shell::app_href;
use crate::pages::desk::{amount, per_session, sender, Desk, Sender, Unanswered, FINISH_FIRST};
use crate::pages::phase2 as ui;

/// A move, and what is said once it is booked.
#[derive(Clone, PartialEq)]
pub(super) struct Order {
    input: PutAwayInput,
    done: String,
}

#[component]
pub fn PutAwayPage() -> impl IntoView {
    per_session(|connection| view! { <PutAway connection /> })
}

#[derive(Clone, Copy)]
struct Putting {
    desk: Desk,
    warehouses: RwSignal<Option<Vec<Warehouse>>>,
    warehouse: RwSignal<Option<Uuid>>,
    work: RwSignal<Option<Work>>,
    /// Why the list could not be read.
    failed: RwSignal<Option<String>>,
    sender: StoredValue<Option<Sender>>,
    unanswered: Unanswered<Order>,
    /// The answers there were when the list was asked for.
    read_at: RwSignal<u32>,
}

impl Putting {
    /// Only one move at a time, whatever the warehouse.
    fn key(self) -> Option<(Sender, Uuid)> {
        Some((self.sender.try_get_value()??, Uuid::nil()))
    }

    fn waiting(self) -> Option<Order> {
        self.unanswered.get(&self.key()?)
    }

    /// Whether a move was answered after the list was asked for: the list may be from before it.
    fn stale(self) -> bool {
        self.read_at.try_get() != Some(self.unanswered.answers())
    }

    async fn start(self) {
        let all = match self
            .desk
            .call(|c| async move { c.list_warehouses().await })
            .await
        {
            Some(Ok(all)) => all,
            Some(Err(err)) => {
                self.work.try_set(None);
                self.failed.try_set(Some(err.user_message()));
                return;
            }
            None => return,
        };
        let active: Vec<Warehouse> = all.into_iter().filter(|w| w.active).collect();
        let chosen = self.warehouse.try_get_untracked().flatten();
        let here = active
            .iter()
            .find(|w| Some(w.id) == chosen)
            .or_else(|| {
                active.iter().find(|w| {
                    w.locations
                        .iter()
                        .any(|l| l.active && l.purpose == "receiving")
                })
            })
            .or(active.first())
            .map(|w| w.id);
        self.warehouses.try_set(Some(active));
        self.warehouse.try_set(here);
        self.load().await;
    }

    /// Reads the list again. Without it nothing can be booked: the one before may be out of date.
    async fn load(self) {
        self.read_at.try_set(untrack(|| self.unanswered.answers()));
        let Some(id) = self.warehouse.try_get_untracked().flatten() else {
            return;
        };
        match self
            .desk
            .call(|c| async move { c.put_away_list(id).await })
            .await
        {
            Some(Ok(list)) => self.show(list),
            Some(Err(err)) => {
                self.work.try_set(None);
                self.failed.try_set(Some(err.user_message()));
            }
            None => {}
        }
    }

    fn show(self, list: PutAwayList) {
        self.failed.try_set(None);
        let Some(Some(warehouse)) = self.warehouses.try_with_untracked(|all| {
            all.as_ref()?
                .iter()
                .find(|w| w.id == list.warehouse_id)
                .cloned()
        }) else {
            return;
        };
        self.work.try_update(|work| match work {
            Some(work) => work.show(&warehouse, list),
            None => *work = Some(Work::new(&warehouse, list)),
        });
    }

    /// Sends a move. Until its answer is clear nothing else is booked.
    async fn send(self, order: Order, again: bool) {
        let Some(key) = self.key() else {
            return;
        };
        let step = order.clone();
        let result = self
            .desk
            .call(|c| async move {
                let input = step.input.clone();
                self.unanswered
                    .send(key, step, again, c.put_away(&input))
                    .await
            })
            .await;
        let failed = match result {
            Some(Ok(_)) => None,
            Some(Err(err)) => Some(err.user_message()),
            None => return,
        };
        if failed.is_none() {
            self.work.try_update(|work| {
                if let Some(work) = work {
                    work.booked = true;
                }
            });
        }
        self.load().await;
        // A scan that came in before the goods were booked was not meant for what comes now.
        let dropped = self.desk.drop_waiting();
        match failed {
            Some(text) => self.desk.fail(text),
            None if dropped => self.desk.ok(format!("{}. {FINISH_FIRST}", order.done)),
            None => self.desk.ok(order.done),
        }
    }

    async fn book(self) {
        let booking = self
            .work
            .try_with_untracked(|work| work.as_ref().map(|work| work.booking(Uuid::new_v4())));
        match booking.flatten() {
            Some(Ok((input, done))) => self.send(Order { input, done }, false).await,
            Some(Err(text)) => self.desk.fail(text),
            None => {}
        }
    }

    async fn scan(self, code: String) {
        if untrack(|| self.waiting()).is_some() {
            return self.desk.fail(FINISH_FIRST);
        }
        if self.work.try_with_untracked(Option::is_some) != Some(true) {
            return;
        }
        let result = match self.desk.call(|c| async move { c.scan(&code).await }).await {
            Some(Ok(result)) => result,
            Some(Err(err)) => return self.desk.fail(err.user_message()),
            None => return,
        };
        // The scan may book, also while the page is still busy: not from an old list.
        if untrack(|| self.stale()) {
            self.load().await;
        }
        let scanned = self
            .work
            .try_update(|work| work.as_mut().map(|work| work.scan(&result)))
            .flatten();
        match scanned {
            Some(Ok(Scanned::Next(text))) => self.desk.ok(text),
            Some(Ok(Scanned::Book)) => self.book().await,
            Some(Err(text)) => self.desk.fail(text),
            None => {}
        }
    }

    fn run(self, work: impl std::future::Future<Output = ()> + 'static) {
        self.desk.run(work, move |code| self.scan(code));
    }

    fn change(self, change: impl FnOnce(&mut Work)) {
        self.work.update(|work| {
            if let Some(work) = work {
                change(work);
            }
        });
    }
}

#[component]
fn PutAway(connection: ConnectionMode) -> impl IntoView {
    let sender = sender(&connection);
    let putting = Putting {
        desk: Desk::new(connection),
        warehouses: RwSignal::new(None),
        warehouse: RwSignal::new(None),
        work: RwSignal::new(None),
        failed: RwSignal::new(None),
        sender: StoredValue::new(sender),
        unanswered: expect_context(),
        read_at: RwSignal::new(0),
    };
    let (desk, work) = (putting.desk, putting.work);
    putting.run(putting.start());

    let waiting = Memo::new(move |_| putting.waiting());
    let stale = Memo::new(move |_| putting.stale());
    // The answer to a move that was sent before this page was opened.
    Effect::new(move |_| {
        if !desk.busy.get() && stale.get() {
            putting.run(putting.load());
        }
    });

    let can_write = Memo::new(move |_| ui::can("inventory.write"));
    let ready = Memo::new(move |_| {
        !desk.busy.get()
            && !stale.get()
            && waiting.with(Option::is_none)
            && work.with(Option::is_some)
    });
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
    let again = move |_| {
        if let Some(order) = waiting.get_untracked() {
            putting.run(putting.send(order, true));
        }
    };
    let rules = move || {
        app_href(&match putting.warehouse.get() {
            Some(id) => format!("/stock/put-away/rules?warehouse={id}"),
            None => "/stock/put-away/rules".into(),
        })
    };

    view! {
        <div class="tc-stack-md" data-target="put-away-page">
            <div class="tc-page-header">
                <div>
                    {ui::link("← Inventory", "/stock")}
                    <h1 class="tc-page-title">"Put away"</h1>
                    <p class="tc-page-subtitle">"What stands in receiving, and where it goes"</p>
                </div>
                <div class="tc-header-actions tc-wrap">
                    {move || putting.warehouses.get().filter(|all| all.len() > 1).map(|all| view! {
                        <select class="tc-input tc-maxw-240" aria-label="Warehouse" data-target="put-away-warehouse"
                            disabled=move || desk.busy.get() || waiting.with(Option::is_some)
                            on:change=move |ev| {
                                putting.warehouse.set(event_target_value(&ev).parse().ok());
                                work.set(None);
                                desk.message.set(None);
                                putting.run(putting.load());
                            }>
                            {all.into_iter().map(|w| view! {
                                <option value=w.id.to_string() selected=move || putting.warehouse.get() == Some(w.id)>
                                    {format!("{} · {}", w.code, w.name)}
                                </option>
                            }).collect_view()}
                        </select>
                    })}
                    <button type="button" class="tc-btn" data-target="put-away-refresh"
                        disabled=move || desk.busy.get() on:click=move |_| putting.run(putting.start())>"Refresh"</button>
                    <A href=rules attr:class="tc-btn" attr:data-target="put-away-rules">"Put-away rules"</A>
                </div>
            </div>

            <Show when=move || !desk.busy.get() && waiting.with(Option::is_some)>
                <div class="tc-alert-error" role="alert" data-target="put-away-unanswered">
                    <p>"The server gave no answer, so the last step may or may not be booked. Try it again first; nothing is booked twice."</p>
                    <button type="button" class="tc-btn tc-btn-primary" data-target="put-away-retry" on:click=again>"Try again"</button>
                </div>
            </Show>
            {move || putting.failed.get().map(|text| view! {
                <p class="tc-alert-error" role="alert" data-target="put-away-failed">{text}</p>
                <button type="button" class="tc-btn" disabled=move || desk.busy.get()
                    on:click=move |_| putting.run(putting.start())>"Load again"</button>
            })}
            <Show when=move || putting.warehouses.with(|all| all.as_ref().is_some_and(Vec::is_empty))>
                <p>"No warehouses yet."</p>
            </Show>
            <Show when=move || work.with(Option::is_none) && desk.busy.get()>
                <p role="status">"Loading…"</p>
            </Show>

            <div class="tc-scan-columns">
                <div class="tc-stack-md">
                    <Show when=move || can_write.get() && !lines.with(Vec::is_empty)>
                        <ScanField message=desk.message
                            label=Signal::derive(move || work.with(|w| w.as_ref().map(Work::prompt).unwrap_or_default()))
                            on_scan=Callback::new(move |code| desk.scanned(code, move |code| putting.scan(code))) />
                    </Show>
                    // The scan field shows it while there is one.
                    <Show when=move || !can_write.get() || lines.with(Vec::is_empty)>
                        {move || desk.message.get().map(|message| match message {
                            Ok(text) => view! { <p class="tc-alert-success" role="status" data-target="scan-ok">{text}</p> }.into_any(),
                            Err(text) => view! { <p class="tc-alert-error" role="alert" data-target="scan-error">{text}</p> }.into_any(),
                        })}
                    </Show>
                    {move || line.get().map(|line| current(&line, putting, ready))}
                </div>
                <div class="tc-stack-md">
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
                </div>
            </div>
        </div>
    }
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
fn current(x: &PutAwayLine, putting: Putting, ready: Memo<bool>) -> AnyView {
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
                disabled=move || !ready.get() on:click=move |_| putting.run(putting.book())>"Put away"</button>
        </div>
    }
    .into_any()
}
