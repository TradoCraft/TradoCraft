//! Packing a delivery note (`/delivery/:id/pack`): scan its goods into packages, give those a
//! weight, a size and an SSCC, print the slips and labels, and ship (ADR 0144). Everything can be
//! done by hand as well.

use leptos::prelude::*;
use rust_decimal::Decimal;
use tradocraft_api_client::delivery::ShipDeliveryInput;
use tradocraft_api_client::picking::{
    DeliveryPackage, DeliveryPackageInput, PackQuantityInput, Packing, PackingDocumentParams,
    PackingLine, ScanMatch, ScanResult,
};
use tradocraft_api_client::ApiError;
use uuid::Uuid;

use super::desk::{amount, label_of, options, per_record, Desk};
use super::pick_walk::{is_goods, not_for_here};
use crate::api::ConnectionMode;
use crate::components::files::save_pdf;
use crate::components::inputs::{format_decimal_clean, parse_decimal_input};
use crate::components::scan::ScanField;
use crate::pages::opt_trimmed;
use crate::pages::phase2::{self as ui, DialogPanel};

const TYPES: &[(&str, &str)] = &[
    ("box", "Box"),
    ("pallet", "Pallet"),
    ("crate", "Crate"),
    ("envelope", "Envelope"),
    ("other", "Other"),
];

/// In millimetres.
const LABEL_SIZES: &[(&str, &str)] = &[("100x150", "100 × 150 mm"), ("100x50", "100 × 50 mm")];

fn left(line: &PackingLine) -> Decimal {
    line.quantity - line.packed
}

/// Whether the rest of a line can be packed without scanning it.
fn can_pack(line: &PackingLine) -> bool {
    left(line) > Decimal::ZERO
        && !line.to_pick
        // Without its lot or unit it could not ship.
        && (line.tracking != "lot" || line.lot_id.is_some())
        && (line.tracking != "serial" || line.serial_unit_id.is_some())
}

/// A note without packages may ship as it is, once everything is picked.
fn can_ship(p: &Packing) -> bool {
    if p.packages.is_empty() {
        !p.lines.is_empty() && !p.lines.iter().any(|l| l.to_pick)
    } else {
        p.complete && p.packages.iter().all(|x| !x.contents.is_empty())
    }
}

/// The package that goods go into: the chosen one, else the last one.
fn target(p: &Packing, chosen: Option<Uuid>) -> Option<&DeliveryPackage> {
    p.packages
        .iter()
        .find(|x| Some(x.id) == chosen)
        .or_else(|| p.packages.last())
}

#[derive(Debug, PartialEq)]
enum Scanned {
    /// The next goods go into this package.
    Into(Uuid),
    Pack(Uuid, Decimal),
}

fn scan(p: &Packing, result: &ScanResult) -> Result<Scanned, String> {
    // The label of a package of this note.
    let package = result
        .matches
        .iter()
        .filter(|m| m.kind == "package")
        .find_map(|m| p.packages.iter().find(|x| x.id == m.id));
    if let Some(package) = package {
        return Ok(Scanned::Into(package.id));
    }
    let goods: Vec<_> = result.matches.iter().filter(|m| is_goods(m)).collect();
    // The code of one product can be the lot number of another.
    let mut products = p
        .lines
        .iter()
        .filter(|l| goods.iter().any(|m| fits(l, m)))
        .map(|l| l.product_id);
    if let Some(first) = products.next()
        && products.any(|id| id != first)
    {
        return Err(format!(
            "{} stands for more than one thing. Scan another code.",
            result.code
        ));
    }
    let mut full = None;
    // Why the first line that is not full cannot take it; a later line of the product may.
    let mut refusal = None;
    for m in goods {
        for line in p.lines.iter().filter(|l| fits(l, m)) {
            if left(line) <= Decimal::ZERO {
                full = Some(line);
                continue;
            }
            if line.to_pick {
                refusal.get_or_insert(format!("{}: still to pick", line.product_code));
                continue;
            }
            // The code names no lot while several are packed: which one it is, matters.
            if line.tracking == "lot"
                && m.lot_number.is_none()
                && p.lines
                    .iter()
                    .any(|x| x.product_id == line.product_id && x.lot_id != line.lot_id)
            {
                return Err("Scan the lot".into());
            }
            let quantity = m.quantity.unwrap_or(Decimal::ONE);
            if quantity > left(line) {
                refusal.get_or_insert(format!(
                    "More than asked: only {} to pack.",
                    amount(left(line), &line.unit)
                ));
                continue;
            }
            return Ok(Scanned::Pack(line.delivery_note_line_id, quantity));
        }
        // Six that were refused are not one of the lot that has the same code.
        if refusal.is_some() {
            break;
        }
    }
    Err(match (refusal, full) {
        (Some(refusal), _) => refusal,
        (None, Some(line)) => format!("{} is packed completely.", line.product_code),
        (None, None) => not_for_here(result),
    })
}

