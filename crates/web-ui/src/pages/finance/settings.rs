//! Finance 3-way match tolerance settings section (`/finance?tab=settings`, gated on
//! `finance.approve`).

use std::str::FromStr;

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use rust_decimal::Decimal;
use tradocraft_api_client::finance::UpdateFinanceSettingsInput;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::inputs::{format_decimal_clean, DecimalInput};
use crate::state::AppContext;

fn parse_tolerance_pct(label: &str, raw: &str) -> Result<Decimal, String> {
    let trimmed = raw.trim().replace(',', ".");
    if trimmed.is_empty() {
        return Err(format!("{label} is required."));
    }
    let val = Decimal::from_str(&trimmed)
        .map_err(|_| format!("{label} must be a percentage between 0 and 100."))?;
    let hundred = Decimal::from(100);
    if val < Decimal::ZERO || val > hundred {
        return Err(format!("{label} must be between 0% and 100%."));
    }
    Ok(val)
}

#[component]
pub fn FinanceSettingsSection() -> impl IntoView {
    let ctx = expect_context::<AppContext>();

    let qty_tol = RwSignal::new(String::new());
    let price_tol = RwSignal::new(String::new());
    let updated_at_text = RwSignal::new(Option::<String>::None);
    let loading = RwSignal::new(false);
    let saving = RwSignal::new(false);
    let fb = Feedback::new();
    let reload = RwSignal::new(0_u64);
    let guard = RequestGuard::new();

    let can_approve = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("finance.approve"))
        })
    });

    Effect::new(move |_| {
        let _tick = reload.get();
        if !can_approve.get() {
            return;
        }
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            |client| async move { client.get_finance_settings().await },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok(s) => {
                        qty_tol.set(format_decimal_clean(s.quantity_tolerance_pct));
                        price_tol.set(format_decimal_clean(s.price_tolerance_pct));
                        updated_at_text.set(
                            s.updated_at
                                .map(crate::components::chatter::format_timestamp),
                        );
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        fb.clear();
        let q = match parse_tolerance_pct("Quantity tolerance (%)", &qty_tol.get_untracked()) {
            Ok(v) => v,
            Err(msg) => {
                fb.fail(msg);
                return;
            }
        };
        let p = match parse_tolerance_pct("Price tolerance (%)", &price_tol.get_untracked()) {
            Ok(v) => v,
            Err(msg) => {
                fb.fail(msg);
                return;
            }
        };
        saving.set(true);
        let body = UpdateFinanceSettingsInput {
            quantity_tolerance_pct: Some(q),
            price_tolerance_pct: Some(p),
            // Changed only on the Flutter settings screen.
            payments_one_person: None,
        };
        spawn_api(
            ctx,
            move |client| async move { client.update_finance_settings(&body).await },
            move |res| {
                set_alive(saving, false);
                match res {
                    Ok(saved) => {
                        qty_tol.set(format_decimal_clean(saved.quantity_tolerance_pct));
                        price_tol.set(format_decimal_clean(saved.price_tolerance_pct));
                        updated_at_text.set(
                            saved
                                .updated_at
                                .map(crate::components::chatter::format_timestamp),
                        );
                        fb.ok("Saved 3-way match tolerances.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    view! {
        <div class="tc-card" data-target="finance-settings-section">
            <div class="tc-card-header">
                <div>
                    <h2 class="tc-page-title" style="font-size: 17px; margin: 0;">"3-Way Match Tolerances"</h2>
                    <p class="tc-muted tc-m-0 tc-mt-xs">
                        "Maximum allowed quantity and unit-price variance percentages before supplier invoice approval requires an override."
                    </p>
                </div>
                <button
                    type="button"
                    class="tc-btn tc-btn-sm"
                    disabled=move || loading.get() || saving.get()
                    data-target="finance-settings-refresh"
                    on:click=move |_| reload.update(|n| *n = n.wrapping_add(1))
                >
                    "Refresh"
                </button>
            </div>

            <FeedbackView fb prefix="finance-settings" />

            <Show
                when=move || !loading.get()
                fallback=|| view! { <p class="tc-muted">"Loading finance settings…"</p> }
            >
                <form class="tc-form" on:submit=on_submit style="max-width: 460px;">
                    <DecimalInput
                        value=qty_tol
                        scale=2
                        percentage_points=true
                        label="Quantity tolerance (%)"
                        placeholder="0"
                        target="finance-qty-tolerance"
                        disabled=Signal::derive(move || saving.get())
                    />
                    <DecimalInput
                        value=price_tol
                        scale=2
                        percentage_points=true
                        label="Price tolerance (%)"
                        placeholder="0"
                        target="finance-price-tolerance"
                        disabled=Signal::derive(move || saving.get())
                    />
                    {move || updated_at_text.get().map(|ts| view! {
                        <p class="tc-muted" style="font-size: 12px; margin: 0;">
                            "Last updated: " {ts}
                        </p>
                    })}
                    <div class="tc-form-actions tc-mt-sm">
                        <button
                            type="submit"
                            class="tc-btn tc-btn-primary"
                            disabled=move || saving.get() || !can_approve.get()
                            data-target="finance-settings-save"
                        >
                            {move || if saving.get() { "Saving…" } else { "Save tolerances" }}
                        </button>
                    </div>
                </form>
            </Show>
        </div>
    }
}
