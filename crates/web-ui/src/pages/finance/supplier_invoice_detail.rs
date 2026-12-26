//! Supplier invoice detail view (`/supplier-invoices/:id`): header, 3-way match report,
//! inline draft line editor, and approval / dispute / payment lifecycle actions.

use chrono::NaiveDate;
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map};
use leptos_router::NavigateOptions;
use rust_decimal::Decimal;
use tradocraft_api_client::finance::{
    ApproveInvoiceInput, DisputeInvoiceInput, InvoiceDetail, InvoiceLineInput, LineStatus,
    UpdateInvoiceInput,
};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::inputs::{format_decimal_clean, DecimalInput};
use crate::components::modal::{ConfirmDialog, Modal};
use crate::components::shell::app_href;
use crate::components::todo_widgets::ObjectTodosButton;
use crate::pages::finance::{
    invoice_status_badge_class, invoice_status_label, payment_state_label,
};
use crate::pages::{opt_trimmed, parse_decimal};
use crate::state::AppContext;

#[derive(Clone, Copy)]
struct EditLineDraft {
    key: u64,
    purchase_order_line_id: Option<Uuid>,
    product_id: Option<Uuid>,
    description: RwSignal<String>,
    quantity: RwSignal<String>,
    unit_price: RwSignal<String>,
    vat_rate: RwSignal<String>,
    /// Kept as they are: they are chosen in the app. None for a new line.
    analytics: StoredValue<Option<Vec<Uuid>>>,
    /// Not shown: the rate at which the company owes the VAT itself, sent back as it was.
    reverse_charge_rate: Option<Decimal>,
    /// Not shown either: the kind of purchase, sent back as it was.
    nature: StoredValue<Option<String>>,
}

fn line_status_badge_class(status: LineStatus) -> &'static str {
    match status {
        LineStatus::Ok => "tc-badge tc-badge-success",
        LineStatus::NotReceived | LineStatus::OverInvoiced | LineStatus::OverCredited => {
            "tc-badge tc-badge-error"
        }
        LineStatus::PriceVariance | LineStatus::NoPoLine => "tc-badge tc-badge-warning",
    }
}