/// Whether a code is of the goods of a line: its product, and its lot or unit where it says which.
fn fits(line: &PackingLine, m: &ScanMatch) -> bool {
    m.product_id == Some(line.product_id)
        && (line.tracking != "serial" || m.serial_unit_id == line.serial_unit_id)
        && (m.lot_number.is_none() || line.lot_number.is_none() || m.lot_number == line.lot_number)
}

#[component]
pub fn PackPage() -> impl IntoView {
    per_record(|id, connection| view! { <Pack id connection /> })
}

#[derive(Clone, Copy)]
struct Bench {
    /// The delivery note.
    id: Uuid,
    desk: Desk,
    packing: RwSignal<Option<Packing>>,
    failed: RwSignal<Option<String>>,
    /// The package that goods go into.
    chosen: RwSignal<Option<Uuid>>,
    /// A change failed and the packages could not be read again: they are, before the next scan.
    stale: StoredValue<bool>,
    /// The id of a package whose creation was not confirmed yet: used again on the next try.
    new_id: StoredValue<Option<Uuid>>,
}

impl Bench {
    async fn read(self) -> Option<Result<Packing, ApiError>> {
        let id = self.id;
        self.desk
            .call(|c| async move { c.get_packing(id).await })
            .await
    }

    async fn load(self) {
        match self.read().await {
            Some(Ok(packing)) => self.show(packing),
            Some(Err(err)) => {
                self.failed.try_set(Some(err.user_message()));
            }
            None => {}
        }
    }

    fn show(self, packing: Packing) {
        self.stale.try_set_value(false);
        self.failed.try_set(None);
        self.packing.try_set(Some(packing));
    }

    /// Shows the answer of a change; false when it was refused, with the reason on the screen.
    async fn changed(self, result: Option<Result<Packing, ApiError>>) -> bool {
        match result {
            Some(Ok(packing)) => {
                self.show(packing);
                true
            }
            Some(Err(err)) => {
                // Somebody else may have packed, or the answer got lost: show what is packed.
                match self.read().await {
                    Some(Ok(packing)) => self.show(packing),
                    _ => {
                        self.stale.try_set_value(true);
                    }
                }
                self.desk.fail(err.user_message());
                false
            }
            None => false,
        }
    }

    async fn add_package(self) -> bool {
        let id = self
            .new_id
            .try_update_value(|new| *new.get_or_insert_with(Uuid::new_v4));
        let note = self.id;
        let body = DeliveryPackageInput {
            id,
            ..Default::default()
        };
        let result = self
            .desk
            .call(|c| async move { c.create_delivery_package(note, &body).await })
            .await;
        let ok = self.changed(result).await;
        if ok {
            self.new_id.try_set_value(None);
            self.chosen.try_set(id);
        }
        ok
    }

    /// Sets how much of a line is in a package.
    async fn put(self, package: Uuid, line: Uuid, quantity: Decimal, inside: Decimal) -> bool {
        let note = self.id;
        let body = PackQuantityInput {
            quantity,
            expected_quantity: Some(inside),
        };
        let result = self
            .desk
            .call(|c| async move { c.pack_delivery_line(note, package, line, &body).await })
            .await;
        self.changed(result).await
    }

    /// Puts more of a line in the current package, making one when there is none.
    async fn pack(self, line_id: Uuid, quantity: Decimal) {
        let none = self
            .packing
            .try_with_untracked(|p| p.as_ref().is_some_and(|p| p.packages.is_empty()));
        if none == Some(true) && !self.add_package().await {
            return;
        }
        let chosen = self.chosen.try_get_untracked().flatten();
        let Some(Some((package, position, inside, goods))) = self.packing.try_with_untracked(|p| {
            let p = p.as_ref()?;
            let package = target(p, chosen)?;
            let line = p
                .lines
                .iter()
                .find(|l| l.delivery_note_line_id == line_id)?;
            let inside: Decimal = package
                .contents
                .iter()
                .filter(|c| c.delivery_note_line_id == line_id)
                .map(|c| c.quantity)
                .sum();
            let goods = format!("{} {}", amount(quantity, &line.unit), line.product_code);
            Some((package.id, package.position, inside, goods))
        }) else {
            return;
        };
        if self.put(package, line_id, inside + quantity, inside).await {
            let complete = self
                .packing
                .try_with_untracked(|p| p.as_ref().is_some_and(|p| p.complete));
            self.desk.ok(if complete == Some(true) {
                "Everything is packed.".to_owned()
            } else {
                format!("{goods} in package {position}")
            });
        }
    }

