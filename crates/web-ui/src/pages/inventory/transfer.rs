//! One transfer between warehouses (`/stock/transfers/{id}`, ADR 0155): the goods of a draft, and
//! receiving them where they arrive. Everything can be scanned or done by hand.

use leptos::prelude::*;
use rust_decimal::Decimal;
use tradocraft_api_client::engineering::{ListSerialsParams, SerialUnit};
use tradocraft_api_client::inventory::{ListStockParams, StockRow};
use tradocraft_api_client::products::{ListProductsParams, Product};
use tradocraft_api_client::transfers::{
    WarehouseTransfer, WarehouseTransferDetail, WarehouseTransferLine, WarehouseTransferLineInput,
    WarehouseTransferSend,
};
use tradocraft_api_client::ApiError;
use uuid::Uuid;

use super::lot_note;
use super::transfer_work::{sent_back, written_off, Entered, Scanned, Step, Work};
use super::transfers::{is_late, status_badge};
use crate::api::ConnectionMode;
use crate::components::inputs::{api_picker_search, parse_decimal_input, SearchPicker};
use crate::components::scan::ScanField;
use crate::pages::desk::{amount, per_record, sender, Desk, Sender, Unanswered, FINISH_FIRST};
use crate::pages::phase2::{self as ui, DialogPanel};
use crate::pages::planning::today_date;
use crate::state::AppContext;

#[component]
pub fn TransferPage() -> impl IntoView {
    per_record(|id, connection| view! { <Transfer id connection /> })
}

/// What the page asks before it goes on.
#[derive(Clone)]
enum Asking {
    Add,
    Send,
    Cancel,
    Return(Entered),
    WriteOff(Entered),
}

#[derive(Clone, Copy)]
struct Moving {
    id: Uuid,
    desk: Desk,
    work: RwSignal<Option<Work>>,
    /// Why the transfer could not be read.
    failed: RwSignal<Option<String>>,
    asking: RwSignal<Option<Asking>>,
    sender: StoredValue<Option<Sender>>,
    unanswered: Unanswered<Step>,
    /// The answers there were when the transfer was asked for.
    read_at: RwSignal<u32>,
}

impl Moving {
    fn key(self) -> Option<(Sender, Uuid)> {
        Some((self.sender.try_get_value()??, self.id))
    }

    fn waiting(self) -> Option<Step> {
        self.unanswered.get(&self.key()?)
    }

    /// Whether a step was answered after the transfer was asked for: it may be from before it.
    fn stale(self) -> bool {
        self.read_at.try_get() != Some(self.unanswered.answers())
    }

    fn status(self) -> Option<String> {
        self.work
            .try_with_untracked(|w| w.as_ref().map(|w| w.transfer.status.clone()))
            .flatten()
    }

    fn read_now(self) {
        self.read_at.try_set(untrack(|| self.unanswered.answers()));
    }

    /// Reads the transfer and the warehouses again. Without them nothing is changed: what is shown
    /// may be out of date.
    async fn load(self) {
        self.read_now();
        let id = self.id;
        let read = self
            .desk
            .call(|c| async move {
                let warehouses = c.list_warehouses().await?;
                Ok((c.get_warehouse_transfer(id).await?, warehouses))
            })
            .await;
        match read {
            Some(Ok((d, warehouses))) => {
                self.failed.try_set(None);
                self.work.try_update(|work| match work {
                    Some(work) => {
                        work.show(d);
                        work.show_warehouses(warehouses);
                    }
                    None => *work = Some(Work::new(d, warehouses)),
                });
            }
            Some(Err(err)) => {
                self.failed.try_set(Some(err.user_message()));
            }
            None => {}
        }
    }

    fn show(self, d: WarehouseTransferDetail) {
        self.work.try_update(|work| {
            if let Some(work) = work {
                work.show(d);
            }
        });
    }

