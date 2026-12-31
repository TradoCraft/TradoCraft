//! What putting away and filling picking locations have in common: a list of what is to be done in
//! a warehouse, computed by the server, and moves booked by a button or by scanning the goods and
//! then the place. It sees to it that no goods are booked twice.

use std::future::Future;

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_query_map;
use tradocraft_api_client::inventory::{StockMove, Warehouse};
use tradocraft_api_client::picking::{ScanMatch, ScanResult};
use tradocraft_api_client::{ApiError, Client};
use uuid::Uuid;

use crate::api::ConnectionMode;
use crate::components::scan::ScanField;
use crate::components::shell::app_href;
use crate::pages::desk::{sender, Desk, Sender, Unanswered, FINISH_FIRST};
use crate::pages::phase2 as ui;

#[derive(Debug, PartialEq)]
pub(super) enum Scanned {
    /// It fits; the text says what comes next.
    Next(String),
    /// The place where the goods go: that books the move.
    Book,
}

/// The list of a warehouse, and the goods in hand.
pub(super) trait Work: Clone + Send + Sync + 'static {
    type List: 'static;
    type Input: Clone + PartialEq + Send + Sync + 'static;

    /// Names the page: its address under `/stock`, and the start of its test targets.
    const PAGE: &'static str;
    /// The type of location that makes a warehouse the first choice.
    const HOME: &'static str;

    async fn fetch(client: Client, warehouse: Uuid) -> Result<Self::List, ApiError>;
    async fn send(client: Client, input: &Self::Input) -> Result<StockMove, ApiError>;

    fn new(warehouse: &Warehouse, list: Self::List) -> Self;
    /// Takes the list as it is now.
    fn show(&mut self, warehouse: &Warehouse, list: Self::List);
    /// The goods in hand were booked.
    fn booked(&mut self);
    /// What to scan next.
    fn prompt(&self) -> String;
    fn scan(&mut self, result: &ScanResult) -> Result<Scanned, String>;
    /// The move of the goods in hand, and what it says when it is done.
    fn booking(&self, id: Uuid) -> Result<(Self::Input, String), String>;
}

/// A move, and what is said once it is booked.
#[derive(Clone, PartialEq)]
pub(super) struct Order<I> {
    input: I,
    done: String,
}

pub(super) struct Guided<W: Work> {
    pub desk: Desk,
    warehouses: RwSignal<Option<Vec<Warehouse>>>,
    warehouse: RwSignal<Option<Uuid>>,
    pub work: RwSignal<Option<W>>,
    /// Why the list could not be read.
    failed: RwSignal<Option<String>>,
    sender: StoredValue<Option<Sender>>,
    unanswered: Unanswered<Order<W::Input>>,
    /// The answers there were when the list was asked for.
    read_at: RwSignal<u32>,
}

impl<W: Work> Clone for Guided<W> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<W: Work> Copy for Guided<W> {}

impl<W: Work> Guided<W> {
    /// Keeps the moves without an answer; provided once, at the root of the application.
    pub fn provide() {
        Unanswered::<Order<W::Input>>::provide();
    }

    /// The state of a page that opens, on the warehouse in the address when there is one.
    pub fn new(connection: ConnectionMode) -> Self {
        let sender = sender(&connection);
        let guided = Self {
            desk: Desk::new(connection),
            warehouses: RwSignal::new(None),
            warehouse: RwSignal::new(warehouse_in_address()),
            work: RwSignal::new(None),
            failed: RwSignal::new(None),
            sender: StoredValue::new(sender),
            unanswered: expect_context(),
            read_at: RwSignal::new(0),
        };
        guided.run(guided.start());
        // The answer to a move that was sent before this page was opened.
        let stale = Memo::new(move |_| guided.stale());
        Effect::new(move |_| {
            if !guided.desk.busy.get() && stale.get() {
                guided.run(guided.load());
            }
        });
        guided
    }

    /// Whether goods can be chosen and booked now.
    pub fn ready(self) -> Memo<bool> {
        Memo::new(move |_| {
            !self.desk.busy.get()
                && !self.stale()
                && self.waiting().is_none()
                && self.work.with(Option::is_some)
        })
    }