    async fn scan(self, code: String) {
        if self.stale.try_get_value() == Some(true) {
            match self.read().await {
                Some(Ok(packing)) => self.show(packing),
                Some(Err(err)) => return self.desk.fail(err.user_message()),
                None => return,
            }
        }
        let result = match self.desk.call(|c| async move { c.scan(&code).await }).await {
            Some(Ok(result)) => result,
            Some(Err(err)) => return self.desk.fail(err.user_message()),
            None => return,
        };
        let Some(Some(scanned)) = self.packing.try_with_untracked(|p| {
            p.as_ref()
                .filter(|p| p.status == "planned")
                .map(|p| scan(p, &result))
        }) else {
            return;
        };
        match scanned {
            Ok(Scanned::Into(id)) => {
                self.chosen.try_set(Some(id));
                let position = self
                    .packing
                    .try_with_untracked(|p| target(p.as_ref()?, Some(id)).map(|x| x.position))
                    .flatten()
                    .unwrap_or_default();
                self.desk.ok(format!("Package {position}"));
            }
            Ok(Scanned::Pack(line, quantity)) => self.pack(line, quantity).await,
            Err(text) => self.desk.fail(text),
        }
    }

    async fn ship(self, carrier: String, tracking_number: String) {
        let id = self.id;
        let body = ShipDeliveryInput {
            carrier: Some(carrier),
            tracking_number: Some(tracking_number),
        };
        match self
            .desk
            .call(|c| async move { c.ship_delivery(id, &body).await })
            .await
        {
            Some(Ok(_)) => {
                // Whatever happens next, nothing of the planned note is shown any more.
                self.packing.try_set(None);
                self.desk.ok("Delivery shipped.");
                self.load().await;
            }
            Some(Err(err)) => {
                // Shipped by somebody else, or the answer got lost: show it as it is now.
                if let Some(Ok(packing)) = self.read().await {
                    self.show(packing);
                }
                self.desk.fail(err.user_message());
            }
            None => {}
        }
    }

    fn run(self, work: impl std::future::Future<Output = ()> + 'static) {
        self.desk.run(work, move |code| self.scan(code));
    }