    /// Says what came of a step. Scans that came in before the transfer got another status were
    /// not meant for what comes now.
    fn tell(self, before: Option<String>, came: Result<String, String>) {
        let dropped = self.status() != before && self.desk.drop_waiting();
        match came {
            Err(text) => self.desk.fail(text),
            Ok(text) if dropped => self.desk.ok(format!("{text} {FINISH_FIRST}")),
            Ok(text) => self.desk.ok(text),
        }
    }

    /// Says what came of a change of the draft. When somebody else changed it meanwhile, or the
    /// answer got lost, the draft is shown as it is now, with the reason why nothing was done.
    async fn changed(
        self,
        result: Option<Result<WarehouseTransferDetail, ApiError>>,
        done: String,
    ) {
        let before = self.status();
        let came = match result {
            Some(Ok(d)) => {
                self.show(d);
                Ok(done)
            }
            Some(Err(err)) => {
                self.load().await;
                Err(err.user_message())
            }
            None => return,
        };
        self.tell(before, came);
    }

    /// Puts other goods on the draft.
    async fn save(self, lines: Vec<WarehouseTransferLineInput>, done: String) {
        let Some(Some(body)) = self
            .work
            .try_with_untracked(|w| w.as_ref().map(|w| w.change(lines)))
        else {
            return;
        };
        let id = self.id;
        let result = self
            .desk
            .call(|c| async move { c.update_warehouse_transfer(id, &body).await })
            .await;
        self.changed(result, done).await;
    }

    async fn add(self, goods: WarehouseTransferLineInput, label: String) {
        if let Some(Some(lines)) = self
            .work
            .try_with_untracked(|w| w.as_ref().map(|w| w.with(goods)))
        {
            self.save(lines, format!("{label} is on the transfer."))
                .await;
        }
    }

    async fn send(self) {
        let Some(Some((version, to))) = self.work.try_with_untracked(|w| {
            w.as_ref()
                .map(|w| (w.transfer.version, w.transfer.to_warehouse_code.clone()))
        }) else {
            return;
        };
        let id = self.id;
        let result = self
            .desk
            .call(|c| async move {
                c.send_warehouse_transfer(id, &WarehouseTransferSend { version })
                    .await
            })
            .await;
        self.changed(result, format!("The goods are on their way to {to}."))
            .await;
    }

    async fn cancel(self) {
        let id = self.id;
        let result = self
            .desk
            .call(|c| async move { c.cancel_warehouse_transfer(id).await })
            .await;
        self.changed(result, "The transfer is cancelled.".into())
            .await;
    }

    /// Books a step for goods that are on their way. Until its answer is clear nothing else is
    /// booked on this transfer.
    async fn book(self, step: Step, again: bool) {
        let Some(key) = self.key() else {
            return;
        };
        let (before, id, sent) = (self.status(), self.id, step.clone());
        let result = self
            .desk
            .call(|c| async move {
                let body = sent.clone();
                let request = async {
                    match &body {
                        Step::Receive(b) => c.receive_warehouse_transfer(id, b).await,
                        Step::Return(b) => c.return_warehouse_transfer(id, b).await,
                        Step::WriteOff(b) => c.write_off_warehouse_transfer(id, b).await,
                    }
                };
                self.unanswered.send(key, sent, again, request).await
            })
            .await;
        let came = match result {
            Some(Ok(d)) => {
                self.work.try_update(|work| {
                    if let Some(work) = work {
                        work.booked(&step);
                        work.show(d);
                    }
                });
                self.read_now();
                Ok(step.done().to_owned())
            }
            Some(Err(err)) => {
                self.load().await;
                Err(err.user_message())
            }
            None => return,
        };
        self.tell(before, came);
    }