    /// Only one move at a time, whatever the warehouse.
    fn key(self) -> Option<(Sender, Uuid)> {
        Some((self.sender.try_get_value()??, Uuid::nil()))
    }

    fn waiting(self) -> Option<Order<W::Input>> {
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
                active
                    .iter()
                    .find(|w| w.locations.iter().any(|l| l.active && l.purpose == W::HOME))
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
        match self.desk.call(|c| W::fetch(c, id)).await {
            Some(Ok(list)) => self.show(id, list),
            Some(Err(err)) => {
                self.work.try_set(None);
                self.failed.try_set(Some(err.user_message()));
            }
            None => {}
        }
    }

    fn show(self, warehouse: Uuid, list: W::List) {
        let Some(Some(warehouse)) = self
            .warehouses
            .try_with_untracked(|all| all.as_ref()?.iter().find(|w| w.id == warehouse).cloned())
        else {
            // Why there are no warehouses is still on the page.
            return;
        };
        self.failed.try_set(None);
        self.work.try_update(|work| match work {
            Some(work) => work.show(&warehouse, list),
            None => *work = Some(W::new(&warehouse, list)),
        });
    }

    /// Sends a move. Until its answer is clear nothing else is booked.
    async fn send(self, order: Order<W::Input>, again: bool) {
        let Some(key) = self.key() else {
            return;
        };
        let step = order.clone();
        let result = self
            .desk
            .call(|c| async move {
                let input = step.input.clone();
                self.unanswered
                    .send(key, step, again, W::send(c, &input))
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
                    work.booked();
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

    fn run(self, work: impl Future<Output = ()> + 'static) {
        self.desk.run(work, move |code| self.scan(code));
    }

    /// Books the goods in hand.
    pub fn confirm(self) {
        self.run(self.book());
    }

    pub fn change(self, change: impl FnOnce(&mut W)) {
        self.work.update(|work| {
            if let Some(work) = work {
                change(work);
            }
        });
    }

    // ---- what every such page shows ----

    /// The page around its goods. `settings` is the page that says what goes where, with its name;
    /// `scanning` whether there is something to scan for.
    pub fn page(
        self,
        title: &'static str,
        subtitle: &'static str,
        settings: (&'static str, &'static str),
        scanning: Memo<bool>,
        in_hand: impl Fn() -> Option<AnyView> + Send + 'static,
        list: AnyView,
    ) -> AnyView {
        let (desk, work) = (self.desk, self.work);
        let page = W::PAGE;
        let waiting = Memo::new(move |_| self.waiting().is_some());
        let again = move |_| {
            if let Some(order) = untrack(|| self.waiting()) {
                self.run(self.send(order, true));
            }
        };
        let (settings_path, settings_name) = settings;
        let settings_href = move || {
            app_href(&in_warehouse(
                &format!("/stock/{page}/{settings_path}"),
                self.warehouse.get(),
            ))
        };
        let choose = move |id| {
            self.warehouse.set(id);
            work.set(None);
            desk.message.set(None);
            self.run(self.load());
        };
        view! {
            <div class="tc-stack-md" data-target=format!("{page}-page")>
                <div class="tc-page-header">
                    <div>
                        {ui::link("← Inventory", "/stock")}
                        <h1 class="tc-page-title">{title}</h1>
                        <p class="tc-page-subtitle">{subtitle}</p>
                    </div>
                    <div class="tc-header-actions tc-wrap">
                        {move || self.warehouses.get().map(|all| warehouse_select(
                            all,
                            format!("{page}-warehouse"),
                            Signal::derive(move || self.warehouse.get()),
                            Signal::derive(move || desk.busy.get() || waiting.get()),
                            choose,
                        ))}
                        <button type="button" class="tc-btn" data-target=format!("{page}-refresh")
                            disabled=move || desk.busy.get() on:click=move |_| self.run(self.start())>"Refresh"</button>
                        <A href=settings_href attr:class="tc-btn" attr:data-target=format!("{page}-{settings_path}")>{settings_name}</A>
                    </div>
                </div>

                <Show when=move || !desk.busy.get() && waiting.get()>
                    <div class="tc-alert-error" role="alert" data-target=format!("{page}-unanswered")>
                        <p>"The server gave no answer, so the last step may or may not be booked. Try it again first; nothing is booked twice."</p>
                        <button type="button" class="tc-btn tc-btn-primary" data-target=format!("{page}-retry") on:click=again>"Try again"</button>
                    </div>
                </Show>
                {move || self.failed.get().map(|text| view! {
                    <p class="tc-alert-error" role="alert" data-target=format!("{page}-failed")>{text}</p>
                    <button type="button" class="tc-btn" disabled=move || desk.busy.get()
                        on:click=move |_| self.run(self.start())>"Load again"</button>
                })}
                <Show when=move || self.warehouses.with(|all| all.as_ref().is_some_and(Vec::is_empty))>
                    <p>"No warehouses yet."</p>
                </Show>
                <Show when=move || work.with(Option::is_none) && desk.busy.get()>
                    <p role="status">"Loading…"</p>
                </Show>

                <div class="tc-scan-columns">
                    <div class="tc-stack-md">
                        <Show when=move || scanning.get()>
                            <ScanField message=desk.message
                                label=Signal::derive(move || work.with(|w| w.as_ref().map(W::prompt).unwrap_or_default()))
                                on_scan=Callback::new(move |code| desk.scanned(code, move |code| self.scan(code))) />
                        </Show>
                        // The scan field shows it while there is one.
                        <Show when=move || !scanning.get()>
                            {move || desk.message.get().map(|message| match message {
                                Ok(text) => view! { <p class="tc-alert-success" role="status" data-target="scan-ok">{text}</p> }.into_any(),
                                Err(text) => view! { <p class="tc-alert-error" role="alert" data-target="scan-error">{text}</p> }.into_any(),
                            })}
                        </Show>
                        {in_hand}
                    </div>
                    <div class="tc-stack-md">{list}</div>
                </div>
            </div>
        }
        .into_any()
    }
}

/// A code can be that of a product and of one of its lots or units. The lot or unit says more, so
/// for that product the match with the product itself is left out.
pub(super) fn keep_named<T>(found: &mut Vec<(T, &ScanMatch)>) {
    let is_named = |m: &ScanMatch| {
        m.lot_number.is_some() || m.serial_number.is_some() || m.serial_unit_id.is_some()
    };
    let named: Vec<Option<Uuid>> = found
        .iter()
        .filter(|(_, m)| is_named(m))
        .map(|(_, m)| m.product_id)
        .collect();
    found.retain(|(_, m)| is_named(m) || !named.contains(&m.product_id));
}

/// The warehouse named in the address (`?warehouse=`).
pub(super) fn warehouse_in_address() -> Option<Uuid> {
    use_query_map().with_untracked(|q| q.get("warehouse").and_then(|id| id.parse().ok()))
}

/// The address of a page that opens on a warehouse.
pub(super) fn in_warehouse(path: &str, warehouse: Option<Uuid>) -> String {
    match warehouse {
        Some(id) => format!("{path}?warehouse={id}"),
        None => path.to_owned(),
    }
}

/// The choice of a warehouse, when there is one to make.
pub(super) fn warehouse_select(
    all: Vec<Warehouse>,
    target: String,
    chosen: Signal<Option<Uuid>>,
    disabled: Signal<bool>,
    on_choose: impl Fn(Option<Uuid>) + 'static,
) -> AnyView {
    if all.len() < 2 {
        return ().into_any();
    }
    view! {
        <select class="tc-input tc-maxw-240" aria-label="Warehouse" data-target=target
            disabled=move || disabled.get()
            on:change=move |ev| on_choose(event_target_value(&ev).parse().ok())>
            {all.into_iter().map(|w| view! {
                <option value=w.id.to_string() selected=move || chosen.get() == Some(w.id)>
                    {format!("{} · {}", w.code, w.name)}
                </option>
            }).collect_view()}
        </select>
    }
    .into_any()
}