    /// Runs a change that says nothing when it succeeds.
    fn change<Fut>(self, request: impl FnOnce(tradocraft_api_client::Client) -> Fut + 'static)
    where
        Fut: std::future::Future<Output = Result<Packing, ApiError>> + 'static,
    {
        self.run(async move {
            let result = self.desk.call(request).await;
            if self.changed(result).await {
                self.desk.message.try_set(None);
            }
        });
    }

    fn download(self, params: PackingDocumentParams) {
        let note = self.id;
        let labels = params.size.is_some();
        self.run(async move {
            let result = self
                .desk
                .call(|c| async move {
                    if labels {
                        c.download_package_labels(note, &params).await
                    } else {
                        c.download_packing_slips(note, &params).await
                    }
                })
                .await;
            let number = self
                .packing
                .try_with_untracked(|p| p.as_ref().map(|p| p.delivery_note_number.clone()))
                .flatten()
                .unwrap_or_default();
            let name = format!("{number}-{}.pdf", if labels { "labels" } else { "packing" });
            match result {
                Some(Ok(bytes)) => match save_pdf(&name, &bytes) {
                    Ok(()) => self.desk.ok(format!("Downloaded {name}.")),
                    Err(err) => self.desk.fail(err),
                },
                Some(Err(err)) => self.desk.fail(err.user_message()),
                None => {}
            }
        });
    }
}

/// What is asked in a dialog.
#[derive(Clone, PartialEq)]
enum Ask {
    Edit(DeliveryPackage),
    Remove(Uuid, i32),
    /// The labels of all packages, or of one.
    Labels(Option<Uuid>),
    Ship(String, String),
}

#[component]
fn Pack(id: Uuid, connection: ConnectionMode) -> impl IntoView {
    let bench = Bench {
        id,
        desk: Desk::new(connection),
        packing: RwSignal::new(None),
        failed: RwSignal::new(None),
        chosen: RwSignal::new(None),
        stale: StoredValue::new(false),
        new_id: StoredValue::new(None),
    };
    let (desk, packing) = (bench.desk, bench.packing);
    bench.run(bench.load());

    let ask = RwSignal::new(None::<Ask>);
    let packs = Memo::new(move |_| {
        ui::can("delivery.ship")
            && packing.with(|p| p.as_ref().is_some_and(|p| p.status == "planned"))
    });
    let into = Memo::new(move |_| {
        packing.with(|p| target(p.as_ref()?, bench.chosen.get()).map(|x| (x.id, x.position)))
    });
    let position = move || into.get().map_or(1, |(_, position)| position);
    let ready = Memo::new(move |_| packing.with(|p| p.as_ref().is_some_and(can_ship)));
    let has_packages =
        Memo::new(move |_| packing.with(|p| p.as_ref().is_some_and(|p| !p.packages.is_empty())));

    view! {
        <div class="tc-stack-md" data-target="pack-page">
            <div class="tc-page-header">
                <div>
                    {ui::link("← Delivery note", &format!("/delivery/{id}"))}
                    <h1 class="tc-page-title">
                        {move || packing.with(|p| p.as_ref().map_or_else(|| "Pack".into(), |p| format!("Pack {}", p.delivery_note_number)))}
                    </h1>
                    {move || packing.with(|p| p.as_ref().map(|p| {
                        let parts = [&p.status, &p.customer_name, &p.carrier, &p.tracking_number];
                        let parts: Vec<_> = parts.into_iter().filter(|s| !s.is_empty()).cloned().collect();
                        view! { <p class="tc-page-subtitle" data-target="pack-summary">{parts.join(" · ")}</p> }
                    }))}
                </div>
                <Show when=move || has_packages.get()>
                    <div class="tc-header-actions tc-wrap">
                        <button type="button" class="tc-btn" data-target="packing-slips" disabled=move || desk.busy.get()
                            on:click=move |_| bench.download(PackingDocumentParams::default())>"Packing slips"</button>
                        <button type="button" class="tc-btn" data-target="package-labels" disabled=move || desk.busy.get()
                            on:click=move |_| ask.set(Some(Ask::Labels(None)))>"Package labels"</button>
                    </div>
                </Show>
            </div>

            {move || bench.failed.get().map(|text| view! {
                <p class="tc-alert-error" role="alert">{text}</p>
                <button type="button" class="tc-btn" disabled=move || desk.busy.get()
                    on:click=move |_| bench.run(bench.load())>"Try again"</button>
            })}
            <Show when=move || packing.with(Option::is_none) && bench.failed.with(Option::is_none)>
                <p role="status">"Loading…"</p>
            </Show>

            <Show when=move || packs.get() fallback=move || {
                // Without the field, what was done shows here.
                move || desk.message.get().map(|message| match message {
                    Ok(text) => view! { <p class="tc-alert-success" role="status">{text}</p> }.into_any(),
                    Err(text) => view! { <p class="tc-alert-error" role="alert">{text}</p> }.into_any(),
                })
            }>
                <ScanField message=desk.message label=Signal::derive(move || format!("Scan into package {}", position()))
                    on_scan=Callback::new(move |code| desk.scanned(code, move |code| bench.scan(code))) />
            </Show>

            <Show when=move || packing.with(Option::is_some)>
                <div class="tc-scan-columns">
                    <section>
                        <h2 class="tc-fs-16">"To pack"</h2>
                        <ul class="tc-pick-lines" aria-label="To pack">
                            {move || packing.with(|p| p.iter().flat_map(|p| &p.lines).map(|l| to_pack(l, packs.get(), bench, position)).collect_view())}
                        </ul>
                        <Show when=move || packing.with(|p| p.as_ref().is_some_and(|p| p.lines.is_empty()))>
                            <p>"No lines on this delivery note."</p>
                        </Show>
                    </section>
                    <section>
                        <h2 class="tc-fs-16">"Packages"</h2>
                        {move || packing.with(|p| p.as_ref().map(|p| p.packages.iter()
                            .map(|x| package(p, x, packs.get(), into, bench, ask)).collect_view()))}
                        <Show when=move || packs.get()>
                            <div class="tc-scan-buttons">
                                <button type="button" class="tc-btn" data-target="package-new" disabled=move || desk.busy.get()
                                    on:click=move |_| bench.run(async move {
                                        if bench.add_package().await {
                                            desk.message.try_set(None);
                                        }
                                    })>"New package"</button>
                                <button type="button" class="tc-btn tc-btn-primary" data-target="pack-ship"
                                    disabled=move || desk.busy.get() || !ready.get()
                                    on:click=move |_| ask.set(packing.with_untracked(|p| p.as_ref()
                                        .map(|p| Ask::Ship(p.carrier.clone(), p.tracking_number.clone()))))>"Ship"</button>
                            </div>
                        </Show>
                    </section>
                </div>
            </Show>

            {move || ask.get().map(|asked| match asked {
                Ask::Edit(package) => view! { <EditPackage bench package ask /> }.into_any(),
                Ask::Remove(package, position) => remove_package(bench, package, position, ask).into_any(),
                Ask::Labels(package) => choose_label(bench, package, ask).into_any(),
                Ask::Ship(carrier, tracking) => view! { <Ship bench carrier tracking ask /> }.into_any(),
            })}
        </div>
    }
}

fn to_pack(
    line: &PackingLine,
    packs: bool,
    bench: Bench,
    position: impl Fn() -> i32 + Send + Copy + 'static,
) -> AnyView {
    let (id, rest) = (line.delivery_note_line_id, left(line));
    let detail = [
        Some(format!(
            "{} of {} packed",
            format_decimal_clean(line.packed),
            amount(line.quantity, &line.unit)
        )),
        line.serial_number.clone().or(line.lot_number.clone()),
        line.to_pick.then(|| "still to pick".to_owned()),
    ];
    let detail = detail.into_iter().flatten().collect::<Vec<_>>().join(" · ");
    let name = format!("{} {}", line.product_code, line.product_name);
    let described = format!("Pack the rest of {name}");
    let state = if rest > Decimal::ZERO {
        "open"
    } else {
        "picked"
    };
    view! {
        <li class=format!("tc-pick-line tc-pick-{state}")>
            <span>{name}</span>
            <small class="tc-muted">{detail}</small>
            {(packs && can_pack(line)).then(|| view! {
                <button type="button" class="tc-btn" title=described disabled=move || bench.desk.busy.get()
                    on:click=move |_| bench.run(bench.pack(id, rest))>
                    {move || format!("Rest in package {}", position())}
                </button>
            })}
        </li>
    }
    .into_any()
}

fn package(
    p: &Packing,
    x: &DeliveryPackage,
    packs: bool,
    into: Memo<Option<(Uuid, i32)>>,
    bench: Bench,
    ask: RwSignal<Option<Ask>>,
) -> AnyView {
    let (id, position) = (x.id, x.position);
    let busy = bench.desk.busy;
    let is_target = move || into.get().is_some_and(|(target, _)| target == id);
    let size = [x.length_cm, x.width_cm, x.height_cm]
        .into_iter()
        .map(|s| s.map(format_decimal_clean))
        .collect::<Option<Vec<_>>>();
    let facts = [
        x.weight_kg
            .map(|w| format!("{} kg", format_decimal_clean(w))),
        size.map(|s| format!("{} cm", s.join(" × "))),
        x.sscc.as_ref().map(|s| format!("SSCC {s}")),
        x.contents.is_empty().then(|| "Empty".to_owned()),
    ];
    let facts = facts.into_iter().flatten().collect::<Vec<_>>().join(" · ");
    let contents = x
        .contents
        .iter()
        .filter_map(|c| {
            let line = p
                .lines
                .iter()
                .find(|l| l.delivery_note_line_id == c.delivery_note_line_id)?;
            let mut text = format!("{} {}", amount(c.quantity, &line.unit), line.product_code);
            if let Some(which) = line.serial_number.as_ref().or(line.lot_number.as_ref()) {
                text = format!("{text} · {which}");
            }
            let (line_id, inside) = (c.delivery_note_line_id, c.quantity);
            let described = format!("Take out {text} of package {position}");
            Some(view! {
                <li>
                    {text}" "
                    {packs.then(|| view! {
                        <button type="button" class="tc-btn" aria-label=described disabled=move || busy.get()
                            on:click=move |_| bench.run(async move {
                                if bench.put(id, line_id, Decimal::ZERO, inside).await {
                                    bench.desk.message.try_set(None);
                                }
                            })>"Take out"</button>
                    })}
                </li>
            })
        })
        .collect_view();
    let title = format!("Package {position} · {}", label_of(TYPES, &x.package_type));
    let (edited, empty) = (x.clone(), x.contents.is_empty());
    let name = move |what: &str| format!("{what} package {position}");
    view! {
        <article class="tc-card tc-package" aria-label=format!("Package {position}")
            class:tc-package-target=move || packs && is_target()>
            <div class="tc-page-header">
                <h3 class="tc-m-0 tc-fs-15">{title}</h3>
                <div class="tc-header-actions tc-wrap">
                    <button type="button" class="tc-btn tc-btn-sm" aria-label=name("Label of") disabled=move || busy.get()
                        on:click=move |_| ask.set(Some(Ask::Labels(Some(id))))>"Label"</button>
                    {packs.then(|| view! {
                        <button type="button" class="tc-btn tc-btn-sm" aria-label=name("Edit") disabled=move || busy.get()
                            on:click=move |_| ask.set(Some(Ask::Edit(edited.clone())))>"Edit"</button>
                        <button type="button" class="tc-btn tc-btn-sm" aria-label=name("Remove") disabled=move || busy.get()
                            on:click=move |_| if empty {
                                bench.change(move |c| async move { c.delete_delivery_package(bench.id, id).await });
                            } else {
                                ask.set(Some(Ask::Remove(id, position)));
                            }>"Remove"</button>
                    })}
                </div>
            </div>
            <p class="tc-muted tc-m-0">{facts}</p>
            <ul>{contents}</ul>
            {packs.then(|| view! {
                <Show when=move || !is_target()>
                    <button type="button" class="tc-btn tc-btn-sm" disabled=move || busy.get()
                        on:click=move |_| bench.chosen.set(Some(id))>{format!("Pack into package {position}")}</button>
                </Show>
            })}
        </article>
    }
    .into_any()
}

fn remove_package(
    bench: Bench,
    id: Uuid,
    position: i32,
    ask: RwSignal<Option<Ask>>,
) -> impl IntoView {
    let title = format!("Remove package {position}");
    view! {
        <DialogPanel title=title.clone() on_close=Callback::new(move |()| ask.set(None))>
            <h2>{title.clone()}</h2>
            <p>"What is in it has to be packed again."</p>
            <div class="tc-phase-actions">
                <button type="button" class="tc-btn tc-btn-danger" on:click=move |_| {
                    ask.set(None);
                    bench.change(move |c| async move { c.delete_delivery_package(bench.id, id).await });
                }>"Remove package"</button>
                <button type="button" class="tc-btn" on:click=move |_| ask.set(None)>"Cancel"</button>
            </div>
        </DialogPanel>
    }
}

fn choose_label(
    bench: Bench,
    package_id: Option<Uuid>,
    ask: RwSignal<Option<Ask>>,
) -> impl IntoView {
    view! {
        <DialogPanel title="Label size" on_close=Callback::new(move |()| ask.set(None))>
            <h2>"Label size"</h2>
            <div class="tc-phase-actions">
                {LABEL_SIZES.iter().map(|(size, label)| view! {
                    <button type="button" class="tc-btn" on:click=move |_| {
                        ask.set(None);
                        bench.download(PackingDocumentParams {
                            package_id,
                            size: Some((*size).to_owned()),
                            lang: None,
                        });
                    }>{*label}</button>
                }).collect_view()}
                <button type="button" class="tc-btn" on:click=move |_| ask.set(None)>"Cancel"</button>
            </div>
        </DialogPanel>
    }
}

fn text_field(
    label: &'static str,
    target: &'static str,
    value: RwSignal<String>,
    focus: bool,
) -> impl IntoView {
    // A scanner ends with Enter, which does nothing here: the next step stays a choice.
    view! {
        <label class="tc-phase-field"><span>{label}</span>
            <input class="tc-input" type="text" data-target=target autocomplete="off" autofocus=focus
                prop:value=move || value.get() on:input=move |ev| value.set(event_target_value(&ev)) />
        </label>
    }
}

/// The type, weight, size and SSCC of a package.
#[component]
fn EditPackage(
    bench: Bench,
    package: DeliveryPackage,
    ask: RwSignal<Option<Ask>>,
) -> impl IntoView {
    let text =
        |value: Option<Decimal>| RwSignal::new(value.map(format_decimal_clean).unwrap_or_default());
    let kind = RwSignal::new(package.package_type.clone());
    let weight = text(package.weight_kg);
    let length = text(package.length_cm);
    let width = text(package.width_cm);
    let height = text(package.height_cm);
    let sscc = RwSignal::new(package.sscc.clone().unwrap_or_default());
    let generate = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let id = package.id;
    let save = move |_| {
        let mut numbers = Vec::with_capacity(4);
        for value in [weight, length, width, height] {
            let raw = opt_trimmed(&value.get_untracked());
            let number = raw.as_deref().and_then(parse_decimal_input);
            if raw.is_some() && number.is_none() {
                error.set(Some("Enter numbers for the weight and the size.".into()));
                return;
            }
            numbers.push(number);
        }
        let sscc = opt_trimmed(&sscc.get_untracked());
        let body = DeliveryPackageInput {
            id: None,
            package_type: Some(kind.get_untracked()),
            weight_kg: numbers[0],
            length_cm: numbers[1],
            width_cm: numbers[2],
            height_cm: numbers[3],
            generate_sscc: sscc.is_none() && generate.get_untracked(),
            sscc,
        };
        ask.set(None);
        bench.change(move |c| async move { c.update_delivery_package(bench.id, id, &body).await });
    };
    let title = format!("Package {}", package.position);
    view! {
        <DialogPanel title=title.clone() on_close=Callback::new(move |()| ask.set(None))>
            <h2>{title.clone()}</h2>
            {move || error.get().map(|text| view! { <p class="tc-alert-error" role="alert">{text}</p> })}
            <label class="tc-phase-field"><span>"Type"</span>
                <select class="tc-input" on:change=move |ev| kind.set(event_target_value(&ev))>{options(TYPES, kind)}</select>
            </label>
            {text_field("Weight (kg)", "package-weight", weight, false)}
            <div class="tc-phase-form">
                {text_field("Length (cm)", "package-length", length, false)}
                {text_field("Width (cm)", "package-width", width, false)}
                {text_field("Height (cm)", "package-height", height, false)}
            </div>
            {text_field("SSCC (18 digits; scan the label or type it, optional)", "package-sscc", sscc, true)}
            <Show when=move || sscc.with(|s| s.trim().is_empty())>
                <label class="tc-checkbox-row">
                    <input type="checkbox" data-target="package-sscc-generate" prop:checked=move || generate.get()
                        on:change=move |ev| generate.set(event_target_checked(&ev)) />
                    <span>"Make an SSCC"</span>
                </label>
            </Show>
            <div class="tc-phase-actions">
                <button type="button" class="tc-btn tc-btn-primary" data-target="package-save" on:click=save>"Save"</button>
                <button type="button" class="tc-btn" on:click=move |_| ask.set(None)>"Cancel"</button>
            </div>
        </DialogPanel>
    }
}

#[component]
fn Ship(
    bench: Bench,
    carrier: String,
    tracking: String,
    ask: RwSignal<Option<Ask>>,
) -> impl IntoView {
    let carrier = RwSignal::new(carrier);
    let tracking = RwSignal::new(tracking);
    view! {
        <DialogPanel title="Ship" on_close=Callback::new(move |()| ask.set(None))>
            <h2>"Ship"</h2>
            {text_field("Carrier", "ship-carrier", carrier, false)}
            {text_field("Tracking number (scan or type it)", "ship-tracking", tracking, true)}
            <div class="tc-phase-actions">
                <button type="button" class="tc-btn tc-btn-primary" data-target="ship-confirm" on:click=move |_| {
                    let to = (carrier.get_untracked().trim().to_owned(), tracking.get_untracked().trim().to_owned());
                    ask.set(None);
                    bench.run(bench.ship(to.0, to.1));
                }>"Ship"</button>
                <button type="button" class="tc-btn" on:click=move |_| ask.set(None)>"Cancel"</button>
            </div>
        </DialogPanel>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn line(n: u128, product: u128, quantity: &str, packed: &str) -> serde_json::Value {
        json!({
            "delivery_note_line_id": id(n), "order_position": 1, "product_id": id(product),
            "product_code": format!("P{product}"), "product_name": "Product", "tracking": "none",
            "unit": "pcs", "quantity": quantity, "packed": packed, "to_pick": false
        })
    }

    fn packing(lines: Vec<serde_json::Value>) -> Packing {
        serde_json::from_value(json!({
            "delivery_note_id": id(90), "delivery_note_number": "DN-1", "status": "planned",
            "customer_name": "Alpha", "carrier": "", "tracking_number": "", "complete": false,
            "lines": lines,
            "packages": [
                {"id": id(50), "position": 1, "package_type": "box", "contents": []},
                {"id": id(51), "position": 2, "package_type": "box", "contents": []}
            ]
        }))
        .unwrap()
    }

    fn code(m: ScanMatch) -> ScanResult {
        ScanResult {
            code: "CODE".into(),
            problem: None,
            matches: vec![m],
        }
    }

    fn product(n: u128) -> ScanMatch {
        ScanMatch {
            kind: "product".into(),
            product_id: Some(id(n)),
            quantity: Some(Decimal::ONE),
            ..Default::default()
        }
    }

    #[test]
    fn goods_go_to_the_line_that_is_not_packed_yet() {
        let mut to_pick = line(4, 12, "1", "0");
        to_pick["to_pick"] = json!(true);
        let p = packing(vec![
            line(1, 10, "2", "2"),
            line(2, 10, "3", "1"),
            line(3, 11, "1", "1"),
            to_pick,
        ]);
        assert_eq!(
            scan(&p, &code(product(10))),
            Ok(Scanned::Pack(id(2), Decimal::ONE))
        );
        let carton = ScanMatch {
            quantity: Some(Decimal::from(6)),
            ..product(10)
        };
        assert_eq!(
            scan(&p, &code(carton)),
            Err("More than asked: only 2 pcs to pack.".into())
        );
        assert_eq!(
            scan(&p, &code(product(11))),
            Err("P11 is packed completely.".into())
        );
        assert_eq!(
            scan(&p, &code(product(12))),
            Err("P12: still to pick".into())
        );
        assert_eq!(
            scan(&p, &code(product(13))),
            Err("CODE does not belong here.".into())
        );
    }

    #[test]
    fn a_later_line_takes_what_the_first_cannot() {
        let mut to_pick = line(1, 10, "5", "0");
        to_pick["to_pick"] = json!(true);
        let p = packing(vec![to_pick, line(2, 10, "2", "0"), line(3, 10, "9", "0")]);
        assert_eq!(
            scan(&p, &code(product(10))),
            Ok(Scanned::Pack(id(2), Decimal::ONE))
        );
        let carton = |quantity: i64| {
            code(ScanMatch {
                quantity: Some(Decimal::from(quantity)),
                ..product(10)
            })
        };
        assert_eq!(
            scan(&p, &carton(6)),
            Ok(Scanned::Pack(id(3), Decimal::from(6)))
        );
        assert_eq!(scan(&p, &carton(10)), Err("P10: still to pick".into()));
    }

    #[test]
    fn a_code_for_two_products_is_refused() {
        let mut lot = line(2, 11, "2", "0");
        lot["tracking"] = json!("lot");
        lot["lot_id"] = json!(id(30));
        lot["lot_number"] = json!("CODE");
        let mut both = code(product(10));
        both.matches.push(ScanMatch {
            kind: "lot".into(),
            lot_id: Some(id(30)),
            lot_number: Some("CODE".into()),
            ..product(11)
        });
        assert_eq!(
            scan(&packing(vec![line(1, 10, "2", "0"), lot]), &both),
            Err("CODE stands for more than one thing. Scan another code.".into())
        );
        // Only one of them is on this note.
        assert_eq!(
            scan(&packing(vec![line(1, 10, "2", "0")]), &both),
            Ok(Scanned::Pack(id(1), Decimal::ONE))
        );
    }

    #[test]
    fn a_refused_carton_is_not_packed_as_one() {
        let mut lot = line(1, 10, "4", "0");
        lot["tracking"] = json!("lot");
        lot["lot_id"] = json!(id(30));
        lot["lot_number"] = json!("CODE");
        let mut both = code(ScanMatch {
            quantity: Some(Decimal::from(6)),
            ..product(10)
        });
        both.matches.push(ScanMatch {
            kind: "lot".into(),
            lot_id: Some(id(30)),
            lot_number: Some("CODE".into()),
            quantity: None,
            ..product(10)
        });
        assert_eq!(
            scan(&packing(vec![lot]), &both),
            Err("More than asked: only 4 pcs to pack.".into())
        );
    }

    #[test]
    fn the_label_of_a_package_chooses_it() {
        let p = packing(vec![line(1, 10, "2", "0")]);
        let label = |n| {
            code(ScanMatch {
                kind: "package".into(),
                id: id(n),
                ..Default::default()
            })
        };
        assert_eq!(scan(&p, &label(50)), Ok(Scanned::Into(id(50))));
        assert_eq!(
            scan(&p, &label(77)),
            Err("CODE does not belong here.".into())
        );
        assert_eq!(target(&p, Some(id(50))).unwrap().position, 1);
        assert_eq!(target(&p, Some(id(77))).unwrap().position, 2);
    }

    #[test]
    fn which_lot_it_is_matters_when_several_are_packed() {
        let lot = |n: u128, lot: u128| {
            let mut l = line(n, 10, "2", "0");
            l["tracking"] = json!("lot");
            l["lot_id"] = json!(id(lot));
            l["lot_number"] = json!(format!("LOT{lot}"));
            l
        };
        let p = packing(vec![lot(1, 30), lot(2, 31)]);
        assert_eq!(scan(&p, &code(product(10))), Err("Scan the lot".into()));
        let named = ScanMatch {
            lot_id: Some(id(31)),
            lot_number: Some("LOT31".into()),
            ..product(10)
        };
        assert_eq!(
            scan(&p, &code(named)),
            Ok(Scanned::Pack(id(2), Decimal::ONE))
        );
        let one = packing(vec![lot(1, 30)]);
        assert_eq!(
            scan(&one, &code(product(10))),
            Ok(Scanned::Pack(id(1), Decimal::ONE))
        );
    }

    #[test]
    fn a_note_ships_without_packages_or_when_all_is_packed() {
        let mut p = packing(vec![line(1, 10, "2", "2")]);
        p.complete = true;
        assert!(!can_ship(&p), "no empty packages");
        p.packages.clear();
        assert!(can_ship(&p));
        p.lines[0].to_pick = true;
        assert!(!can_ship(&p));
        assert!(!can_pack(&p.lines[0]));
    }
}