    async fn scan(self, code: String) {
        let busy_with = untrack(|| self.waiting()).is_some()
            || self.asking.try_with_untracked(Option::is_some) != Some(false);
        if busy_with {
            return self.desk.fail(FINISH_FIRST);
        }
        if self.failed.try_with_untracked(Option::is_some) != Some(false) {
            return;
        }
        let result = match self.desk.call(|c| async move { c.scan(&code).await }).await {
            Some(Ok(result)) => result,
            Some(Err(err)) => return self.desk.fail(err.user_message()),
            None => return,
        };
        // A step from before this page was opened got its answer meanwhile.
        if untrack(|| self.stale()) {
            let before = self.status();
            self.load().await;
            if self.status() != before {
                return self.desk.fail(FINISH_FIRST);
            }
        }
        let scanned = self
            .work
            .try_update(|work| work.as_mut().map(|work| work.scan(&result)))
            .flatten();
        match scanned {
            Some(Ok(Scanned::Said(text))) => self.desk.ok(text),
            Some(Ok(Scanned::Add(goods, label))) => self.add(goods, label).await,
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

    /// Asks about a step for the quantities that were entered, or says what is wrong with them.
    fn ask_about(self, asking: fn(Entered) -> Asking) {
        let entered = self
            .work
            .with_untracked(|w| w.as_ref().map(Work::quantities));
        match entered {
            Some(Ok(entered)) => {
                self.desk.message.set(None);
                self.asking.set(Some(asking(entered)));
            }
            Some(Err(text)) => self.desk.fail(text),
            None => {}
        }
    }

    fn receive(self) {
        let step = self
            .work
            .with_untracked(|w| w.as_ref().map(|w| w.receipt(Uuid::new_v4)));
        match step {
            Some(Ok(step)) => self.run(self.book(step, false)),
            Some(Err(text)) => self.desk.fail(text),
            None => {}
        }
    }
}

#[component]
fn Transfer(id: Uuid, connection: ConnectionMode) -> impl IntoView {
    let sender = sender(&connection);
    let moving = Moving {
        id,
        desk: Desk::new(connection),
        work: RwSignal::new(None),
        failed: RwSignal::new(None),
        asking: RwSignal::new(None),
        sender: StoredValue::new(sender),
        unanswered: expect_context(),
        read_at: RwSignal::new(0),
    };
    let (desk, work, asking) = (moving.desk, moving.work, moving.asking);
    moving.run(moving.load());

    let waiting = Memo::new(move |_| moving.waiting());
    let stale = Memo::new(move |_| moving.stale());
    // The answer to a step that was sent before this page was opened.
    Effect::new(move |_| {
        if !desk.busy.get() && stale.get() {
            moving.run(moving.load());
        }
    });

    let can_write = Memo::new(move |_| ui::can("inventory.write"));
    let ready = Memo::new(move |_| {
        !desk.busy.get()
            && !stale.get()
            && waiting.with(Option::is_none)
            && moving.failed.with(Option::is_none)
    });
    let transfer = Memo::new(move |_| work.with(|w| w.as_ref().map(|w| w.transfer.clone())));
    let lines =
        Memo::new(move |_| work.with(|w| w.as_ref().map(|w| w.lines.clone()).unwrap_or_default()));
    let status_is = move |status: &'static str| {
        Memo::new(move |_| transfer.with(|t| t.as_ref().is_some_and(|t| t.status == status)))
    };
    let (draft, on_its_way) = (status_is("draft"), status_is("in_transit"));
    let active = Memo::new(move |_| can_write.get() && (draft.get() || on_its_way.get()));
    // The list opens where this transfer is in it.
    let back = move || {
        let listed = transfer.with(|t| {
            t.as_ref()
                .is_none_or(|t| matches!(t.status.as_str(), "in_transit" | "done"))
        });
        let path = if listed {
            "/stock/transfers"
        } else {
            "/stock/transfers?status=all"
        };
        ui::link("← Transfers", path)
    };
    let again = move |_| {
        if let Some(step) = waiting.get_untracked() {
            moving.run(moving.book(step, true));
        }
    };

    view! {
        <div class="tc-stack-md" data-target="transfer-page">
            <div class="tc-page-header">
                <div>
                    {back}
                    <h1 class="tc-page-title">
                        {move || transfer.get().map(|t| view! { {t.number}" "{status_badge(&t.status)} })}
                    </h1>
                </div>
                <button type="button" class="tc-btn" data-target="transfer-refresh"
                    disabled=move || desk.busy.get() on:click=move |_| moving.run(moving.load())>"Refresh"</button>
            </div>
            {move || transfer.get().map(|t| about(&t))}

            <Show when=move || !desk.busy.get() && waiting.with(Option::is_some)>
                <div class="tc-alert-error" role="alert" data-target="transfer-unanswered">
                    <p>"The server gave no answer, so the last step may or may not be booked. Try it again first; nothing is booked twice."</p>
                    <button type="button" class="tc-btn tc-btn-primary" data-target="transfer-retry" on:click=again>"Try again"</button>
                </div>
            </Show>
            {move || moving.failed.get().map(|text| view! {
                <p class="tc-alert-error" role="alert" data-target="transfer-failed">{text}</p>
                <button type="button" class="tc-btn" disabled=move || desk.busy.get()
                    on:click=move |_| moving.run(moving.load())>"Load again"</button>
            })}
            <Show when=move || transfer.with(Option::is_none) && desk.busy.get()>
                <p role="status">"Loading…"</p>
            </Show>

            <div class="tc-scan-columns">
                <div class="tc-stack-md">
                    <Show when=move || active.get()>
                        <ScanField message=desk.message
                            label=Signal::derive(move || work.with(|w| w.as_ref().map(Work::prompt).unwrap_or_default().to_owned()))
                            on_scan=Callback::new(move |code| desk.scanned(code, move |code| moving.scan(code))) />
                        {place(moving, draft)}
                    </Show>
                    // The scan field shows it while there is one.
                    <Show when=move || !active.get()>
                        {move || desk.message.get().map(|message| match message {
                            Ok(text) => view! { <p class="tc-alert-success" role="status" data-target="scan-ok">{text}</p> }.into_any(),
                            Err(text) => view! { <p class="tc-alert-error" role="alert" data-target="scan-error">{text}</p> }.into_any(),
                        })}
                    </Show>
                    <Show when=move || can_write.get() && draft.get()>{draft_buttons(moving, ready, lines)}</Show>
                    <Show when=move || can_write.get() && on_its_way.get()>{arrival_buttons(moving, ready)}</Show>
                </div>
                <div class="tc-stack-md">
                    <Show when=move || transfer.with(Option::is_some) && lines.with(Vec::is_empty)>
                        <p data-target="transfer-empty">"There are no goods on this transfer yet."</p>
                    </Show>
                    <ul class="tc-pick-lines" aria-label="Goods" data-target="transfer-lines">
                        {move || {
                            let can_change = can_write.get();
                            let status = transfer.with(|t| t.as_ref().map(|t| t.status.clone())).unwrap_or_default();
                            lines.get().into_iter().map(|x| goods(&x, &status, can_change, moving, ready)).collect_view()
                        }}
                    </ul>
                </div>
            </div>
            {move || asking.get().map(|what| untrack(|| dialog(what, moving)))}
        </div>
    }
}

/// From where to where, and when.
fn about(t: &WarehouseTransfer) -> AnyView {
    let mut facts = vec![
        (
            "From",
            format!("{} · {}", t.from_warehouse_code, t.from_warehouse_name),
        ),
        (
            "To",
            format!("{} · {}", t.to_warehouse_code, t.to_warehouse_name),
        ),
    ];
    if let Some(day) = t.expected_on {
        facts.push(("Expected on", day.to_string()));
    }
    if let Some(at) = t.sent_at {
        let by = t.sent_by_name.as_deref().unwrap_or_default();
        facts.push(("Sent", format!("{} · {by}", at.date_naive())));
    }
    if !t.note.is_empty() {
        facts.push(("Note", t.note.clone()));
    }
    let late = is_late(t, today_date());
    view! {
        <div class="tc-card tc-detail-grid" data-target="transfer-about">
            {facts.into_iter().map(|(label, value)| view! {
                <div class="tc-detail-kv"><strong>{label}</strong><span>{value}</span></div>
            }).collect_view()}
        </div>
        {late.then(|| view! {
            <p class="tc-m-0 tc-text-error" data-target="transfer-late"><strong>"These goods should have arrived by now."</strong></p>
        })}
    }
    .into_any()
}

/// Where the goods are taken from, or received.
fn place(moving: Moving, draft: Memo<bool>) -> AnyView {
    let work = moving.work;
    let places =
        Memo::new(move |_| work.with(|w| w.as_ref().map(Work::places).unwrap_or_default()));
    let chosen = Memo::new(move |_| work.with(|w| w.as_ref().and_then(Work::place)));
    view! {
        <label class="tc-phase-field">
            <span>{move || if draft.get() { "Taken from" } else { "Received in" }}</span>
            <select class="tc-input" data-target="transfer-place" disabled=move || moving.desk.busy.get()
                on:change=move |ev| { let id = event_target_value(&ev).parse().ok(); moving.change(|w| w.set_place(id)); }>
                <option value="" selected=move || chosen.get().is_none()>"Choose…"</option>
                {move || places.get().into_iter().map(|l| {
                    let name = if l.name.is_empty() { l.code } else { format!("{} · {}", l.code, l.name) };
                    view! { <option value=l.id.to_string() selected=move || chosen.get() == Some(l.id)>{name}</option> }
                }).collect_view()}
            </select>
        </label>
    }
    .into_any()
}

fn draft_buttons(
    moving: Moving,
    ready: Memo<bool>,
    lines: Memo<Vec<WarehouseTransferLine>>,
) -> AnyView {
    let ask = move |what: Asking| {
        moving.desk.message.set(None);
        moving.asking.set(Some(what));
    };
    view! {
        <div class="tc-scan-buttons">
            <button type="button" class="tc-btn tc-btn-primary tc-scan-main" data-target="transfer-send"
                disabled=move || !ready.get() || lines.with(Vec::is_empty) on:click=move |_| ask(Asking::Send)>"Send"</button>
            <button type="button" class="tc-btn" data-target="transfer-add"
                disabled=move || !ready.get() on:click=move |_| ask(Asking::Add)>"Add goods"</button>
            <button type="button" class="tc-btn" data-target="transfer-cancel"
                disabled=move || !ready.get() on:click=move |_| ask(Asking::Cancel)>"Cancel transfer"</button>
        </div>
    }
    .into_any()
}

fn arrival_buttons(moving: Moving, ready: Memo<bool>) -> AnyView {
    let everything = move |_| {
        moving.desk.message.set(None);
        moving.change(Work::everything_arrived);
    };
    view! {
        <div class="tc-scan-buttons">
            <button type="button" class="tc-btn tc-btn-primary tc-scan-main" data-target="transfer-receive"
                disabled=move || !ready.get() on:click=move |_| moving.receive()>"Receive"</button>
            <button type="button" class="tc-btn" data-target="transfer-all"
                disabled=move || !ready.get() on:click=everything>"Everything arrived"</button>
            <button type="button" class="tc-btn" data-target="transfer-return"
                disabled=move || !ready.get() on:click=move |_| moving.ask_about(Asking::Return)>"Send back"</button>
            <Show when=move || ui::can("inventory.admin")>
                <button type="button" class="tc-btn" data-target="transfer-write-off"
                    disabled=move || !ready.get() on:click=move |_| moving.ask_about(Asking::WriteOff)>"Write off as lost"</button>
            </Show>
        </div>
    }
    .into_any()
}

/// A line: what it is, how far it is, and what can be done with it now.
fn goods(
    x: &WarehouseTransferLine,
    status: &str,
    can_change: bool,
    moving: Moving,
    ready: Memo<bool>,
) -> AnyView {
    let id = x.id;
    let title = format!("{} {}", amount(x.quantity, &x.unit), x.product_code);
    let part = |label: &str, quantity: Decimal| {
        (quantity > Decimal::ZERO).then(|| format!("{label} {}", amount(quantity, &x.unit)))
    };
    let on_its_way = status == "in_transit";
    let what = [
        Some(x.product_name.clone()),
        x.lot_number.as_ref().map(|lot| format!("Lot {lot}")),
        x.serial_number
            .as_ref()
            .map(|s| format!("Serial number {s}")),
    ];
    let progress = [
        Some(x.from_location.clone()),
        part("received", x.received_quantity),
        part("returned", x.returned_quantity),
        part("lost", x.lost_quantity),
        part("on its way", x.open_quantity).filter(|_| on_its_way),
    ];
    let join = |parts: Vec<String>| parts.join(" · ");
    let action = if can_change && status == "draft" {
        let remove = move |_| {
            let lines = moving
                .work
                .with_untracked(|w| w.as_ref().map(|w| w.without(id)));
            if let Some(lines) = lines {
                moving.run(moving.save(lines, "The goods are off the transfer.".into()));
            }
        };
        view! {
            <button type="button" class="tc-btn" aria-label=format!("Remove {title}")
                disabled=move || !ready.get() on:click=remove>"Remove"</button>
        }
        .into_any()
    } else if can_change && on_its_way && x.open_quantity > Decimal::ZERO {
        let typed = move || {
            moving.work.with(|w| {
                w.as_ref()
                    .and_then(|w| w.entered.get(&id).cloned())
                    .unwrap_or_default()
            })
        };
        view! {
            <label class="tc-phase-field"><span>{format!("Quantity ({})", x.unit)}</span>
                <input class="tc-input" type="text" inputmode="decimal" data-target=format!("transfer-quantity-{id}")
                    aria-label=format!("Quantity of {title}") prop:value=typed
                    disabled=move || moving.waiting().is_some()
                    on:input=move |ev| { let typed = event_target_value(&ev); moving.change(|w| { w.entered.insert(id, typed); }); } />
            </label>
        }
        .into_any()
    } else {
        ().into_any()
    };
    view! {
        <li class="tc-pick-line">
            <div>
                <strong>{title}</strong>
                <p class="tc-m-0 tc-muted">{join(what.into_iter().flatten().collect())}</p>
                <p class="tc-m-0">{join(progress.into_iter().flatten().collect())}</p>
            </div>
            {action}
        </li>
    }
    .into_any()
}

fn dialog(what: Asking, moving: Moving) -> AnyView {
    let close = move || moving.asking.set(None);
    let confirm = move |title: &'static str,
                        text: String,
                        keep: &'static str,
                        go: Box<dyn Fn() + Send + Sync>| {
        view! {
            <DialogPanel title on_close=Callback::new(move |()| close())>
                <h2>{title}</h2>
                <p>{text}</p>
                <div class="tc-phase-actions">
                    <button type="button" class="tc-btn tc-btn-primary" data-target="transfer-confirm"
                        disabled=move || moving.desk.busy.get() on:click=move |_| { close(); go(); }>{title}</button>
                    <button type="button" class="tc-btn" on:click=move |_| close()>{keep}</button>
                </div>
            </DialogPanel>
        }
        .into_any()
    };
    match what {
        Asking::Add => view! { <AddGoods moving /> }.into_any(),
        Asking::Send => {
            let text = moving.work.with_untracked(|w| {
                w.as_ref().map(|w| {
                    let t = &w.transfer;
                    format!(
                        "The goods leave {} now. They are on their way until they are received in {}.",
                        t.from_warehouse_code, t.to_warehouse_code
                    )
                })
            });
            confirm(
                "Send",
                text.unwrap_or_default(),
                "Cancel",
                Box::new(move || moving.run(moving.send())),
            )
        }
        Asking::Cancel => confirm(
            "Cancel transfer",
            "Nothing was sent yet. The transfer cannot be used again.".into(),
            "Keep it",
            Box::new(move || moving.run(moving.cancel())),
        ),
        Asking::Return(entered) => confirm(
            "Send back",
            "The quantities you entered go back into stock at the location they were taken from."
                .into(),
            "Cancel",
            Box::new(move || moving.run(moving.book(sent_back(&entered, Uuid::new_v4), false))),
        ),
        Asking::WriteOff(entered) => view! { <Loss moving entered /> }.into_any(),
    }
}

/// Goods that never arrived leave the stock for good, with what happened.
#[component]
fn Loss(moving: Moving, entered: Entered) -> impl IntoView {
    let note = RwSignal::new(String::new());
    let empty = move || note.with(|n| n.trim().is_empty());
    let entered = StoredValue::new(entered);
    let close = move || moving.asking.set(None);
    let write_off = move |_| {
        let note = note.get_untracked().trim().to_owned();
        let step = entered.with_value(|entered| written_off(entered, note, Uuid::new_v4));
        close();
        moving.run(moving.book(step, false));
    };
    view! {
        <DialogPanel title="Write off as lost" on_close=Callback::new(move |()| close())>
            <h2>"Write off as lost"</h2>
            <p>"The quantities you entered leave the stock for good. With automatic posting on, their value is booked as a cost."</p>
            <label class="tc-phase-field"><span>"What happened?"</span>
                <input class="tc-input" type="text" autofocus data-target="transfer-loss-note"
                    prop:value=move || note.get() on:input=move |ev| note.set(event_target_value(&ev)) />
            </label>
            <div class="tc-phase-actions">
                <button type="button" class="tc-btn tc-btn-primary" data-target="transfer-confirm"
                    disabled=move || empty() || moving.desk.busy.get() on:click=write_off>"Write off as lost"</button>
                <button type="button" class="tc-btn" on:click=move |_| close()>"Cancel"</button>
            </div>
        </DialogPanel>
    }
}

/// Adding goods by hand, from what is in stock in the warehouse they leave.
#[component]
fn AddGoods(moving: Moving) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let warehouse = moving
        .work
        .with_untracked(|w| w.as_ref().map(|w| w.transfer.from_warehouse_id));
    let product = RwSignal::new(None::<Product>);
    let place = RwSignal::new(None::<usize>);
    let unit = RwSignal::new(None::<SerialUnit>);
    let quantity = RwSignal::new(String::new());
    let refusal = RwSignal::new(None::<String>);
    let stock = ui::load(RwSignal::new(0), move |client| {
        let product_id = product.with(|p| p.as_ref().map(|p| p.id));
        async move {
            let Some(product_id) = product_id else {
                return Ok(Vec::new());
            };
            let params = ListStockParams {
                product_id: Some(product_id),
                warehouse_id: warehouse,
                limit: Some(200),
                ..Default::default()
            };
            Ok(client.list_stock(&params).await?.items)
        }
    });
    // Nothing to choose when it is in one place.
    Effect::new(move |_| {
        let rows = stock.with(|s| s.as_ref().and_then(|s| s.as_ref().ok()).map(Vec::len));
        place.set((rows == Some(1)).then_some(0));
        unit.set(None);
    });
    let products = api_picker_search(ctx, |client, q| async move {
        let params = ListProductsParams::new().q(q).active(true).limit(20);
        let mut found = client.list_products(&params).await?.items;
        found.retain(|p| p.product_type != "service");
        Ok(found)
    });
    let close = move || moving.asking.set(None);
    let add = move |_| {
        let row = place
            .get_untracked()
            .and_then(|i| stock.with_untracked(|s| s.as_ref()?.as_ref().ok()?.get(i).cloned()));
        match input(
            product.get_untracked().as_ref(),
            row.as_ref(),
            unit.with_untracked(|u| u.as_ref().map(|u| u.id)),
            &quantity.get_untracked(),
        ) {
            Ok((goods, label)) => {
                close();
                moving.run(moving.add(goods, label));
            }
            Err(text) => refusal.set(Some(text.into())),
        }
    };
    let row_name = |r: &StockRow| {
        let mut parts = vec![r.location.clone()];
        if let Some(lot) = &r.lot_number {
            parts.push(format!("Lot {lot}{}", lot_note(r.lot_status.as_deref())));
        }
        parts.push(amount(r.on_hand, &r.unit));
        parts.join(" · ")
    };
    let from = move |p: Product, rows: Vec<StockRow>| {
        if rows.is_empty() {
            return view! { <p data-target="goods-none">{format!("{} is not in stock in this warehouse.", p.code)}</p> }
                .into_any();
        }
        let id = p.id;
        let how_much = if p.tracking == "serial" {
            let units = api_picker_search(ctx, move |client, q| async move {
                let params = ListSerialsParams {
                    q: Some(q),
                    product_id: Some(id),
                    status: Some("in_stock".into()),
                    limit: Some(20),
                    ..Default::default()
                };
                Ok(client.list_serials(&params).await?.items)
            });
            view! {
                <SearchPicker search=units selected=unit label="Serial number" target="goods-serial"
                    display=Callback::new(|u: SerialUnit| u.serial_number) />
            }
            .into_any()
        } else {
            view! {
                <label class="tc-phase-field"><span>{format!("Quantity ({})", p.unit)}</span>
                    <input class="tc-input" type="text" inputmode="decimal" data-target="goods-quantity"
                        prop:value=move || quantity.get() on:input=move |ev| quantity.set(event_target_value(&ev)) />
                </label>
            }
            .into_any()
        };
        view! {
            <label class="tc-phase-field"><span>"Taken from"</span>
                <select class="tc-input" data-target="goods-from"
                    on:change=move |ev| place.set(event_target_value(&ev).parse().ok())>
                    <option value="" selected=move || place.get().is_none()>"Choose…"</option>
                    {rows.iter().enumerate().map(|(i, r)| view! {
                        <option value=i.to_string() selected=move || place.get() == Some(i)>{row_name(r)}</option>
                    }).collect_view()}
                </select>
            </label>
            {how_much}
        }
        .into_any()
    };
    view! {
        <DialogPanel title="Add goods" on_close=Callback::new(move |()| close())>
            <h2>"Add goods"</h2>
            {move || refusal.get().map(|text| view! { <p class="tc-alert-error" role="alert">{text}</p> })}
            <SearchPicker search=products selected=product label="Product" target="goods-product"
                display=Callback::new(|p: Product| format!("{} · {}", p.code, p.name)) />
            {ui::loaded(stock, move |rows| match product.get_untracked() {
                Some(p) => from(p, rows),
                None => ().into_any(),
            })}
            <div class="tc-phase-actions">
                <button type="button" class="tc-btn tc-btn-primary" data-target="goods-add"
                    disabled=move || moving.desk.busy.get() on:click=add>"Add goods"</button>
                <button type="button" class="tc-btn" on:click=move |_| close()>"Cancel"</button>
            </div>
        </DialogPanel>
    }
}

/// The goods that were chosen by hand and how they are called, or what is missing.
fn input(
    product: Option<&Product>,
    row: Option<&StockRow>,
    unit: Option<Uuid>,
    quantity: &str,
) -> Result<(WarehouseTransferLineInput, String), &'static str> {
    let product = product.ok_or("Choose a product.")?;
    let row = row.ok_or("Choose where the goods are taken from.")?;
    let serial = product.tracking == "serial";
    if serial && unit.is_none() {
        return Err("Choose the serial number.");
    }
    let quantity = if serial {
        Decimal::ONE
    } else {
        parse_decimal_input(quantity)
            .filter(|q| *q > Decimal::ZERO)
            .ok_or("Enter a quantity above 0.")?
    };
    let goods = WarehouseTransferLineInput {
        product_id: product.id,
        from_location_id: row.location_id,
        lot_id: row.lot_id,
        serial_unit_id: unit.filter(|_| serial),
        quantity,
    };
    Ok((
        goods,
        format!("{} {}", amount(quantity, &product.unit), product.code),
    ))
}
