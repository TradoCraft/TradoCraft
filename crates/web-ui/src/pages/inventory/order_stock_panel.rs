//! Reusable Available-To-Promise & reservation panel embedded on Sales Order screens.

use std::collections::HashMap;

use leptos::prelude::*;
use rust_decimal::Decimal;
use tradocraft_api_client::inventory::{
    LineAvailability, OrderAvailability, ReserveInput, Warehouse,
};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::feedback::{Feedback, FeedbackView};
use crate::state::AppContext;

pub fn availability_badge_class(state: &str) -> &'static str {
    match state {
        "reserved" => "tc-badge tc-badge-success",
        "available" => "tc-badge tc-badge-primary",
        "partial" => "tc-badge tc-badge-warning",
        "short" => "tc-badge tc-badge-error",
        _ => "tc-badge",
    }
}

/// Computes the target reservation quantity needed for a line without exceeding available stock.
pub fn compute_fill_quantity(line: &LineAvailability) -> Decimal {
    let remaining = (line.ordered_stock - line.consumed).max(Decimal::ZERO);
    let free = line.available.max(Decimal::ZERO);
    (line.reserved + free).min(remaining)
}

#[component]
pub fn OrderStockPanel(
    #[prop(into)] order_id: Signal<Uuid>,
    #[prop(into, optional)] revision: Option<Signal<i64>>,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();

    let availability = RwSignal::new(Option::<OrderAvailability>::None);
    let warehouses = RwSignal::new(Vec::<Warehouse>::new());
    let selected_warehouse = RwSignal::new(String::new());
    let line_qty_overrides = RwSignal::new(HashMap::<Uuid, String>::new());
    let loading = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let fb = Feedback::new();
    let reload = RwSignal::new(0_u64);
    let guard = RequestGuard::new();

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

    Effect::new(move |_| {
        let oid = order_id.get();
        let _rev = revision.map(|r| r.get());
        let _tick = reload.get();
        if !can_read.get() {
            availability.set(None);
            return;
        }
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            move |client| async move {
                let avail = client.get_order_availability(oid).await?;
                let whs = client.list_warehouses().await.unwrap_or_default();
                Ok::<_, tradocraft_api_client::ApiError>((avail, whs))
            },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok((avail, whs)) => {
                        availability.set(Some(avail));
                        warehouses.set(whs);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let set_reservation = Callback::new(move |(line_id, qty): (Uuid, Decimal)| {
        let wh_id = selected_warehouse
            .get_untracked()
            .trim()
            .parse::<Uuid>()
            .ok();
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .set_order_line_reservation(
                        line_id,
                        &ReserveInput {
                            quantity: qty,
                            warehouse_id: if qty.is_zero() { None } else { wh_id },
                            location_id: None,
                            lot_id: None,
                        },
                    )
                    .await
            },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(_) => {
                        if qty.is_zero() {
                            fb.ok("Released line reservation.");
                        } else {
                            fb.ok("Updated line reservation.");
                        }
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
        <Show when=move || can_read.get()>
            {move || {
                let Some(avail) = availability.get() else {
                    return view! {
                        <Show when=move || loading.get() || fb.error.with(Option::is_some)>
                            <div class="tc-card" style="padding: var(--space-md);" data-target="order-stock-panel">
                                <h3 style="margin: 0 0 var(--space-xs); font-size: 14px;">"Stock & Reservations"</h3>
                                <FeedbackView fb=fb prefix="order-stock" dismissible=true />
                                <Show when=move || loading.get()>
                                    <p class="tc-m-0 tc-muted">"Checking availability..."</p>
                                </Show>
                            </div>
                        </Show>
                    }
                    .into_any();
                };

                let stocked: Vec<LineAvailability> = avail
                    .lines
                    .into_iter()
                    .filter(|line| line.state != "not_stocked")
                    .collect();
                if stocked.is_empty() {
                    return ().into_any();
                }
                let reservable = avail.reservable;
                let order_status = avail.order_status;

                view! {
                    <div class="tc-card" style="padding: var(--space-md); display: flex; flex-direction: column; gap: var(--space-sm);" data-target="order-stock-panel">
                        <div style="display: flex; align-items: center; justify-content: space-between; gap: var(--space-sm); flex-wrap: wrap;">
                            <div>
                                <h3 style="margin: 0; font-size: 14px;">"Stock & Reservations"</h3>
                                {(!reservable && order_status != "cancelled").then(|| view! {
                                    <p style="margin: 2px 0 0; font-size: 12px; color: var(--on-surface-variant);">
                                        "Confirm this order before reserving stock."
                                    </p>
                                })}
                            </div>
                            <div class="tc-flex-center-xs">
                                <Show when=move || can_write.get() && reservable>
                                    <select
                                        class="tc-select"
                                        style="max-width: 220px;"
                                        data-target="order-stock-warehouse"
                                        prop:value=move || selected_warehouse.get()
                                        on:change=move |ev| selected_warehouse.set(event_target_value(&ev))
                                    >
                                        <option value="">"Any warehouse"</option>
                                        {move || warehouses.get().into_iter().filter(|w| w.active).map(|w| {
                                            let id_str = w.id.to_string();
                                            view! { <option value=id_str>{format!("{} · {}", w.code, w.name)}</option> }
                                        }).collect_view()}
                                    </select>
                                </Show>
                                <button
                                    type="button"
                                    class="tc-btn tc-btn-sm"
                                    data-target="order-stock-refresh"
                                    disabled=move || loading.get() || busy.get()
                                    on:click=move |_| reload.update(|n| *n += 1)
                                >
                                    "Refresh"
                                </button>
                            </div>
                        </div>

                        <FeedbackView fb=fb prefix="order-stock" dismissible=true />

                        <div class="tc-table-wrap">
                            <table class="tc-table">
                                <thead>
                                    <tr>
                                        <th>"Product"</th>
                                        <th class="tc-num">"Need"</th>
                                        <th class="tc-num">"Reserved"</th>
                                        <th class="tc-num">"Avail"</th>
                                        <th>"Status"</th>
                                        <Show when=move || can_write.get() && reservable>
                                            <th>"Action"</th>
                                        </Show>
                                    </tr>
                                </thead>
                                <tbody>
                                    {stocked.into_iter().map(|line| {
                                        let line_id = line.order_line_id;
                                        let fill = compute_fill_quantity(&line);
                                        let can_reserve = fill > line.reserved;
                                        let can_release = !line.reserved.is_zero();
                                        let qty_input = RwSignal::new(
                                            line_qty_overrides
                                                .with_untracked(|m| m.get(&line_id).cloned())
                                                .unwrap_or_else(|| fill.normalize().to_string()),
                                        );
                                        let badge = availability_badge_class(&line.state);
                                        let shortfall = line.shortfall;
                                        let product_label = format!("{} · {}", line.product_code, line.description);
                                        let need = (line.ordered_stock - line.consumed).max(Decimal::ZERO);

                                        view! {
                                            <tr data-target=format!("order-stock-line-{line_id}")>
                                                <td>
                                                    <div>{product_label}</div>
                                                    {(!line.quarantined.is_zero()).then(|| view! {
                                                        <div class="tc-text-xs">
                                                            {format!("In quarantine or blocked: {}", line.quarantined)}
                                                        </div>
                                                    })}
                                                    {(!line.expired.is_zero()).then(|| view! {
                                                        <div class="tc-text-xs">
                                                            {format!("Expired lots: {}", line.expired)}
                                                        </div>
                                                    })}
                                                </td>
                                                <td class="tc-num">{format!("{} {}", need, line.unit)}</td>
                                                <td class="tc-num">{line.reserved.to_string()}</td>
                                                <td class="tc-num">
                                                    <div>{line.available.to_string()}</div>
                                                    {(!shortfall.is_zero()).then(|| view! {
                                                        <div style="font-size: 11px; color: var(--color-error);">
                                                            {format!("Short {shortfall}")}
                                                        </div>
                                                    })}
                                                </td>
                                                <td><span class=badge>{line.state}</span></td>
                                                <Show when=move || can_write.get() && reservable>
                                                    <td>
                                                        <div style="display: flex; align-items: center; gap: 4px;">
                                                            <input
                                                                type="text"
                                                                class="tc-input tc-num"
                                                                style="width: 72px; padding: 4px 6px;"
                                                                data-target=format!("order-stock-qty-{line_id}")
                                                                prop:value=move || qty_input.get()
                                                                on:input=move |ev| {
                                                                    let val = event_target_value(&ev);
                                                                    qty_input.set(val.clone());
                                                                    line_qty_overrides.update(|m| {
                                                                        m.insert(line_id, val);
                                                                    });
                                                                }
                                                            />
                                                            <button
                                                                type="button"
                                                                class="tc-btn tc-btn-sm tc-btn-primary"
                                                                data-target=format!("order-stock-reserve-{line_id}")
                                                                disabled=move || busy.get() || (!can_reserve && qty_input.get().trim().parse::<Decimal>().ok().is_none_or(|d| d <= Decimal::ZERO))
                                                                on:click=move |_| {
                                                                    let raw = qty_input.get_untracked();
                                                                    match raw.trim().parse::<Decimal>() {
                                                                        Ok(d) => set_reservation.run((line_id, d)),
                                                                        Err(_) => { fb.fail("Enter a valid reservation quantity."); },
                                                                    }
                                                                }
                                                            >
                                                                "Reserve"
                                                            </button>
                                                            {can_release.then(|| view! {
                                                                <button
                                                                    type="button"
                                                                    class="tc-btn tc-btn-sm tc-btn-ghost"
                                                                    data-target=format!("order-stock-release-{line_id}")
                                                                    disabled=move || busy.get()
                                                                    on:click=move |_| set_reservation.run((line_id, Decimal::ZERO))
                                                                >
                                                                    "Release"
                                                                </button>
                                                            })}
                                                        </div>
                                                    </td>
                                                </Show>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    </div>
                }
                .into_any()
            }}
        </Show>
    }
}
