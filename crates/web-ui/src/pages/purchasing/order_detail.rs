//! Purchase Order detail screen (`/purchase-orders/:id`): lines progress, draft editor,
//! lifecycle transitions, Receive Goods modal, linked Goods Receipts, and Supplier Invoice trigger.

use std::collections::HashMap;
use std::str::FromStr;

use chrono::NaiveDate;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map};
use leptos_router::NavigateOptions;
use rust_decimal::Decimal;
use tradocraft_api_client::inventory::Warehouse;
use tradocraft_api_client::suppliers::{
    GoodsReceiptSummary, PurchaseOrderDetail, ReceiveGoodsInput, ReceiveGoodsLineInput,
    SupplierProduct, UpdatePurchaseOrderInput,
};
use tradocraft_api_client::ApiError;
use uuid::Uuid;

use crate::api::ConnectionMode;
use crate::api::{ApiClient, WebApiClient};
use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::inputs::DecimalInput;
use crate::components::modal::{ConfirmDialog, Modal};
use crate::components::shell::app_href;
use crate::pages::purchasing::{
    build_po_lines, po_status_badge_class, po_status_label, PoLineDraft, PoLinesEditor,
};
use crate::state::AppContext;

#[derive(Clone)]
struct ReceiveLineDraft {
    po_line_id: Uuid,
    product_id: Uuid,
    product_code: String,
    product_name: String,
    remaining: Decimal,
    qty: RwSignal<String>,
    lot_number: RwSignal<String>,
    serial_numbers: RwSignal<String>,
    tracking: RwSignal<String>,
}

