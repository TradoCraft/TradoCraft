//! Inventory hub (`/stock`): product/location balances, lots, moves ledger, integrity check,
//! and shared stock move / lot / reversal dialogs.

pub mod count_accuracy;
pub mod count_plan;
pub mod counts;
mod guided;
pub mod order_stock_panel;
pub mod product_stock;
pub mod put_away;
pub mod put_away_rules;
mod put_away_work;
pub mod replenishment;
pub mod replenishment_levels;
mod replenishment_work;
pub mod transfer;
mod transfer_work;
pub mod transfers;
pub mod warehouses;

use std::str::FromStr;

use chrono::NaiveDate;
use leptos::prelude::*;
use leptos_router::components::A;
use rust_decimal::Decimal;
use tradocraft_api_client::inventory::{
    AdjustmentInput, Integrity, IssueInput, ListLotsParams, ListMovesParams,
    ListProductStockParams, ListStockParams, Lot, LotInput, ProductStock, ReceiptInput,
    ReverseInput, StockMove, StockRow, TransferInput, Warehouse,
};
use tradocraft_api_client::products::{ListProductsParams, Product};
use tradocraft_api_client::{ApiError, Client};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::inputs::{api_picker_search, DecimalInput, SearchPicker};
use crate::components::modal::{ConfirmDialog, Modal};
use crate::components::shell::app_href;
use crate::components::tabs::{resolve_active_segment, SegmentTab, SegmentedTabs};
use crate::pages::desk::Unanswered;
use crate::pages::opt_trimmed;
use crate::state::AppContext;

/// The products that can lie in stock, by what is typed.
async fn stock_products(client: &Client, q: String) -> Result<Vec<Product>, ApiError> {
    let params = ListProductsParams::new().q(q).active(true).limit(20);
    let mut found = client.list_products(&params).await?.items;
    found.retain(|p| p.product_type != "service");
    Ok(found)
}