#[component]
pub fn SupplierInvoiceDetailPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let params = use_params_map();
    let navigate = use_navigate();

    let inv_id =
        Memo::new(move |_| params.with(|p| p.get("id").and_then(|raw| Uuid::parse_str(&raw).ok())));

    let inv = RwSignal::new(Option::<InvoiceDetail>::None);
    let loading = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let fb = Feedback::new();
    let reload = RwSignal::new(0_u64);
    let guard = RequestGuard::new();

    // Draft editing signals
    let editing = RwSignal::new(false);
    let edit_number = RwSignal::new(String::new());
    let edit_date = RwSignal::new(String::new());
    let edit_due = RwSignal::new(String::new());
    let edit_notes = RwSignal::new(String::new());
    let next_line_key = RwSignal::new(1_u64);
    let edit_lines = RwSignal::new(Vec::<EditLineDraft>::new());

    // Modals (always outside Show)
    let override_open = RwSignal::new(false);
    let override_reason = RwSignal::new(String::new());
    let dispute_open = RwSignal::new(false);
    let dispute_reason = RwSignal::new(String::new());
    let delete_open = RwSignal::new(false);

    let is_signed_in = Memo::new(move |_| ctx.session.with(|s| s.is_some()));
    let can_read = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("finance.read"))
        })
    });
    let can_write = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("finance.write"))
        })
    });
    let can_approve = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("finance.approve"))
        })
    });

    Effect::new(move |_| {
        let _tick = reload.get();
        let Some(id) = inv_id.get() else {
            return;
        };
        if !can_read.get() {
            return;
        }
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.get_supplier_invoice(id).await },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok(loaded) => inv.set(Some(loaded)),
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let start_edit = Callback::new(move |()| {
        let Some(current) = inv.get_untracked() else {
            return;
        };
        edit_number.set(current.invoice_number);
        edit_date.set(current.invoice_date.to_string());
        edit_due.set(current.due_date.to_string());
        edit_notes.set(current.notes);
        let mut k = next_line_key.get_untracked();
        let rows = current
            .lines
            .into_iter()
            .map(|l| {
                let row = EditLineDraft {
                    key: k,
                    purchase_order_line_id: l.purchase_order_line_id,
                    product_id: l.product_id,
                    reverse_charge_rate: Some(l.reverse_charge_rate),
                    nature: StoredValue::new(Some(l.nature).filter(|n| !n.is_empty())),
                    analytics: StoredValue::new(Some(
                        l.analytics.iter().map(|a| a.analytic_account_id).collect(),
                    )),
                    description: RwSignal::new(l.description),
                    quantity: RwSignal::new(format_decimal_clean(l.quantity)),
                    unit_price: RwSignal::new(format_decimal_clean(l.unit_price)),
                    vat_rate: RwSignal::new(format_decimal_clean(l.vat_rate)),
                };
                k += 1;
                row
            })
            .collect();
        next_line_key.set(k);
        edit_lines.set(rows);
        fb.clear();
        editing.set(true);
    });

    let save_draft = Callback::new(move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(id) = inv_id.get_untracked() else {
            return;
        };
        fb.clear();
        let num = edit_number.get_untracked().trim().to_string();
        if num.is_empty() || num.len() > 64 {
            fb.fail("Supplier invoice number is required (max 64 characters).");
            return;
        }
        let inv_date = match NaiveDate::parse_from_str(edit_date.get_untracked().trim(), "%Y-%m-%d")
        {
            Ok(d) => d,
            Err(_) => {
                fb.fail("Invoice date must use YYYY-MM-DD format.");
                return;
            }
        };
        let due_date = match opt_trimmed(&edit_due.get_untracked()) {
            Some(raw) => match NaiveDate::parse_from_str(&raw, "%Y-%m-%d") {
                Ok(d) => Some(d),
                Err(_) => {
                    fb.fail("Due date must use YYYY-MM-DD format.");
                    return;
                }
            },
            None => None,
        };
        let mut lines_in = Vec::new();
        for l in edit_lines.get_untracked() {
            let desc = l.description.get_untracked().trim().to_string();
            if desc.is_empty() {
                fb.fail("Every line requires a description.");
                return;
            }
            let qty =
                match parse_decimal("Line quantity", &l.quantity.get_untracked(), Decimal::ZERO) {
                    Ok(v) if v > Decimal::ZERO => v,
                    Ok(_) => {
                        fb.fail("Line quantity must be greater than zero.");
                        return;
                    }
                    Err(msg) => {
                        fb.fail(msg);
                        return;
                    }
                };
            let price =
                match parse_decimal("Unit price", &l.unit_price.get_untracked(), Decimal::ZERO) {
                    Ok(v) if v >= Decimal::ZERO => v,
                    Ok(_) => {
                        fb.fail("Unit price cannot be negative.");
                        return;
                    }
                    Err(msg) => {
                        fb.fail(msg);
                        return;
                    }
                };
            let vat = match opt_trimmed(&l.vat_rate.get_untracked()) {
                Some(raw) => match parse_decimal("VAT rate (%)", &raw, Decimal::ZERO) {
                    Ok(v) if v >= Decimal::ZERO => Some(v),
                    Ok(_) => {
                        fb.fail("VAT rate cannot be negative.");
                        return;
                    }
                    Err(msg) => {
                        fb.fail(msg);
                        return;
                    }
                },
                None => None,
            };
            lines_in.push(InvoiceLineInput {
                purchase_order_line_id: l.purchase_order_line_id,
                product_id: l.product_id,
                description: Some(desc),
                quantity: qty,
                unit_price: price,
                vat_rate: vat,
                reverse_charge_rate: l.reverse_charge_rate,
                nature: l.nature.get_value(),
                analytics: l.analytics.get_value(),
            });
        }
        // VAT on a line: the supplier charged it, so the company owes none itself.
        if lines_in
            .iter()
            .any(|l| l.vat_rate.is_some_and(|r| !r.is_zero()))
        {
            for l in &mut lines_in {
                l.reverse_charge_rate = None;
            }
        }
        if lines_in.is_empty() {
            fb.fail("At least one line is required.");
            return;
        }
        let body = UpdateInvoiceInput {
            invoice_number: Some(num),
            invoice_date: Some(inv_date),
            due_date,
            vat_regime: None,
            notes: Some(edit_notes.get_untracked().trim().to_string()),
            remittance_reference: None,
            lines: Some(lines_in),
        };
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.update_supplier_invoice(id, &body).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(updated) => {
                        inv.set(Some(updated));
                        editing.set(false);
                        fb.ok("Draft invoice updated.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let run_submit_match = Callback::new(move |()| {
        let Some(id) = inv_id.get_untracked() else {
            return;
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.submit_supplier_invoice_match(id).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(updated) => {
                        inv.set(Some(updated));
                        fb.ok("3-way match run.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let run_reopen = Callback::new(move |()| {
        let Some(id) = inv_id.get_untracked() else {
            return;
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.reopen_supplier_invoice(id).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(updated) => {
                        inv.set(Some(updated));
                        fb.ok("Reopened supplier invoice as draft.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let trigger_approve = Callback::new(move |()| {
        let Some(current) = inv.get_untracked() else {
            return;
        };
        if !current.match_report.matched {
            override_reason.set(String::new());
            override_open.set(true);
            return;
        }
        let id = current.id;
        busy.set(true);
        fb.clear();
        let body = ApproveInvoiceInput {
            override_reason: None,
        };
        spawn_api(
            ctx,
            move |client| async move { client.approve_supplier_invoice(id, &body).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(updated) => {
                        inv.set(Some(updated));
                        fb.ok("Supplier invoice approved.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let submit_override = Callback::new(move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(id) = inv_id.get_untracked() else {
            return;
        };
        let reason = override_reason.get_untracked().trim().to_string();
        if reason.is_empty() {
            fb.fail("An override reason is required when 3-way match fails.");
            return;
        }
        let body = ApproveInvoiceInput {
            override_reason: Some(reason),
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.approve_supplier_invoice(id, &body).await },
            move |res| {
                set_alive(busy, false);
                override_open.set(false);
                match res {
                    Ok(updated) => {
                        inv.set(Some(updated));
                        fb.ok("Supplier invoice approved with override.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let submit_dispute = Callback::new(move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(id) = inv_id.get_untracked() else {
            return;
        };
        let reason = dispute_reason.get_untracked().trim().to_string();
        if reason.is_empty() {
            fb.fail("Dispute reason is required.");
            return;
        }
        let body = DisputeInvoiceInput { reason };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.dispute_supplier_invoice(id, &body).await },
            move |res| {
                set_alive(busy, false);
                dispute_open.set(false);
                match res {
                    Ok(updated) => {
                        inv.set(Some(updated));
                        fb.ok("Supplier invoice marked as disputed.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let confirm_delete = {
        let navigate = navigate.clone();
        Callback::new(move |()| {
            let Some(id) = inv_id.get_untracked() else {
                return;
            };
            let navigate = navigate.clone();
            busy.set(true);
            fb.clear();
            spawn_api(
                ctx,
                move |client| async move { client.delete_supplier_invoice(id).await },
                move |res| {
                    set_alive(busy, false);
                    delete_open.set(false);
                    match res {
                        Ok(()) => {
                            navigate("/finance?tab=invoices", NavigateOptions::default());
                        }
                        Err(err) => {
                            fb.fail(err.user_message());
                        }
                    }
                },
            );
        })
    };

    let delete_message = Signal::derive(move || {
        let num = inv
            .get()
            .map(|i| i.invoice_number)
            .unwrap_or_else(|| "this invoice".to_string());
        format!("Delete draft supplier invoice {num}? This cannot be undone.")
    });

    view! {
        <div data-target="supplier-invoice-detail-page">
            <Show
                when=move || inv_id.get().is_some()
                fallback=|| view! {
                    <div class="tc-card" data-target="supplier-invoice-invalid-id">
                        <h2 class="tc-page-title tc-fs-16">"Invalid supplier invoice ID"</h2>
                        <A href=app_href("/finance?tab=invoices") attr:class="tc-btn tc-btn-primary tc-btn-sm">
                            "Back to Finance"
                        </A>
                    </div>
                }.into_any()
            >
                <Show
                    when=move || is_signed_in.get()
                    fallback=|| view! {
                        <div class="tc-card">
                            <p class="tc-m-0 tc-mb-md">"Sign in to view this supplier invoice."</p>
                            <A href=app_href("/login") attr:class="tc-btn tc-btn-primary">"Go to sign in"</A>
                        </div>
                    }.into_any()
                >
                    <Show
                        when=move || can_read.get()
                        fallback=|| view! {
                            <div class="tc-card">
                                <h1 class="tc-page-title">"Supplier invoice"</h1>
                                <p class="tc-muted">"You do not have permission to view supplier invoices."</p>
                            </div>
                        }
                    >
                        <div class="tc-page-header">
                            <div>
                                <div class="tc-header-actions" style="margin-bottom: 4px;">
                                    <span class="tc-badge" data-target="inv-detail-kind">
                                        {move || if inv.get().is_some_and(|d| d.kind == "credit_note") { "Supplier Credit Note" } else { "Supplier Invoice" }}
                                    </span>
                                    {move || inv.get().map(|d| view! {
                                        <span class=invoice_status_badge_class(&d.status) data-target="inv-detail-status">
                                            {invoice_status_label(&d.status).to_string()}
                                        </span>
                                        {d.payment_state.as_deref().map(|s| view! {
                                            <span
                                                class=if s == "paid" { "tc-badge tc-badge-success" } else { "tc-badge" }
                                                data-target="inv-detail-payment"
                                            >
                                                {payment_state_label(s).to_string()}
                                            </span>
                                        })}
                                    })}
                                </div>
                                <h1 class="tc-page-title" data-target="inv-detail-title">
                                    {move || inv.get().map_or_else(
                                        || "Loading invoice…".to_string(),
                                        |d| format!("{} · {}", d.invoice_number, d.number),
                                    )}
                                </h1>
                                <p class="tc-page-subtitle">
                                    {move || inv.get().map(|d| format!(
                                        "{} · Invoice {} · Due {} · {}",
                                        d.supplier_name, d.invoice_date, d.due_date, d.currency
                                    )).unwrap_or_default()}
                                </p>
                            </div>
                            <div class="tc-header-actions">
                                {view! {
                                    <A href=app_href("/finance?tab=invoices") attr:class="tc-btn tc-btn-sm">
                                        "← Supplier Invoices"
                                    </A>
                                }.into_any()}
                                {move || inv_id.get().map(|id| {
                                    let todo_label = Signal::derive(move || {
                                        inv.get().map_or_else(
                                            || "Supplier invoice".to_string(),
                                            |d| format!("{} · {}", d.invoice_number, d.number),
                                        )
                                    });
                                    view! {
                                        <ObjectTodosButton
                                            kind="supplier_invoice"
                                            id=id
                                            label=todo_label
                                            location=format!("/supplier-invoices/{id}")
                                        />
                                    }
                                })}
                                <button
                                    type="button"
                                    class="tc-btn tc-btn-sm"
                                    disabled=move || loading.get() || busy.get()
                                    on:click=move |_| reload.update(|n| *n = n.wrapping_add(1))
                                >
                                    "Refresh"
                                </button>
                            </div>
                        </div>

                        <FeedbackView fb prefix="supplier-invoice-detail" />

                        <Show when=move || !loading.get() && inv.get().is_some()>
                            {move || inv.get().map(|d| {
                                let status = d.status.as_str();
                                let is_open = status == "draft" || status == "matched";
                                // A credit note's lines follow its invoice: it is not edited here.
                                // A draft credit note is deleted and registered again, not edited.
                                let is_draft = status == "draft";
                                let editable = is_draft && d.kind != "credit_note";
                                let is_approved = status == "approved";
                                let can_reopen = status == "disputed" || status == "matched";
                                let can_dispute = is_open || is_approved;
                                let po_link = d.purchase_order_id.map(|po_id| (po_id, d.purchase_order_number.clone().unwrap_or_else(|| "Purchase Order".to_string())));
                                let credited_link = d.credited_invoice_id.map(|id| (id, d.credited_invoice_number.clone().unwrap_or_default()));

                                view! {
                                    <div class="tc-card tc-mb-md">
                                        <div class="tc-header-actions tc-wrap">
                                            <Show when=move || editable && can_write.get() && !editing.get()>
                                                <button
                                                    type="button"
                                                    class="tc-btn"
                                                    disabled=move || busy.get()
                                                    data-target="inv-edit"
                                                    on:click=move |_| start_edit.run(())
                                                >
                                                    "Edit draft"
                                                </button>
                                            </Show>
                                            <Show when=move || is_open && can_write.get() && !editing.get()>
                                                <button
                                                    type="button"
                                                    class="tc-btn"
                                                    disabled=move || busy.get()
                                                    data-target="inv-submit-match"
                                                    on:click=move |_| run_submit_match.run(())
                                                >
                                                    "Submit match"
                                                </button>
                                            </Show>
                                            <Show when=move || is_open && can_approve.get() && !editing.get()>
                                                <button
                                                    type="button"
                                                    class="tc-btn tc-btn-primary"
                                                    disabled=move || busy.get()
                                                    data-target="inv-approve"
                                                    on:click=move |_| trigger_approve.run(())
                                                >
                                                    "Approve"
                                                </button>
                                            </Show>
                                            <Show when=move || can_dispute && can_write.get() && !editing.get()>
                                                <button
                                                    type="button"
                                                    class="tc-btn"
                                                    disabled=move || busy.get()
                                                    data-target="inv-dispute"
                                                    on:click=move |_| {
                                                        dispute_reason.set(String::new());
                                                        dispute_open.set(true);
                                                    }
                                                >
                                                    "Dispute"
                                                </button>
                                            </Show>
                                            <Show when=move || can_reopen && can_write.get() && !editing.get()>
                                                <button
                                                    type="button"
                                                    class="tc-btn"
                                                    disabled=move || busy.get()
                                                    data-target="inv-reopen"
                                                    on:click=move |_| run_reopen.run(())
                                                >
                                                    "Reopen"
                                                </button>
                                            </Show>
                                            <Show when=move || is_draft && can_write.get() && !editing.get()>
                                                <button
                                                    type="button"
                                                    class="tc-btn tc-btn-danger"
                                                    disabled=move || busy.get()
                                                    data-target="inv-delete"
                                                    on:click=move |_| delete_open.set(true)
                                                >
                                                    "Delete draft"
                                                </button>
                                            </Show>
                                        </div>

                                        <div style="margin-top: var(--space-sm); display: flex; gap: 16px; flex-wrap: wrap; align-items: center;">
                                            {credited_link.map(|(id, num)| view! {
                                                <span>
                                                    "Credits invoice: "
                                                    <A href=app_href(&format!("/supplier-invoices/{id}")) attr:class="tc-link" attr:data-target="inv-detail-credited">
                                                        <strong>{num}</strong>
                                                    </A>
                                                </span>
                                            }.into_any())}
                                            {po_link.map(|(po_id, po_num)| view! {
                                                <span>
                                                    "Purchase order: "
                                                    <A href=app_href(&format!("/purchase-orders/{po_id}")) attr:class="tc-link">
                                                        <strong>{po_num}</strong>
                                                    </A>
                                                </span>
                                            }.into_any())}
                                            <span>{format!("Net: {} {}", d.net_total, d.currency)}</span>
                                            <span>{format!("VAT: {} {}", d.vat_total, d.currency)}</span>
                                            <span><strong>{format!("Gross: {} {}", d.gross_total, d.currency)}</strong></span>
                                            {d.amount_due.map(|due| view! {
                                                <span data-target="inv-detail-due">{format!("Due: {} {}", due, d.currency)}</span>
                                            })}
                                            <span>{format!("Updated: {}", format_timestamp(d.updated_at))}</span>
                                        </div>
                                        {(!d.dispute_reason.trim().is_empty()).then(|| view! {
                                            <div class="tc-error tc-mt-sm" data-target="inv-dispute-banner">
                                                <strong>"Dispute reason: "</strong>
                                                {d.dispute_reason.clone()}
                                            </div>
                                        })}
                                        {(!d.override_reason.trim().is_empty()).then(|| view! {
                                            <div class="tc-notice tc-mt-sm" data-target="inv-override-banner">
                                                <strong>"Approval override reason: "</strong>
                                                {d.override_reason.clone()}
                                            </div>
                                        })}
                                        {(!d.notes.trim().is_empty()).then(|| view! {
                                            <p style="margin: 8px 0 0;"><strong>"Notes: "</strong>{d.notes.clone()}</p>
                                        })}
                                    </div>

                                    // 3-Way Match Report Banner + Lines Comparison
                                    {
                                        let rep = d.match_report.clone();
                                        let banner_cls = if rep.matched { "tc-notice" } else { "tc-error" };
                                        let match_by_line = rep
                                            .lines
                                            .iter()
                                            .cloned()
                                            .map(|m| (m.invoice_line_id, m))
                                            .collect::<std::collections::HashMap<_, _>>();
                                        let lines_sv = StoredValue::new(d.lines.clone());
                                        let match_sv = StoredValue::new(match_by_line);
                                        view! {
                                            <div class="tc-card tc-mb-md" data-target="supplier-invoice-match-report">
                                                <div class=banner_cls style="margin-bottom: var(--space-sm);">
                                                    <strong>
                                                        {if rep.matched {
                                                            "3-Way Match Passed"
                                                        } else {
                                                            "3-Way Match Variance Detected"
                                                        }}
                                                    </strong>
                                                    {format!(
                                                        " · Price tolerance: ±{}% · Quantity tolerance: ±{}%",
                                                        rep.price_tolerance_pct, rep.quantity_tolerance_pct
                                                    )}
                                                </div>

                                                {move || if editing.get() {
                                                    view! {
                                                        <form class="tc-form" on:submit=move |ev| save_draft.run(ev) data-target="inv-edit-form">
                                                            <div class="tc-form-row">
                                                                <label class="tc-field">
                                                                    <span>"Supplier invoice number"</span>
                                                                    <input
                                                                        class="tc-input"
                                                                        type="text"
                                                                        required=true
                                                                        data-target="inv-edit-number"
                                                                        prop:value=move || edit_number.get()
                                                                        on:input=move |ev| edit_number.set(event_target_value(&ev))
                                                                    />
                                                                </label>
                                                                <label class="tc-field">
                                                                    <span>"Invoice date"</span>
                                                                    <input
                                                                        class="tc-input"
                                                                        type="date"
                                                                        required=true
                                                                        prop:value=move || edit_date.get()
                                                                        on:input=move |ev| edit_date.set(event_target_value(&ev))
                                                                    />
                                                                </label>
                                                                <label class="tc-field">
                                                                    <span>"Due date"</span>
                                                                    <input
                                                                        class="tc-input"
                                                                        type="date"
                                                                        prop:value=move || edit_due.get()
                                                                        on:input=move |ev| edit_due.set(event_target_value(&ev))
                                                                    />
                                                                </label>
                                                            </div>
                                                            <label class="tc-field">
                                                                <span>"Notes"</span>
                                                                <input
                                                                    class="tc-input"
                                                                    type="text"
                                                                    prop:value=move || edit_notes.get()
                                                                    on:input=move |ev| edit_notes.set(event_target_value(&ev))
                                                                />
                                                            </label>
                                                            <div style="display: flex; justify-content: space-between; align-items: center; margin: var(--space-sm) 0;">
                                                                <strong>"Lines"</strong>
                                                                <button
                                                                    type="button"
                                                                    class="tc-btn tc-btn-sm"
                                                                    on:click=move |_| {
                                                                        let k = next_line_key.get_untracked();
                                                                        next_line_key.set(k + 1);
                                                                        edit_lines.update(|rows| rows.push(EditLineDraft {
                                                                            key: k,
                                                                            purchase_order_line_id: None,
                                                                            reverse_charge_rate: None,
                                                                            nature: StoredValue::new(None),
                                                                            analytics: StoredValue::new(None),
                                                                            product_id: None,
                                                                            description: RwSignal::new(String::new()),
                                                                            quantity: RwSignal::new("1".to_string()),
                                                                            unit_price: RwSignal::new("0".to_string()),
                                                                            vat_rate: RwSignal::new("21".to_string()),
                                                                        }));
                                                                    }
                                                                >
                                                                    "+ Add line"
                                                                </button>
                                                            </div>
                                                            <For
                                                                each=move || edit_lines.get()
                                                                key=|row| row.key
                                                                children=move |row| {
                                                                    let row_key = row.key;
                                                                    view! {
                                                                        <div class="tc-card" style="margin-bottom: 8px; padding: var(--space-sm);">
                                                                            <div class="tc-form-row" style="align-items: flex-end;">
                                                                                <label class="tc-field" style="flex: 2;">
                                                                                    <span>"Description"</span>
                                                                                    <input
                                                                                        class="tc-input"
                                                                                        type="text"
                                                                                        prop:value=move || row.description.get()
                                                                                        on:input=move |ev| row.description.set(event_target_value(&ev))
                                                                                    />
                                                                                </label>
                                                                                <DecimalInput value=row.quantity scale=4 label="Qty" target=format!("inv-edit-qty-{row_key}") />
                                                                                <DecimalInput value=row.unit_price scale=4 label="Unit price" target=format!("inv-edit-price-{row_key}") />
                                                                                <DecimalInput value=row.vat_rate scale=2 label="VAT %" target=format!("inv-edit-vat-{row_key}") />
                                                                                <button
                                                                                    type="button"
                                                                                    class="tc-btn tc-btn-sm tc-btn-danger"
                                                                                    disabled=move || edit_lines.with(|r| r.len() <= 1)
                                                                                    on:click=move |_| edit_lines.update(|rows| rows.retain(|r| r.key != row_key))
                                                                                >
                                                                                    "Remove"
                                                                                </button>
                                                                            </div>
                                                                        </div>
                                                                    }
                                                                }
                                                            />
                                                            <div class="tc-form-actions">
                                                                <button
                                                                    type="button"
                                                                    class="tc-btn"
                                                                    on:click=move |_| editing.set(false)
                                                                >
                                                                    "Cancel"
                                                                </button>
                                                                <button
                                                                    type="submit"
                                                                    class="tc-btn tc-btn-primary"
                                                                    disabled=move || busy.get()
                                                                    data-target="inv-edit-save"
                                                                >
                                                                    "Save draft"
                                                                </button>
                                                            </div>
                                                        </form>
                                                    }.into_any()
                                                } else {
                                                    let cur_lines = lines_sv.get_value();
                                                    let cur_match = match_sv.get_value();
                                                    view! {
                                                        <div class="tc-table-wrap">
                                                            <table class="tc-table" data-target="supplier-invoice-lines-table">
                                                                <thead>
                                                                    <tr>
                                                                        <th>"#"</th>
                                                                        <th>"Description"</th>
                                                                        <th class="tc-text-right">"Ordered / Recv / Invoiced"</th>
                                                                        <th class="tc-text-right">"Qty"</th>
                                                                        <th class="tc-text-right">"PO price"</th>
                                                                        <th class="tc-text-right">"Inv price"</th>
                                                                        <th class="tc-text-right">"Var %"</th>
                                                                        <th class="tc-text-right">"Gross"</th>
                                                                        <th>"Match"</th>
                                                                    </tr>
                                                                </thead>
                                                                <tbody>
                                                                    {cur_lines.into_iter().map(|line| {
                                                                        let m = cur_match.get(&line.id).cloned();
                                                                        let (po_counts, po_price, var_pct, chip) = match m {
                                                                            Some(lm) => {
                                                                                let counts = format!(
                                                                                    "{} / {} / {}",
                                                                                    lm.ordered_quantity.map_or_else(|| "-".into(), |q| q.to_string()),
                                                                                    lm.received_quantity.map_or_else(|| "-".into(), |q| q.to_string()),
                                                                                    lm.invoiced_quantity.map_or_else(|| "-".into(), |q| q.to_string()),
                                                                                );
                                                                                let pp = lm.po_unit_price.map_or_else(|| "-".into(), |p| p.to_string());
                                                                                let vp = lm.price_variance_pct.map_or_else(|| "-".into(), |p| format!("{p}%"));
                                                                                let cls = line_status_badge_class(lm.status);
                                                                                let lbl = lm.status.label();
                                                                                (counts, pp, vp, (cls, lbl))
                                                                            }
                                                                            None => (
                                                                                "- / - / -".into(),
                                                                                "-".into(),
                                                                                "-".into(),
                                                                                ("tc-badge", "Unmatched"),
                                                                            ),
                                                                        };
                                                                        view! {
                                                                            <tr>
                                                                                <td>{line.line_number}</td>
                                                                                <td>{line.description}</td>
                                                                                <td class="tc-text-right">{po_counts}</td>
                                                                                <td class="tc-text-right">{line.quantity.to_string()}</td>
                                                                                <td class="tc-text-right">{po_price}</td>
                                                                                <td class="tc-text-right">{line.unit_price.to_string()}</td>
                                                                                <td class="tc-text-right">{var_pct}</td>
                                                                                <td class="tc-text-right"><strong>{line.line_gross.to_string()}</strong></td>
                                                                                <td><span class=chip.0>{chip.1}</span></td>
                                                                            </tr>
                                                                        }
                                                                    }).collect_view()}
                                                                </tbody>
                                                            </table>
                                                        </div>
                                                    }.into_any()
                                                }}
                                            </div>
                                        }
                                    }

                                }.into_any()
                            })}
                        </Show>
                    </Show>
                </Show>
            </Show>

            // Override Approval Modal
            <Modal
                open=Signal::derive(move || override_open.get())
                title=Signal::derive(|| "Approve invoice with match override".to_string())
                on_close=Callback::new(move |()| override_open.set(false))
                target="inv-override-modal"
            >
                <form class="tc-form" on:submit=move |ev| submit_override.run(ev)>
                    <p class="tc-muted tc-m-0 tc-mb-sm">
                        "This invoice has 3-way match variances outside company tolerances. Explain why payment should still be approved."
                    </p>
                    <label class="tc-field">
                        <span>"Override reason"</span>
                        <input
                            class="tc-input"
                            type="text"
                            required=true
                            data-target="inv-override-reason"
                            prop:value=move || override_reason.get()
                            on:input=move |ev| override_reason.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| override_open.set(false)>"Cancel"</button>
                        <button
                            type="submit"
                            class="tc-btn tc-btn-primary"
                            disabled=move || busy.get()
                            data-target="inv-override-submit"
                        >
                            "Approve with override"
                        </button>
                    </div>
                </form>
            </Modal>

            // Dispute Modal
            <Modal
                open=Signal::derive(move || dispute_open.get())
                title=Signal::derive(|| "Dispute supplier invoice".to_string())
                on_close=Callback::new(move |()| dispute_open.set(false))
                target="inv-dispute-modal"
            >
                <form class="tc-form" on:submit=move |ev| submit_dispute.run(ev)>
                    <label class="tc-field">
                        <span>"Dispute reason"</span>
                        <input
                            class="tc-input"
                            type="text"
                            required=true
                            data-target="inv-dispute-reason"
                            prop:value=move || dispute_reason.get()
                            on:input=move |ev| dispute_reason.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| dispute_open.set(false)>"Cancel"</button>
                        <button
                            type="submit"
                            class="tc-btn tc-btn-danger"
                            disabled=move || busy.get()
                            data-target="inv-dispute-submit"
                        >
                            "Mark disputed"
                        </button>
                    </div>
                </form>
            </Modal>



            <ConfirmDialog
                open=Signal::derive(move || delete_open.get())
                title=Signal::derive(|| "Delete draft invoice".to_string())
                message=delete_message
                confirm_label="Delete"
                destructive=true
                busy=Signal::derive(move || busy.get())
                target="inv-delete-confirm"
                on_confirm=confirm_delete
                on_cancel=Callback::new(move |()| delete_open.set(false))
            />
        </div>
    }
}