fn parse_serials_list(raw: &str) -> Vec<String> {
    raw.split(['\n', ','])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

#[component]
pub fn PurchaseOrderDetailPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let params = use_params_map();
    let navigate = use_navigate();

    let po_id = Memo::new(move |_| {
        params.with(|p| p.get("id").and_then(|raw| Uuid::parse_str(raw.trim()).ok()))
    });

    let loading = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let po = RwSignal::new(Option::<PurchaseOrderDetail>::None);
    let receipts = RwSignal::new(Vec::<GoodsReceiptSummary>::new());
    let fb = Feedback::new();
    let reload = RwSignal::new(0_u64);
    let guard = RequestGuard::new();

    // Draft edit signals
    let editing = RwSignal::new(false);
    let edit_expected = RwSignal::new(String::new());
    let edit_currency = RwSignal::new(String::new());
    let edit_notes = RwSignal::new(String::new());
    let edit_lines = RwSignal::new(Vec::<PoLineDraft>::new());
    let edit_next_key = RwSignal::new(1_u64);
    let supplier_prices = RwSignal::new(HashMap::<Uuid, SupplierProduct>::new());

    // Cancel & Receive dialogs
    let confirm_cancel = RwSignal::new(false);
    let receive_open = RwSignal::new(false);
    // The receipt last booked, and whether it was booked as first sent rather than as edited.
    let last_receipt = RwSignal::new(Option::<(Uuid, String, bool)>::None);

    let is_signed_in = Memo::new(move |_| ctx.session.with(|s| s.is_some()));
    let can_write = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("purchasing.write"))
        })
    });
    let can_approve = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("purchasing.approve"))
        })
    });
    let can_receipt = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("purchasing.receipt"))
        })
    });
    let can_finance_write = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("finance.write"))
        })
    });

    Effect::new(move |_| {
        let _ = reload.get();
        let Some(id) = po_id.get() else {
            return;
        };
        if !is_signed_in.get() {
            let _ = guard.bump();
            loading.set(false);
            po.set(None);
            receipts.set(Vec::new());
            return;
        }
        let generation = guard.bump();
        loading.set(true);
        editing.set(false);
        spawn_api(
            ctx,
            move |client| async move {
                let detail = client.get_purchase_order(id).await?;
                let list = client.list_order_receipts(id).await.unwrap_or_default();
                Ok::<_, ApiError>((detail, list))
            },
            move |res| {
                if !guard.is_current(generation) {
                    return;
                }
                let _ = set_alive(loading, false);
                match res {
                    Ok((detail, list)) => {
                        let _ = set_alive(po, Some(detail));
                        let _ = set_alive(receipts, list);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let start_edit = move |_| {
        let Some(current) = po.get_untracked() else {
            return;
        };
        edit_expected.set(
            current
                .expected_delivery_date
                .map(|d| d.to_string())
                .unwrap_or_default(),
        );
        edit_currency.set(current.currency.clone());
        edit_notes.set(current.notes.clone());
        let mut drafts = Vec::with_capacity(current.lines.len());
        let mut next_k = 1_u64;
        for line in &current.lines {
            drafts.push(PoLineDraft::from_po_line(next_k, line));
            next_k += 1;
        }
        edit_next_key.set(next_k);
        edit_lines.set(drafts);
        editing.set(true);
        fb.clear();

        let sid = current.supplier_id;
        spawn_api(
            ctx,
            move |client| async move { client.list_supplier_products(sid).await },
            move |res| {
                if let Ok(list) = res {
                    let map: HashMap<_, _> = list.into_iter().map(|p| (p.product_id, p)).collect();
                    let _ = set_alive(supplier_prices, map);
                }
            },
        );
    };

    let save_edit = move |_| {
        let Some(id) = po_id.get_untracked() else {
            return;
        };
        if busy.get_untracked() {
            return;
        }
        let exp_raw = edit_expected.get_untracked();
        let expected_delivery_date = if exp_raw.trim().is_empty() {
            None
        } else {
            match NaiveDate::parse_from_str(exp_raw.trim(), "%Y-%m-%d") {
                Ok(d) => Some(d),
                Err(_) => {
                    fb.fail("Expected delivery date must use YYYY-MM-DD.");
                    return;
                }
            }
        };
        let drafts = edit_lines.get_untracked();
        let lines_built = match build_po_lines(&drafts) {
            Ok(v) => v,
            Err(msg) => {
                fb.fail(msg);
                return;
            }
        };
        let cur = edit_currency.get_untracked().trim().to_ascii_uppercase();
        let req = UpdatePurchaseOrderInput {
            // An emptied field removes the date; leaving it out would keep the stored one.
            clear_expected_delivery_date: expected_delivery_date.is_none(),
            expected_delivery_date,
            currency: (!cur.is_empty()).then_some(cur),
            notes: Some(edit_notes.get_untracked().trim().to_string()),
            lines: Some(lines_built),
            analytics: None,
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.update_purchase_order(id, &req).await },
            move |res| {
                let _ = set_alive(busy, false);
                match res {
                    Ok(updated) => {
                        let _ = set_alive(po, Some(updated));
                        let _ = set_alive(editing, false);
                        fb.ok("Purchase order saved.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let run_transition = Callback::new(move |action: &'static str| {
        let Some(id) = po_id.get_untracked() else {
            return;
        };
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                match action {
                    "approve" => client.approve_purchase_order(id).await,
                    "send" => client.send_purchase_order(id).await,
                    "cancel" => client.cancel_purchase_order(id).await,
                    _ => unreachable!(),
                }
            },
            move |res| {
                let _ = set_alive(busy, false);
                let _ = set_alive(confirm_cancel, false);
                match res {
                    Ok(updated) => {
                        let _ = set_alive(po, Some(updated));
                        let msg = match action {
                            "approve" => "Purchase order approved.",
                            "send" => "Purchase order sent.",
                            "cancel" => "Purchase order cancelled.",
                            _ => "Updated.",
                        };
                        fb.ok(msg);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let open_invoice_shortcut = {
        let navigate = navigate.clone();
        Callback::new(move |id: Uuid| {
            navigate(
                &format!("/finance?tab=invoices&po={id}"),
                NavigateOptions::default(),
            );
        })
    };

    view! {
        <div data-target="po-detail-page">
            <Show
                when=move || po_id.get().is_some()
                fallback=|| view! {
                    <div class="tc-card" data-target="po-invalid-id">
                        <h2 class="tc-page-title tc-fs-16">"Invalid purchase order ID"</h2>
                        <A href=app_href("/purchasing?tab=orders") attr:class="tc-btn tc-btn-primary tc-btn-sm">
                            "Back to Purchase Orders"
                        </A>
                    </div>
                }
            >
                <Show
                    when=move || is_signed_in.get()
                    fallback=|| view! {
                        <div class="tc-card">
                            <p class="tc-m-0 tc-mb-md">"Sign in to view this purchase order."</p>
                            <A href=app_href("/login") attr:class="tc-btn tc-btn-primary">"Go to sign in"</A>
                        </div>
                    }
                >
                    <div class="tc-page-header">
                        <div>
                            <div class="tc-header-actions" style="margin-bottom: 4px;">
                                <span class="tc-badge">"Purchase Order"</span>
                                {move || po.get().map(|d| view! {
                                    <span class=po_status_badge_class(&d.status) data-target="po-detail-status">
                                        {po_status_label(&d.status).to_string()}
                                    </span>
                                })}
                            </div>
                            <h1 class="tc-page-title" data-target="po-detail-number">
                                {move || po.get().map(|d| d.number).unwrap_or_else(|| "Purchase Order".to_string())}
                            </h1>
                        </div>
                        <div class="tc-header-actions">
                            <A href=app_href("/purchasing?tab=orders") attr:class="tc-btn tc-btn-sm" attr:data-target="po-back-list">
                                "All orders"
                            </A>
                            <button
                                type="button"
                                class="tc-btn tc-btn-sm"
                                data-target="po-detail-refresh"
                                disabled=move || loading.get() || busy.get()
                                on:click=move |_| reload.update(|n| *n = n.wrapping_add(1))
                            >
                                "Refresh"
                            </button>
                            {move || {
                                let Some(d) = po.get() else {
                                    return view! { <span></span> }.into_any();
                                };
                                let st = d.status.as_str();
                                let id = d.id;
                                if editing.get() {
                                    return view! { <span></span> }.into_any();
                                }
                                view! {
                                    <>
                                        {(st == "draft" && can_write.get()).then(|| view! {
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-sm"
                                                data-target="po-edit"
                                                disabled=move || busy.get()
                                                on:click=start_edit
                                            >
                                                "Edit draft"
                                            </button>
                                        })}
                                        {(st == "draft" && can_approve.get()).then(|| view! {
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-primary tc-btn-sm"
                                                data-target="po-approve"
                                                disabled=move || busy.get()
                                                on:click=move |_| run_transition.run("approve")
                                            >
                                                "Approve"
                                            </button>
                                        })}
                                        {(st == "approved" && can_write.get()).then(|| view! {
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-primary tc-btn-sm"
                                                data-target="po-send"
                                                disabled=move || busy.get()
                                                on:click=move |_| run_transition.run("send")
                                            >
                                                "Send"
                                            </button>
                                        })}
                                        {(matches!(st, "approved" | "sent" | "partially_received") && can_receipt.get()).then(|| view! {
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-primary tc-btn-sm"
                                                data-target="po-receive"
                                                disabled=move || busy.get()
                                                on:click=move |_| receive_open.set(true)
                                            >
                                                "Receive goods"
                                            </button>
                                        })}
                                        {(matches!(st, "partially_received" | "received") && can_finance_write.get()).then(|| view! {
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-sm"
                                                data-target="po-create-invoice"
                                                disabled=move || busy.get()
                                                on:click=move |_| open_invoice_shortcut.run(id)
                                            >
                                                "Create supplier invoice"
                                            </button>
                                        })}
                                        {(matches!(st, "draft" | "approved" | "sent") && can_write.get()).then(|| view! {
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-sm tc-btn-danger"
                                                data-target="po-cancel"
                                                disabled=move || busy.get()
                                                on:click=move |_| confirm_cancel.set(true)
                                            >
                                                "Cancel PO"
                                            </button>
                                        })}
                                    </>
                                }.into_any()
                            }}
                        </div>
                    </div>

                    <FeedbackView fb prefix="po-detail" dismissible=true />

                    {move || last_receipt.get().map(|(rid, rnum, as_first_sent)| view! {
                        <div class="tc-alert-success" style="margin-bottom: var(--space-md); display: flex; align-items: center; justify-content: space-between; gap: var(--space-sm);" data-target="po-receive-last-banner">
                            <span>{if as_first_sent {
                                format!("Goods receipt {rnum} was booked as first sent; the changes made since were not booked.")
                            } else {
                                format!("Booked goods receipt {rnum}.")
                            }}</span>
                            <A href=app_href(&format!("/goods-receipts/{rid}")) attr:class="tc-btn tc-btn-sm" attr:data-target="po-receive-last-link">
                                "Open receipt"
                            </A>
                        </div>
                    })}

                    {move || {
                        if loading.get() && po.with(Option::is_none) {
                            return view! { <div class="tc-card">"Loading purchase order…"</div> }.into_any();
                        }
                        let Some(d) = po.get() else {
                            return view! { <div></div> }.into_any();
                        };
                        let currency = d.currency.clone();
                        view! {
                            <div class="tc-stack-lg">
                                <div class="tc-card">
                                    <div class="tc-detail-grid">
                                        <div class="tc-detail-kv">
                                            <span class="tc-label">"Supplier"</span>
                                            <A href=app_href(&format!("/suppliers/{}", d.supplier_id))>
                                                {d.supplier_name.clone()}
                                            </A>
                                        </div>
                                        <div class="tc-detail-kv">
                                            <span class="tc-label">"Order date"</span>
                                            <span class="tc-mono">{d.order_date.to_string()}</span>
                                        </div>
                                        <div class="tc-detail-kv">
                                            <span class="tc-label">"Expected delivery"</span>
                                            <span class="tc-mono">{d.expected_delivery_date.map(|v| v.to_string()).unwrap_or_else(|| "—".to_string())}</span>
                                        </div>
                                        <div class="tc-detail-kv">
                                            <span class="tc-label">"Currency"</span>
                                            <span class="tc-mono">{d.currency.clone()}</span>
                                        </div>
                                        <div class="tc-detail-kv">
                                            <span class="tc-label">"Subtotal"</span>
                                            <span class="tc-mono">{format!("{} {}", d.currency, d.subtotal)}</span>
                                        </div>
                                        <div class="tc-detail-kv">
                                            <span class="tc-label">"Tax"</span>
                                            <span class="tc-mono">{format!("{} {}", d.currency, d.tax_total)}</span>
                                        </div>
                                        <div class="tc-detail-kv">
                                            <span class="tc-label">"Total"</span>
                                            <strong class="tc-mono">{format!("{} {}", d.currency, d.total)}</strong>
                                        </div>
                                        <div class="tc-detail-kv">
                                            <span class="tc-label">"Notes"</span>
                                            <span>{if d.notes.trim().is_empty() { "—".to_string() } else { d.notes.clone() }}</span>
                                        </div>
                                    </div>
                                </div>

                                <Show
                                    when=move || editing.get()
                                    fallback=move || {
                                        let lines = po.with(|opt| opt.as_ref().map(|x| x.lines.clone()).unwrap_or_default());
                                        let curr = currency.clone();
                                        view! {
                                            <div class="tc-card">
                                                <h2 class="tc-page-title" style="font-size: 16px; margin-bottom: var(--space-md);">"Lines"</h2>
                                                <div class="tc-table-wrap">
                                                    <table class="tc-table" data-target="po-lines-table">
                                                        <thead>
                                                            <tr>
                                                                <th>"#"</th>
                                                                <th>"Product"</th>
                                                                <th class="tc-num">"Ordered"</th>
                                                                <th class="tc-num">"Received"</th>
                                                                <th class="tc-num">"Unit price"</th>
                                                                <th class="tc-num">"VAT %"</th>
                                                                <th class="tc-num">"Line total"</th>
                                                            </tr>
                                                        </thead>
                                                        <tbody>
                                                            {lines.into_iter().map(|line| {
                                                                let vat_str = line.vat_rate.map(|v| format!("{} %", v.normalize())).unwrap_or_else(|| "—".to_string());
                                                                view! {
                                                                    <tr data-target=format!("po-line-{}", line.line_number)>
                                                                        <td class="tc-mono">{line.line_number}</td>
                                                                        <td>
                                                                            <div class="tc-mono">{line.product_code}</div>
                                                                            <div class="tc-text-xs">{line.product_name}</div>
                                                                        </td>
                                                                        <td class="tc-num tc-mono">{line.quantity.normalize().to_string()}</td>
                                                                        <td class="tc-num tc-mono" data-target=format!("po-received-{}", line.line_number)>
                                                                            {line.quantity_received.normalize().to_string()}
                                                                        </td>
                                                                        <td class="tc-num tc-mono">{format!("{} {}", curr, line.unit_price)}</td>
                                                                        <td class="tc-num tc-mono">{vat_str}</td>
                                                                        <td class="tc-num tc-mono">{format!("{} {}", curr, line.line_total)}</td>
                                                                    </tr>
                                                                }
                                                            }).collect_view()}
                                                        </tbody>
                                                    </table>
                                                </div>
                                            </div>
                                        }
                                    }
                                >
                                    <div class="tc-card tc-stack-md" data-target="po-edit-panel">
                                        <h2 class="tc-page-title tc-fs-16">"Edit draft"</h2>
                                        <div class="tc-form-grid">
                                            <div class="tc-field">
                                                <label class="tc-label" for="po-edit-expected">"Expected delivery date"</label>
                                                <input
                                                    id="po-edit-expected"
                                                    type="date"
                                                    class="tc-input"
                                                    data-target="po-edit-expected"
                                                    prop:value=move || edit_expected.get()
                                                    on:input=move |ev| edit_expected.set(event_target_value(&ev))
                                                />
                                            </div>
                                            <div class="tc-field">
                                                <label class="tc-label" for="po-edit-currency">"Currency"</label>
                                                <input
                                                    id="po-edit-currency"
                                                    type="text"
                                                    class="tc-input"
                                                    data-target="po-edit-currency"
                                                    prop:value=move || edit_currency.get()
                                                    on:input=move |ev| edit_currency.set(event_target_value(&ev))
                                                />
                                            </div>
                                            <div class="tc-field tc-form-span-2">
                                                <label class="tc-label" for="po-edit-notes">"Notes"</label>
                                                <textarea
                                                    id="po-edit-notes"
                                                    rows="2"
                                                    class="tc-input"
                                                    data-target="po-edit-notes"
                                                    prop:value=move || edit_notes.get()
                                                    on:input=move |ev| edit_notes.set(event_target_value(&ev))
                                                />
                                            </div>
                                        </div>
                                        <PoLinesEditor
                                            lines=edit_lines
                                            next_key=edit_next_key
                                            prices=Signal::derive(move || supplier_prices.get())
                                            target="po-edit-lines"
                                        />
                                        <div class="tc-form-actions">
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-sm"
                                                data-target="po-edit-cancel"
                                                disabled=move || busy.get()
                                                on:click=move |_| editing.set(false)
                                            >
                                                "Cancel"
                                            </button>
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-primary tc-btn-sm"
                                                data-target="po-edit-save"
                                                disabled=move || busy.get()
                                                on:click=save_edit
                                            >
                                                {move || if busy.get() { "Saving…" } else { "Save draft" }}
                                            </button>
                                        </div>
                                    </div>
                                </Show>

                                <Show when=move || !receipts.with(Vec::is_empty)>
                                    <div class="tc-card" data-target="po-receipts-list">
                                        <h2 class="tc-page-title" style="font-size: 16px; margin-bottom: var(--space-md);">"Goods receipts"</h2>
                                        <ul class="tc-home-list">
                                            {move || receipts.get().into_iter().map(|gr| {
                                                let href = app_href(&format!("/goods-receipts/{}", gr.id));
                                                let number_target = format!("po-receipt-{}", gr.number);
                                                let number_label = gr.number;
                                                view! {
                                                    <li>
                                                        <A href=href attr:class="tc-home-list-item tc-home-list-btn" attr:data-target=number_target>
                                                            <span class="tc-mono">{number_label}</span>
                                                            <span class="tc-text-sm">
                                                                {format_timestamp(gr.received_date)}
                                                            </span>
                                                        </A>
                                                    </li>
                                                }
                                            }).collect_view()}
                                        </ul>
                                    </div>
                                </Show>
                            </div>
                        }.into_any()
                    }}

                    <ConfirmDialog
                        open=confirm_cancel
                        title=Signal::derive(|| "Cancel purchase order?".to_string())
                        message=Signal::derive(|| "Cancelling stops further approvals or receipts on this purchase order.".to_string())
                        confirm_label="Cancel PO"
                        cancel_label="Keep"
                        destructive=true
                        busy=busy
                        target="po-cancel-dialog"
                        on_confirm=Callback::new(move |()| run_transition.run("cancel"))
                        on_cancel=Callback::new(move |()| confirm_cancel.set(false))
                    />

                    <ReceiveGoodsModal
                        open=receive_open
                        po=Signal::derive(move || po.get())
                        on_booked=Callback::new(move |(rid, rnum, as_first_sent): (Uuid, String, bool)| {
                            receive_open.set(false);
                            last_receipt.set(Some((rid, rnum, as_first_sent)));
                            reload.update(|n| *n = n.wrapping_add(1));
                        })
                    />
                </Show>
            </Show>
        </div>
    }
}

thread_local! {
    /// Receipts sent without a definite answer, per environment, company and purchase order. They
    /// outlive the dialog, so closing and reopening it cannot start a second receipt while the
    /// first may be booked, and a receipt left in one environment is never sent to another that
    /// holds the same order.
    static UNSETTLED_RECEIPTS: std::cell::RefCell<HashMap<(String, Uuid), ReceiveGoodsInput>> =
        std::cell::RefCell::new(HashMap::new());
}

/// The server and company a receipt goes to.
fn receipt_scope(ctx: AppContext) -> String {
    ctx.session.with_untracked(|s| match s {
        Some(active) => {
            let server = match &active.connection {
                ConnectionMode::Live(session) => session.base_url.as_str(),
                ConnectionMode::MockDemo => "mock",
            };
            // The company the client writes to: the pinned one, else the one `/me` reported.
            let company = match &active.connection {
                ConnectionMode::Live(session) => session.company_id,
                ConnectionMode::MockDemo => None,
            }
            .unwrap_or(active.me.company.id);
            format!("{server}|{company}")
        }
        None => String::new(),
    })
}

fn unsettled_receipt(scope: &str, po_id: Uuid) -> Option<ReceiveGoodsInput> {
    UNSETTLED_RECEIPTS.with(|m| m.borrow().get(&(scope.to_string(), po_id)).cloned())
}

fn set_unsettled_receipt(scope: &str, po_id: Uuid, req: Option<ReceiveGoodsInput>) {
    let key = (scope.to_string(), po_id);
    UNSETTLED_RECEIPTS.with(|m| match req {
        Some(req) => {
            m.borrow_mut().insert(key, req);
        }
        None => {
            m.borrow_mut().remove(&key);
        }
    });
}

/// Code of a passing conflict (a deadlock): the same request can be sent again.
const RETRY_CODE: &str = "retry";
/// Code of a receipt id sent again with other content than the receipt was booked with.
const RECEIPT_ALREADY_BOOKED: &str = "receipt_already_booked";

/// Whether an error answer proves the receipt was not booked. A passing conflict proves nothing.
/// The first attempt rolls back on any other 4xx but a 408, which a proxy can send while the
/// server still books the receipt. Once an attempt went unanswered, the server replays a booked
/// receipt before it checks anything else, so a validation, not-found or lasting conflict answer
/// proves that one was not booked; a 401, 403, 408 or 429 never reached that check.
fn receipt_settled_by(status: u16, code: Option<&str>, retry: bool) -> bool {
    if code == Some(RETRY_CODE) {
        return false;
    }
    if retry {
        matches!(status, 400 | 404 | 409 | 422)
    } else {
        (400..500).contains(&status) && status != 408
    }
}

const UNSETTLED_RECEIPT_MESSAGE: &str = "The receipt may have been booked: book again to send the \
     same receipt, which is not booked twice.";

/// The place to propose for a receipt, as `warehouse|location`: the receiving location when there is
/// exactly one (ADR 0154), else the first place. `None` when `chosen` can stay.
fn place_for_receipt(warehouses: &[Warehouse], chosen: &str) -> Option<String> {
    let places: Vec<_> = warehouses
        .iter()
        .filter(|w| w.active)
        .flat_map(|w| w.locations.iter().filter(|l| l.active))
        .map(|l| (format!("{}|{}", l.warehouse_id, l.id), l.purpose.as_str()))
        .collect();
    if places.iter().any(|(place, _)| place == chosen) {
        return None;
    }
    let mut receiving = places.iter().filter(|(_, purpose)| *purpose == "receiving");
    let only = receiving.next().filter(|_| receiving.next().is_none());
    only.or(places.first()).map(|(place, _)| place.clone())
}

#[component]
fn ReceiveGoodsModal(
    open: RwSignal<bool>,
    #[prop(into)] po: Signal<Option<PurchaseOrderDetail>>,
    on_booked: Callback<(Uuid, String, bool)>,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let warehouses = RwSignal::new(Vec::<Warehouse>::new());
    let location_choice = RwSignal::new(String::new());
    let carrier = RwSignal::new(String::new());
    let tracking = RwSignal::new(String::new());
    let delivery_note = RwSignal::new(String::new());
    let notes = RwSignal::new(String::new());
    let rows = RwSignal::new(Vec::<ReceiveLineDraft>::new());
    let fb = Feedback::new();
    let busy = RwSignal::new(false);
    // One id per opening of the dialog: resending after a lost reply returns the receipt that was
    // booked instead of booking it twice.
    let receipt_id = RwSignal::new(Uuid::new_v4());
    // A receipt sent without a definite answer (no reply, or a server error): it may have been
    // booked, so the form stays locked and booking again resends exactly this request.
    let unsettled = RwSignal::new(None::<ReceiveGoodsInput>);

    Effect::new(move |_| {
        if !open.get() {
            fb.clear();
            busy.set(false);
            return;
        }
        receipt_id.set(Uuid::new_v4());
        // A receipt still unsettled from an earlier opening is resent as it was.
        // It is shown as it was sent.
        let scope = receipt_scope(ctx);
        let pending = po
            .get_untracked()
            .and_then(|d| unsettled_receipt(&scope, d.id));
        let pending_shown = pending.is_some();
        unsettled.set(pending.clone());
        let sent = |f: fn(&ReceiveGoodsInput) -> &Option<String>| {
            pending
                .as_ref()
                .and_then(|p| f(p).clone())
                .unwrap_or_default()
        };
        carrier.set(sent(|p| &p.carrier));
        tracking.set(sent(|p| &p.tracking_number));
        delivery_note.set(sent(|p| &p.supplier_delivery_note));
        notes.set(sent(|p| &p.notes));
        if let Some(p) = &pending {
            location_choice.set(format!("{}|{}", p.warehouse_id, p.location_id));
        }
        fb.clear();
        if pending_shown {
            fb.fail(format!(
                "An earlier receipt got no definite answer. {UNSETTLED_RECEIPT_MESSAGE}"
            ));
        }

        if let Some(detail) = po.get_untracked() {
            let line_drafts: Vec<ReceiveLineDraft> = detail
                .lines
                .iter()
                .filter_map(|l| {
                    let rem = l.quantity - l.quantity_received;
                    let sent_line = pending
                        .as_ref()
                        .map(|p| p.lines.iter().find(|s| s.po_line_id == l.id));
                    let qty = match sent_line {
                        None => rem.normalize().to_string(),
                        Some(Some(s)) => s.quantity.normalize().to_string(),
                        Some(None) => "0".to_string(),
                    };
                    let sent_line = sent_line.flatten();
                    (rem > Decimal::ZERO).then(|| ReceiveLineDraft {
                        po_line_id: l.id,
                        product_id: l.product_id,
                        product_code: l.product_code.clone(),
                        product_name: l.product_name.clone(),
                        remaining: rem,
                        qty: RwSignal::new(qty),
                        lot_number: RwSignal::new(
                            sent_line
                                .and_then(|s| s.lot_number.clone())
                                .unwrap_or_default(),
                        ),
                        serial_numbers: RwSignal::new(
                            sent_line
                                .and_then(|s| s.serial_numbers.as_ref())
                                .map(|list| list.join("\n"))
                                .unwrap_or_default(),
                        ),
                        tracking: RwSignal::new("none".to_string()),
                    })
                })
                .collect();

            for row in &line_drafts {
                let pid = row.product_id;
                let tracking_sig = row.tracking;
                if let Some(active) = ctx.session.get_untracked() {
                    leptos::task::spawn_local(async move {
                        if let Ok(p) = WebApiClient.get_product(&active.connection, pid).await {
                            let _ = set_alive(tracking_sig, p.tracking);
                        }
                    });
                }
            }
            rows.set(line_drafts);
        } else {
            rows.set(Vec::new());
        }

        spawn_api(
            ctx,
            |client| async move { client.list_warehouses().await },
            move |res| match res {
                Ok(list) => {
                    // A pending receipt keeps the location it was sent to.
                    let pending = unsettled.try_with_untracked(Option::is_some) == Some(true);
                    if !pending
                        && let Some(chosen) = location_choice.try_get_untracked()
                        && let Some(place) = place_for_receipt(&list, &chosen)
                    {
                        let _ = set_alive(location_choice, place);
                    }
                    let _ = set_alive(warehouses, list);
                }
                Err(err) => {
                    fb.fail(format!("Could not load warehouses: {}", err.user_message()));
                }
            },
        );
    });

    let on_submit = Callback::new(move |()| {
        if busy.get_untracked() {
            return;
        }
        let Some(detail) = po.get_untracked() else {
            return;
        };
        let po_id = detail.id;
        let send = move |req: ReceiveGoodsInput| {
            let scope = receipt_scope(ctx);
            let retry = unsettled.get_untracked().is_some();
            let sent_id = req.id;
            unsettled.set(Some(req.clone()));
            set_unsettled_receipt(&scope, po_id, Some(req.clone()));
            busy.set(true);
            fb.clear();
            spawn_api(
                ctx,
                move |client| async move { client.receive_goods(po_id, &req).await },
                move |res| {
                    let _ = set_alive(busy, false);
                    match res {
                        Ok(gr) => {
                            set_unsettled_receipt(&scope, po_id, None);
                            let _ = set_alive(unsettled, None);
                            on_booked.run((gr.id, gr.number, false));
                        }
                        // The receipt was booked as first sent, before this edited version: show
                        // that receipt, saying the changes were not booked.
                        Err(ApiError::Http {
                            status: 409,
                            body: Some(b),
                            ..
                        }) if b.code.as_deref() == Some(RECEIPT_ALREADY_BOOKED) => {
                            // The request stays pending (and the form locked) until the booked
                            // receipt is shown: should loading it fail, booking again repeats
                            // this with the same id instead of starting a second receipt.
                            if let Some(rid) = sent_id {
                                let _ = set_alive(busy, true);
                                spawn_api(
                                    ctx,
                                    move |client| async move { client.get_goods_receipt(rid).await },
                                    move |res| {
                                        let _ = set_alive(busy, false);
                                        match res {
                                            Ok(gr) => {
                                                set_unsettled_receipt(&scope, po_id, None);
                                                let _ = set_alive(unsettled, None);
                                                on_booked.run((gr.id, gr.number, true));
                                            }
                                            Err(err) => {
                                                fb.fail(format!(
                                                    "{} {} {UNSETTLED_RECEIPT_MESSAGE}",
                                                    b.message,
                                                    err.user_message()
                                                ));
                                            }
                                        }
                                    },
                                );
                            } else {
                                fb.fail(b.message);
                            }
                        }
                        // The answer proves nothing was booked: the form can be changed.
                        Err(err @ ApiError::Http { status, .. })
                            if receipt_settled_by(
                                status,
                                match &err {
                                    ApiError::Http { body, .. } => {
                                        body.as_ref().and_then(|b| b.code.as_deref())
                                    }
                                    _ => None,
                                },
                                retry,
                            ) =>
                        {
                            set_unsettled_receipt(&scope, po_id, None);
                            let _ = set_alive(unsettled, None);
                            fb.fail(err.user_message());
                        }
                        Err(err) => {
                            fb.fail(format!(
                                "{} {UNSETTLED_RECEIPT_MESSAGE}",
                                err.user_message()
                            ));
                        }
                    }
                },
            );
        };
        if let Some(req) = unsettled.get_untracked() {
            send(req);
            return;
        }
        let picked = location_choice.get_untracked();
        let Some((w_raw, l_raw)) = picked.split_once('|') else {
            fb.fail("Choose a destination location.");
            return;
        };
        let (Ok(warehouse_id), Ok(location_id)) = (Uuid::parse_str(w_raw), Uuid::parse_str(l_raw))
        else {
            fb.fail("Invalid destination location.");
            return;
        };

        let mut line_inputs = Vec::new();
        for r in rows.get_untracked() {
            let q_raw = r.qty.get_untracked();
            let q = match Decimal::from_str(q_raw.trim().replace(',', ".").as_str()) {
                Ok(v) if v >= Decimal::ZERO && v <= r.remaining => v,
                _ => {
                    fb.fail(format!(
                        "{}: receive quantity must be 0..={}.",
                        r.product_code,
                        r.remaining.normalize()
                    ));
                    return;
                }
            };
            if q.is_zero() {
                continue;
            }
            let track = r.tracking.get_untracked();
            let mut lot = None;
            let mut serials = None;
            if track == "lot" {
                let raw = r.lot_number.get_untracked();
                if raw.trim().is_empty() {
                    fb.fail(format!("{}: lot number is required.", r.product_code));
                    return;
                }
                lot = Some(raw.trim().to_string());
            } else if track == "serial" {
                if !q.fract().is_zero() {
                    fb.fail(format!(
                        "{}: serial-tracked items require a whole quantity.",
                        r.product_code
                    ));
                    return;
                }
                let list = parse_serials_list(&r.serial_numbers.get_untracked());
                let expected = q.to_string().parse::<usize>().unwrap_or(0);
                if list.len() != expected {
                    fb.fail(format!(
                        "{}: enter {expected} serial numbers.",
                        r.product_code
                    ));
                    return;
                }
                serials = Some(list);
            }
            line_inputs.push(ReceiveGoodsLineInput {
                po_line_id: r.po_line_id,
                quantity: q,
                lot_number: lot,
                serial_numbers: serials,
            });
        }
        if line_inputs.is_empty() {
            fb.fail("Enter a non-zero quantity for at least one line.");
            return;
        }

        let opt = |sig: RwSignal<String>| {
            let v = sig.get_untracked();
            (!v.trim().is_empty()).then(|| v.trim().to_string())
        };
        let req = ReceiveGoodsInput {
            id: Some(receipt_id.get_untracked()),
            warehouse_id,
            location_id,
            carrier: opt(carrier),
            tracking_number: opt(tracking),
            supplier_delivery_note: opt(delivery_note),
            notes: opt(notes),
            lines: line_inputs,
        };
        send(req);
    });

    let footer = ViewFn::from(move || {
        view! {
            <button
                type="button"
                class="tc-btn"
                data-target="po-receive-cancel"
                disabled=move || busy.get()
                on:click=move |_| open.set(false)
            >
                "Cancel"
            </button>
            <button
                type="button"
                class="tc-btn tc-btn-primary"
                data-target="po-receive-submit"
                disabled=move || busy.get()
                on:click=move |_| on_submit.run(())
            >
                {move || if busy.get() { "Booking…" } else { "Book Goods Receipt" }}
            </button>
        }
    });

    let title = Signal::derive(|| "Receive Goods".to_string());

    view! {
        <Modal
            open=open
            title=title
            on_close=Callback::new(move |()| open.set(false))
            target="po-receive-modal"
            footer=footer
        >
            <div class="tc-stack-md">
                <FeedbackView fb prefix="po-receive" />
                <fieldset
                    class="tc-stack-md"
                    style="border: none; padding: 0; margin: 0; min-width: 0;"
                    data-target="po-receive-form"
                    disabled=move || unsettled.with(Option::is_some)
                >

                <div class="tc-field">
                    <label class="tc-label" for="po-receive-location">"Destination location *"</label>
                    <select
                        id="po-receive-location"
                        class="tc-select"
                        data-target="po-receive-location"
                        prop:value=move || location_choice.get()
                        on:change=move |ev| location_choice.set(event_target_value(&ev))
                    >
                        <option value="">"Choose warehouse location…"</option>
                        {move || warehouses.get().into_iter().filter(|w| w.active).flat_map(|w| {
                            let w_label = format!("{} · {}", w.code, w.name);
                            let wid = w.id;
                            w.locations.into_iter().filter(|l| l.active).map(move |l| {
                                let val = format!("{wid}|{}", l.id);
                                let text = format!("{w_label} / {} · {}", l.code, l.name);
                                let place = val.clone();
                                view! { <option value=val selected=move || location_choice.with(|c| *c == place)>{text}</option> }
                            })
                        }).collect_view()}
                    </select>
                </div>

                <div class="tc-form-grid">
                    <div class="tc-field">
                        <label class="tc-label" for="po-receive-carrier">"Carrier"</label>
                        <input
                            id="po-receive-carrier"
                            type="text"
                            class="tc-input"
                            data-target="po-receive-carrier"
                            prop:value=move || carrier.get()
                            on:input=move |ev| carrier.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="po-receive-tracking">"Tracking number"</label>
                        <input
                            id="po-receive-tracking"
                            type="text"
                            class="tc-input"
                            data-target="po-receive-tracking"
                            prop:value=move || tracking.get()
                            on:input=move |ev| tracking.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="po-receive-note">"Supplier delivery note"</label>
                        <input
                            id="po-receive-note"
                            type="text"
                            class="tc-input"
                            data-target="po-receive-note"
                            prop:value=move || delivery_note.get()
                            on:input=move |ev| delivery_note.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="po-receive-notes">"Notes"</label>
                        <input
                            id="po-receive-notes"
                            type="text"
                            class="tc-input"
                            data-target="po-receive-notes"
                            prop:value=move || notes.get()
                            on:input=move |ev| notes.set(event_target_value(&ev))
                        />
                    </div>
                </div>

                <div class="tc-stack-sm">
                    <div class="tc-label">"Lines to receive"</div>
                    {move || rows.get().into_iter().map(|r| {
                        let code = r.product_code.clone();
                        let code_lot = code.clone();
                        let code_serial = code.clone();
                        let name = r.product_name.clone();
                        let rem = r.remaining.normalize().to_string();
                        view! {
                            <div class="tc-card" style="padding: var(--space-sm); display: flex; flex-direction: column; gap: var(--space-xs);" data-target=format!("po-receive-line-{code}")>
                                <div class="tc-between">
                                    <span><strong class="tc-mono">{code.clone()}</strong>" · "{name}</span>
                                    <span class="tc-badge tc-mono">{format!("Open: {rem}")}</span>
                                </div>
                                <DecimalInput
                                    value=r.qty
                                    label="Receive qty"
                                    target=format!("po-receive-qty-{code}")
                                />
                                {move || match r.tracking.get().as_str() {
                                    "lot" => view! {
                                        <div class="tc-field">
                                            <label class="tc-label">"Lot number *"</label>
                                            <input
                                                type="text"
                                                class="tc-input tc-mono"
                                                data-target=format!("po-receive-lot-{code_lot}")
                                                prop:value=move || r.lot_number.get()
                                                on:input=move |ev| r.lot_number.set(event_target_value(&ev))
                                            />
                                        </div>
                                    }.into_any(),
                                    "serial" => view! {
                                        <div class="tc-field">
                                            <label class="tc-label">"Serial numbers (one per line or comma-separated) *"</label>
                                            <textarea
                                                rows="2"
                                                class="tc-input tc-mono"
                                                data-target=format!("po-receive-serials-{code_serial}")
                                                prop:value=move || r.serial_numbers.get()
                                                on:input=move |ev| r.serial_numbers.set(event_target_value(&ev))
                                            />
                                        </div>
                                    }.into_any(),
                                    _ => view! { <span></span> }.into_any(),
                                }}
                            </div>
                        }
                    }).collect_view()}
                </div>
                </fieldset>
            </div>
        </Modal>
    }
}

#[cfg(test)]
mod place_for_receipt_tests {
    use super::{place_for_receipt, Warehouse};
    use uuid::Uuid;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    /// Warehouse 1 with these locations: number, purpose, active.
    fn warehouse(locations: &[(u128, &str, bool)]) -> Vec<Warehouse> {
        let locations: Vec<_> = locations
            .iter()
            .map(|(n, purpose, active)| {
                serde_json::json!({
                    "id": id(*n), "warehouse_id": id(1), "code": n.to_string(), "name": "",
                    "purpose": purpose, "active": active
                })
            })
            .collect();
        serde_json::from_value(serde_json::json!([{
            "id": id(1), "code": "WH", "name": "", "kind": "warehouse", "active": true,
            "locations": locations
        }]))
        .unwrap()
    }

    fn place(n: u128) -> Option<String> {
        Some(format!("{}|{}", id(1), id(n)))
    }

    #[test]
    fn the_only_receiving_location_is_proposed() {
        let one = [
            (10, "storage", true),
            (11, "receiving", true),
            (12, "receiving", false),
        ];
        assert_eq!(place_for_receipt(&warehouse(&one), ""), place(11));
        // What was chosen stays, unless it can no longer be used.
        assert_eq!(
            place_for_receipt(&warehouse(&one), &place(10).unwrap()),
            None
        );
        assert_eq!(
            place_for_receipt(&warehouse(&one), &place(12).unwrap()),
            place(11)
        );
        // Without exactly one: the first place, as before.
        let two = [
            (10, "storage", true),
            (11, "receiving", true),
            (12, "receiving", true),
        ];
        assert_eq!(place_for_receipt(&warehouse(&two), ""), place(10));
        assert_eq!(place_for_receipt(&warehouse(&two[..1]), ""), place(10));
        let mut closed = warehouse(&one);
        closed[0].active = false;
        assert_eq!(place_for_receipt(&closed, ""), None);
    }
}

#[cfg(test)]
mod receipt_settle_tests {
    use super::receipt_settled_by;

    #[test]
    fn only_a_definite_answer_unlocks_an_unsettled_receipt() {
        // A first attempt rolled back on any client error but a proxy timeout.
        for status in [400, 401, 403, 404, 409, 422, 429] {
            assert!(receipt_settled_by(status, None, false), "{status}");
        }
        // A retry: a booked receipt would have been replayed before these checks.
        for status in [400, 404, 409, 422] {
            assert!(receipt_settled_by(status, None, true), "{status}");
        }
        for status in [401, 403, 408, 429, 500, 502, 503] {
            assert!(!receipt_settled_by(status, None, true), "{status}");
        }
        assert!(!receipt_settled_by(408, None, false));
        assert!(!receipt_settled_by(503, None, false));
        // A passing conflict proves nothing, first attempt or not.
        assert!(!receipt_settled_by(409, Some("retry"), false));
        assert!(!receipt_settled_by(409, Some("retry"), true));
    }
}