pub fn stock_segments() -> Vec<SegmentTab> {
    vec![
        SegmentTab::new("balances", "Product Balances"),
        SegmentTab::new("locations", "Location Breakdown"),
        SegmentTab::new("lots", "Lots"),
        SegmentTab::new("moves", "Moves Ledger"),
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveKind {
    Receive,
    Issue,
    Transfer,
    Adjust,
}

impl MoveKind {
    pub fn title(self) -> &'static str {
        match self {
            MoveKind::Receive => "Receive stock",
            MoveKind::Issue => "Issue stock",
            MoveKind::Transfer => "Transfer stock",
            MoveKind::Adjust => "Adjust stock",
        }
    }
}

/// Shared modal for booking Receipt, Issue, Transfer, or Adjustment stock moves.
#[component]
pub fn MoveModal(
    open: RwSignal<bool>,
    #[prop(into)] kind: Signal<MoveKind>,
    #[prop(optional)] preset_product: Option<RwSignal<Option<Product>>>,
    warehouses: RwSignal<Vec<Warehouse>>,
    fb: Feedback,
    on_done: Callback<()>,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let move_id = RwSignal::new(Uuid::new_v4());
    let selected_product = RwSignal::new(preset_product.and_then(|s| s.get_untracked()));
    let from_location_id = RwSignal::new(String::new());
    let to_location_id = RwSignal::new(String::new());
    let qty = RwSignal::new("1".to_string());
    let uom = RwSignal::new(String::new());
    let lot_number = RwSignal::new(String::new());
    let lot_id = RwSignal::new(String::new());
    let expiry = RwSignal::new(String::new());
    let serial_number = RwSignal::new(String::new());
    let unit_cost = RwSignal::new(String::new());
    let currency = RwSignal::new("EUR".to_string());
    let reason = RwSignal::new(String::new());
    let adjust_mode = RwSignal::new("new_quantity".to_string());
    let note = RwSignal::new(String::new());
    let lots = RwSignal::new(Vec::<Lot>::new());
    let product_uoms = RwSignal::new(Vec::<String>::new());
    let busy = RwSignal::new(false);

    let can_cost = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("inventory.cost"))
        })
    });

    Effect::new(move |_| {
        if open.get() {
            move_id.set(Uuid::new_v4());
            qty.set("1".to_string());
            lot_number.set(String::new());
            lot_id.set(String::new());
            expiry.set(String::new());
            serial_number.set(String::new());
            unit_cost.set(String::new());
            note.set(String::new());
            adjust_mode.set("new_quantity".to_string());
            reason.set(match kind.get_untracked() {
                MoveKind::Receive => "manual_receipt".to_string(),
                MoveKind::Issue => "consumption".to_string(),
                MoveKind::Transfer => "transfer".to_string(),
                MoveKind::Adjust => String::new(),
            });
            if let Some(sig) = preset_product
                && let Some(p) = sig.get_untracked()
            {
                selected_product.set(Some(p));
            }
            let whs = warehouses.get_untracked();
            let first_loc = whs
                .iter()
                .filter(|w| w.active)
                .flat_map(|w| w.locations.iter().filter(|l| l.active))
                .map(|l| l.id.to_string())
                .next()
                .unwrap_or_default();
            if from_location_id.get_untracked().is_empty() {
                from_location_id.set(first_loc.clone());
            }
            if to_location_id.get_untracked().is_empty() {
                to_location_id.set(first_loc);
            }
        }
    });

    Effect::new(move |_| {
        if !open.get() {
            return;
        }
        let Some(p) = selected_product.get() else {
            lots.set(Vec::new());
            product_uoms.set(Vec::new());
            uom.set(String::new());
            return;
        };
        let pid = p.id;
        let base_unit = p.unit.clone();
        uom.set(base_unit.clone());
        spawn_api(
            ctx,
            move |client| async move {
                let ls = client
                    .list_lots(&ListLotsParams {
                        product_id: Some(pid),
                        in_stock: Some(true),
                    })
                    .await
                    .unwrap_or_default();
                let alt_uoms = client.get_product_uoms(pid).await.unwrap_or_default();
                Ok::<_, tradocraft_api_client::ApiError>((ls, alt_uoms))
            },
            move |res| {
                if let Ok((ls, alt_uoms)) = res {
                    lots.set(ls);
                    let mut list = vec![base_unit.clone()];
                    for u in alt_uoms {
                        if u.uom_code != base_unit {
                            list.push(u.uom_code);
                        }
                    }
                    product_uoms.set(list);
                }
            },
        );
    });

    let product_search = api_picker_search(ctx, |client, query| async move {
        let page = client
            .list_products(&ListProductsParams::new().q(query).active(true).limit(20))
            .await?;
        Ok(page.items)
    });

    let submit = Callback::new(move |()| {
        let Some(prod) = selected_product.get_untracked() else {
            fb.fail("Select a product.");
            return;
        };
        let Ok(quantity) = Decimal::from_str(qty.get_untracked().trim()) else {
            fb.fail("Quantity must be a valid decimal.");
            return;
        };
        let current_kind = kind.get_untracked();
        if current_kind != MoveKind::Adjust && quantity <= Decimal::ZERO {
            fb.fail("Quantity must be greater than zero.");
            return;
        }
        let id = move_id.get_untracked();
        let pid = prod.id;
        let chosen_uom = opt_trimmed(&uom.get_untracked());
        let lot_num = opt_trimmed(&lot_number.get_untracked());
        let chosen_lot_id = lot_id.get_untracked().trim().parse::<Uuid>().ok();
        let exp_date = match opt_trimmed(&expiry.get_untracked()) {
            Some(raw) => match NaiveDate::parse_from_str(&raw, "%Y-%m-%d") {
                Ok(d) => Some(d),
                Err(_) => {
                    fb.fail("Expiry date must be YYYY-MM-DD.");
                    return;
                }
            },
            None => None,
        };
        let serial_num = opt_trimmed(&serial_number.get_untracked());
        let cost = match opt_trimmed(&unit_cost.get_untracked()) {
            Some(raw) => match Decimal::from_str(&raw) {
                Ok(c) => Some(c),
                Err(_) => {
                    fb.fail("Unit cost must be a valid decimal.");
                    return;
                }
            },
            None => None,
        };
        let cur = opt_trimmed(&currency.get_untracked());
        let rsn = opt_trimmed(&reason.get_untracked());
        let nt = note.get_untracked().trim().to_string();

        match current_kind {
            MoveKind::Receive => {
                let Ok(loc) = Uuid::parse_str(to_location_id.get_untracked().trim()) else {
                    fb.fail("Select a destination location.");
                    return;
                };
                busy.set(true);
                fb.clear();
                spawn_api(
                    ctx,
                    move |client| async move {
                        client
                            .receive_stock(&ReceiptInput {
                                id,
                                product_id: pid,
                                location_id: loc,
                                quantity,
                                uom: chosen_uom,
                                lot_number: lot_num,
                                expiry_date: exp_date,
                                serial_unit_id: None,
                                serial_number: serial_num,
                                unit_cost: cost,
                                currency: cur,
                                reason: rsn,
                                note: nt,
                            })
                            .await
                    },
                    move |res| {
                        set_alive(busy, false);
                        match res {
                            Ok(m) => {
                                open.set(false);
                                fb.ok(format!("Booked receipt #{}.", m.seq));
                                on_done.run(());
                            }
                            Err(err) => {
                                fb.fail(err.user_message());
                            }
                        }
                    },
                );
            }
            MoveKind::Issue => {
                let Ok(loc) = Uuid::parse_str(from_location_id.get_untracked().trim()) else {
                    fb.fail("Select a source location.");
                    return;
                };
                busy.set(true);
                fb.clear();
                spawn_api(
                    ctx,
                    move |client| async move {
                        client
                            .issue_stock(&IssueInput {
                                id,
                                product_id: pid,
                                location_id: loc,
                                quantity,
                                uom: chosen_uom,
                                lot_id: chosen_lot_id,
                                serial_unit_id: None,
                                reason: rsn,
                                consume_reservation_line: None,
                                customer_id: None,
                                note: nt,
                            })
                            .await
                    },
                    move |res| {
                        set_alive(busy, false);
                        match res {
                            Ok(m) => {
                                open.set(false);
                                fb.ok(format!("Booked issue #{}.", m.seq));
                                on_done.run(());
                            }
                            Err(err) => {
                                fb.fail(err.user_message());
                            }
                        }
                    },
                );
            }
            MoveKind::Transfer => {
                let Ok(from_loc) = Uuid::parse_str(from_location_id.get_untracked().trim()) else {
                    fb.fail("Select a source location.");
                    return;
                };
                let Ok(to_loc) = Uuid::parse_str(to_location_id.get_untracked().trim()) else {
                    fb.fail("Select a destination location.");
                    return;
                };
                if from_loc == to_loc {
                    fb.fail("Source and destination locations must differ.");
                    return;
                }
                busy.set(true);
                fb.clear();
                spawn_api(
                    ctx,
                    move |client| async move {
                        client
                            .transfer_stock(&TransferInput {
                                id,
                                product_id: pid,
                                from_location_id: from_loc,
                                to_location_id: to_loc,
                                quantity,
                                uom: chosen_uom,
                                lot_id: chosen_lot_id,
                                serial_unit_id: None,
                                reason: rsn,
                                note: nt,
                            })
                            .await
                    },
                    move |res| {
                        set_alive(busy, false);
                        match res {
                            Ok(m) => {
                                open.set(false);
                                fb.ok(format!("Booked transfer #{}.", m.seq));
                                on_done.run(());
                            }
                            Err(err) => {
                                fb.fail(err.user_message());
                            }
                        }
                    },
                );
            }
            MoveKind::Adjust => {
                let Ok(loc) = Uuid::parse_str(to_location_id.get_untracked().trim()) else {
                    fb.fail("Select a location.");
                    return;
                };
                if nt.is_empty() {
                    fb.fail("Adjustment note is required.");
                    return;
                }
                let is_delta = adjust_mode.get_untracked() == "delta";
                busy.set(true);
                fb.clear();
                spawn_api(
                    ctx,
                    move |client| async move {
                        client
                            .adjust_stock(&AdjustmentInput {
                                id,
                                product_id: pid,
                                location_id: loc,
                                lot_id: chosen_lot_id,
                                lot_number: lot_num,
                                expiry_date: exp_date,
                                new_quantity: (!is_delta).then_some(quantity),
                                delta: is_delta.then_some(quantity),
                                note: nt,
                            })
                            .await
                    },
                    move |res| {
                        set_alive(busy, false);
                        match res {
                            Ok(m) => {
                                open.set(false);
                                fb.ok(format!("Booked adjustment #{}.", m.seq));
                                on_done.run(());
                            }
                            Err(err) => {
                                fb.fail(err.user_message());
                            }
                        }
                    },
                );
            }
        }
    });

    let footer = ViewFn::from(move || {
        view! {
            <button type="button" class="tc-btn" on:click=move |_| open.set(false)>"Cancel"</button>
            <button
                type="button"
                class="tc-btn tc-btn-primary"
                data-target="move-modal-submit"
                disabled=move || busy.get()
                on:click=move |_| submit.run(())
            >
                {move || if busy.get() { "Booking..." } else { "Book move" }}
            </button>
        }
    });

    let location_options = move || {
        warehouses
            .get()
            .into_iter()
            .filter(|w| w.active)
            .flat_map(|w| {
                let wcode = w.code;
                w.locations.into_iter().filter(|l| l.active).map(move |l| {
                    (
                        l.id.to_string(),
                        format!("{wcode} / {} · {}", l.code, l.name),
                    )
                })
            })
            .collect::<Vec<_>>()
    };

    view! {
        <Modal
            open=open
            title=Signal::derive(move || kind.get().title().to_string())
            target="move-modal"
            on_close=Callback::new(move |()| open.set(false))
            footer=footer
        >
            <div class="tc-form-grid">
                <div class="tc-field tc-form-span-2">
                    <SearchPicker<Product>
                        search=product_search
                        selected=selected_product
                        display=Callback::new(|p: Product| format!("{} · {}", p.code, p.name))
                        label="Product *"
                        target="move-product"
                    />
                </div>

                {move || {
                    let k = kind.get();
                    let locs = location_options();
                    view! {
                        <>
                            {(k == MoveKind::Issue || k == MoveKind::Transfer).then(|| {
                                let locs_from = locs.clone();
                                view! {
                                    <div class="tc-field">
                                        <label class="tc-label" for="move-from-loc">"From location *"</label>
                                        <select
                                            id="move-from-loc"
                                            data-target="move-from-location"
                                            class="tc-select"
                                            prop:value=move || from_location_id.get()
                                            on:change=move |ev| from_location_id.set(event_target_value(&ev))
                                        >
                                            {locs_from.into_iter().map(|(id, lbl)| view! {
                                                <option value=id>{lbl}</option>
                                            }).collect_view()}
                                        </select>
                                    </div>
                                }
                            })}
                            {(k == MoveKind::Receive || k == MoveKind::Transfer || k == MoveKind::Adjust).then(|| {
                                let locs_to = locs.clone();
                                view! {
                                    <div class="tc-field">
                                        <label class="tc-label" for="move-to-loc">
                                            {if k == MoveKind::Adjust { "Location *" } else { "To location *" }}
                                        </label>
                                        <select
                                            id="move-to-loc"
                                            data-target="move-to-location"
                                            class="tc-select"
                                            prop:value=move || to_location_id.get()
                                            on:change=move |ev| to_location_id.set(event_target_value(&ev))
                                        >
                                            {locs_to.into_iter().map(|(id, lbl)| view! {
                                                <option value=id>{lbl}</option>
                                            }).collect_view()}
                                        </select>
                                    </div>
                                }
                            })}
                        </>
                    }
                }}

                {move || (kind.get() == MoveKind::Adjust).then(|| view! {
                    <div class="tc-field">
                        <label class="tc-label" for="move-adj-mode">"Adjustment mode"</label>
                        <select
                            id="move-adj-mode"
                            data-target="move-adjust-mode"
                            class="tc-select"
                            prop:value=move || adjust_mode.get()
                            on:change=move |ev| adjust_mode.set(event_target_value(&ev))
                        >
                            <option value="new_quantity">"Set new quantity"</option>
                            <option value="delta">"Quantity delta (+/-)"</option>
                        </select>
                    </div>
                })}

                <DecimalInput value=qty scale=4 label="Quantity *" target="move-qty" required=true />

                {move || (kind.get() != MoveKind::Adjust && !product_uoms.get().is_empty()).then(|| view! {
                    <div class="tc-field">
                        <label class="tc-label" for="move-uom">"Unit of measure"</label>
                        <select
                            id="move-uom"
                            data-target="move-uom"
                            class="tc-select"
                            prop:value=move || uom.get()
                            on:change=move |ev| uom.set(event_target_value(&ev))
                        >
                            {product_uoms.get().into_iter().map(|u| view! {
                                <option value=u.clone()>{u.clone()}</option>
                            }).collect_view()}
                        </select>
                    </div>
                })}

                {move || (kind.get() == MoveKind::Receive || kind.get() == MoveKind::Adjust).then(|| view! {
                    <>
                        <div class="tc-field">
                            <label class="tc-label" for="move-lot-num">"Lot number (optional)"</label>
                            <input
                                id="move-lot-num"
                                data-target="move-lot-number"
                                class="tc-input"
                                type="text"
                                prop:value=move || lot_number.get()
                                on:input=move |ev| lot_number.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="tc-field">
                            <label class="tc-label" for="move-expiry">"Expiry (YYYY-MM-DD)"</label>
                            <input
                                id="move-expiry"
                                data-target="move-expiry"
                                class="tc-input"
                                type="text"
                                prop:value=move || expiry.get()
                                on:input=move |ev| expiry.set(event_target_value(&ev))
                            />
                        </div>
                    </>
                })}

                {move || (kind.get() != MoveKind::Receive && !lots.get().is_empty()).then(|| view! {
                    <div class="tc-field">
                        <label class="tc-label" for="move-lot-id">"Lot (optional)"</label>
                        <select
                            id="move-lot-id"
                            data-target="move-lot-id"
                            class="tc-select"
                            prop:value=move || lot_id.get()
                            on:change=move |ev| lot_id.set(event_target_value(&ev))
                        >
                            <option value="">"— Auto / none —"</option>
                            {lots.get().into_iter().map(|l| {
                                let id = l.id.to_string();
                                view! { <option value=id>{format!("{}{} ({})", l.lot_number, lot_note(Some(&l.status)), l.on_hand)}</option> }
                            }).collect_view()}
                        </select>
                    </div>
                })}

                {move || (kind.get() == MoveKind::Receive && selected_product.get().is_some_and(|p| p.tracking == "serial")).then(|| view! {
                    <div class="tc-field">
                        <label class="tc-label" for="move-serial">"Serial number"</label>
                        <input
                            id="move-serial"
                            data-target="move-serial-number"
                            class="tc-input"
                            type="text"
                            prop:value=move || serial_number.get()
                            on:input=move |ev| serial_number.set(event_target_value(&ev))
                        />
                    </div>
                })}

                {move || (kind.get() == MoveKind::Receive && can_cost.get()).then(|| view! {
                    <>
                        <DecimalInput value=unit_cost scale=4 label="Unit cost (optional)" target="move-unit-cost" />
                        <div class="tc-field">
                            <label class="tc-label" for="move-currency">"Currency"</label>
                            <input
                                id="move-currency"
                                data-target="move-currency"
                                class="tc-input"
                                type="text"
                                prop:value=move || currency.get()
                                on:input=move |ev| currency.set(event_target_value(&ev))
                            />
                        </div>
                    </>
                })}

                {move || {
                    let k = kind.get();
                    (k != MoveKind::Adjust).then(|| {
                        let choices: &[(&str, &str)] = match k {
                            MoveKind::Receive => &[("manual_receipt", "Manual receipt"), ("return", "Customer return")],
                            MoveKind::Issue => &[("consumption", "Consumption"), ("shipment", "Shipment"), ("scrap", "Scrap"), ("repair_use", "Repair use")],
                            MoveKind::Transfer => &[("transfer", "Warehouse transfer"), ("van_replenishment", "Van replenishment")],
                            MoveKind::Adjust => &[],
                        };
                        view! {
                            <div class="tc-field">
                                <label class="tc-label" for="move-reason">"Reason"</label>
                                <select
                                    id="move-reason"
                                    data-target="move-reason"
                                    class="tc-select"
                                    prop:value=move || reason.get()
                                    on:change=move |ev| reason.set(event_target_value(&ev))
                                >
                                    {choices.iter().map(|(v, lbl)| view! { <option value=*v>{*lbl}</option> }).collect_view()}
                                </select>
                            </div>
                        }
                    })
                }}

                <div class="tc-field tc-form-span-2">
                    <label class="tc-label" for="move-note">
                        {move || if kind.get() == MoveKind::Adjust { "Note *" } else { "Note" }}
                    </label>
                    <input
                        id="move-note"
                        data-target="move-note"
                        class="tc-input"
                        type="text"
                        prop:value=move || note.get()
                        on:input=move |ev| note.set(event_target_value(&ev))
                    />
                </div>
            </div>
        </Modal>
    }
}

