//! Product stock detail screen (`/stock/products/:id`): balances across locations,
//! lots, alternate UoMs, moves ledger with reversal, and quick stock moves.

use std::str::FromStr;

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;
use rust_decimal::Decimal;
use tradocraft_api_client::inventory::{
    ListLotsParams, ListMovesParams, ListProductStockParams, ListStockParams, Lot, ProductStock,
    ProductUom, ProductUomsInput, StockMove, StockRow, Uom, Warehouse,
};
use tradocraft_api_client::products::Product;
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::shell::app_href;
use crate::pages::inventory::{EditLotModal, MoveKind, MoveModal, ReverseMoveModal};
use crate::state::AppContext;

#[derive(Clone, Copy)]
struct ProductUomDraft {
    key: u64,
    uom_code: RwSignal<String>,
    factor: RwSignal<String>,
}

#[component]
pub fn ProductStockPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let params = use_params_map();

    let product_id = Memo::new(move |_| {
        params.with(|p| p.get("id").and_then(|raw| Uuid::parse_str(raw.trim()).ok()))
    });

    let product = RwSignal::new(Option::<Product>::None);
    let summary = RwSignal::new(Option::<ProductStock>::None);
    let balances = RwSignal::new(Vec::<StockRow>::new());
    let lots = RwSignal::new(Vec::<Lot>::new());
    let moves = RwSignal::new(Vec::<StockMove>::new());
    let warehouses = RwSignal::new(Vec::<Warehouse>::new());
    let all_uoms = RwSignal::new(Vec::<Uom>::new());
    let uom_drafts = RwSignal::new(Vec::<ProductUomDraft>::new());
    let next_uom_key = RwSignal::new(1_u64);

    let loading = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let fb = Feedback::new();
    let reload = RwSignal::new(0_u64);
    let guard = RequestGuard::new();

    // Modals
    let move_modal_open = RwSignal::new(false);
    let move_kind = RwSignal::new(MoveKind::Receive);
    let edit_lot = RwSignal::new(Option::<Lot>::None);
    let reverse_target = RwSignal::new(Option::<StockMove>::None);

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
        let Some(pid) = product_id.get() else {
            return;
        };
        let _tick = reload.get();
        if !can_read.get() {
            return;
        }
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            move |client| async move {
                let prod = client.get_product(pid).await?;
                let ps = client
                    .list_product_stock(&ListProductStockParams {
                        product_id: Some(pid),
                        limit: Some(1),
                        ..Default::default()
                    })
                    .await?;
                let rows = client
                    .list_stock(&ListStockParams {
                        product_id: Some(pid),
                        include_zero: Some(false),
                        limit: Some(100),
                        ..Default::default()
                    })
                    .await?;
                let lot_list = client
                    .list_lots(&ListLotsParams {
                        product_id: Some(pid),
                        ..Default::default()
                    })
                    .await?;
                let move_page = client
                    .list_moves(&ListMovesParams {
                        product_id: Some(pid),
                        limit: Some(50),
                        ..Default::default()
                    })
                    .await?;
                let puoms = client.get_product_uoms(pid).await.unwrap_or_default();
                let uoms = client.list_uoms().await.unwrap_or_default();
                let whs = client.list_warehouses().await.unwrap_or_default();
                Ok::<_, tradocraft_api_client::ApiError>((
                    prod,
                    ps.items.into_iter().next(),
                    rows.items,
                    lot_list,
                    move_page.items,
                    puoms,
                    uoms,
                    whs,
                ))
            },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok((prod, sum, rows, lot_list, mv, puoms, uoms, whs)) => {
                        product.set(Some(prod));
                        summary.set(sum);
                        balances.set(rows);
                        lots.set(lot_list);
                        moves.set(mv);
                        all_uoms.set(uoms);
                        warehouses.set(whs);
                        let mut k = 1_u64;
                        let drafts: Vec<ProductUomDraft> = puoms
                            .into_iter()
                            .map(|u| {
                                let key = k;
                                k += 1;
                                ProductUomDraft {
                                    key,
                                    uom_code: RwSignal::new(u.uom_code),
                                    factor: RwSignal::new(u.factor.normalize().to_string()),
                                }
                            })
                            .collect();
                        next_uom_key.set(k);
                        uom_drafts.set(drafts);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let save_uoms = Callback::new(move |()| {
        let Some(pid) = product_id.get_untracked() else {
            return;
        };
        let drafts = uom_drafts.get_untracked();
        let mut out = Vec::with_capacity(drafts.len());
        for d in drafts {
            let code = d.uom_code.get_untracked().trim().to_string();
            if code.is_empty() {
                fb.fail("Each alternate UoM must specify a unit code.");
                return;
            }
            let Ok(factor) = Decimal::from_str(d.factor.get_untracked().trim()) else {
                fb.fail(format!("Factor for {code} must be a valid decimal."));
                return;
            };
            if factor <= Decimal::ZERO {
                fb.fail(format!("Factor for {code} must be greater than zero."));
                return;
            }
            out.push(ProductUom {
                uom_code: code,
                factor,
            });
        }
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .set_product_uoms(pid, &ProductUomsInput { uoms: out })
                    .await
            },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(_) => {
                        fb.ok("Saved product UoM conversions.");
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
        <div data-target="product-stock-page" class="tc-stack-md">
            <div class="tc-flex-center">
                <A href=app_href("/stock") attr:class="tc-btn tc-btn-ghost tc-btn-sm" attr:data-target="product-stock-back">
                    "← Inventory"
                </A>
            </div>

            <FeedbackView fb=fb prefix="product-stock" dismissible=true />

            {move || match product.get() {
                None => view! {
                    <div class="tc-card">
                        <p class="tc-m-0 tc-muted">
                            {if loading.get() { "Loading product stock..." } else { "Product not found or inaccessible." }}
                        </p>
                    </div>
                }.into_any(),
                Some(prod) => {
                    let sum = summary.get();
                    view! {
                        <>
                            <div class="tc-page-header">
                                <div>
                                    <div class="tc-row">
                                        <h1 class="tc-page-title">{format!("{} · {}", prod.code, prod.name)}</h1>
                                        <span class="tc-badge">{format!("Unit: {}", prod.unit)}</span>
                                        <span class="tc-badge">{format!("Tracking: {}", prod.tracking)}</span>
                                        {sum.as_ref().is_some_and(|s| s.below_reorder).then(|| view! {
                                            <span class="tc-badge tc-badge-warning">"Below reorder"</span>
                                        })}
                                    </div>
                                </div>
                                <Show when=move || can_write.get()>
                                    <div class="tc-header-actions">
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-primary tc-btn-sm"
                                            data-target="product-stock-receive"
                                            on:click=move |_| { move_kind.set(MoveKind::Receive); move_modal_open.set(true); }
                                        >
                                            "Receive"
                                        </button>
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-sm"
                                            data-target="product-stock-issue"
                                            on:click=move |_| { move_kind.set(MoveKind::Issue); move_modal_open.set(true); }
                                        >
                                            "Issue"
                                        </button>
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-sm"
                                            data-target="product-stock-transfer"
                                            on:click=move |_| { move_kind.set(MoveKind::Transfer); move_modal_open.set(true); }
                                        >
                                            "Transfer"
                                        </button>
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-sm"
                                            data-target="product-stock-adjust"
                                            on:click=move |_| { move_kind.set(MoveKind::Adjust); move_modal_open.set(true); }
                                        >
                                            "Adjust"
                                        </button>
                                    </div>
                                </Show>
                            </div>

                            {sum.map(|s| view! {
                                <div class="tc-detail-grid" data-target="product-stock-summary">
                                    <div class="tc-detail-kv"><strong>"On hand"</strong><span>{s.on_hand.to_string()}</span></div>
                                    <div class="tc-detail-kv"><strong>"In vans"</strong><span>{s.in_vans.to_string()}</span></div>
                                    <div class="tc-detail-kv"><strong>"On its way"</strong><span>{s.in_transit.to_string()}</span></div>
                                    <div class="tc-detail-kv"><strong>"Reserved"</strong><span>{s.reserved.to_string()}</span></div>
                                    <div class="tc-detail-kv"><strong>"Available"</strong><span>{s.available.to_string()}</span></div>
                                    <div class="tc-detail-kv">
                                        <strong>"Reorder min / max"</strong>
                                        <span>{format!(
                                            "{} / {}",
                                            s.reorder_min.map(|v| v.to_string()).unwrap_or_else(|| "—".to_string()),
                                            s.reorder_max.map(|v| v.to_string()).unwrap_or_else(|| "—".to_string()),
                                        )}</span>
                                    </div>
                                </div>
                            })}

                            <div class="tc-card">
                                <h2 class="tc-m-0 tc-mb-sm tc-fs-15">"Balances by location"</h2>
                                <div class="tc-table-wrap">
                                    <table class="tc-table">
                                        <thead>
                                            <tr>
                                                <th>"Location"</th>
                                                <th>"Kind"</th>
                                                <th>"Lot"</th>
                                                <th>"Expiry"</th>
                                                <th class="tc-num">"On hand"</th>
                                                <th class="tc-num">"Reserved"</th>
                                                <th class="tc-num">"Available"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {move || {
                                                let list = balances.get();
                                                if list.is_empty() {
                                                    return view! {
                                                        <tr><td colspan="7" class="tc-muted">"No non-zero stock at any location."</td></tr>
                                                    }.into_any();
                                                }
                                                list.into_iter().map(|r| view! {
                                                    <tr>
                                                        <td>{r.location}</td>
                                                        <td><span class="tc-badge">{r.warehouse_kind}</span></td>
                                                        <td class="tc-mono">{format!("{}{}", r.lot_number.as_deref().unwrap_or("—"), super::lot_note(r.lot_status.as_deref()))}</td>
                                                        <td class="tc-mono">{r.expiry_date.map(|d| d.to_string()).unwrap_or_else(|| "—".to_string())}</td>
                                                        <td class="tc-num">{r.on_hand.to_string()}</td>
                                                        <td class="tc-num">{r.reserved.to_string()}</td>
                                                        <td class="tc-num">{r.available.to_string()}</td>
                                                    </tr>
                                                }).collect_view().into_any()
                                            }}
                                        </tbody>
                                    </table>
                                </div>
                            </div>

                            <div class="tc-card">
                                <h2 class="tc-m-0 tc-mb-sm tc-fs-15">"Lots"</h2>
                                <div class="tc-table-wrap">
                                    <table class="tc-table">
                                        <thead>
                                            <tr>
                                                <th>"Lot number"</th>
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
                                                        <tr><td colspan="5" class="tc-muted">"No lots recorded."</td></tr>
                                                    }.into_any();
                                                }
                                                list.into_iter().map(|l| {
                                                    let l_edit = StoredValue::new(l.clone());
                                                    view! {
                                                        <tr>
                                                            <td class="tc-mono">{format!("{}{}", l.lot_number, super::lot_note(Some(&l.status)))}</td>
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

                            <div class="tc-card" data-target="product-uoms-section">
                                <div class="tc-page-header tc-mb-sm">
                                    <h2 style="margin: 0; font-size: 15px;">"Alternate Units of Measure"</h2>
                                    <Show when=move || can_write.get()>
                                        <div class="tc-header-actions">
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-sm"
                                                data-target="product-uom-add"
                                                on:click=move |_| {
                                                    let first = all_uoms.get_untracked().into_iter().find(|u| u.active).map(|u| u.code).unwrap_or_default();
                                                    let k = next_uom_key.get_untracked();
                                                    next_uom_key.set(k + 1);
                                                    uom_drafts.update(|v| {
                                                        v.push(ProductUomDraft {
                                                            key: k,
                                                            uom_code: RwSignal::new(first),
                                                            factor: RwSignal::new("1".to_string()),
                                                        });
                                                    });
                                                }
                                            >
                                                "+ Add UoM"
                                            </button>
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-primary tc-btn-sm"
                                                data-target="product-uom-save"
                                                disabled=move || busy.get()
                                                on:click=move |_| save_uoms.run(())
                                            >
                                                "Save UoMs"
                                            </button>
                                        </div>
                                    </Show>
                                </div>
                                {move || {
                                    let drafts = uom_drafts.get();
                                    if drafts.is_empty() {
                                        return view! {
                                            <p class="tc-m-0 tc-muted">"No alternate UoMs configured."</p>
                                        }.into_any();
                                    }
                                    view! {
                                        <div class="tc-stack-xs">
                                            {drafts.into_iter().map(|d| {
                                                let k = d.key;
                                                view! {
                                                    <div class="tc-flex-center">
                                                        <select
                                                            class="tc-select"
                                                            style="max-width: 180px;"
                                                            prop:value=move || d.uom_code.get()
                                                            on:change=move |ev| d.uom_code.set(event_target_value(&ev))
                                                        >
                                                            <option value="">"Select UoM..."</option>
                                                            {move || all_uoms.get().into_iter().map(|u| {
                                                                let code = u.code.clone();
                                                                view! { <option value=code>{format!("{} ({})", u.code, u.name)}</option> }
                                                            }).collect_view()}
                                                        </select>
                                                        <input
                                                            type="text"
                                                            inputmode="decimal"
                                                            class="tc-input tc-num"
                                                            style="max-width: 120px;"
                                                            prop:value=move || d.factor.get()
                                                            on:input=move |ev| d.factor.set(event_target_value(&ev))
                                                        />
                                                        <Show when=move || can_write.get()>
                                                            <button
                                                                type="button"
                                                                class="tc-btn tc-btn-sm tc-btn-ghost"
                                                                on:click=move |_| uom_drafts.update(|v| v.retain(|x| x.key != k))
                                                            >
                                                                "Remove"
                                                            </button>
                                                        </Show>
                                                    </div>
                                                }
                                            }).collect_view()}
                                        </div>
                                    }.into_any()
                                }}
                            </div>

                            <div class="tc-card">
                                <h2 class="tc-m-0 tc-mb-sm tc-fs-15">"Recent stock moves"</h2>
                                <div class="tc-table-wrap">
                                    <table class="tc-table">
                                        <thead>
                                            <tr>
                                                <th class="tc-num">"Seq"</th>
                                                <th>"Kind"</th>
                                                <th class="tc-num">"Qty"</th>
                                                <th>"From → To"</th>
                                                <th>"Lot / Serial"</th>
                                                <Show when=move || can_cost.get()><th class="tc-num">"Unit Cost"</th></Show>
                                                <th>"Occurred"</th>
                                                <Show when=move || can_admin.get()><th>"Actions"</th></Show>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {move || {
                                                let list = moves.get();
                                                if list.is_empty() {
                                                    return view! {
                                                        <tr><td colspan="8" class="tc-muted">"No moves for this product."</td></tr>
                                                    }.into_any();
                                                }
                                                list.into_iter().map(|m| {
                                                    let m_rev = StoredValue::new(m.clone());
                                                    let can_rev = m.reversed_by.is_none() && m.reversed_of.is_none();
                                                    let lot_serial = match (&m.lot_number, &m.serial_number) {
                                                        (Some(l), Some(s)) => format!("{l} / {s}"),
                                                        (Some(l), None) => l.clone(),
                                                        (None, Some(s)) => s.clone(),
                                                        (None, None) => "—".to_string(),
                                                    };
                                                    view! {
                                                        <tr>
                                                            <td class="tc-num tc-mono">{m.seq}</td>
                                                            <td><span class="tc-badge">{format!("{} ({})", m.kind, m.reason)}</span></td>
                                                            <td class="tc-num">{format!("{} {}", m.quantity, m.unit)}</td>
                                                            <td>{format!("{} → {}", m.from_location, m.to_location)}</td>
                                                            <td class="tc-mono">{lot_serial}</td>
                                                            <Show when=move || can_cost.get()>
                                                                <td class="tc-num">{m.unit_cost.map(|c| format!("{} {}", m.currency.as_deref().unwrap_or(""), c)).unwrap_or_else(|| "—".to_string())}</td>
                                                            </Show>
                                                            <td class="tc-mono">{format_timestamp(m.occurred_at)}</td>
                                                            <Show when=move || can_admin.get()>
                                                                <td>
                                                                    {can_rev.then(|| view! {
                                                                        <button
                                                                            type="button"
                                                                            class="tc-btn tc-btn-sm tc-btn-ghost"
                                                                            on:click=move |_| reverse_target.set(Some(m_rev.get_value()))
                                                                        >
                                                                            "Reverse"
                                                                        </button>
                                                                    })}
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
                    }.into_any()
                }
            }}

            <MoveModal
                open=move_modal_open
                kind=move_kind
                preset_product=product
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
        </div>
    }
}
