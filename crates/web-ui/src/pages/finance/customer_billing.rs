//! Customer billing section (`/finance?tab=customer-invoices`): customer invoices,
//! credit notes, legacy invoices, posting, and PDF export.

use chrono::NaiveDate;
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use rust_decimal::Decimal;
use tradocraft_api_client::customer_billing::{
    BillingDocument, BillingSummary, CreditDraftInput, CreditDraftLineInput, InvoiceDraftInput,
    InvoiceDraftLineInput, LegacyInvoiceInput, LegacyInvoiceLineInput, ListCustomerInvoicesParams,
};
use tradocraft_api_client::customers::{Customer, ListCustomersParams};
use tradocraft_api_client::delivery::{
    DeliveryNote, DeliverySummary, ListDeliveriesParams, ShipmentConversionInput,
};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::files::download_api_pdf;
use crate::components::inputs::{
    api_picker_search, format_decimal_clean, DecimalInput, SearchPicker,
};
use crate::components::modal::{ConfirmDialog, Modal};
use crate::pages::finance::today_iso;
use crate::pages::{opt_trimmed, parse_decimal};
use crate::state::AppContext;

const PAGE_LIMIT: i64 = 50;

const VAT_REGIMES: &[(&str, &str)] = &[
    ("domestic", "Domestic"),
    ("domestic_reverse_charge", "Domestic reverse charge"),
    ("intra_eu", "Intra-EU"),
    ("outside_eu", "Outside EU"),
];

#[derive(Clone)]
struct DeliveryLineDraft {
    delivery_line_id: Uuid,
    order_line_id: Uuid,
    product_code: String,
    description: String,
    unit: String,
    delivered_qty: Decimal,
    order_quantity: Decimal,
    order_unit: String,
    /// The order line's quantity is known in the stock unit; without it the line is blocked.
    conversion_verified: bool,
    quantity: RwSignal<String>,
}

#[derive(Clone)]
struct CreditLineDraft {
    invoice_line_id: Uuid,
    product_code: String,
    description: String,
    max_qty: String,
    quantity: RwSignal<String>,
    net_total: RwSignal<String>,
}

#[derive(Clone, Copy)]
struct LegacyLineDraft {
    key: u64,
    product_code: RwSignal<String>,
    description: RwSignal<String>,
    unit: RwSignal<String>,
    quantity: RwSignal<String>,
    net_total: RwSignal<String>,
    vat_rate: RwSignal<String>,
    vat_total: RwSignal<String>,
    included_in_turnover: RwSignal<bool>,
}

impl LegacyLineDraft {
    fn new(key: u64) -> Self {
        Self {
            key,
            product_code: RwSignal::new(String::new()),
            description: RwSignal::new(String::new()),
            unit: RwSignal::new("pcs".to_string()),
            quantity: RwSignal::new("1".to_string()),
            net_total: RwSignal::new("0".to_string()),
            vat_rate: RwSignal::new("21".to_string()),
            vat_total: RwSignal::new("0".to_string()),
            included_in_turnover: RwSignal::new(true),
        }
    }
}

fn billing_kind_label(summary: &BillingSummary) -> &'static str {
    if summary.is_legacy {
        "Legacy invoice"
    } else if summary.kind == "invoice" {
        "Invoice"
    } else {
        "Credit note"
    }
}

fn billing_status_badge(status: &str) -> &'static str {
    match status {
        "posted" => "tc-badge tc-badge-success",
        "draft" => "tc-badge",
        _ => "tc-badge",
    }
}