/// Keeps the steps without an answer for as long as the application is open.
pub fn provide_unanswered() {
    guided::Guided::<put_away_work::Work>::provide();
    guided::Guided::<replenishment_work::Work>::provide();
    Unanswered::<transfer_work::Step>::provide();
}

/// ` (blocked)` or ` (in quarantine)` behind a lot that cannot be used, else nothing.
pub(crate) fn lot_note(status: Option<&str>) -> &'static str {
    match status {
        Some("quarantine") => " (in quarantine)",
        Some("blocked") => " (blocked)",
        _ => "",
    }
}

/// Modal to edit lot expiry date and notes.
#[component]
pub fn EditLotModal(
    target_lot: RwSignal<Option<Lot>>,
    fb: Feedback,
    on_done: Callback<()>,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let expiry = RwSignal::new(String::new());
    let notes = RwSignal::new(String::new());
    let busy = RwSignal::new(false);

    Effect::new(move |_| {
        if let Some(l) = target_lot.get() {
            expiry.set(l.expiry_date.map(|d| d.to_string()).unwrap_or_default());
            notes.set(l.notes);
        }
    });

    let save = Callback::new(move |()| {
        let Some(l) = target_lot.get_untracked() else {
            return;
        };
        let expiry_date = match opt_trimmed(&expiry.get_untracked()) {
            Some(raw) => match NaiveDate::parse_from_str(&raw, "%Y-%m-%d") {
                Ok(d) => Some(d),
                Err(_) => {
                    fb.fail("Expiry date must be YYYY-MM-DD.");
                    return;
                }
            },
            None => None,
        };
        let note_val = notes.get_untracked().trim().to_string();
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .update_lot(
                        l.id,
                        &LotInput {
                            expiry_date,
                            notes: note_val,
                        },
                    )
                    .await
            },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(updated) => {
                        target_lot.set(None);
                        fb.ok(format!("Updated lot {}.", updated.lot_number));
                        on_done.run(());
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let footer = ViewFn::from(move || {
        view! {
            <button type="button" class="tc-btn" on:click=move |_| target_lot.set(None)>"Cancel"</button>
            <button
                type="button"
                class="tc-btn tc-btn-primary"
                data-target="lot-modal-submit"
                disabled=move || busy.get()
                on:click=move |_| save.run(())
            >
                "Save lot"
            </button>
        }
    });

    view! {
        <Modal
            open=Signal::derive(move || target_lot.get().is_some())
            title=Signal::derive(move || {
                target_lot
                    .get()
                    .map(|l| format!("Edit lot {}", l.lot_number))
                    .unwrap_or_else(|| "Edit lot".to_string())
            })
            target="lot-modal"
            on_close=Callback::new(move |()| target_lot.set(None))
            footer=footer
        >
            <div class="tc-form-grid">
                <div class="tc-field tc-form-span-2">
                    <label class="tc-label" for="lot-expiry">"Expiry date (YYYY-MM-DD)"</label>
                    <input
                        id="lot-expiry"
                        data-target="lot-expiry-input"
                        class="tc-input"
                        type="text"
                        placeholder="YYYY-MM-DD"
                        prop:value=move || expiry.get()
                        on:input=move |ev| expiry.set(event_target_value(&ev))
                    />
                </div>
                <div class="tc-field tc-form-span-2">
                    <label class="tc-label" for="lot-notes">"Notes"</label>
                    <textarea
                        id="lot-notes"
                        data-target="lot-notes-input"
                        class="tc-input"
                        rows="3"
                        prop:value=move || notes.get()
                        on:input=move |ev| notes.set(event_target_value(&ev))
                    />
                </div>
            </div>
        </Modal>
    }
}

/// Modal to reverse a booked stock move (optionally bypassing stock balance checks with `force`).
#[component]
pub fn ReverseMoveModal(
    target_move: RwSignal<Option<StockMove>>,
    fb: Feedback,
    on_done: Callback<()>,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let rev_id = RwSignal::new(Uuid::new_v4());
    let note = RwSignal::new(String::new());
    let force = RwSignal::new(false);
    let busy = RwSignal::new(false);

    Effect::new(move |_| {
        if target_move.get().is_some() {
            rev_id.set(Uuid::new_v4());
            note.set(String::new());
            force.set(false);
        }
    });

    let submit = Callback::new(move |()| {
        let Some(mv) = target_move.get_untracked() else {
            return;
        };
        let id = rev_id.get_untracked();
        let note_val = note.get_untracked().trim().to_string();
        let force_val = force.get_untracked();
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .reverse_move(
                        mv.id,
                        &ReverseInput {
                            id,
                            note: note_val,
                            force: force_val,
                        },
                    )
                    .await
            },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(rev) => {
                        target_move.set(None);
                        fb.ok(format!(
                            "Reversed move with compensating entry #{}.",
                            rev.seq
                        ));
                        on_done.run(());
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let footer = ViewFn::from(move || {
        view! {
            <button type="button" class="tc-btn" on:click=move |_| target_move.set(None)>"Cancel"</button>
            <button
                type="button"
                class="tc-btn tc-btn-danger"
                data-target="reverse-modal-submit"
                disabled=move || busy.get()
                on:click=move |_| submit.run(())
            >
                "Reverse move"
            </button>
        }
    });

    view! {
        <Modal
            open=Signal::derive(move || target_move.get().is_some())
            title=Signal::derive(move || {
                target_move
                    .get()
                    .map(|m| format!("Reverse move #{}", m.seq))
                    .unwrap_or_else(|| "Reverse move".to_string())
            })
            target="reverse-move-modal"
            on_close=Callback::new(move |()| target_move.set(None))
            footer=footer
        >
            <div class="tc-form-grid">
                <div class="tc-field tc-form-span-2">
                    <label class="tc-label" for="rev-note">"Reason / note"</label>
                    <input
                        id="rev-note"
                        data-target="reverse-note"
                        class="tc-input"
                        type="text"
                        prop:value=move || note.get()
                        on:input=move |ev| note.set(event_target_value(&ev))
                    />
                </div>
                <div class="tc-field tc-form-span-2">
                    <label class="tc-checkbox-row">
                        <input
                            type="checkbox"
                            data-target="reverse-force"
                            prop:checked=move || force.get()
                            on:change=move |ev| force.set(event_target_checked(&ev))
                        />
                        <span>"Force reversal even if current stock is lower"</span>
                    </label>
                </div>
            </div>
        </Modal>
    }
}

#[component]
pub fn InventoryPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();

    let active_segment = RwSignal::new("balances".to_string());
    let warehouses = RwSignal::new(Vec::<Warehouse>::new());
    let filter_q = RwSignal::new(String::new());
    let filter_wh = RwSignal::new(String::new());
    let filter_loc = RwSignal::new(String::new());
    let in_stock_only = RwSignal::new(false);
    let below_reorder = RwSignal::new(false);
    let include_zero = RwSignal::new(false);
    let move_kind_filter = RwSignal::new(String::new());

    let product_rows = RwSignal::new(Vec::<ProductStock>::new());
    let product_total = RwSignal::new(0_i64);
    let stock_rows = RwSignal::new(Vec::<StockRow>::new());
    let stock_total = RwSignal::new(0_i64);
    let lots = RwSignal::new(Vec::<Lot>::new());
    let moves = RwSignal::new(Vec::<StockMove>::new());
    let moves_total = RwSignal::new(0_i64);
    let loading = RwSignal::new(false);
    let fb = Feedback::new();
    let reload = RwSignal::new(0_u64);
    let guard = RequestGuard::new();

    // Modals & admin diagnostics
    let move_modal_open = RwSignal::new(false);
    let move_kind = RwSignal::new(MoveKind::Receive);
    let edit_lot = RwSignal::new(Option::<Lot>::None);
    let reverse_target = RwSignal::new(Option::<StockMove>::None);
    let inspect_move = RwSignal::new(Option::<StockMove>::None);
    let integrity_result = RwSignal::new(Option::<Integrity>::None);
    let integrity_open = RwSignal::new(false);
    let rebuild_confirm = RwSignal::new(false);
    let admin_busy = RwSignal::new(false);

    let is_signed_in = Memo::new(move |_| ctx.session.with(|s| s.is_some()));
    let can_read = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("inventory.read"))
        })
    });
    let can_write = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("inventory.write"))
        })
    });
    let can_admin = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("inventory.admin"))
        })
    });
    let can_cost = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("inventory.cost"))
        })
    });

    Effect::new(move |_| {
        let seg = active_segment.get();
        let _tick = reload.get();
        let q = opt_trimmed(&filter_q.get());
        let wh_id = filter_wh.get().trim().parse::<Uuid>().ok();
        let loc_id = filter_loc.get().trim().parse::<Uuid>().ok();
        let only_in_stock = in_stock_only.get();
        let only_below = below_reorder.get();
        let with_zero = include_zero.get();
        let mv_kind = opt_trimmed(&move_kind_filter.get());
        if !can_read.get() {
            return;
        }
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            move |client| async move {
                let whs = client.list_warehouses().await?;
                match seg.as_str() {
                    "locations" => {
                        let page = client
                            .list_stock(&ListStockParams {
                                warehouse_id: wh_id,
                                location_id: loc_id,
                                q,
                                include_zero: with_zero.then_some(true),
                                limit: Some(150),
                                offset: Some(0),
                                ..Default::default()
                            })
                            .await?;
                        Ok::<_, tradocraft_api_client::ApiError>((
                            whs,
                            None,
                            Some(page),
                            None,
                            None,
                        ))
                    }
                    "lots" => {
                        let ls = client
                            .list_lots(&ListLotsParams {
                                in_stock: only_in_stock.then_some(true),
                                ..Default::default()
                            })
                            .await?;
                        Ok((whs, None, None, Some(ls), None))
                    }
                    "moves" => {
                        let mv = client
                            .list_moves(&ListMovesParams {
                                location_id: loc_id,
                                kind: mv_kind,
                                limit: Some(100),
                                offset: Some(0),
                                ..Default::default()
                            })
                            .await?;
                        Ok((whs, None, None, None, Some(mv)))
                    }
                    _ => {
                        let ps = client
                            .list_product_stock(&ListProductStockParams {
                                warehouse_id: wh_id,
                                q,
                                in_stock: only_in_stock.then_some(true),
                                below_reorder: only_below.then_some(true),
                                limit: Some(100),
                                offset: Some(0),
                                ..Default::default()
                            })
                            .await?;
                        Ok((whs, Some(ps), None, None, None))
                    }
                }
            },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok((whs, ps_opt, sr_opt, lot_opt, mv_opt)) => {
                        warehouses.set(whs);
                        if let Some(ps) = ps_opt {
                            product_rows.set(ps.items);
                            product_total.set(ps.total);
                        }
                        if let Some(sr) = sr_opt {
                            stock_rows.set(sr.items);
                            stock_total.set(sr.total);
                        }
                        if let Some(ls) = lot_opt {
                            lots.set(ls);
                        }
                        if let Some(mv) = mv_opt {
                            moves.set(mv.items);
                            moves_total.set(mv.total);
                        }
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let open_move_detail = Callback::new(move |id: Uuid| {
        spawn_api(
            ctx,
            move |client| async move { client.get_move(id).await },
            move |res| match res {
                Ok(m) => inspect_move.set(Some(m)),
                Err(err) => {
                    fb.fail(err.user_message());
                }
            },
        );
    });

    let run_integrity = Callback::new(move |()| {
        admin_busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.inventory_integrity().await },
            move |res| {
                set_alive(admin_busy, false);
                match res {
                    Ok(rep) => {
                        integrity_result.set(Some(rep));
                        integrity_open.set(true);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let run_rebuild = Callback::new(move |()| {
        admin_busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.rebuild_inventory_balances().await },
            move |res| {
                set_alive(admin_busy, false);
                rebuild_confirm.set(false);
                match res {
                    Ok(rebuilt) => {
                        fb.ok(format!(
                            "Rebuilt inventory balances ({} balance rows).",
                            rebuilt.balance_rows
                        ));
                        reload.update(|n| *n += 1);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    view! {
        <div data-target="stock-page" class="tc-stack-md">
            <div class="tc-page-header">
                <div>
                    <h1 class="tc-page-title">"Inventory"</h1>
                    <p class="tc-page-subtitle">"Real-time stock balances, warehouses, lots, moves ledger, and cycle counts"</p>
                </div>
                <div class="tc-header-actions tc-wrap">
                    <A href=app_href("/stock/warehouses") attr:class="tc-btn tc-btn-sm" attr:data-target="stock-nav-warehouses">
                        "Warehouses & UoMs"
                    </A>
                    <A href=app_href("/stock/put-away") attr:class="tc-btn tc-btn-sm" attr:data-target="stock-nav-put-away">
                        "Put away"
                    </A>
                    <A href=app_href("/stock/replenishment") attr:class="tc-btn tc-btn-sm" attr:data-target="stock-nav-replenishment">
                        "Fill picking locations"
                    </A>
                    <A href=app_href("/stock/transfers") attr:class="tc-btn tc-btn-sm" attr:data-target="stock-nav-transfers">
                        "Transfers between warehouses"
                    </A>
                    <A href=app_href("/stock/counts") attr:class="tc-btn tc-btn-sm" attr:data-target="stock-nav-counts">
                        "Cycle Counts"
                    </A>
                    <Show when=move || can_write.get()>
                        <button
                            type="button"
                            class="tc-btn tc-btn-primary tc-btn-sm"
                            data-target="stock-receive"
                            on:click=move |_| { move_kind.set(MoveKind::Receive); move_modal_open.set(true); }
                        >
                            "Receive"
                        </button>
                        <button
                            type="button"
                            class="tc-btn tc-btn-sm"
                            data-target="stock-issue"
                            on:click=move |_| { move_kind.set(MoveKind::Issue); move_modal_open.set(true); }
                        >
                            "Issue"
                        </button>
                        <button
                            type="button"
                            class="tc-btn tc-btn-sm"
                            data-target="stock-transfer"
                            on:click=move |_| { move_kind.set(MoveKind::Transfer); move_modal_open.set(true); }
                        >
                            "Transfer"
                        </button>
                        <button
                            type="button"
                            class="tc-btn tc-btn-sm"
                            data-target="stock-adjust"
                            on:click=move |_| { move_kind.set(MoveKind::Adjust); move_modal_open.set(true); }
                        >
                            "Adjust"
                        </button>
                    </Show>
                    <Show when=move || can_admin.get()>
                        <button
                            type="button"
                            class="tc-btn tc-btn-ghost tc-btn-sm"
                            data-target="stock-integrity"
                            disabled=move || admin_busy.get()
                            on:click=move |_| run_integrity.run(())
                        >
                            "Integrity"
                        </button>
                        <button
                            type="button"
                            class="tc-btn tc-btn-ghost tc-btn-sm"
                            data-target="stock-rebuild"
                            disabled=move || admin_busy.get()
                            on:click=move |_| rebuild_confirm.set(true)
                        >
                            "Rebuild"
                        </button>
                    </Show>
                </div>
            </div>

            <FeedbackView fb=fb prefix="stock" dismissible=true />

            <Show
                when=move || is_signed_in.get() && can_read.get()
                fallback=move || view! {
                    <div class="tc-card">
                        <p class="tc-m-0 tc-muted">
                            "Sign in with inventory.read permission to view stock."
                        </p>
                    </div>
                }
            >
                <SegmentedTabs
                    tabs=stock_segments()
                    active=Signal::derive(move || {
                        resolve_active_segment(Some(&active_segment.get()), &stock_segments())
                            .unwrap_or_else(|| "balances".to_string())
                    })
                    on_select=Callback::new(move |id: String| active_segment.set(id))
                    target="stock-segments"
                />

                {move || match active_segment.get().as_str() {
                    "locations" => view! {
                        <>
                            <div class="tc-toolbar">
                                <input
                                    type="search"
                                    class="tc-input tc-maxw-240"
                                    placeholder="Search product or location..."
                                    data-target="stock-loc-search"
                                    prop:value=move || filter_q.get()
                                    on:input=move |ev| filter_q.set(event_target_value(&ev))
                                />
                                <select
                                    class="tc-select"
                                    style="max-width: 200px;"
                                    data-target="stock-loc-warehouse"
                                    prop:value=move || filter_wh.get()
                                    on:change=move |ev| {
                                        filter_wh.set(event_target_value(&ev));
                                        filter_loc.set(String::new());
                                    }
                                >
                                    <option value="">"All warehouses"</option>
                                    {warehouses.get().into_iter().map(|w| {
                                        let id = w.id.to_string();
                                        view! { <option value=id>{format!("{} · {}", w.code, w.name)}</option> }
                                    }).collect_view()}
                                </select>
                                <label class="tc-checkbox-row tc-m-0">
                                    <input
                                        type="checkbox"
                                        data-target="stock-include-zero"
                                        prop:checked=move || include_zero.get()
                                        on:change=move |ev| include_zero.set(event_target_checked(&ev))
                                    />
                                    <span>"Include zero"</span>
                                </label>
                            </div>
                            <div class="tc-card">
                                <div class="tc-table-wrap">
                                    <table class="tc-table">
                                        <thead>
                                            <tr>
                                                <th>"Product"</th>
                                                <th>"Location"</th>
                                                <th>"Kind"</th>
                                                <th>"Lot"</th>
                                                <th class="tc-num">"On hand"</th>
                                                <th class="tc-num">"Reserved"</th>
                                                <th class="tc-num">"Available"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {move || {
                                                let list = stock_rows.get();
                                                if list.is_empty() {
                                                    return view! {
                                                        <tr><td colspan="7" class="tc-muted">
                                                            {if loading.get() { "Loading location balances..." } else { "No stock rows match." }}
                                                        </td></tr>
                                                    }.into_any();
                                                }
                                                list.into_iter().map(|r| {
                                                    let pid = r.product_id;
                                                    view! {
                                                        <tr>
                                                            <td>
                                                                <A href=app_href(&format!("/stock/products/{pid}"))>
                                                                    <span class="tc-mono">{r.product_code}</span>
                                                                    " · "
                                                                    {r.product_name}
                                                                </A>
                                                            </td>
                                                            <td>{r.location}</td>
                                                            <td><span class="tc-badge">{r.warehouse_kind}</span></td>
                                                            <td class="tc-mono">{format!("{}{}", r.lot_number.as_deref().unwrap_or("—"), lot_note(r.lot_status.as_deref()))}</td>
                                                            <td class="tc-num">{format!("{} {}", r.on_hand, r.unit)}</td>
                                                            <td class="tc-num">{r.reserved.to_string()}</td>
                                                            <td class="tc-num">{r.available.to_string()}</td>
                                                        </tr>
                                                    }
                                                }).collect_view().into_any()
                                            }}
                                        </tbody>
                                    </table>
                                </div>
                                <p style="margin: var(--space-xs) 0 0; font-size: 12px; color: var(--on-surface-variant);">
                                    {move || format!("{} rows total", stock_total.get())}
                                </p>
                            </div>
                        </>
                    }.into_any(),
                    "lots" => view! {
                        <>
                            <div class="tc-toolbar">
                                <label class="tc-checkbox-row tc-m-0">
                                    <input
                                        type="checkbox"
                                        data-target="lots-in-stock"
                                        prop:checked=move || in_stock_only.get()
                                        on:change=move |ev| in_stock_only.set(event_target_checked(&ev))
                                    />
                                    <span>"In stock only"</span>
                                </label>
                            </div>
                            <div class="tc-card">
                                <div class="tc-table-wrap">
                                    <table class="tc-table">
                                        <thead>
                                            <tr>
                                                <th>"Lot"</th>
                                                <th>"Product"</th>
                                                <th>"Expiry"</th>
                                                <th class="tc-num">"On hand"</th>
                                                <th>"Notes"</th>
                                                <Show when=move || can_admin.get()><th>"Actions"</th></Show>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {move || {
                                                let list = lots.get();
                                                if list.is_empty() {
                                                    return view! {
                                                        <tr><td colspan="6" class="tc-muted">"No lots match."</td></tr>
                                                    }.into_any();
                                                }
                                                list.into_iter().map(|l| {
                                                    let pid = l.product_id;
                                                    let l_edit = StoredValue::new(l.clone());
                                                    view! {
                                                        <tr>
                                                            <td class="tc-mono">{format!("{}{}", l.lot_number, lot_note(Some(&l.status)))}</td>
                                                            <td>
                                                                <A href=app_href(&format!("/stock/products/{pid}")) attr:class="tc-mono">
                                                                    {l.product_code}
                                                                </A>
                                                            </td>
                                                            <td class="tc-mono">{l.expiry_date.map(|d| d.to_string()).unwrap_or_else(|| "—".to_string())}</td>
                                                            <td class="tc-num">{l.on_hand.to_string()}</td>
                                                            <td>{l.notes}</td>
                                                            <Show when=move || can_admin.get()>
                                                                <td>
                                                                    <button
                                                                        type="button"
                                                                        class="tc-btn tc-btn-sm"
                                                                        on:click=move |_| edit_lot.set(Some(l_edit.get_value()))
                                                                    >
                                                                        "Edit"
                                                                    </button>
                                                                </td>
                                                            </Show>
                                                        </tr>
                                                    }
                                                }).collect_view().into_any()
                                            }}
                                        </tbody>
                                    </table>
                                </div>
                            </div>
                        </>
                    }.into_any(),
                    "moves" => view! {
                        <>
                            <div class="tc-toolbar">
                                <select
                                    class="tc-select"
                                    style="max-width: 180px;"
                                    data-target="moves-kind-filter"
                                    prop:value=move || move_kind_filter.get()
                                    on:change=move |ev| move_kind_filter.set(event_target_value(&ev))
                                >
                                    <option value="">"All kinds"</option>
                                    <option value="receipt">"Receipt"</option>
                                    <option value="issue">"Issue"</option>
                                    <option value="transfer">"Transfer"</option>
                                    <option value="adjustment">"Adjustment"</option>
                                </select>
                            </div>
                            <div class="tc-card">
                                <div class="tc-table-wrap">
                                    <table class="tc-table">
                                        <thead>
                                            <tr>
                                                <th class="tc-num">"Seq"</th>
                                                <th>"Product"</th>
                                                <th>"Kind"</th>
                                                <th class="tc-num">"Qty"</th>
                                                <th>"From → To"</th>
                                                <Show when=move || can_cost.get()><th class="tc-num">"Cost"</th></Show>
                                                <th>"Occurred"</th>
                                                <th>"Actions"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {move || {
                                                let list = moves.get();
                                                if list.is_empty() {
                                                    return view! {
                                                        <tr><td colspan="8" class="tc-muted">"No stock moves found."</td></tr>
                                                    }.into_any();
                                                }
                                                list.into_iter().map(|m| {
                                                    let mid = m.id;
                                                    let pid = m.product_id;
                                                    let m_rev = m.clone();
                                                    let can_rev = m.reversed_by.is_none() && m.reversed_of.is_none();
                                                    view! {
                                                        <tr data-target=format!("move-row-{mid}")>
                                                            <td class="tc-num tc-mono">
                                                                <button
                                                                    type="button"
                                                                    class="tc-btn tc-btn-ghost tc-btn-sm tc-mono"
                                                                    on:click=move |_| open_move_detail.run(mid)
                                                                >
                                                                    {format!("#{}", m.seq)}
                                                                </button>
                                                            </td>
                                                            <td>
                                                                <A href=app_href(&format!("/stock/products/{pid}"))>
                                                                    <span class="tc-mono">{m.product_code}</span>
                                                                    " · "
                                                                    {m.product_name}
                                                                </A>
                                                            </td>
                                                            <td><span class="tc-badge">{format!("{} ({})", m.kind, m.reason)}</span></td>
                                                            <td class="tc-num">{format!("{} {}", m.quantity, m.unit)}</td>
                                                            <td>{format!("{} → {}", m.from_location, m.to_location)}</td>
                                                            <Show when=move || can_cost.get()>
                                                                <td class="tc-num">{m.unit_cost.map(|c| format!("{} {}", m.currency.as_deref().unwrap_or(""), c)).unwrap_or_else(|| "—".to_string())}</td>
                                                            </Show>
                                                            <td class="tc-mono">{format_timestamp(m.occurred_at)}</td>
                                                            <td>
                                                                {if can_rev && can_admin.get() {
                                                                    view! {
                                                                        <button
                                                                            type="button"
                                                                            class="tc-btn tc-btn-sm tc-btn-ghost"
                                                                            data-target=format!("move-reverse-{mid}")
                                                                            on:click=move |_| reverse_target.set(Some(m_rev.clone()))
                                                                        >
                                                                            "Reverse"
                                                                        </button>
                                                                    }.into_any()
                                                                } else {
                                                                    view! { <span class="tc-muted">"—"</span> }.into_any()
                                                                }}
                                                            </td>
                                                        </tr>
                                                    }
                                                }).collect_view().into_any()
                                            }}
                                        </tbody>
                                    </table>
                                </div>
                                <p style="margin: var(--space-xs) 0 0; font-size: 12px; color: var(--on-surface-variant);">
                                    {move || format!("{} moves total", moves_total.get())}
                                </p>
                            </div>
                        </>
                    }.into_any(),
                    _ => view! {
                        <>
                            <div class="tc-toolbar">
                                <input
                                    type="search"
                                    class="tc-input tc-maxw-240"
                                    placeholder="Search products..."
                                    data-target="stock-search"
                                    prop:value=move || filter_q.get()
                                    on:input=move |ev| filter_q.set(event_target_value(&ev))
                                />
                                <select
                                    class="tc-select"
                                    style="max-width: 200px;"
                                    data-target="stock-warehouse-filter"
                                    prop:value=move || filter_wh.get()
                                    on:change=move |ev| filter_wh.set(event_target_value(&ev))
                                >
                                    <option value="">"All warehouses"</option>
                                    {warehouses.get().into_iter().map(|w| {
                                        let id = w.id.to_string();
                                        view! { <option value=id>{format!("{} · {}", w.code, w.name)}</option> }
                                    }).collect_view()}
                                </select>
                                <label class="tc-checkbox-row tc-m-0">
                                    <input
                                        type="checkbox"
                                        data-target="stock-in-stock"
                                        prop:checked=move || in_stock_only.get()
                                        on:change=move |ev| in_stock_only.set(event_target_checked(&ev))
                                    />
                                    <span>"In stock only"</span>
                                </label>
                                <label class="tc-checkbox-row tc-m-0">
                                    <input
                                        type="checkbox"
                                        data-target="stock-below-reorder"
                                        prop:checked=move || below_reorder.get()
                                        on:change=move |ev| below_reorder.set(event_target_checked(&ev))
                                    />
                                    <span>"Below reorder"</span>
                                </label>
                            </div>
                            <div class="tc-card">
                                <div class="tc-table-wrap">
                                    <table class="tc-table">
                                        <thead>
                                            <tr>
                                                <th>"Product"</th>
                                                <th>"Tracking"</th>
                                                <th class="tc-num">"On hand"</th>
                                                <th class="tc-num">"In vans"</th>
                                                <th class="tc-num">"On its way"</th>
                                                <th class="tc-num">"Reserved"</th>
                                                <th class="tc-num">"Available"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {move || {
                                                let list = product_rows.get();
                                                if list.is_empty() {
                                                    return view! {
                                                        <tr><td colspan="7" class="tc-muted">
                                                            {if loading.get() { "Loading stock balances..." } else { "No stock rows match." }}
                                                        </td></tr>
                                                    }.into_any();
                                                }
                                                list.into_iter().map(|p| {
                                                    let pid = p.product_id;
                                                    view! {
                                                        <tr data-target=format!("stock-product-row-{pid}")>
                                                            <td>
                                                                <A href=app_href(&format!("/stock/products/{pid}"))>
                                                                    <span class="tc-mono">{p.code}</span>
                                                                    " · "
                                                                    {p.name}
                                                                </A>
                                                                {p.below_reorder.then(|| view! {
                                                                    <span class="tc-badge tc-badge-warning" style="margin-left: 6px;">"Low"</span>
                                                                })}
                                                            </td>
                                                            <td><span class="tc-badge">{p.tracking}</span></td>
                                                            <td class="tc-num">{format!("{} {}", p.on_hand, p.unit)}</td>
                                                            <td class="tc-num">{p.in_vans.to_string()}</td>
                                                            <td class="tc-num">{p.in_transit.to_string()}</td>
                                                            <td class="tc-num">{p.reserved.to_string()}</td>
                                                            <td class="tc-num">{p.available.to_string()}</td>
                                                        </tr>
                                                    }
                                                }).collect_view().into_any()
                                            }}
                                        </tbody>
                                    </table>
                                </div>
                                <p style="margin: var(--space-xs) 0 0; font-size: 12px; color: var(--on-surface-variant);">
                                    {move || format!("{} products total", product_total.get())}
                                </p>
                            </div>
                        </>
                    }.into_any(),
                }}
            </Show>

            <MoveModal
                open=move_modal_open
                kind=move_kind
                warehouses=warehouses
                fb=fb
                on_done=Callback::new(move |()| reload.update(|n| *n += 1))
            />

            <EditLotModal
                target_lot=edit_lot
                fb=fb
                on_done=Callback::new(move |()| reload.update(|n| *n += 1))
            />

            <ReverseMoveModal
                target_move=reverse_target
                fb=fb
                on_done=Callback::new(move |()| reload.update(|n| *n += 1))
            />

            <Modal
                open=Signal::derive(move || inspect_move.get().is_some())
                title="Stock move details"
                target="inspect-move-modal"
                on_close=Callback::new(move |()| inspect_move.set(None))
            >
                {move || inspect_move.get().map(|m| view! {
                    <div class="tc-detail-grid">
                        <div class="tc-detail-kv"><strong>"Sequence"</strong><span class="tc-mono">{format!("#{}", m.seq)}</span></div>
                        <div class="tc-detail-kv"><strong>"Kind"</strong><span>{format!("{} ({})", m.kind, m.reason)}</span></div>
                        <div class="tc-detail-kv"><strong>"Product"</strong><span>{format!("{} · {}", m.product_code, m.product_name)}</span></div>
                        <div class="tc-detail-kv"><strong>"Quantity"</strong><span>{format!("{} {}", m.quantity, m.unit)}</span></div>
                        <div class="tc-detail-kv"><strong>"From"</strong><span>{m.from_location}</span></div>
                        <div class="tc-detail-kv"><strong>"To"</strong><span>{m.to_location}</span></div>
                        <div class="tc-detail-kv"><strong>"Occurred"</strong><span class="tc-mono">{format_timestamp(m.occurred_at)}</span></div>
                        <div class="tc-detail-kv"><strong>"By"</strong><span>{m.created_by_name}</span></div>
                        {(!m.note.is_empty()).then(|| view! {
                            <div class="tc-detail-kv"><strong>"Note"</strong><span>{m.note}</span></div>
                        })}
                    </div>
                })}
            </Modal>

            <Modal
                open=integrity_open
                title="Inventory Ledger Integrity"
                target="integrity-modal"
                on_close=Callback::new(move |()| integrity_open.set(false))
            >
                {move || integrity_result.get().map(|rep| {
                    if rep.ok {
                        view! {
                            <div class="tc-alert-success">"All stock balance rows match the ledger."</div>
                        }.into_any()
                    } else {
                        view! {
                            <div class="tc-stack-sm">
                                <div class="tc-alert-error">
                                    {format!("Found {} balance mismatches against the ledger.", rep.differences.len())}
                                </div>
                                <table class="tc-table">
                                    <thead>
                                        <tr>
                                            <th>"Product"</th>
                                            <th>"Location"</th>
                                            <th class="tc-num">"Ledger"</th>
                                            <th class="tc-num">"Balance"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {rep.differences.into_iter().map(|d| view! {
                                            <tr>
                                                <td class="tc-mono">{d.product_id.to_string()}</td>
                                                <td class="tc-mono">{d.location_id.to_string()}</td>
                                                <td class="tc-num">{d.ledger_quantity.to_string()}</td>
                                                <td class="tc-num">{d.balance_quantity.to_string()}</td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        }.into_any()
                    }
                })}
            </Modal>

            <ConfirmDialog
                open=rebuild_confirm
                title="Rebuild inventory balances"
                message="Recompute all stock balance rows from the stock ledger?"
                confirm_label="Rebuild"
                busy=admin_busy
                target="rebuild-confirm"
                on_confirm=run_rebuild
                on_cancel=Callback::new(move |()| rebuild_confirm.set(false))
            />
        </div>
    }
}
