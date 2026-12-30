//! Quotation deep-parity extras: PDF download, reject, revise, repricing comparison,
//! and live pricing preview.

use leptos::prelude::*;
use tradocraft_api_client::sales::{
    PricingPreview, PricingPreviewInput, Quotation, QuotationStatus, RepricingComparison,
    ReviseInput, RevisionPricing,
};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::files::download_api_pdf;
use crate::state::AppContext;

/// Quotation detail actions: PDF, Reject, Revise, and Repricing comparison.
#[component]
pub fn QuotationDetailExtras(
    quotation_id: Uuid,
    number: String,
    status: QuotationStatus,
    on_updated: Callback<Quotation>,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let busy = RwSignal::new(0_u32);
    let pricing_mode = RwSignal::new("current".to_string());
    let repricing = RwSignal::new(Option::<RepricingComparison>::None);
    let repricing_guard = RequestGuard::new();
    let num_pdf = number.clone();

    view! {
        <div class="tc-card" style="padding: var(--space-sm); display: flex; flex-direction: column; gap: var(--space-sm);" data-target="quotation-extras">
            <div class="tc-toolbar tc-wrap">
                <button
                    type="button"
                    class="tc-btn tc-btn-sm"
                    data-target="quotation-pdf"
                    on:click=move |_| {
                        let fname = format!("{num_pdf}.pdf");
                        download_api_pdf(ctx, fb, fname, move |c| async move {
                            c.download_quotation_pdf(quotation_id).await
                        });
                    }
                >
                    "Download PDF"
                </button>

                <button
                    type="button"
                    class="tc-btn tc-btn-sm"
                    data-target="quotation-repricing-btn"
                    disabled={move || busy.get() > 0}
                    on:click=move |_| {
                        let token = repricing_guard.bump();
                        busy.update(|b| *b += 1);
                        spawn_api(
                            ctx,
                            move |c| async move { c.get_quotation_repricing(quotation_id).await },
                            move |res| {
                                busy.try_update(|b| *b = b.saturating_sub(1));
                                if !repricing_guard.is_current(token) {
                                    return;
                                }
                                match res {
                                    Ok(cmp) => {
                                        set_alive(repricing, Some(cmp));
                                    }
                                    Err(e) => {
                                        fb.fail(e.user_message());
                                    }
                                }
                            },
                        );
                    }
                >
                    "Check Repricing"
                </button>

                {(status == QuotationStatus::Sent).then(|| view! {
                    <button
                        type="button"
                        class="tc-btn tc-btn-sm tc-btn-danger"
                        data-target="quotation-reject"
                        disabled={move || busy.get() > 0}
                        on:click=move |_| {
                            busy.update(|b| *b += 1);
                            spawn_api(
                                ctx,
                                move |c| async move { c.reject_quotation(quotation_id).await },
                                move |res| {
                                    busy.try_update(|b| *b = b.saturating_sub(1));
                                    match res {
                                        Ok(q) => {
                                            fb.ok("Quotation marked as rejected.");
                                            on_updated.run(q);
                                        }
                                        Err(e) => {
                                            fb.fail(e.user_message());
                                        }
                                    }
                                },
                            );
                        }
                    >
                        "Reject"
                    </button>
                })}

                {matches!(status, QuotationStatus::Sent | QuotationStatus::Accepted | QuotationStatus::Rejected).then(|| view! {
                    <div class="tc-flex-center-xs">
                        <select
                            class="tc-select"
                            data-target="quotation-revise-pricing"
                            prop:value=move || pricing_mode.get()
                            on:change=move |ev| pricing_mode.set(event_target_value(&ev))
                        >
                            <option value="current">"Current prices"</option>
                            <option value="keep">"Keep prices"</option>
                        </select>
                        <button
                            type="button"
                            class="tc-btn tc-btn-sm"
                            data-target="quotation-revise"
                            disabled={move || busy.get() > 0}
                            on:click=move |_| {
                                let pricing = if pricing_mode.get_untracked() == "keep" {
                                    RevisionPricing::Keep
                                } else {
                                    RevisionPricing::Current
                                };
                                busy.update(|b| *b += 1);
                                spawn_api(
                                    ctx,
                                    move |c| async move {
                                        c.revise_quotation(quotation_id, &ReviseInput { pricing }).await
                                    },
                                    move |res| {
                                        busy.try_update(|b| *b = b.saturating_sub(1));
                                        match res {
                                            Ok(q) => {
                                                fb.ok(format!("Created revision r{}.", q.revision));
                                                on_updated.run(q);
                                            }
                                            Err(e) => {
                                                fb.fail(e.user_message());
                                            }
                                        }
                                    },
                                );
                            }
                        >
                            "Create Revision"
                        </button>
                    </div>
                })}
            </div>

            <FeedbackView fb prefix="quotation-extras" />

            {move || repricing.get().map(|cmp| view! {
                <div class="tc-fs-12" data-target="quotation-repricing-result">
                    <p style="margin: 0 0 var(--space-xs);">
                        {format!(
                            "Price date: {} → {} · Subtotal: {} → {} (diff: {})",
                            cmp.old_price_date, cmp.new_price_date, cmp.old_subtotal, cmp.new_subtotal, cmp.difference
                        )}
                        {cmp.shipping_requote_needed.then_some(" · Shipping requote needed")}
                    </p>
                    <table class="tc-table">
                        <thead>
                            <tr><th>"#"</th><th>"Product"</th><th>"Old"</th><th>"New"</th><th>"Diff"</th></tr>
                        </thead>
                        <tbody>
                            {cmp.lines.into_iter().map(|l| view! {
                                <tr>
                                    <td>{l.position}</td>
                                    <td class="tc-mono">{l.product_code}</td>
                                    <td class="tc-num">{l.old_line_total.to_string()}</td>
                                    <td class="tc-num">{l.new_line_total.to_string()}</td>
                                    <td class="tc-num">{l.difference.to_string()}</td>
                                </tr>
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>
            })}
        </div>
    }
}

/// Live pricing preview trigger & result panel for the quotation line editor.
#[component]
pub fn QuotationPricingPreview(
    build_request: Signal<Result<PricingPreviewInput, String>>,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let busy = RwSignal::new(false);
    let preview = RwSignal::new(Option::<PricingPreview>::None);
    let guard = RequestGuard::new();

    view! {
        <div class="tc-stack-xs" data-target="quotation-pricing-preview">
            <div class="tc-flex-center-xs">
                <button
                    type="button"
                    class="tc-btn tc-btn-sm"
                    data-target="quotation-preview-btn"
                    disabled=move || busy.get()
                    on:click=move |_| {
                        let req = match build_request.get_untracked() {
                            Ok(r) if !r.lines.is_empty() => r,
                            Ok(_) => {
                                fb.fail("Add at least one line to preview pricing.");
                                return;
                            }
                            Err(e) => {
                                fb.fail(e);
                                return;
                            }
                        };
                        fb.clear();
                        let token = guard.bump();
                        busy.set(true);
                        spawn_api(
                            ctx,
                            move |c| async move { c.preview_pricing(&req).await },
                            move |res| {
                                set_alive(busy, false);
                                if !guard.is_current(token) {
                                    return;
                                }
                                match res {
                                    Ok(p) => {
                                        set_alive(preview, Some(p));
                                    }
                                    Err(e) => {
                                        fb.fail(e.user_message());
                                    }
                                }
                            },
                        );
                    }
                >
                    {move || if busy.get() { "Previewing…" } else { "Preview Pricing" }}
                </button>
            </div>
            <FeedbackView fb prefix="quotation-preview" />
            {move || preview.get().map(|p| view! {
                <div class="tc-card" style="padding: var(--space-sm); font-size: 12px;" data-target="quotation-preview-result">
                    <div style="display: flex; justify-content: space-between; margin-bottom: var(--space-xs);">
                        <span>{format!("Zone: {} · Cust disc: {}%", p.price_zone_code, p.customer_discount_percent)}</span>
                        <span>{format!("Subtotal: {} · VAT: {} · Total: {}", p.subtotal, p.vat_total, p.total)}</span>
                    </div>
                    {(!p.warnings.is_empty()).then(|| view! {
                        <ul style="margin: 0; padding-left: 16px; color: var(--warning, #d97706);">
                            {p.warnings.into_iter().map(|w| view! { <li>{w.message}</li> }).collect_view()}
                        </ul>
                    })}
                </div>
            })}
        </div>
    }
}
