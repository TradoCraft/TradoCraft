//! Delivery settings: the closure policy and the GS1 prefix of package labels (`/delivery/settings`, gated on `delivery.admin`).

use leptos::prelude::*;
use leptos_router::components::A;
use tradocraft_api_client::delivery::DeliverySettings;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::shell::app_href;
use crate::state::AppContext;

pub const CLOSURE_POLICIES: &[(&str, &str, &str)] = &[
    (
        "warn",
        "Warn",
        "Planned date is saved when the customer has a closure, and a warning banner is shown.",
    ),
    (
        "override",
        "Override",
        "Requires `delivery.override_closure` and an override reason to save on a customer closure.",
    ),
    (
        "block",
        "Block",
        "Always refuses scheduling a delivery on a day when the customer is closed.",
    ),
];

#[component]
pub fn DeliverySettingsPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();

    let policy = RwSignal::new(Option::<String>::None);
    let prefix = RwSignal::new(String::new());
    let loading = RwSignal::new(false);
    let saving = RwSignal::new(false);
    let fb = Feedback::new();
    let guard = RequestGuard::new();

    let can_admin = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("delivery.admin"))
        })
    });

    Effect::new(move |_| {
        if !can_admin.get() {
            return;
        }
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            |client| async move { client.get_delivery_settings().await },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok(s) => {
                        prefix.set(s.gs1_company_prefix.unwrap_or_default());
                        policy.set(Some(s.closure_policy));
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let save = Callback::new(move |()| {
        let Some(p) = policy.get_untracked() else {
            return;
        };
        // Blank clears it.
        let gs1 = prefix.get_untracked().trim().to_string();
        saving.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .update_delivery_settings(&DeliverySettings {
                        closure_policy: p,
                        gs1_company_prefix: Some(gs1),
                    })
                    .await
            },
            move |res| {
                set_alive(saving, false);
                match res {
                    Ok(saved) => {
                        prefix.set(saved.gs1_company_prefix.unwrap_or_default());
                        policy.set(Some(saved.closure_policy));
                        fb.ok("Saved delivery settings.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    view! {
        <div data-target="delivery-settings-page" class="tc-stack-md">
            <div class="tc-page-header">
                <div>
                    <div class="tc-mb-xs">
                        <A href=app_href("/delivery") attr:class="tc-btn tc-btn-ghost tc-btn-sm" attr:data-target="delivery-settings-back">
                            "← Deliveries"
                        </A>
                    </div>
                    <h1 class="tc-page-title">"Delivery Settings"</h1>
                    <p class="tc-page-subtitle">"Customer closures on planned delivery dates, and the numbers on package labels"</p>
                </div>
            </div>

            <FeedbackView fb=fb prefix="delivery-settings" dismissible=true />

            <Show
                when=move || can_admin.get()
                fallback=move || view! {
                    <div class="tc-card">
                        <p class="tc-m-0 tc-muted">
                            "You need delivery.admin permission to manage delivery settings."
                        </p>
                    </div>
                }
            >
                {move || match policy.get() {
                    None => view! {
                        <div class="tc-card">
                            <p class="tc-m-0 tc-muted">
                                {if loading.get() { "Loading settings..." } else { "Unable to load settings." }}
                            </p>
                        </div>
                    }.into_any(),
                    Some(current) => view! {
                        <div class="tc-card" style="max-width: 640px; display: flex; flex-direction: column; gap: var(--space-md);">
                            <h2 class="tc-m-0 tc-fs-16">"Closure policy"</h2>
                            <div class="tc-stack-sm">
                                {CLOSURE_POLICIES.iter().map(|(val, title, desc)| {
                                    let val_str = (*val).to_string();
                                    let checked = current == *val;
                                    let v = val_str.clone();
                                    view! {
                                        <label
                                            class="tc-checkbox-row"
                                            style="align-items: flex-start; padding: var(--space-sm); border: 1px solid var(--outline-variant); border-radius: var(--radius-sm);"
                                            data-target=format!("closure-policy-{val}")
                                        >
                                            <input
                                                type="radio"
                                                name="closure-policy"
                                                value=val_str
                                                prop:checked=checked
                                                disabled=move || saving.get()
                                                on:change=move |_| policy.set(Some(v.clone()))
                                            />
                                            <div>
                                                <div><strong>{*title}</strong></div>
                                                <div class="tc-muted tc-fs-13">{*desc}</div>
                                            </div>
                                        </label>
                                    }
                                }).collect_view()}
                            </div>
                            <label class="tc-phase-field">
                                <span>"GS1 company prefix (4 to 12 digits)"</span>
                                <input
                                    type="text"
                                    inputmode="numeric"
                                    class="tc-input"
                                    data-target="delivery-gs1-prefix"
                                    disabled=move || saving.get()
                                    prop:value=move || prefix.get()
                                    on:input=move |ev| prefix.set(event_target_value(&ev))
                                />
                                <small class="tc-muted">"The SSCC numbers made for packages start with it. Leave it empty when you have none."</small>
                            </label>
                            <div class="tc-form-actions">
                                <button
                                    type="button"
                                    class="tc-btn tc-btn-primary"
                                    data-target="delivery-settings-save"
                                    disabled=move || saving.get()
                                    on:click=move |_| save.run(())
                                >
                                    {move || if saving.get() { "Saving..." } else { "Save settings" }}
                                </button>
                            </div>
                        </div>
                    }.into_any(),
                }}
            </Show>
        </div>
    }
}
