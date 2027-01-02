//! One count of units with a serial number (`/stock/serial-counts/:id`, ADR 0159): scan what is at
//! the location. An inventory administrator sees what is missing, decides about it, and posts.

use std::collections::HashMap;
use std::future::Future;

use leptos::prelude::*;
use tradocraft_api_client::inventory::{
    MissingUnit, SerialCount, SerialCountDetail, SerialCountPosting, SerialCountUnit, SerialScan,
};
use tradocraft_api_client::picking::{ScanMatch, ScanResult};
use tradocraft_api_client::{ApiError, Client};
use uuid::Uuid;

use super::serial_counts::{keep_filter, places, status_badge};
use crate::api::ConnectionMode;
use crate::components::chatter::format_timestamp;
use crate::components::scan::ScanField;
use crate::pages::desk::{not_for_here, per_record, Desk, FINISH_FIRST};
use crate::pages::phase2::{self as ui, DialogPanel};

/// What can be done about a missing unit. The first is what is proposed, so that nothing is
/// written off by not looking.
const ACTIONS: [(&str, &str); 3] = [
    ("keep", "Leave as it is"),
    ("scrap", "Write off"),
    ("move", "It is at another location"),
];

/// Results of units that are put at the location when the count is posted.
const TO_BOOK: &[&str] = &["elsewhere", "unlocated", "scrapped"];