#[component]
pub fn CustomerBillingSection() -> impl IntoView {
    let ctx = expect_context::<AppContext>();

    let docs = RwSignal::new(Vec::<BillingSummary>::new());
    let kind_filter = RwSignal::new(String::new());
    let status_filter = RwSignal::new(String::new());
    let customer_filter = RwSignal::new(Option::<Customer>::None);
    let offset = RwSignal::new(0_i64);
    let loading = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let reload = RwSignal::new(0_u64);
    let fb = Feedback::new();
    let list_guard = RequestGuard::new();
    let detail_guard = RequestGuard::new();

    // Detail modal
    let detail_open = RwSignal::new(false);
    let detail_id = RwSignal::new(Option::<Uuid>::None);
    let detail = RwSignal::new(Option::<BillingDocument>::None);
    let detail_fb = Feedback::new();
    let confirm_discard = RwSignal::new(false);

    // New draft from delivery modal
    let new_open = RwSignal::new(false);
    let picked_delivery = RwSignal::new(Option::<DeliverySummary>::None);
    let loaded_delivery = RwSignal::new(Option::<DeliveryNote>::None);
    let draft_date = RwSignal::new(today_iso());
    let draft_lines = RwSignal::new(Vec::<DeliveryLineDraft>::new());
    let new_fb = Feedback::new();

    // Record a verified shipment conversion for a blocked line
    let conversion_row = RwSignal::new(Option::<DeliveryLineDraft>::None);
    let conversion_qty = RwSignal::new(String::new());
    let conversion_note = RwSignal::new(String::new());
    let conversion_fb = Feedback::new();

    // Credit note modal
    let credit_open = RwSignal::new(false);
    let credit_source = RwSignal::new(Option::<BillingDocument>::None);
    let credit_date = RwSignal::new(today_iso());
    let credit_reason = RwSignal::new(String::new());
    let credit_lines = RwSignal::new(Vec::<CreditLineDraft>::new());
    let credit_fb = Feedback::new();

    // Legacy invoice modal
    let legacy_open = RwSignal::new(false);
    let legacy_customer = RwSignal::new(Option::<Customer>::None);
    let legacy_number = RwSignal::new(String::new());
    let legacy_date = RwSignal::new(today_iso());
    let legacy_currency = RwSignal::new("EUR".to_string());
    let legacy_vat_regime = RwSignal::new("domestic".to_string());
    let legacy_evidence = RwSignal::new(String::new());
    let legacy_next_key = RwSignal::new(1_u64);
    let legacy_lines = RwSignal::new(vec![LegacyLineDraft::new(0)]);
    let legacy_fb = Feedback::new();

    let can_read = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("billing.read"))
        })
    });
    let can_write = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("billing.write"))
        })
    });
    let can_post = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("billing.post"))
        })
    });

    Effect::new(move |_| {
        let _tick = reload.get();
        let k = opt_trimmed(&kind_filter.get());
        let st = opt_trimmed(&status_filter.get());
        let cid = customer_filter.get().map(|c| c.id);
        let off = offset.get();
        if !can_read.get() {
            return;
        }
        let token = list_guard.bump();
        loading.set(true);
        let params = ListCustomerInvoicesParams {
            kind: k,
            status: st,
            customer_id: cid,
            limit: Some(PAGE_LIMIT),
            offset: Some(off),
        };
        spawn_api(
            ctx,
            move |client| async move { client.list_customer_invoices(&params).await },
            move |res| {
                if !list_guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok(items) => docs.set(items),
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let load_detail = Callback::new(move |id: Uuid| {
        detail_id.set(Some(id));
        detail.set(None);
        detail_fb.clear();
        detail_open.set(true);
        busy.set(true);
        let token = detail_guard.bump();
        spawn_api(
            ctx,
            move |client| async move { client.get_customer_invoice(id).await },
            move |res| {
                if !detail_guard.is_current(token) {
                    return;
                }
                set_alive(busy, false);
                match res {
                    Ok(d) => detail.set(Some(d)),
                    Err(err) => {
                        detail_fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let on_post_detail = Callback::new(move |()| {
        let Some(id) = detail_id.get_untracked() else {
            return;
        };
        busy.set(true);
        detail_fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.post_customer_invoice(id).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(updated) => {
                        detail.set(Some(updated));
                        detail_fb.ok("Billing document posted.");
                        reload.update(|n| *n = n.wrapping_add(1));
                    }
                    Err(err) => {
                        detail_fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let on_confirm_discard = Callback::new(move |()| {
        let Some(id) = detail_id.get_untracked() else {
            return;
        };
        busy.set(true);
        detail_fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.delete_customer_invoice(id).await },
            move |res| {
                set_alive(busy, false);
                confirm_discard.set(false);
                match res {
                    Ok(()) => {
                        detail_open.set(false);
                        detail.set(None);
                        fb.ok("Draft billing document discarded.");
                        reload.update(|n| *n = n.wrapping_add(1));
                    }
                    Err(err) => {
                        detail_fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let on_download_pdf = Callback::new(move |()| {
        let Some(doc) = detail.get_untracked() else {
            return;
        };
        let id = doc.document.id;
        let num = doc
            .document
            .number
            .clone()
            .unwrap_or_else(|| "invoice".to_string());
        download_api_pdf(
            ctx,
            detail_fb,
            format!("{num}.pdf"),
            move |client| async move { client.get_customer_invoice_pdf(id).await },
        );
    });

    let open_credit_modal = Callback::new(move |doc: BillingDocument| {
        let rows = doc
            .lines
            .iter()
            .map(|l| {
                let qty = l.creditable_quantity.unwrap_or(l.quantity);
                CreditLineDraft {
                    invoice_line_id: l.id,
                    product_code: l.product_code.clone(),
                    description: l.description.clone(),
                    max_qty: format_decimal_clean(qty),
                    quantity: RwSignal::new(format_decimal_clean(qty)),
                    net_total: RwSignal::new(
                        l.creditable_net_total
                            .map(format_decimal_clean)
                            .unwrap_or_default(),
                    ),
                }
            })
            .collect();
        credit_source.set(Some(doc));
        credit_date.set(today_iso());
        credit_reason.set(String::new());
        credit_lines.set(rows);
        credit_fb.clear();
        detail_open.set(false);
        credit_open.set(true);
    });

    let open_new_modal = Callback::new(move |()| {
        picked_delivery.set(None);
        loaded_delivery.set(None);
        draft_date.set(today_iso());
        draft_lines.set(Vec::new());
        new_fb.clear();
        new_open.set(true);
    });

    // Only the newest pick may fill the draft: an older reply would put another note's lines
    // (and note id) under the delivery the picker shows.
    let pick_guard = RequestGuard::new();
    let on_pick_delivery = Callback::new(move |choice: Option<DeliverySummary>| {
        let token = pick_guard.bump();
        loaded_delivery.set(None);
        draft_lines.set(Vec::new());
        new_fb.clear();
        let Some(summary) = choice else {
            return;
        };
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.get_delivery(summary.id).await },
            move |res| {
                set_alive(busy, false);
                if !pick_guard.is_current(token) {
                    return;
                }
                match res {
                    Ok(note) => {
                        let rows = note
                            .lines
                            .iter()
                            .map(|l| DeliveryLineDraft {
                                delivery_line_id: l.id,
                                order_line_id: l.order_line_id,
                                product_code: l.product_code.clone(),
                                description: l.product_name.clone(),
                                unit: l.unit.clone(),
                                delivered_qty: l.quantity,
                                order_quantity: l.order_quantity,
                                order_unit: l.order_unit.clone(),
                                conversion_verified: l.shipment_conversion_verified,
                                // A blocked line cannot be invoiced: leave it out of the draft.
                                quantity: RwSignal::new(if l.shipment_conversion_verified {
                                    format_decimal_clean(l.quantity)
                                } else {
                                    String::new()
                                }),
                            })
                            .collect();
                        draft_lines.set(rows);
                        loaded_delivery.set(Some(note));
                    }
                    Err(err) => {
                        new_fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let submit_new_draft = move |ev: SubmitEvent| {
        ev.prevent_default();
        new_fb.clear();
        let Some(note) = loaded_delivery.get_untracked() else {
            new_fb.fail("Select a shipped delivery note first.");
            return;
        };
        let doc_date =
            match NaiveDate::parse_from_str(draft_date.get_untracked().trim(), "%Y-%m-%d") {
                Ok(d) => d,
                Err(_) => {
                    new_fb.fail("Document date must use YYYY-MM-DD format.");
                    return;
                }
            };
        let mut lines_in = Vec::new();
        for row in draft_lines.get_untracked() {
            let qty = match parse_decimal(
                &format!("Quantity for {}", row.product_code),
                &row.quantity.get_untracked(),
                Decimal::ZERO,
            ) {
                Ok(q) => q,
                Err(msg) => {
                    new_fb.fail(msg);
                    return;
                }
            };
            if qty > Decimal::ZERO {
                lines_in.push(InvoiceDraftLineInput {
                    delivery_line_id: row.delivery_line_id,
                    quantity: qty,
                });
            }
        }
        if lines_in.is_empty() {
            new_fb.fail("Include at least one line with positive quantity.");
            return;
        }
        let body = InvoiceDraftInput {
            delivery_note_id: note.id,
            document_date: doc_date,
            lines: lines_in,
            request_id: Some(Uuid::new_v4()),
        };
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.create_customer_invoice(&body).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(doc) => {
                        new_open.set(false);
                        let created_id = doc.document.id;
                        detail_id.set(Some(created_id));
                        detail.set(Some(doc));
                        detail_fb.ok("Customer invoice draft created.");
                        detail_open.set(true);
                        reload.update(|n| *n = n.wrapping_add(1));
                    }
                    Err(err) => {
                        new_fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let open_conversion = move |row: DeliveryLineDraft| {
        conversion_qty.set(String::new());
        conversion_note.set(String::new());
        conversion_fb.clear();
        conversion_row.set(Some(row));
    };

    let submit_conversion = move |ev: SubmitEvent| {
        ev.prevent_default();
        conversion_fb.clear();
        let Some(row) = conversion_row.get_untracked() else {
            return;
        };
        let ordered = match parse_decimal(
            "Ordered quantity",
            &conversion_qty.get_untracked(),
            Decimal::ZERO,
        ) {
            Ok(q) if q > Decimal::ZERO => q,
            Ok(_) => {
                conversion_fb.fail("Enter the ordered quantity in the stock unit.");
                return;
            }
            Err(msg) => {
                conversion_fb.fail(msg);
                return;
            }
        };
        let note = conversion_note.get_untracked().trim().to_string();
        if note.is_empty() {
            conversion_fb.fail("Note how the conversion was verified.");
            return;
        }
        let body = ShipmentConversionInput {
            stock_unit: row.unit.clone(),
            ordered_stock_quantity: ordered,
            note,
        };
        let order_line_id = row.order_line_id;
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .record_shipment_conversion(order_line_id, &body)
                    .await
            },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(_) => {
                        conversion_row.set(None);
                        // Reload the note so the line can be invoiced.
                        on_pick_delivery.run(picked_delivery.get_untracked());
                        new_fb.ok("Verified conversion recorded.");
                    }
                    Err(err) => {
                        conversion_fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let submit_credit = move |ev: SubmitEvent| {
        ev.prevent_default();
        credit_fb.clear();
        let Some(src) = credit_source.get_untracked() else {
            return;
        };
        let doc_date =
            match NaiveDate::parse_from_str(credit_date.get_untracked().trim(), "%Y-%m-%d") {
                Ok(d) => d,
                Err(_) => {
                    credit_fb.fail("Credit date must use YYYY-MM-DD format.");
                    return;
                }
            };
        let reason = credit_reason.get_untracked().trim().to_string();
        if reason.is_empty() {
            credit_fb.fail("Credit reason is required.");
            return;
        }
        let mut lines_in = Vec::new();
        for row in credit_lines.get_untracked() {
            let qty = match parse_decimal(
                &format!("Quantity for {}", row.product_code),
                &row.quantity.get_untracked(),
                Decimal::ZERO,
            ) {
                Ok(q) => q,
                Err(msg) => {
                    credit_fb.fail(msg);
                    return;
                }
            };
            if qty <= Decimal::ZERO {
                continue;
            }
            let net_override = match opt_trimmed(&row.net_total.get_untracked()) {
                Some(raw) => match parse_decimal("Credit net total", &raw, Decimal::ZERO) {
                    Ok(v) => Some(v),
                    Err(msg) => {
                        credit_fb.fail(msg);
                        return;
                    }
                },
                None => None,
            };
            lines_in.push(CreditDraftLineInput {
                invoice_line_id: row.invoice_line_id,
                quantity: qty,
                net_total: net_override,
            });
        }
        if lines_in.is_empty() {
            credit_fb.fail("At least one credit line must have positive quantity.");
            return;
        }
        let body = CreditDraftInput {
            invoice_id: src.document.id,
            document_date: doc_date,
            reason,
            lines: lines_in,
            request_id: Some(Uuid::new_v4()),
        };
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.create_customer_credit(&body).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(created) => {
                        credit_open.set(false);
                        detail_id.set(Some(created.document.id));
                        detail.set(Some(created));
                        detail_fb.ok("Credit note draft created.");
                        detail_open.set(true);
                        reload.update(|n| *n = n.wrapping_add(1));
                    }
                    Err(err) => {
                        credit_fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let open_legacy_modal = Callback::new(move |()| {
        legacy_customer.set(None);
        legacy_number.set(String::new());
        legacy_date.set(today_iso());
        legacy_currency.set("EUR".to_string());
        legacy_vat_regime.set("domestic".to_string());
        legacy_evidence.set(String::new());
        let k = legacy_next_key.get_untracked();
        legacy_next_key.set(k + 1);
        legacy_lines.set(vec![LegacyLineDraft::new(k)]);
        legacy_fb.clear();
        legacy_open.set(true);
    });

    let submit_legacy = move |ev: SubmitEvent| {
        ev.prevent_default();
        legacy_fb.clear();
        let Some(cust) = legacy_customer.get_untracked() else {
            legacy_fb.fail("Customer is required.");
            return;
        };
        let number = legacy_number.get_untracked().trim().to_string();
        if number.is_empty() {
            legacy_fb.fail("Original invoice number is required.");
            return;
        }
        let doc_date =
            match NaiveDate::parse_from_str(legacy_date.get_untracked().trim(), "%Y-%m-%d") {
                Ok(d) => d,
                Err(_) => {
                    legacy_fb.fail("Document date must use YYYY-MM-DD format.");
                    return;
                }
            };
        let currency = legacy_currency.get_untracked().trim().to_uppercase();
        if currency.is_empty() {
            legacy_fb.fail("Currency is required.");
            return;
        }
        let evidence = legacy_evidence.get_untracked().trim().to_string();
        if evidence.is_empty() {
            legacy_fb.fail("Evidence reference is required.");
            return;
        }
        let mut parsed_lines = Vec::new();
        for l in legacy_lines.get_untracked() {
            let pcode = l.product_code.get_untracked().trim().to_string();
            let desc = l.description.get_untracked().trim().to_string();
            let unit = l.unit.get_untracked().trim().to_string();
            if pcode.is_empty() || desc.is_empty() || unit.is_empty() {
                legacy_fb.fail("Every line requires product code, description, and unit.");
                return;
            }
            let qty =
                match parse_decimal("Line quantity", &l.quantity.get_untracked(), Decimal::ONE) {
                    Ok(v) if v > Decimal::ZERO => v,
                    Ok(_) => {
                        legacy_fb.fail("Line quantity must be greater than zero.");
                        return;
                    }
                    Err(msg) => {
                        legacy_fb.fail(msg);
                        return;
                    }
                };
            let net_total = match parse_decimal(
                "Line net total",
                &l.net_total.get_untracked(),
                Decimal::ZERO,
            ) {
                Ok(v) => v,
                Err(msg) => {
                    legacy_fb.fail(msg);
                    return;
                }
            };
            let vat_rate =
                match parse_decimal("Line VAT rate", &l.vat_rate.get_untracked(), Decimal::ZERO) {
                    Ok(v) => v,
                    Err(msg) => {
                        legacy_fb.fail(msg);
                        return;
                    }
                };
            let vat_total = match parse_decimal(
                "Line VAT total",
                &l.vat_total.get_untracked(),
                Decimal::ZERO,
            ) {
                Ok(v) => v,
                Err(msg) => {
                    legacy_fb.fail(msg);
                    return;
                }
            };
            parsed_lines.push(LegacyInvoiceLineInput {
                product_code: pcode,
                description: desc,
                unit,
                quantity: qty,
                net_total,
                vat_rate,
                vat_total,
                included_in_turnover: l.included_in_turnover.get_untracked(),
            });
        }
        if parsed_lines.is_empty() {
            legacy_fb.fail("Add at least one invoice line.");
            return;
        }
        let body = LegacyInvoiceInput {
            customer_id: cust.id,
            number,
            document_date: doc_date,
            currency,
            vat_regime: legacy_vat_regime.get_untracked(),
            evidence_reference: evidence,
            lines: parsed_lines,
        };
        busy.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.create_legacy_customer_invoice(&body).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(doc) => {
                        legacy_open.set(false);
                        fb.ok(format!(
                            "Registered legacy invoice {}.",
                            doc.document.number.as_deref().unwrap_or("-")
                        ));
                        reload.update(|n| *n = n.wrapping_add(1));
                    }
                    Err(err) => {
                        legacy_fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let search_customers = api_picker_search(ctx, |client, q| async move {
        let params = if q.trim().is_empty() {
            ListCustomersParams::default().limit(20)
        } else {
            ListCustomersParams::default().q(q).limit(20)
        };
        client.list_customers(&params).await.map(|p| p.items)
    });

    let search_shipped_deliveries = api_picker_search(ctx, |client, q| async move {
        let params = ListDeliveriesParams {
            status: Some("shipped".to_string()),
            q: opt_trimmed(&q),
            limit: Some(20),
            ..Default::default()
        };
        client.list_deliveries(&params).await.map(|p| p.items)
    });

    let confirm_discard_msg = Signal::derive(move || {
        let label = detail
            .get()
            .and_then(|d| d.document.number)
            .unwrap_or_else(|| "this draft".to_string());
        format!("Discard customer billing draft {label}? This cannot be undone.")
    });

    view! {
        <div data-target="customer-billing-section">
            <div class="tc-card tc-mb-md">
                <div class="tc-card-header">
                    <div>
                        <h2 class="tc-page-title" style="font-size: 17px; margin: 0;">"Customer Billing"</h2>
                        <p class="tc-muted tc-m-0 tc-mt-xs">
                            "Customer invoices, credit notes, legacy invoices, posting, and PDF generation."
                        </p>
                    </div>
                    <div class="tc-header-actions">
                        <Show when=move || can_write.get()>
                            <button
                                type="button"
                                class="tc-btn tc-btn-primary"
                                data-target="customer-billing-new-btn"
                                on:click=move |_| open_new_modal.run(())
                            >
                                "+ New customer invoice"
                            </button>
                        </Show>
                        <Show when=move || can_post.get()>
                            <button
                                type="button"
                                class="tc-btn"
                                data-target="customer-billing-legacy-btn"
                                on:click=move |_| open_legacy_modal.run(())
                            >
                                "Register legacy invoice"
                            </button>
                        </Show>
                        <button
                            type="button"
                            class="tc-btn tc-btn-sm"
                            disabled=move || loading.get()
                            on:click=move |_| reload.update(|n| *n = n.wrapping_add(1))
                        >
                            "Refresh"
                        </button>
                    </div>
                </div>

                <div class="tc-toolbar" style="margin-top: var(--space-sm); flex-wrap: wrap;">
                    <select
                        class="tc-input tc-w-auto"
                        data-target="customer-billing-kind-filter"
                        prop:value=move || kind_filter.get()
                        on:change=move |ev| {
                            offset.set(0);
                            kind_filter.set(event_target_value(&ev));
                        }
                    >
                        <option value="">"All types"</option>
                        <option value="invoice">"Invoices"</option>
                        <option value="credit">"Credit notes"</option>
                    </select>
                    <select
                        class="tc-input tc-w-auto"
                        data-target="customer-billing-status-filter"
                        prop:value=move || status_filter.get()
                        on:change=move |ev| {
                            offset.set(0);
                            status_filter.set(event_target_value(&ev));
                        }
                    >
                        <option value="">"All statuses"</option>
                        <option value="draft">"Draft"</option>
                        <option value="posted">"Posted"</option>
                    </select>
                    <div style="min-width: 260px; flex: 1;">
                        <SearchPicker
                            search=search_customers
                            selected=customer_filter
                            display=Callback::new(|c: Customer| format!("{} · {}", c.code, c.name))
                            on_select=Callback::new(move |_| offset.set(0))
                            placeholder="Filter by customer…"
                            target="customer-billing-customer-filter"
                        />
                    </div>
                </div>

                <FeedbackView fb prefix="customer-billing" />
            </div>

            <div class="tc-card">
                <Show
                    when=move || !loading.get()
                    fallback=|| view! { <p class="tc-muted">"Loading customer billing documents…"</p> }
                >
                    <Show
                        when=move || docs.with(|d| !d.is_empty())
                        fallback=|| view! { <p class="tc-muted" data-target="customer-billing-empty">"No customer billing documents found."</p> }
                    >
                        <div class="tc-table-wrap">
                            <table class="tc-table" data-target="customer-billing-table">
                                <thead>
                                    <tr>
                                        <th>"Number"</th>
                                        <th>"Type"</th>
                                        <th>"Customer"</th>
                                        <th>"Date"</th>
                                        <th>"Status"</th>
                                        <th class="tc-text-right">"Net"</th>
                                        <th class="tc-text-right">"VAT"</th>
                                        <th class="tc-text-right">"Gross"</th>
                                        <th></th>
                                    </tr>
                                </thead>
                                <tbody>
                                    <For
                                        each=move || docs.get()
                                        key=|d| d.id
                                        children=move |d| {
                                            let row_id = d.id;
                                            let number = d.number.clone().unwrap_or_else(|| "Draft".to_string());
                                            let kind_label = billing_kind_label(&d);
                                            let badge_cls = billing_status_badge(&d.status);
                                            let status_str = d.status.clone();
                                            let cur = d.currency.clone();
                                            let cur2 = d.currency.clone();
                                            let cur3 = d.currency.clone();
                                            view! {
                                                <tr data-target=format!("customer-billing-row-{row_id}")>
                                                    <td><strong>{number}</strong></td>
                                                    <td>{kind_label}</td>
                                                    <td>{d.customer_name}</td>
                                                    <td>{d.document_date.to_string()}</td>
                                                    <td><span class=badge_cls>{status_str}</span></td>
                                                    <td class="tc-text-right">{format!("{} {cur}", d.net_total)}</td>
                                                    <td class="tc-text-right">{format!("{} {cur2}", d.vat_total)}</td>
                                                    <td class="tc-text-right"><strong>{format!("{} {cur3}", d.gross_total)}</strong></td>
                                                    <td class="tc-text-right">
                                                        <button
                                                            type="button"
                                                            class="tc-btn tc-btn-sm"
                                                            data-target=format!("customer-billing-open-{row_id}")
                                                            on:click=move |_| load_detail.run(row_id)
                                                        >
                                                            "Open"
                                                        </button>
                                                    </td>
                                                </tr>
                                            }
                                        }
                                    />
                                </tbody>
                            </table>
                        </div>
                        <div class="tc-toolbar" style="justify-content: flex-end; margin-top: var(--space-sm);">
                            <button
                                type="button"
                                class="tc-btn tc-btn-sm"
                                disabled=move || offset.get() <= 0 || loading.get()
                                on:click=move |_| offset.update(|o| *o = (*o - PAGE_LIMIT).max(0))
                            >
                                "Previous"
                            </button>
                            <button
                                type="button"
                                class="tc-btn tc-btn-sm"
                                disabled=move || docs.with(|d| (d.len() as i64) < PAGE_LIMIT) || loading.get()
                                on:click=move |_| offset.update(|o| *o += PAGE_LIMIT)
                            >
                                "Next"
                            </button>
                        </div>
                    </Show>
                </Show>
            </div>

            // Detail Modal (always kept outside Show)
            <Modal
                open=Signal::derive(move || detail_open.get())
                title=Signal::derive(move || {
                    detail.get().map_or_else(
                        || "Customer Billing Document".to_string(),
                        |d| format!(
                            "{} · {}",
                            billing_kind_label(&d.document),
                            d.document.number.as_deref().unwrap_or("Draft")
                        ),
                    )
                })
                on_close=Callback::new(move |()| detail_open.set(false))
                target="customer-billing-detail-modal"
                footer=ViewFn::from(move || view! {
                    <div class="tc-header-actions" style="width: 100%; justify-content: flex-end;">
                        <Show when=move || {
                            detail.get().is_some_and(|d| d.document.status == "draft") && can_write.get()
                        }>
                            <button
                                type="button"
                                class="tc-btn tc-btn-danger"
                                disabled=move || busy.get()
                                data-target="customer-billing-discard-btn"
                                on:click=move |_| confirm_discard.set(true)
                            >
                                "Discard draft"
                            </button>
                        </Show>
                        <Show when=move || {
                            detail.get().is_some_and(|d| d.document.status == "draft") && can_post.get()
                        }>
                            <button
                                type="button"
                                class="tc-btn tc-btn-primary"
                                disabled=move || busy.get()
                                data-target="customer-billing-post-btn"
                                on:click=move |_| on_post_detail.run(())
                            >
                                "Post document"
                            </button>
                        </Show>
                        <Show when=move || {
                            detail.get().is_some_and(|d| d.document.status == "posted" && !d.document.is_legacy)
                        }>
                            <button
                                type="button"
                                class="tc-btn"
                                disabled=move || busy.get()
                                data-target="customer-billing-pdf-btn"
                                on:click=move |_| on_download_pdf.run(())
                            >
                                "Download PDF"
                            </button>
                        </Show>
                        <Show when=move || {
                            detail.get().is_some_and(|d| d.document.status == "posted" && d.document.kind == "invoice") && can_write.get()
                        }>
                            <button
                                type="button"
                                class="tc-btn tc-btn-primary"
                                disabled=move || busy.get()
                                data-target="customer-billing-new-credit-btn"
                                on:click=move |_| {
                                    if let Some(d) = detail.get_untracked() {
                                        open_credit_modal.run(d);
                                    }
                                }
                            >
                                "New credit note"
                            </button>
                        </Show>
                        <button
                            type="button"
                            class="tc-btn"
                            on:click=move |_| detail_open.set(false)
                        >
                            "Close"
                        </button>
                    </div>
                })
            >
                <FeedbackView fb=detail_fb prefix="customer-billing-detail" />
                {move || detail.get().map(|d| {
                    let s = d.document.clone();
                    view! {
                        <div>
                            <p style="margin: 0 0 8px;">
                                <strong>{s.customer_name.clone()}</strong>
                                " · Date: " {s.document_date.to_string()}
                                {s.due_date.map(|dd| format!(" · Due: {dd}")).unwrap_or_default()}
                                " · VAT regime: " {d.vat_regime.clone()}
                            </p>
                            {s.source_invoice_number.clone().map(|num| view! {
                                <p class="tc-muted" style="margin: 0 0 6px;">"Original invoice: " {num}</p>
                            })}
                            {d.payment_reference.clone().map(|reference| view! {
                                <p class="tc-muted" style="margin: 0 0 6px;">
                                    "Payment reference: " {reference}
                                </p>
                            })}
                            {d.payment_iban.clone().map(|iban| view! {
                                <p class="tc-muted" style="margin: 0 0 6px;">"Pay to IBAN: " {iban}</p>
                            })}
                            {s.evidence_reference.clone().map(|ev_ref| view! {
                                <p class="tc-muted" style="margin: 0 0 6px;">"Evidence reference: " {ev_ref}</p>
                            })}
                            {(!s.reason.trim().is_empty()).then(|| view! {
                                <p class="tc-muted" style="margin: 0 0 8px;">"Reason: " {s.reason.clone()}</p>
                            })}
                            <div class="tc-table-wrap" style="margin: var(--space-sm) 0;">
                                <table class="tc-table">
                                    <thead>
                                        <tr>
                                            <th>"Product"</th>
                                            <th>"Qty"</th>
                                            <th class="tc-text-right">"Net"</th>
                                            <th class="tc-text-right">"VAT %"</th>
                                            <th class="tc-text-right">"Gross"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {d.lines.into_iter().map(|line| view! {
                                            <tr>
                                                <td>
                                                    <strong>{line.product_code}</strong>
                                                    " · " {line.description}
                                                </td>
                                                <td>{format!("{} {}", line.quantity, line.unit)}</td>
                                                <td class="tc-text-right">{line.net_total.to_string()}</td>
                                                <td class="tc-text-right">{format!("{}%", line.vat_rate)}</td>
                                                <td class="tc-text-right">{format!("{} {}", line.gross_total, s.currency)}</td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </div>
                            <p style="text-align: right; margin: 8px 0 0;">
                                "Net: " {format!("{} {}", s.net_total, s.currency)}
                                " · VAT: " {format!("{} {}", s.vat_total, s.currency)}
                                " · " <strong>{format!("Total: {} {}", s.gross_total, s.currency)}</strong>
                            </p>
                            {d.rebate_progress.map(|rp| view! {
                                <div class="tc-notice tc-mt-sm">
                                    <strong>{format!("Rebate {} progress: ", rp.rate_year)}</strong>
                                    {rp.message}
                                </div>
                            })}
                        </div>
                    }
                })}
            </Modal>

            <ConfirmDialog
                open=Signal::derive(move || confirm_discard.get())
                title=Signal::derive(|| "Discard draft".to_string())
                message=confirm_discard_msg
                confirm_label="Discard"
                destructive=true
                busy=Signal::derive(move || busy.get())
                target="customer-billing-discard-confirm"
                on_confirm=on_confirm_discard
                on_cancel=Callback::new(move |()| confirm_discard.set(false))
            />

            // New Customer Invoice Draft from Delivery Modal
            <Modal
                open=Signal::derive(move || new_open.get())
                title=Signal::derive(|| "New customer invoice from delivery".to_string())
                on_close=Callback::new(move |()| new_open.set(false))
                target="customer-billing-new-modal"
            >
                <FeedbackView fb=new_fb prefix="customer-billing-new" />
                <form class="tc-form" on:submit=submit_new_draft>
                    <SearchPicker
                        search=search_shipped_deliveries
                        selected=picked_delivery
                        display=Callback::new(|d: DeliverySummary| {
                            format!("{} · {} ({})", d.number, d.customer_name, d.order_number)
                        })
                        on_select=on_pick_delivery
                        label="Shipped delivery note"
                        placeholder="Search shipped deliveries…"
                        target="customer-billing-delivery-picker"
                    />
                    <label class="tc-field">
                        <span>"Document date (YYYY-MM-DD)"</span>
                        <input
                            class="tc-input"
                            type="date"
                            prop:value=move || draft_date.get()
                            on:input=move |ev| draft_date.set(event_target_value(&ev))
                        />
                    </label>
                    <Show when=move || loaded_delivery.get().is_some()>
                        <div>
                            <h4 style="margin: var(--space-sm) 0;">"Lines to invoice"</h4>
                            <For
                                each=move || draft_lines.get()
                                key=|row| row.delivery_line_id
                                children=move |row| {
                                    let target = format!("cb-draft-qty-{}", row.delivery_line_id);
                                    let blocked = !row.conversion_verified;
                                    let conversion_target =
                                        format!("cb-draft-conversion-{}", row.delivery_line_id);
                                    let row_for_dialog = row.clone();
                                    view! {
                                        <div class="tc-card" style="margin-bottom: 8px; padding: var(--space-sm);">
                                            <div style="display: flex; justify-content: space-between; align-items: center; gap: 12px;">
                                                <div>
                                                    <strong>{row.product_code}</strong>
                                                    " · " {row.description}
                                                    <div class="tc-muted tc-fs-12">
                                                        {format!("Delivered: {} {}", row.delivered_qty, row.unit)}
                                                    </div>
                                                </div>
                                                <Show
                                                    when=move || !blocked
                                                    fallback=move || {
                                                        let row = row_for_dialog.clone();
                                                        let target = conversion_target.clone();
                                                        view! {
                                                            <div style="display: flex; flex-direction: column; align-items: flex-end; gap: 4px;">
                                                                <span class="tc-badge tc-badge-warning">"Unit conversion not verified"</span>
                                                                <Show when=move || can_post.get()>
                                                                    {
                                                                        let row = row.clone();
                                                                        view! {
                                                                            <button
                                                                                type="button"
                                                                                class="tc-btn"
                                                                                data-target=target.clone()
                                                                                disabled=move || busy.get()
                                                                                on:click=move |_| open_conversion(row.clone())
                                                                            >
                                                                                "Record verified conversion"
                                                                            </button>
                                                                        }
                                                                    }
                                                                </Show>
                                                            </div>
                                                        }
                                                    }
                                                >
                                                    <div style="width: 140px;">
                                                        <DecimalInput
                                                            value=row.quantity
                                                            scale=4
                                                            label="Qty"
                                                            target=target.clone()
                                                        />
                                                    </div>
                                                </Show>
                                            </div>
                                            {blocked.then(|| view! {
                                                <p class="tc-muted" style="font-size: 12px; margin: 4px 0 0;">
                                                    "This line shipped before unit conversions were recorded. It cannot be invoiced until the ordered quantity is recorded in the stock unit."
                                                </p>
                                            })}
                                        </div>
                                    }
                                }
                            />
                        </div>
                    </Show>
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| new_open.set(false)>"Cancel"</button>
                        <button
                            type="submit"
                            class="tc-btn tc-btn-primary"
                            disabled=move || busy.get() || loaded_delivery.get().is_none()
                            data-target="customer-billing-new-submit"
                        >
                            {move || if busy.get() { "Creating…" } else { "Create invoice draft" }}
                        </button>
                    </div>
                </form>
            </Modal>

            // Record Verified Shipment Conversion Modal
            <Modal
                open=Signal::derive(move || conversion_row.get().is_some())
                title=Signal::derive(|| "Record verified conversion".to_string())
                on_close=Callback::new(move |()| conversion_row.set(None))
                target="customer-billing-conversion-modal"
            >
                <FeedbackView fb=conversion_fb prefix="customer-billing-conversion" />
                <form class="tc-form" on:submit=submit_conversion>
                    <p class="tc-muted tc-m-0">
                        {move || conversion_row.get().map(|row| format!(
                            "{} · {}: ordered {} {}, shipped {} {}. State the whole ordered quantity in {}, as verified in a source document. It cannot be changed afterwards.",
                            row.product_code,
                            row.description,
                            format_decimal_clean(row.order_quantity),
                            row.order_unit,
                            format_decimal_clean(row.delivered_qty),
                            row.unit,
                            row.unit,
                        ))}
                    </p>
                    <label class="tc-field">
                        <span>"Stock unit"</span>
                        <input
                            class="tc-input"
                            type="text"
                            readonly=true
                            data-target="customer-billing-conversion-unit"
                            prop:value=move || conversion_row.get().map(|row| row.unit).unwrap_or_default()
                        />
                    </label>
                    <DecimalInput
                        value=conversion_qty
                        scale=4
                        label="Ordered quantity in stock unit"
                        target="customer-billing-conversion-qty"
                        required=true
                    />
                    <label class="tc-field">
                        <span>"Note (how the conversion was verified)"</span>
                        <textarea
                            class="tc-input"
                            required=true
                            rows=3
                            data-target="customer-billing-conversion-note"
                            prop:value=move || conversion_note.get()
                            on:input=move |ev| conversion_note.set(event_target_value(&ev))
                        ></textarea>
                    </label>
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| conversion_row.set(None)>"Cancel"</button>
                        <button
                            type="submit"
                            class="tc-btn tc-btn-primary"
                            disabled=move || busy.get()
                            data-target="customer-billing-conversion-submit"
                        >
                            "Record conversion"
                        </button>
                    </div>
                </form>
            </Modal>

            // New Credit Note Modal
            <Modal
                open=Signal::derive(move || credit_open.get())
                title=Signal::derive(move || {
                    let num = credit_source
                        .get()
                        .and_then(|d| d.document.number)
                        .unwrap_or_default();
                    format!("New credit note for {num}")
                })
                on_close=Callback::new(move |()| credit_open.set(false))
                target="customer-billing-credit-modal"
            >
                <FeedbackView fb=credit_fb prefix="customer-billing-credit" />
                <form class="tc-form" on:submit=submit_credit>
                    <label class="tc-field">
                        <span>"Credit date (YYYY-MM-DD)"</span>
                        <input
                            class="tc-input"
                            type="date"
                            prop:value=move || credit_date.get()
                            on:input=move |ev| credit_date.set(event_target_value(&ev))
                        />
                    </label>
                    <label class="tc-field">
                        <span>"Reason"</span>
                        <input
                            class="tc-input"
                            type="text"
                            required=true
                            data-target="customer-billing-credit-reason"
                            prop:value=move || credit_reason.get()
                            on:input=move |ev| credit_reason.set(event_target_value(&ev))
                        />
                    </label>
                    <For
                        each=move || credit_lines.get()
                        key=|row| row.invoice_line_id
                        children=move |row| {
                            let qty_target = format!("cb-credit-qty-{}", row.invoice_line_id);
                            let net_target = format!("cb-credit-net-{}", row.invoice_line_id);
                            view! {
                                <div class="tc-card" style="margin-bottom: 8px; padding: var(--space-sm);">
                                    <strong>{row.product_code}</strong>
                                    " · " {row.description}
                                    <div class="tc-muted" style="font-size: 12px; margin-bottom: 6px;">
                                        "Max creditable qty: " {row.max_qty}
                                    </div>
                                    <div class="tc-form-row">
                                        <DecimalInput value=row.quantity scale=4 label="Credit qty" target=qty_target />
                                        <DecimalInput value=row.net_total scale=2 label="Net total override (opt)" target=net_target />
                                    </div>
                                </div>
                            }
                        }
                    />
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| credit_open.set(false)>"Cancel"</button>
                        <button
                            type="submit"
                            class="tc-btn tc-btn-primary"
                            disabled=move || busy.get()
                            data-target="customer-billing-credit-submit"
                        >
                            {move || if busy.get() { "Creating…" } else { "Create credit note" }}
                        </button>
                    </div>
                </form>
            </Modal>

            // Register Legacy Customer Invoice Modal
            <Modal
                open=Signal::derive(move || legacy_open.get())
                title=Signal::derive(|| "Register legacy customer invoice".to_string())
                on_close=Callback::new(move |()| legacy_open.set(false))
                target="customer-billing-legacy-modal"
            >
                <FeedbackView fb=legacy_fb prefix="customer-billing-legacy" />
                <form class="tc-form" on:submit=submit_legacy>
                    <SearchPicker
                        search=search_customers
                        selected=legacy_customer
                        display=Callback::new(|c: Customer| format!("{} · {}", c.code, c.name))
                        label="Customer"
                        placeholder="Search customer…"
                        target="customer-billing-legacy-customer"
                    />
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Original invoice number"</span>
                            <input
                                class="tc-input"
                                type="text"
                                required=true
                                data-target="customer-billing-legacy-number"
                                prop:value=move || legacy_number.get()
                                on:input=move |ev| legacy_number.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"Document date"</span>
                            <input
                                class="tc-input"
                                type="date"
                                required=true
                                data-target="customer-billing-legacy-date"
                                prop:value=move || legacy_date.get()
                                on:input=move |ev| legacy_date.set(event_target_value(&ev))
                            />
                        </label>
                    </div>
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Evidence reference"</span>
                            <input
                                class="tc-input"
                                type="text"
                                required=true
                                data-target="customer-billing-legacy-evidence"
                                prop:value=move || legacy_evidence.get()
                                on:input=move |ev| legacy_evidence.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"Currency"</span>
                            <input
                                class="tc-input"
                                type="text"
                                required=true
                                data-target="customer-billing-legacy-currency"
                                prop:value=move || legacy_currency.get()
                                on:input=move |ev| legacy_currency.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"VAT regime"</span>
                            <select
                                class="tc-input"
                                prop:value=move || legacy_vat_regime.get()
                                on:change=move |ev| legacy_vat_regime.set(event_target_value(&ev))
                            >
                                {VAT_REGIMES.iter().map(|(val, lbl)| view! {
                                    <option value=*val>{*lbl}</option>
                                }).collect_view()}
                            </select>
                        </label>
                    </div>

                    <div style="display: flex; justify-content: space-between; align-items: center; margin: var(--space-sm) 0;">
                        <strong>"Lines"</strong>
                        <button
                            type="button"
                            class="tc-btn tc-btn-sm"
                            on:click=move |_| {
                                let k = legacy_next_key.get_untracked();
                                legacy_next_key.set(k + 1);
                                legacy_lines.update(|rows| rows.push(LegacyLineDraft::new(k)));
                            }
                        >
                            "+ Add line"
                        </button>
                    </div>

                    <For
                        each=move || legacy_lines.get()
                        key=|row| row.key
                        children=move |row| {
                            let row_key = row.key;
                            view! {
                                <div class="tc-card" style="margin-bottom: 8px; padding: var(--space-sm);">
                                    <div class="tc-form-row">
                                        <label class="tc-field">
                                            <span>"Product code"</span>
                                            <input
                                                class="tc-input"
                                                type="text"
                                                prop:value=move || row.product_code.get()
                                                on:input=move |ev| row.product_code.set(event_target_value(&ev))
                                            />
                                        </label>
                                        <label class="tc-field">
                                            <span>"Description"</span>
                                            <input
                                                class="tc-input"
                                                type="text"
                                                prop:value=move || row.description.get()
                                                on:input=move |ev| row.description.set(event_target_value(&ev))
                                            />
                                        </label>
                                        <label class="tc-field">
                                            <span>"Unit"</span>
                                            <input
                                                class="tc-input"
                                                type="text"
                                                prop:value=move || row.unit.get()
                                                on:input=move |ev| row.unit.set(event_target_value(&ev))
                                            />
                                        </label>
                                    </div>
                                    <div class="tc-form-row">
                                        <DecimalInput value=row.quantity scale=4 label="Qty" target=format!("cb-leg-qty-{row_key}") />
                                        <DecimalInput value=row.net_total scale=2 label="Net total" target=format!("cb-leg-net-{row_key}") />
                                        <DecimalInput value=row.vat_rate scale=2 label="VAT rate (%)" target=format!("cb-leg-vr-{row_key}") />
                                        <DecimalInput value=row.vat_total scale=2 label="VAT total" target=format!("cb-leg-vt-{row_key}") />
                                    </div>
                                    <div class="tc-between">
                                        <label style="display: flex; gap: 6px; align-items: center;">
                                            <input
                                                type="checkbox"
                                                prop:checked=move || row.included_in_turnover.get()
                                                on:change=move |ev| row.included_in_turnover.set(event_target_checked(&ev))
                                            />
                                            <span>"Include in annual rebate turnover"</span>
                                        </label>
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-sm tc-btn-danger"
                                            disabled=move || legacy_lines.with(|r| r.len() <= 1)
                                            on:click=move |_| legacy_lines.update(|rows| rows.retain(|r| r.key != row_key))
                                        >
                                            "Remove"
                                        </button>
                                    </div>
                                </div>
                            }
                        }
                    />
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| legacy_open.set(false)>"Cancel"</button>
                        <button
                            type="submit"
                            class="tc-btn tc-btn-primary"
                            disabled=move || busy.get()
                            data-target="customer-billing-legacy-submit"
                        >
                            {move || if busy.get() { "Saving…" } else { "Register legacy invoice" }}
                        </button>
                    </div>
                </form>
            </Modal>
        </div>
    }
}