/// The units by what has to be done about them: results, title while counting, title afterwards.
const GROUPS: [(&[&str], &str, &str); 5] = [
    (&["missing"], "Missing", "Missing"),
    (
        TO_BOOK,
        "Found, will be booked at this location",
        "Found, not here according to the system",
    ),
    (
        &["unavailable", "moved"],
        "Scanned, nothing is booked",
        "Scanned, nothing is booked",
    ),
    (&["here"], "In their place", "In their place"),
    (&["left"], "Left during the count", "Left during the count"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Decision {
    action: &'static str,
    /// Where the unit is, when it has to be moved.
    location: Option<Uuid>,
}

impl Default for Decision {
    fn default() -> Self {
        Self {
            action: ACTIONS[0].0,
            location: None,
        }
    }
}

type Decisions = HashMap<Uuid, Decision>;

fn known_action(value: &str) -> Option<&'static str> {
    let found = ACTIONS.iter().find(|(action, _)| *action == value);
    found.map(|(action, _)| *action)
}

fn status_text(status: &str) -> &str {
    match status {
        "delivered" => "Delivered",
        "installed" => "Installed",
        "built_in" => "Built in",
        "scrapped" => "Scrapped",
        _ => "On its way to another warehouse",
    }
}

fn result_text(unit: &SerialCountUnit) -> String {
    match unit.result.as_str() {
        "missing" => match (unit.action.as_deref(), &unit.moved_to) {
            (Some("scrap"), _) => "Written off".into(),
            (Some("move"), Some(to)) => format!("Moved to {to}"),
            (Some("keep"), _) => "Left as it is".into(),
            _ => "Not scanned".into(),
        },
        "elsewhere" => format!(
            "At {} according to the system",
            unit.location.as_deref().unwrap_or("another location")
        ),
        "unlocated" => "In stock, but without a location".into(),
        "scrapped" => "Was written off before".into(),
        "unavailable" => format!(
            "{} according to the system: check what happened",
            status_text(&unit.unit_status)
        ),
        "moved" => "Moved after it was scanned. Scan it again if it is still here.".into(),
        "left" => "Left this location during the count".into(),
        _ => "In its place".into(),
    }
}

/// Shows a scanned unit, without reading the whole count again.
fn put(detail: &mut SerialCountDetail, unit: SerialCountUnit) {
    let id = unit.serial_unit_id;
    detail.units.retain(|u| u.serial_unit_id != id);
    detail.units.insert(0, unit);
    let found = detail.units.iter().filter(|u| u.found_at.is_some());
    detail.count.found_count = found.count() as i64;
}

/// What a code means for a count.
#[derive(Debug, PartialEq)]
enum Scanned {
    /// The location of the count itself.
    Here,
    /// Serial numbers can repeat across products.
    Units(Vec<(Uuid, ScanMatch)>),
}

fn read(result: &ScanResult, count: &SerialCount) -> Result<Scanned, String> {
    // A GS1 label, such as our own, is a product with its unit; a bare serial number is a unit.
    let units: Vec<_> = result
        .matches
        .iter()
        .filter(|m| count.product_id.is_none() || m.product_id == count.product_id)
        .filter_map(|m| Some((m.serial_unit_id?, m.clone())))
        .collect();
    if !units.is_empty() {
        return Ok(Scanned::Units(units));
    }
    let mut places = result.matches.iter().filter(|m| m.kind == "location");
    match places.next() {
        Some(place) if place.location_id == Some(count.location_id) => Ok(Scanned::Here),
        Some(place) => Err(format!(
            "This is {}. The count is for {}.",
            place.label, count.location
        )),
        None => Err(not_for_here(result)),
    }
}

/// What is approved, and what it does. It is exactly what is shown: the server refuses it when the
/// count changed meanwhile.
fn posting(
    units: &[SerialCountUnit],
    decisions: &Decisions,
) -> Result<(SerialCountPosting, String), String> {
    let mut missing = Vec::new();
    for unit in units.iter().filter(|u| u.result == "missing") {
        let id = unit.serial_unit_id;
        let Decision { action, location } = decisions.get(&id).copied().unwrap_or_default();
        let location_id = location.filter(|_| action == "move");
        if action == "move" && location_id.is_none() {
            return Err(format!("Choose where {} is.", unit.serial_number));
        }
        missing.push(MissingUnit {
            serial_unit_id: id,
            action: action.into(),
            location_id,
        });
    }
    let found: Vec<Uuid> = units
        .iter()
        .filter(|u| TO_BOOK.contains(&u.result.as_str()))
        .map(|u| u.serial_unit_id)
        .collect();
    let of = |action: &str| missing.iter().filter(|m| m.action == action).count();
    let text = format!(
        "Found and booked at this location: {}. Missing: {} written off, {} moved, {} left as they are.",
        found.len(),
        of("scrap"),
        of("move"),
        of("keep")
    );
    Ok((SerialCountPosting { missing, found }, text))
}

/// What the page asks before it goes on.
#[derive(Clone)]
enum Asking {
    Which(Vec<(Uuid, ScanMatch)>),
    Post(SerialCountPosting, String),
    Cancel,
}

#[derive(Clone, Copy)]
struct Counting {
    id: Uuid,
    desk: Desk,
    detail: RwSignal<Option<SerialCountDetail>>,
    places: RwSignal<Vec<(Uuid, String)>>,
    /// Why the count could not be read: what is shown may be out of date.
    failed: RwSignal<Option<String>>,
    asking: RwSignal<Option<Asking>>,
    decisions: RwSignal<Decisions>,
}

impl Counting {
    async fn load(self) {
        let id = self.id;
        let answer = self
            .desk
            .call(|c| async move {
                let warehouses = c.list_warehouses().await?;
                Ok((c.get_serial_count(id).await?, warehouses))
            })
            .await;
        match answer {
            Some(Ok((detail, warehouses))) => {
                self.failed.try_set(None);
                self.places.try_set(places(&warehouses));
                self.detail.try_set(Some(detail));
            }
            Some(Err(err)) => {
                self.failed.try_set(Some(err.user_message()));
            }
            None => {}
        }
    }

    async fn scan(self, code: String) {
        if self.asking.try_with_untracked(Option::is_some) != Some(false) {
            return self.desk.fail(FINISH_FIRST);
        }
        let Some(Some(count)) = self
            .detail
            .try_with_untracked(|d| d.as_ref().map(|d| d.count.clone()))
        else {
            return;
        };
        if count.status != "counting" {
            return self
                .desk
                .fail("The count is closed: that scan was not used.");
        }
        let result = match self.desk.call(|c| async move { c.scan(&code).await }).await {
            Some(Ok(result)) => result,
            Some(Err(err)) => return self.desk.fail(err.user_message()),
            None => return,
        };
        match read(&result, &count) {
            Ok(Scanned::Here) => self.desk.ok(format!("Scanning at {}.", count.location)),
            Ok(Scanned::Units(units)) if units.len() == 1 => self.found(units[0].0).await,
            Ok(Scanned::Units(units)) => {
                set(self.desk.message, None);
                set(self.asking, Some(Asking::Which(units)));
            }
            Err(text) => self.desk.fail(text),
        }
    }

    /// Records that a unit is at the location.
    async fn found(self, unit: Uuid) {
        let id = self.id;
        let body = SerialScan {
            serial_unit_id: unit,
        };
        let result = self
            .desk
            .call(|c| async move { c.scan_serial_unit(id, &body).await })
            .await;
        match result {
            Some(Ok(unit)) => {
                let before = |d: &SerialCountDetail| {
                    let mut same = d.units.iter();
                    same.any(|u| u.serial_unit_id == unit.serial_unit_id && u.found_at.is_some())
                };
                let again = self
                    .detail
                    .try_with_untracked(|d| d.as_ref().is_some_and(before));
                let text = if again == Some(true) {
                    format!("{} was already scanned.", unit.serial_number)
                } else {
                    format!("{} · {}", unit.serial_number, unit.product_code)
                };
                self.detail.try_update(|detail| {
                    if let Some(detail) = detail {
                        put(detail, unit);
                    }
                });
                self.desk.ok(text);
            }
            Some(Err(err)) => self.refused(err).await,
            None => {}
        }
    }

    /// Somebody else may have changed or closed the count: shows it as it is now, with the reason.
    async fn refused(self, err: ApiError) {
        self.load().await;
        self.desk.fail(err.user_message());
    }

    async fn change<F, Fut>(self, request: F, done: String)
    where
        F: FnOnce(Client) -> Fut,
        Fut: Future<Output = Result<SerialCountDetail, ApiError>>,
    {
        match self.desk.call(request).await {
            Some(Ok(detail)) => {
                self.detail.try_set(Some(detail));
                self.desk.ok(done);
            }
            Some(Err(err)) => self.refused(err).await,
            None => {}
        }
    }

    fn run(self, work: impl Future<Output = ()> + 'static) {
        self.desk.run(work, move |code| self.scan(code));
    }

    fn ask(self, what: Asking) {
        self.desk.message.set(None);
        self.asking.set(Some(what));
    }

    fn ask_to_post(self) {
        let posting = self.detail.with_untracked(|d| {
            let units = d.as_ref().map(|d| d.units.as_slice()).unwrap_or_default();
            self.decisions
                .with_untracked(|decisions| posting(units, decisions))
        });
        match posting {
            Ok((body, text)) => self.ask(Asking::Post(body, text)),
            Err(text) => self.desk.fail(text),
        }
    }

    fn decide(self, unit: Uuid, change: impl FnOnce(&mut Decision)) {
        self.decisions
            .update(|all| change(all.entry(unit).or_default()));
    }

    fn decision(self, unit: Uuid) -> Decision {
        self.decisions
            .with(|all| all.get(&unit).copied().unwrap_or_default())
    }
}

/// Sets what may be gone with the page.
fn set<T: Send + Sync + 'static>(signal: RwSignal<T>, value: T) {
    signal.try_set(value);
}

#[component]
pub fn SerialCountPage() -> impl IntoView {
    per_record(|id, connection| view! { <Count id connection /> })
}

#[component]
fn Count(id: Uuid, connection: ConnectionMode) -> impl IntoView {
    let counting = Counting {
        id,
        desk: Desk::new(connection),
        detail: RwSignal::new(None),
        places: RwSignal::new(Vec::new()),
        failed: RwSignal::new(None),
        asking: RwSignal::new(None),
        decisions: RwSignal::new(HashMap::new()),
    };
    counting.run(counting.load());
    let (desk, detail) = (counting.desk, counting.detail);
    let count = Memo::new(move |_| detail.with(|d| d.as_ref().map(|d| d.count.clone())));
    let open =
        Memo::new(move |_| count.with(|c| c.as_ref().is_some_and(|c| c.status == "counting")));
    let blind = Memo::new(move |_| detail.with(|d| d.as_ref().is_some_and(|d| d.blind)));
    let can_scan = Memo::new(move |_| open.get() && ui::can("inventory.write"));
    let can_post = Memo::new(move |_| open.get() && ui::can("inventory.admin"));
    let ready = Memo::new(move |_| !desk.busy.get() && counting.failed.with(Option::is_none));
    let location =
        move || count.with(|c| c.as_ref().map(|c| c.location.clone()).unwrap_or_default());
    view! {
        <div class="tc-stack-md" data-target="serial-count-page">
            <div class="tc-page-header">
                <div>
                    {move || ui::link("← Serial number counts", &keep_filter("/stock/serial-counts"))}
                    <h1 class="tc-page-title">
                        {move || count.get().map(|c| view! {
                            {c.number}" "<span data-target="serial-count-status">{status_badge(&c.status)}</span>
                        })}
                    </h1>
                </div>
                <button type="button" class="tc-btn" data-target="serial-count-refresh"
                    disabled=move || desk.busy.get() on:click=move |_| counting.run(counting.load())>"Refresh"</button>
            </div>
            {move || count.get().map(|c| about(&c))}
            {move || counting.failed.get().map(|text| view! {
                <p class="tc-alert-error" role="alert" data-target="serial-count-failed">{text}</p>
            })}
            <Show when=move || count.with(Option::is_none) && desk.busy.get()>
                <p role="status">"Loading…"</p>
            </Show>
            <div class="tc-scan-columns">
                <div class="tc-stack-md">
                    <Show when=move || can_scan.get()>
                        <ScanField message=desk.message
                            label=Signal::derive(move || format!("Scan every unit at {}", location()))
                            on_scan=Callback::new(move |code| desk.scanned(code, move |code| counting.scan(code))) />
                    </Show>
                    // The scan field shows it while there is one.
                    <Show when=move || !can_scan.get()>
                        {move || desk.message.get().map(|message| match message {
                            Ok(text) => view! { <p class="tc-alert-success" role="status" data-target="scan-ok">{text}</p> }.into_any(),
                            Err(text) => view! { <p class="tc-alert-error" role="alert" data-target="scan-error">{text}</p> }.into_any(),
                        })}
                    </Show>
                    <Show when=move || blind.get()>
                        <p class="tc-m-0" data-target="serial-count-blind">"Scan every unit you see. An inventory administrator sees what is missing."</p>
                    </Show>
                    <Show when=move || can_scan.get() || can_post.get()>
                        <div class="tc-scan-buttons">
                            <Show when=move || can_post.get()>
                                <button type="button" class="tc-btn tc-btn-primary tc-scan-main" data-target="serial-count-post"
                                    disabled=move || !ready.get() on:click=move |_| counting.ask_to_post()>"Post count"</button>
                            </Show>
                            <Show when=move || can_scan.get()>
                                <button type="button" class="tc-btn" data-target="serial-count-cancel"
                                    disabled=move || !ready.get() on:click=move |_| counting.ask(Asking::Cancel)>"Cancel count"</button>
                            </Show>
                        </div>
                    </Show>
                </div>
                <div class="tc-stack-md">
                    <Show when=move || detail.with(|d| d.as_ref().is_some_and(|d| d.units.is_empty()))>
                        <p data-target="serial-count-empty">{move || if open.get() { "Nothing was scanned yet." } else { "Nothing was scanned." }}</p>
                    </Show>
                    {GROUPS.into_iter().map(|(results, now, then)| view! {
                        <Group counting results title=Signal::derive(move || if open.get() { now } else { then }) can_scan can_post ready />
                    }).collect_view()}
                </div>
            </div>
            {move || counting.asking.get().map(|what| untrack(|| dialog(what, counting)))}
        </div>
    }
}

fn about(count: &SerialCount) -> AnyView {
    let facts = [
        ("Location", count.location.clone()),
        ("Product", count.product_code.clone().unwrap_or_default()),
        ("Scanned", count.found_count.to_string()),
        (
            "Expected",
            count
                .expected_count
                .map_or_else(String::new, |n| n.to_string()),
        ),
        (
            "Started (UTC)",
            format!(
                "{} · {}",
                format_timestamp(count.created_at),
                count.created_by_name
            ),
        ),
        (
            "Closed (UTC)",
            count.closed_at.map(format_timestamp).unwrap_or_default(),
        ),
        ("Note", count.note.clone()),
    ];
    view! {
        <div class="tc-card tc-detail-grid" data-target="serial-count-about">
            {facts.into_iter().filter(|(_, value)| !value.is_empty()).map(|(label, value)| view! {
                <div class="tc-detail-kv"><strong>{label}</strong><span>{value}</span></div>
            }).collect_view()}
        </div>
    }
    .into_any()
}

/// Units with the same kind of result. A location can hold thousands: a scan only draws its own.
#[component]
fn Group(
    counting: Counting,
    results: &'static [&'static str],
    title: Signal<&'static str>,
    can_scan: Memo<bool>,
    can_post: Memo<bool>,
    ready: Memo<bool>,
) -> impl IntoView {
    let units = Memo::new(move |_| {
        counting.detail.with(|d| {
            let all = d.iter().flat_map(|d| &d.units);
            all.filter(|u| results.contains(&u.result.as_str()))
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let missing = results == ["missing"];
    let all_missing = move |ev: leptos::ev::Event| {
        if let Some(action) = known_action(&event_target_value(&ev)) {
            counting.decisions.update(|all| {
                units.with_untracked(|units| {
                    for unit in units {
                        all.entry(unit.serial_unit_id).or_default().action = action;
                    }
                });
            });
            // It may have asked where a unit is.
            counting.desk.message.set(None);
        }
        // Each unit shows what was chosen; this only hands it out.
        event_target::<leptos::web_sys::HtmlSelectElement>(&ev).set_value("");
    };
    view! {
        <Show when=move || units.with(|u| !u.is_empty())>
            <section class="tc-stack-sm" data-target=format!("serial-group-{}", results[0])>
                <h2 class="tc-m-0">{move || format!("{} ({})", title.get(), units.with(Vec::len))}</h2>
                <Show when=move || missing && can_post.get() && units.with(|u| u.len() > 1)>
                    <select class="tc-select" aria-label="All missing units" data-target="serial-decide-all"
                        disabled=move || !ready.get() on:change=all_missing>
                        <option value="">"All missing units…"</option>
                        {ACTIONS.map(|(action, label)| view! { <option value=action>{label}</option> }).collect_view()}
                    </select>
                </Show>
                <ul class="tc-pick-lines">
                    <For each=move || units.get()
                        key=|u| (u.serial_unit_id, u.found_at, result_text(u))
                        children=move |unit| row(&unit, counting, can_scan, can_post, ready) />
                </ul>
            </section>
        </Show>
    }
}

fn row(
    unit: &SerialCountUnit,
    counting: Counting,
    can_scan: Memo<bool>,
    can_post: Memo<bool>,
    ready: Memo<bool>,
) -> AnyView {
    let id = unit.serial_unit_id;
    let serial = unit.serial_number.clone();
    let scanned = unit.found_at.is_some();
    let missing = unit.result == "missing";
    let take_back = format!("Take back the scan of {serial}");
    let (what, place) = (
        format!("What to do with {serial}"),
        format!("Where {serial} is"),
    );
    let unscan = move |_| {
        let count = counting.id;
        let done = format!("The scan of {serial} was taken back.");
        counting.run(counting.change(
            move |c| async move { c.unscan_serial_unit(count, id).await },
            done,
        ));
    };
    view! {
        <li class="tc-pick-line" data-target="serial-unit">
            <div>
                <strong>{format!("{} · {}", unit.serial_number, unit.product_code)}</strong>
                <p class="tc-m-0 tc-muted">{unit.product_name.clone()}</p>
                <p class="tc-m-0">{result_text(unit)}</p>
            </div>
            {move || (scanned && can_scan.get()).then(|| view! {
                <button type="button" class="tc-btn" aria-label=take_back.clone()
                    disabled=move || !ready.get() on:click=unscan.clone()>"Take back"</button>
            })}
            {move || (missing && can_post.get()).then(|| view! {
                <select class="tc-select" aria-label=what.clone() disabled=move || !ready.get()
                    on:change=move |ev| if let Some(action) = known_action(&event_target_value(&ev)) {
                        counting.decide(id, |d| d.action = action);
                        counting.desk.message.set(None);
                    }>
                    {ACTIONS.map(|(action, label)| view! {
                        <option value=action prop:selected=move || counting.decision(id).action == action>{label}</option>
                    }).collect_view()}
                </select>
            })}
            {move || (missing && can_post.get() && counting.decision(id).action == "move").then(|| {
                let here = counting.detail.with_untracked(|d| d.as_ref().map(|d| d.count.location_id));
                let chosen = counting.decisions.with_untracked(|all| all.get(&id).and_then(|d| d.location));
                view! {
                    <select class="tc-select" aria-label=place.clone() disabled=move || !ready.get()
                        on:change=move |ev| {
                            let location = event_target_value(&ev).parse().ok();
                            counting.decisions.update_untracked(|all| all.entry(id).or_default().location = location);
                            // It may have asked for this.
                            counting.desk.message.set(None);
                        }>
                        <option value="">"Choose the location…"</option>
                        {counting.places.get().into_iter().filter(|(place, _)| Some(*place) != here).map(|(place, name)| view! {
                            <option value=place.to_string() selected={chosen == Some(place)}>{name}</option>
                        }).collect_view()}
                    </select>
                }
            })}
        </li>
    }
    .into_any()
}

fn dialog(what: Asking, counting: Counting) -> AnyView {
    let close = move || counting.asking.set(None);
    let id = counting.id;
    let confirm = move |title: &'static str, text: String, keep: &'static str, go: Callback<()>| {
        view! {
            <DialogPanel title on_close=Callback::new(move |()| close())>
                <h2>{title}</h2>
                <p>{text}</p>
                <div class="tc-phase-actions">
                    <button type="button" class="tc-btn tc-btn-primary" data-target="serial-count-confirm"
                        disabled=move || counting.desk.busy.get() on:click=move |_| { close(); go.run(()); }>{title}</button>
                    <button type="button" class="tc-btn" on:click=move |_| close()>{keep}</button>
                </div>
            </DialogPanel>
        }
        .into_any()
    };
    match what {
        Asking::Which(units) => view! {
            <DialogPanel title="Which unit is it?" on_close=Callback::new(move |()| close())>
                <h2>"Which unit is it?"</h2>
                <p>"Several products have a unit with this serial number."</p>
                <div class="tc-stack-sm" data-target="serial-which">
                    {units.into_iter().map(|(unit, m)| {
                        let parts = [m.serial_number, m.product_code, m.product_name];
                        let name = parts.into_iter().flatten().collect::<Vec<_>>().join(" · ");
                        view! {
                            <button type="button" class="tc-btn" disabled=move || counting.desk.busy.get()
                                on:click=move |_| { close(); counting.run(counting.found(unit)); }>{name}</button>
                        }
                    }).collect_view()}
                    <button type="button" class="tc-btn" on:click=move |_| close()>"Cancel"</button>
                </div>
            </DialogPanel>
        }
        .into_any(),
        Asking::Post(body, text) => confirm(
            "Post count",
            text,
            "Cancel",
            Callback::new(move |()| {
                let body = body.clone();
                counting.run(counting.change(
                    move |c| async move { c.post_serial_count(id, &body).await },
                    "The count is posted.".into(),
                ));
            }),
        ),
        Asking::Cancel => confirm(
            "Cancel count",
            "The count is closed without changing any stock. What was scanned stays on it.".into(),
            "Keep counting",
            Callback::new(move |()| {
                counting.run(counting.change(
                    move |c| async move { c.cancel_serial_count(id).await },
                    "The count is cancelled.".into(),
                ));
            }),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn unit(n: u128, result: &str) -> SerialCountUnit {
        serde_json::from_value(json!({
            "serial_unit_id": id(n), "serial_number": format!("SN{n}"), "product_id": id(100),
            "product_code": "P", "product_name": "Pump", "result": result, "unit_status": "in_stock",
            "found_at": (!matches!(result, "missing" | "left")).then_some("2027-01-01T10:00:00Z"),
        }))
        .unwrap()
    }

    fn count(product: Option<Uuid>) -> SerialCount {
        serde_json::from_value(json!({
            "id": id(1), "number": "SNC-2027-00001", "location_id": id(50), "location": "MAIN/A",
            "product_id": product, "status": "counting", "note": "", "created_by_name": "An",
            "created_at": "2027-01-01T09:00:00Z", "found_count": 0, "expected_count": 2,
        }))
        .unwrap()
    }

    fn scan(matches: Vec<ScanMatch>) -> ScanResult {
        ScanResult {
            code: "X".into(),
            problem: None,
            matches,
        }
    }

    fn place(n: u128) -> ScanMatch {
        ScanMatch {
            kind: "location".into(),
            label: "MAIN/B".into(),
            location_id: Some(id(n)),
            ..Default::default()
        }
    }

    fn serial(n: u128, product: u128) -> ScanMatch {
        ScanMatch {
            kind: "serial_unit".into(),
            id: id(n),
            serial_unit_id: Some(id(n)),
            product_id: Some(id(product)),
            ..Default::default()
        }
    }

    #[test]
    fn every_result_is_in_one_group() {
        for result in [
            "missing",
            "left",
            "here",
            "elsewhere",
            "unlocated",
            "scrapped",
            "unavailable",
            "moved",
        ] {
            let groups = GROUPS.iter().filter(|(r, ..)| r.contains(&result));
            assert_eq!(groups.count(), 1, "{result}");
        }
    }

    #[test]
    fn a_scan_replaces_the_unit_and_counts_it_once() {
        let mut detail = SerialCountDetail {
            count: count(None),
            units: vec![unit(1, "missing"), unit(2, "missing")],
            blind: false,
        };
        put(&mut detail, unit(2, "here"));
        put(&mut detail, unit(2, "here"));
        put(&mut detail, unit(3, "elsewhere"));
        let order: Vec<_> = detail.units.iter().map(|u| u.serial_unit_id).collect();
        assert_eq!(order, [id(3), id(2), id(1)]);
        assert_eq!(detail.count.found_count, 2);
    }

    #[test]
    fn a_code_is_a_unit_of_the_count_or_its_location() {
        let any = count(None);
        let both = scan(vec![serial(1, 100), serial(2, 200), place(51)]);
        assert!(matches!(read(&both, &any), Ok(Scanned::Units(u)) if u.len() == 2));
        let label = ScanMatch {
            kind: "product".into(),
            id: id(200),
            ..serial(2, 200)
        };
        let gs1 = read(&scan(vec![label.clone()]), &any).unwrap();
        assert_eq!(gs1, Scanned::Units(vec![(id(2), label)]));
        let one = read(&both, &count(Some(id(200)))).unwrap();
        assert_eq!(one, Scanned::Units(vec![(id(2), serial(2, 200))]));
        assert_eq!(read(&scan(vec![place(50)]), &any), Ok(Scanned::Here));
        let other = read(&scan(vec![place(51)]), &any).unwrap_err();
        assert_eq!(other, "This is MAIN/B. The count is for MAIN/A.");
        assert!(read(&scan(vec![serial(1, 100)]), &count(Some(id(200)))).is_err());
        assert!(read(&scan(vec![]), &any).is_err());
    }

    #[test]
    fn what_is_posted_names_every_missing_and_found_unit() {
        let units = [
            unit(1, "missing"),
            unit(2, "missing"),
            unit(3, "missing"),
            unit(4, "scrapped"),
            unit(5, "elsewhere"),
            unit(6, "moved"),
            unit(7, "here"),
            unit(8, "left"),
        ];
        let mut decisions = Decisions::new();
        let decide = |action, location| Decision { action, location };
        decisions.insert(id(2), decide("scrap", Some(id(51))));
        decisions.insert(id(3), decide("move", None));
        // Of a unit that is no longer missing.
        decisions.insert(id(7), decide("scrap", None));
        assert_eq!(
            posting(&units, &decisions).unwrap_err(),
            "Choose where SN3 is."
        );
        decisions.insert(id(3), decide("move", Some(id(51))));
        let (body, text) = posting(&units, &decisions).unwrap();
        assert_eq!(body.found, [id(4), id(5)]);
        let missing: Vec<_> = body
            .missing
            .iter()
            .map(|m| (m.serial_unit_id, m.action.as_str(), m.location_id))
            .collect();
        assert_eq!(
            missing,
            [
                (id(1), "keep", None),
                (id(2), "scrap", None),
                (id(3), "move", Some(id(51)))
            ]
        );
        assert!(text.contains("booked at this location: 2."));
        assert!(text.contains("1 written off, 1 moved, 1 left"));
    }
}
