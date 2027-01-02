//! Customer detail sub-panels: VAT/VIES check, contacts, closures, and product rebates.

use chrono::NaiveDate;
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use tradocraft_api_client::custom_fields::{CustomFieldDefinition, CustomFieldEntity};
use tradocraft_api_client::{
    Closure, ClosureInput, Contact, ContactInput, Customer, CustomerCounts, CustomerRebate,
    ListClosuresParams, ListContactsParams, PhoneInput, RebateInput, VatCheck, VatCheckParams,
};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::custom_fields_section::CustomFieldsSection;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::inputs::parse_decimal_input;
use crate::i18n::{tr, trs};
use crate::pages::opt_trimmed;
use crate::state::AppContext;

/// Splits a comma/semicolon/newline separated list into trimmed non-empty items.
pub fn split_list(raw: &str) -> Vec<String> {
    raw.split([',', ';', '\n'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

/// Parses an optional `YYYY-MM-DD` input; `Err` on non-empty invalid text.
pub fn parse_opt_date(raw: &str) -> Result<Option<NaiveDate>, String> {
    let t = raw.trim();
    if t.is_empty() {
        return Ok(None);
    }
    NaiveDate::parse_from_str(t, "%Y-%m-%d")
        .map(Some)
        .map_err(|_| format!("'{t}' is not a valid date (YYYY-MM-DD)."))
}

/// Builds a [`ContactInput`] from form text.
pub fn build_contact_input(
    first: &str,
    last: &str,
    job_title: &str,
    emails: &str,
    phones: &str,
) -> Result<ContactInput, String> {
    let last = last.trim();
    if last.is_empty() {
        return Err("Last name is required.".into());
    }
    Ok(ContactInput {
        last_name: last.to_string(),
        first_name: opt_trimmed(first),
        job_title: opt_trimmed(job_title),
        emails: split_list(emails),
        phones: split_list(phones)
            .into_iter()
            .map(|number| PhoneInput {
                label: None,
                number,
            })
            .collect(),
        ..ContactInput::default()
    })
}

/// Builds a [`RebateInput`] from form text.
pub fn build_rebate_input(
    scope: &str,
    target_id: &str,
    percent: &str,
    from: &str,
    to: &str,
    notes: &str,
) -> Result<RebateInput, String> {
    let pct = parse_decimal_input(percent).ok_or("Percent must be a number.")?;
    if pct.is_sign_negative() || pct > rust_decimal::Decimal::from(100) {
        return Err("Percent must be between 0 and 100.".into());
    }
    let target = Uuid::parse_str(target_id.trim())
        .map_err(|_| "A valid product or family ID is required.".to_string())?;
    let (valid_from, valid_to) = (parse_opt_date(from)?, parse_opt_date(to)?);
    if let (Some(f), Some(t)) = (valid_from, valid_to)
        && t < f
    {
        return Err("Valid-to must not be before valid-from.".into());
    }
    let is_family = scope == "family";
    Ok(RebateInput {
        scope: scope.to_string(),
        percent: pct,
        product_id: (!is_family).then_some(target),
        family_id: is_family.then_some(target),
        valid_from,
        valid_to,
        notes: opt_trimmed(notes),
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Panel {
    Contacts,
    Closures,
    Rebates,
}

/// Tabbed sub-panels for one customer, rendered below the customer summary.
#[component]
pub fn CustomerSubPanels(customer: Customer) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let cid = customer.id;
    let panel = RwSignal::new(Panel::Contacts);
    let counts = RwSignal::new(Option::<CustomerCounts>::None);
    let counts_nonce = RwSignal::new(0_u64);
    let counts_guard = RequestGuard::new();

    Effect::new(move |_| {
        counts_nonce.get();
        let token = counts_guard.bump();
        spawn_api(
            ctx,
            move |c| async move { c.get_customer_counts(cid).await },
            move |res| {
                if counts_guard.is_current(token)
                    && let Ok(v) = res
                {
                    set_alive(counts, Some(v));
                }
            },
        );
    });
    let bump_counts = move || {
        counts_nonce.try_update(|n| *n = n.wrapping_add(1));
    };

    // VAT / VIES check
    let vat_fb = Feedback::new();
    let vat_result = RwSignal::new(Option::<VatCheck>::None);
    let vat_busy = RwSignal::new(false);
    let vat_number = customer.vat_number.clone();
    let vat_country = customer.country_code.clone();
    let has_vat = vat_number.as_deref().is_some_and(|v| !v.trim().is_empty());
    let on_vat = move |_| {
        let Some(vn) = vat_number.clone().filter(|v| !v.trim().is_empty()) else {
            return;
        };
        if vat_busy.get_untracked() {
            return;
        }
        vat_busy.set(true);
        vat_fb.clear();
        let params = VatCheckParams {
            vat_number: vn,
            country_code: Some(vat_country.clone()),
            exclude_id: Some(cid),
            lookup: Some(true),
        };
        spawn_api(
            ctx,
            move |c| async move { c.check_customer_vat(&params).await },
            move |res| {
                set_alive(vat_busy, false);
                match res {
                    Ok(v) => {
                        set_alive(vat_result, Some(v));
                    }
                    Err(e) => {
                        vat_fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    let tab_btn = move |p: Panel,
                        label: &'static str,
                        target: &'static str,
                        n: Signal<Option<i64>>| {
        let _ = bump_counts; // kept for clarity; panels bump counts_nonce directly
        view! {
            <button
                type="button"
                role="tab"
                data-target=target
                class=move || if panel.get() == p { "tc-segment-btn tc-segment-btn-active" } else { "tc-segment-btn" }
                aria-selected=move || (panel.get() == p).to_string()
                on:click=move |_| panel.set(p)
            >
                {label}
                {move || n.get().map(|n| format!(" ({n})"))}
            </button>
        }
    };
    let n_contacts = Signal::derive(move || counts.get().map(|c| c.contacts));
    let n_closures = Signal::derive(move || counts.get().map(|c| c.closures));
    let n_rebates = Signal::derive(move || counts.get().map(|c| c.product_rebates));

    view! {
        <div data-target="customer-subpanels" class="tc-stack-md">
            <Show when=move || has_vat>
                <div class="tc-card" data-target="customer-vat-check">
                    <div class="tc-toolbar">
                        <button
                            type="button"
                            class="tc-btn tc-btn-sm"
                            data-target="customer-vat-check-btn"
                            disabled=move || vat_busy.get()
                            on:click=on_vat.clone()
                        >
                            {move || if vat_busy.get() { "Checking…" } else { "Check VAT number (VIES)" }}
                        </button>
                    </div>
                    <FeedbackView fb=vat_fb prefix="customer-vat" />
                    {move || vat_result.get().map(|v| view! {
                        <p data-target="customer-vat-result">
                            <span class="tc-badge">{format!("{:?}", v.status)}</span>
                            " "
                            {v.message.clone().unwrap_or_default()}
                            {v.vies.as_ref().map(|l| format!(
                                " · VIES: {:?}{}",
                                l.state,
                                l.name.as_ref().map(|n| format!(" · {n}")).unwrap_or_default()
                            ))}
                            {(!v.duplicates.is_empty()).then(|| format!(" · {} other record(s) use this VAT number", v.duplicates.len()))}
                        </p>
                    })}
                </div>
            </Show>

            <nav class="tc-segments" role="tablist" aria-label="Customer sections" data-target="customer-panel-tabs">
                {tab_btn(Panel::Contacts, "Contacts", "customer-tab-contacts", n_contacts)}
                {tab_btn(Panel::Closures, "Closures", "customer-tab-closures", n_closures)}
                {tab_btn(Panel::Rebates, "Rebates", "customer-tab-rebates", n_rebates)}
            </nav>

            {move || match panel.get() {
                Panel::Contacts => view! { <ContactsPanel customer_id=cid counts_nonce=counts_nonce /> }.into_any(),
                Panel::Closures => view! { <ClosuresPanel customer_id=cid counts_nonce=counts_nonce /> }.into_any(),
                Panel::Rebates => view! { <RebatesPanel customer_id=cid counts_nonce=counts_nonce /> }.into_any(),
            }}
        </div>
    }
}

/// Whether the contacts offer their additional fields, from the contact definitions (`None` when
/// they could not be read). Retired definitions count: a contact can hold values of them, which
/// the section shows read-only, and only loading the values of each contact would tell. When the
/// definitions cannot be read the action stays, so the section can show the error and a Retry.
fn contact_fields_action(defs: Option<&[CustomFieldDefinition]>) -> bool {
    defs.is_none_or(|d| !d.is_empty())
}

#[component]
fn ContactsPanel(customer_id: Uuid, counts_nonce: RwSignal<u64>) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let items = RwSignal::new(Vec::<Contact>::new());
    let load_err = RwSignal::new(Option::<String>::None);
    let loading = RwSignal::new(true);
    let include_inactive = RwSignal::new(false);
    let nonce = RwSignal::new(0_u64);
    let guard = RequestGuard::new();
    let fb = Feedback::new();
    let busy = RwSignal::new(false);
    let (first, last, job, emails, phones) = (
        RwSignal::new(String::new()),
        RwSignal::new(String::new()),
        RwSignal::new(String::new()),
        RwSignal::new(String::new()),
        RwSignal::new(String::new()),
    );
    // The contact whose additional fields are open (ADR 0118), and whether the company defines
    // any for contacts: without, the row action and the section stay away. See
    // `contact_fields_action` for retired fields and a failed read.
    let selected = RwSignal::new(Option::<(Uuid, String)>::None);
    let has_custom_fields = RwSignal::new(false);
    spawn_api(
        ctx,
        |c| async move {
            c.list_custom_field_definitions(Some(CustomFieldEntity::Contact))
                .await
        },
        move |res| {
            set_alive(
                has_custom_fields,
                contact_fields_action(res.as_ref().ok().map(Vec::as_slice)),
            );
        },
    );

    Effect::new(move |_| {
        nonce.get();
        let inactive = include_inactive.get();
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            move |c| async move {
                c.list_customer_contacts(
                    customer_id,
                    &ListContactsParams {
                        include_inactive: inactive,
                    },
                )
                .await
            },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok(v) => {
                        set_alive(items, v);
                        set_alive(load_err, None);
                    }
                    Err(e) => {
                        set_alive(load_err, Some(e.user_message()));
                    }
                }
            },
        );
    });

    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        if busy.get_untracked() {
            return;
        }
        let input = match build_contact_input(
            &first.get_untracked(),
            &last.get_untracked(),
            &job.get_untracked(),
            &emails.get_untracked(),
            &phones.get_untracked(),
        ) {
            Ok(i) => i,
            Err(e) => {
                fb.fail(e);
                return;
            }
        };
        let snap = [
            (first, first.get_untracked()),
            (last, last.get_untracked()),
            (job, job.get_untracked()),
            (emails, emails.get_untracked()),
            (phones, phones.get_untracked()),
        ];
        busy.set(true);
        spawn_api(
            ctx,
            move |c| async move { c.create_customer_contact(customer_id, &input).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(c) => {
                        fb.ok(format!("Added contact {}.", c.full_name));
                        for (s, submitted) in &snap {
                            if s.try_get_untracked().as_deref() == Some(submitted.as_str()) {
                                set_alive(*s, String::new());
                            }
                        }
                        nonce.try_update(|n| *n = n.wrapping_add(1));
                        counts_nonce.try_update(|n| *n = n.wrapping_add(1));
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    view! {
        <div class="tc-card" data-target="customer-contacts">
            <label class="tc-field">
                <input type="checkbox" data-target="customer-contacts-inactive"
                    prop:checked=move || include_inactive.get()
                    on:change=move |ev| include_inactive.set(event_target_checked(&ev)) />
                <span>"Show inactive"</span>
            </label>
            {move || load_err.get().map(|m| view! {
                <div class="tc-alert-error" role="alert" data-target="customer-contacts-load-error">
                    {m}
                    <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| { nonce.try_update(|n| *n = n.wrapping_add(1)); }>"Retry"</button>
                </div>
            })}
            <Show when=move || loading.get()>
                <p class="tc-muted">"Loading contacts…"</p>
            </Show>
            <table class="tc-table" data-target="customer-contacts-table">
                <thead><tr><th>"Name"</th><th>"Job title"</th><th>"Email"</th><th>"Phone"</th><th>"Portal"</th>
                    <Show when=move || has_custom_fields.get()><th>{trs("custom_fields.section", "Additional fields")}</th></Show></tr></thead>
                <tbody>
                    {move || items.get().into_iter().map(|c| view! {
                        <tr>
                            <td>{c.full_name.clone()}{(!c.active).then_some(" (inactive)")}</td>
                            <td>{c.job_title.clone()}</td>
                            <td>{c.emails.iter().map(|e| e.email.clone()).collect::<Vec<_>>().join(", ")}</td>
                            <td>{c.phones.iter().map(|p| p.number.clone()).collect::<Vec<_>>().join(", ")}</td>
                            <td>{if c.portal_access { c.portal_scope.clone() } else { "—".to_string() }}</td>
                            <Show when=move || has_custom_fields.get()>
                                {
                                    let (id, name) = (c.id, c.full_name.clone());
                                    let full_name = c.full_name.clone();
                                    let aria = move || format!("{} {full_name}", tr("custom_fields.open_for", "Additional fields of"));
                                    view! {
                                        <td>
                                            <button type="button" class="tc-btn tc-btn-sm" data-target=format!("contact-custom-fields-{id}")
                                                aria-label=aria
                                                aria-pressed=move || (selected.with(|s| s.as_ref().map(|s| s.0) == Some(id))).to_string()
                                                on:click=move |_| selected.set(Some((id, name.clone())))>
                                                {trs("custom_fields.open", "Open")}
                                            </button>
                                        </td>
                                    }
                                }
                            </Show>
                        </tr>
                    }).collect_view()}
                </tbody>
            </table>
            <Show when=move || !loading.get() && load_err.get().is_none() && items.with(|i| i.is_empty())>
                <p class="tc-muted" data-target="customer-contacts-empty">"No contacts yet."</p>
            </Show>
            <FeedbackView fb prefix="customer-contacts" />
            <CustomFieldsSection
                entity=CustomFieldEntity::Contact
                record_id=Signal::derive(move || selected.with(|s| s.as_ref().map(|s| s.0)))
                subject=Signal::derive(move || selected.with(|s| s.as_ref().map(|s| s.1.clone())))
            />
            <form class="tc-form" data-target="customer-contact-form" on:submit=on_submit>
                <div class="tc-form-row">
                    <label class="tc-field"><span>"First name"</span>
                        <input class="tc-input" data-target="contact-first" prop:value=move || first.get() on:input=move |ev| first.set(event_target_value(&ev)) /></label>
                    <label class="tc-field"><span>"Last name *"</span>
                        <input class="tc-input" data-target="contact-last" prop:value=move || last.get() on:input=move |ev| last.set(event_target_value(&ev)) /></label>
                    <label class="tc-field"><span>"Job title"</span>
                        <input class="tc-input" data-target="contact-job" prop:value=move || job.get() on:input=move |ev| job.set(event_target_value(&ev)) /></label>
                </div>
                <div class="tc-form-row">
                    <label class="tc-field"><span>"Emails (comma separated)"</span>
                        <input class="tc-input" data-target="contact-emails" prop:value=move || emails.get() on:input=move |ev| emails.set(event_target_value(&ev)) /></label>
                    <label class="tc-field"><span>"Phones (comma separated)"</span>
                        <input class="tc-input" data-target="contact-phones" prop:value=move || phones.get() on:input=move |ev| phones.set(event_target_value(&ev)) /></label>
                </div>
                <div class="tc-form-actions">
                    <button type="submit" class="tc-btn tc-btn-primary" data-target="contact-add" disabled=move || busy.get()>"Add contact"</button>
                </div>
            </form>
        </div>
    }
}

#[component]
fn ClosuresPanel(customer_id: Uuid, counts_nonce: RwSignal<u64>) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let items = RwSignal::new(Vec::<Closure>::new());
    let load_err = RwSignal::new(Option::<String>::None);
    let loading = RwSignal::new(true);
    let nonce = RwSignal::new(0_u64);
    let guard = RequestGuard::new();
    let fb = Feedback::new();
    let busy = RwSignal::new(0_u32);
    let (from, to, kind, notes) = (
        RwSignal::new(String::new()),
        RwSignal::new(String::new()),
        RwSignal::new("holiday".to_string()),
        RwSignal::new(String::new()),
    );
    let check_date = RwSignal::new(String::new());
    let check_msg = RwSignal::new(Option::<String>::None);

    Effect::new(move |_| {
        nonce.get();
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            move |c| async move {
                c.list_customer_closures(customer_id, &ListClosuresParams::default())
                    .await
            },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok(v) => {
                        set_alive(items, v);
                        set_alive(load_err, None);
                    }
                    Err(e) => {
                        set_alive(load_err, Some(e.user_message()));
                    }
                }
            },
        );
    });
    let refresh = move || {
        nonce.try_update(|n| *n = n.wrapping_add(1));
        counts_nonce.try_update(|n| *n = n.wrapping_add(1));
    };

    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let (starts, ends) = match (
            parse_opt_date(&from.get_untracked()),
            parse_opt_date(&to.get_untracked()),
        ) {
            (Ok(Some(s)), Ok(e)) => (s, e),
            (Ok(None), _) => {
                fb.fail("Start date is required.");
                return;
            }
            (Err(e), _) | (_, Err(e)) => {
                fb.fail(e);
                return;
            }
        };
        if ends.is_some_and(|e| e < starts) {
            fb.fail("End date must not be before the start date.");
            return;
        }
        let input = ClosureInput {
            starts_on: starts,
            ends_on: ends,
            kind: opt_trimmed(&kind.get_untracked()),
            notes: opt_trimmed(&notes.get_untracked()),
        };
        let snap = [
            (from, from.get_untracked()),
            (to, to.get_untracked()),
            (notes, notes.get_untracked()),
        ];
        busy.update(|b| *b += 1);
        spawn_api(
            ctx,
            move |c| async move { c.create_customer_closure(customer_id, &input).await },
            move |res| {
                busy.try_update(|b| *b = b.saturating_sub(1));
                match res {
                    Ok(_) => {
                        fb.ok("Closure added.");
                        for (s, submitted) in &snap {
                            if s.try_get_untracked().as_deref() == Some(submitted.as_str()) {
                                set_alive(*s, String::new());
                            }
                        }
                        refresh();
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    let check_guard = RequestGuard::new();
    let on_check = move |_| {
        let token = check_guard.bump();
        check_msg.set(None);
        let Ok(Some(date)) = parse_opt_date(&check_date.get_untracked()) else {
            fb.fail("Enter a valid date (YYYY-MM-DD) to check.");
            return;
        };
        spawn_api(
            ctx,
            move |c| async move { c.check_customer_closure(customer_id, date).await },
            move |res| {
                if !check_guard.is_current(token) {
                    return;
                }
                match res {
                    Ok(d) if d.closed => {
                        set_alive(
                            check_msg,
                            Some(format!(
                                "{} falls in a closure; next open day {}.",
                                d.date, d.next_open_day
                            )),
                        );
                    }
                    Ok(d) => {
                        set_alive(
                            check_msg,
                            Some(format!("{} is an open delivery day.", d.date)),
                        );
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    view! {
        <div class="tc-card" data-target="customer-closures">
            {move || load_err.get().map(|m| view! {
                <div class="tc-alert-error" role="alert" data-target="customer-closures-load-error">
                    {m}
                    <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| { nonce.try_update(|n| *n = n.wrapping_add(1)); }>"Retry"</button>
                </div>
            })}
            <Show when=move || loading.get()><p class="tc-muted">"Loading closures…"</p></Show>
            <table class="tc-table" data-target="customer-closures-table">
                <thead><tr><th>"From"</th><th>"To"</th><th>"Kind"</th><th>"Notes"</th><th>"Actions"</th></tr></thead>
                <tbody>
                    {move || items.get().into_iter().map(|c| {
                        let id = c.id;
                        view! {
                            <tr>
                                <td>{c.starts_on.to_string()}</td>
                                <td>{c.ends_on.to_string()}</td>
                                <td>{c.kind.clone()}</td>
                                <td>{c.notes.clone()}</td>
                                <td>
                                    <button type="button" class="tc-btn tc-btn-sm tc-btn-danger"
                                        data-target=format!("closure-delete-{id}")
                                        disabled={move || busy.get() > 0}
                                        on:click=move |_| {
                                            busy.update(|b| *b += 1);
                                            spawn_api(
                                                ctx,
                                                move |cl| async move { cl.delete_customer_closure(customer_id, id).await },
                                                move |res| {
                                                    busy.try_update(|b| *b = b.saturating_sub(1));
                                                    match res {
                                                        Ok(()) => { fb.ok("Closure deleted."); refresh(); }
                                                        Err(e) => { fb.fail(e.user_message()); }
                                                    }
                                                },
                                            );
                                        }
                                    >"Delete"</button>
                                </td>
                            </tr>
                        }
                    }).collect_view()}
                </tbody>
            </table>
            <Show when=move || !loading.get() && load_err.get().is_none() && items.with(|i| i.is_empty())>
                <p class="tc-muted" data-target="customer-closures-empty">"No closures registered."</p>
            </Show>
            <FeedbackView fb prefix="customer-closures" />
            <form class="tc-form" data-target="customer-closure-form" on:submit=on_submit>
                <div class="tc-form-row">
                    <label class="tc-field"><span>"From (YYYY-MM-DD) *"</span>
                        <input class="tc-input" type="date" data-target="closure-from" prop:value=move || from.get() on:input=move |ev| from.set(event_target_value(&ev)) /></label>
                    <label class="tc-field"><span>"To (blank = single day)"</span>
                        <input class="tc-input" type="date" data-target="closure-to" prop:value=move || to.get() on:input=move |ev| to.set(event_target_value(&ev)) /></label>
                    <label class="tc-field"><span>"Kind"</span>
                        <input class="tc-input" data-target="closure-kind" prop:value=move || kind.get() on:input=move |ev| kind.set(event_target_value(&ev)) /></label>
                    <label class="tc-field"><span>"Notes"</span>
                        <input class="tc-input" data-target="closure-notes" prop:value=move || notes.get() on:input=move |ev| notes.set(event_target_value(&ev)) /></label>
                </div>
                <div class="tc-form-actions">
                    <button type="submit" class="tc-btn tc-btn-primary" data-target="closure-add" disabled={move || busy.get() > 0}>"Add closure"</button>
                </div>
            </form>
            <div class="tc-toolbar">
                <label class="tc-field"><span>"Check delivery date"</span>
                    <input class="tc-input" type="date" data-target="closure-check-date" prop:value=move || check_date.get() on:input=move |ev| check_date.set(event_target_value(&ev)) /></label>
                <button type="button" class="tc-btn" data-target="closure-check" on:click=on_check>"Check"</button>
                {move || check_msg.get().map(|m| view! { <span data-target="closure-check-result">{m}</span> })}
            </div>
        </div>
    }
}

#[component]
fn RebatesPanel(customer_id: Uuid, counts_nonce: RwSignal<u64>) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let items = RwSignal::new(Vec::<CustomerRebate>::new());
    let load_err = RwSignal::new(Option::<String>::None);
    let loading = RwSignal::new(true);
    let nonce = RwSignal::new(0_u64);
    let guard = RequestGuard::new();
    let fb = Feedback::new();
    let busy = RwSignal::new(0_u32);
    let (scope, target, pct, from, to, notes) = (
        RwSignal::new("product".to_string()),
        RwSignal::new(String::new()),
        RwSignal::new(String::new()),
        RwSignal::new(String::new()),
        RwSignal::new(String::new()),
        RwSignal::new(String::new()),
    );

    Effect::new(move |_| {
        nonce.get();
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            move |c| async move { c.list_customer_rebates(customer_id).await },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok(v) => {
                        set_alive(items, v);
                        set_alive(load_err, None);
                    }
                    Err(e) => {
                        set_alive(load_err, Some(e.user_message()));
                    }
                }
            },
        );
    });
    let refresh = move || {
        nonce.try_update(|n| *n = n.wrapping_add(1));
        counts_nonce.try_update(|n| *n = n.wrapping_add(1));
    };

    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let input = match build_rebate_input(
            &scope.get_untracked(),
            &target.get_untracked(),
            &pct.get_untracked(),
            &from.get_untracked(),
            &to.get_untracked(),
            &notes.get_untracked(),
        ) {
            Ok(i) => i,
            Err(e) => {
                fb.fail(e);
                return;
            }
        };
        let snap = [
            (target, target.get_untracked()),
            (pct, pct.get_untracked()),
            (from, from.get_untracked()),
            (to, to.get_untracked()),
            (notes, notes.get_untracked()),
        ];
        busy.update(|b| *b += 1);
        spawn_api(
            ctx,
            move |c| async move { c.create_customer_rebate(customer_id, &input).await },
            move |res| {
                busy.try_update(|b| *b = b.saturating_sub(1));
                match res {
                    Ok(_) => {
                        fb.ok("Rebate added.");
                        for (s, submitted) in &snap {
                            if s.try_get_untracked().as_deref() == Some(submitted.as_str()) {
                                set_alive(*s, String::new());
                            }
                        }
                        refresh();
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    view! {
        <div class="tc-card" data-target="customer-rebates">
            {move || load_err.get().map(|m| view! {
                <div class="tc-alert-error" role="alert" data-target="customer-rebates-load-error">
                    {m}
                    <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| { nonce.try_update(|n| *n = n.wrapping_add(1)); }>"Retry"</button>
                </div>
            })}
            <Show when=move || loading.get()><p class="tc-muted">"Loading rebates…"</p></Show>
            <table class="tc-table" data-target="customer-rebates-table">
                <thead><tr><th>"Scope"</th><th>"Target"</th><th>"%"</th><th>"Valid"</th><th>"Notes"</th><th>"Actions"</th></tr></thead>
                <tbody>
                    {move || items.get().into_iter().map(|r| {
                        let id = r.id;
                        let target_label = r.product_code.clone().or(r.family_code.clone()).unwrap_or_default();
                        let valid = format!(
                            "{} → {}",
                            r.valid_from.map(|d| d.to_string()).unwrap_or_else(|| "…".into()),
                            r.valid_to.map(|d| d.to_string()).unwrap_or_else(|| "…".into())
                        );
                        view! {
                            <tr>
                                <td>{r.scope.clone()}</td>
                                <td class="tc-mono">{target_label}</td>
                                <td class="tc-num">{r.percent.to_string()}</td>
                                <td>{valid}</td>
                                <td>{r.notes.clone()}</td>
                                <td>
                                    <button type="button" class="tc-btn tc-btn-sm tc-btn-danger"
                                        data-target=format!("rebate-delete-{id}")
                                        disabled={move || busy.get() > 0}
                                        on:click=move |_| {
                                            busy.update(|b| *b += 1);
                                            spawn_api(
                                                ctx,
                                                move |cl| async move { cl.delete_customer_rebate(customer_id, id).await },
                                                move |res| {
                                                    busy.try_update(|b| *b = b.saturating_sub(1));
                                                    match res {
                                                        Ok(()) => { fb.ok("Rebate deleted."); refresh(); }
                                                        Err(e) => { fb.fail(e.user_message()); }
                                                    }
                                                },
                                            );
                                        }
                                    >"Delete"</button>
                                </td>
                            </tr>
                        }
                    }).collect_view()}
                </tbody>
            </table>
            <Show when=move || !loading.get() && load_err.get().is_none() && items.with(|i| i.is_empty())>
                <p class="tc-muted" data-target="customer-rebates-empty">"No product or family rebates."</p>
            </Show>
            <FeedbackView fb prefix="customer-rebates" />
            <form class="tc-form" data-target="customer-rebate-form" on:submit=on_submit>
                <div class="tc-form-row">
                    <label class="tc-field"><span>"Scope"</span>
                        <select class="tc-select" data-target="rebate-scope"
                            on:change=move |ev| scope.set(event_target_value(&ev))>
                            <option value="product" selected=move || scope.get() == "product">"Product"</option>
                            <option value="family" selected=move || scope.get() == "family">"Product family"</option>
                        </select></label>
                    <label class="tc-field"><span>{move || if scope.get() == "family" { "Family ID *" } else { "Product ID *" }}</span>
                        <input class="tc-input tc-mono" data-target="rebate-target" prop:value=move || target.get() on:input=move |ev| target.set(event_target_value(&ev)) /></label>
                    <label class="tc-field"><span>"Percent *"</span>
                        <input class="tc-input" data-target="rebate-percent" inputmode="decimal" prop:value=move || pct.get() on:input=move |ev| pct.set(event_target_value(&ev)) /></label>
                </div>
                <div class="tc-form-row">
                    <label class="tc-field"><span>"Valid from"</span>
                        <input class="tc-input" type="date" data-target="rebate-from" prop:value=move || from.get() on:input=move |ev| from.set(event_target_value(&ev)) /></label>
                    <label class="tc-field"><span>"Valid to"</span>
                        <input class="tc-input" type="date" data-target="rebate-to" prop:value=move || to.get() on:input=move |ev| to.set(event_target_value(&ev)) /></label>
                    <label class="tc-field"><span>"Notes"</span>
                        <input class="tc-input" data-target="rebate-notes" prop:value=move || notes.get() on:input=move |ev| notes.set(event_target_value(&ev)) /></label>
                </div>
                <div class="tc-form-actions">
                    <button type="submit" class="tc-btn tc-btn-primary" data-target="rebate-add" disabled={move || busy.get() > 0}>"Add rebate"</button>
                </div>
            </form>
            <AnnualRebatePanel customer_id=customer_id />
        </div>
    }
}

#[component]
fn AnnualRebatePanel(customer_id: Uuid) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let schedules = RwSignal::new(Vec::<tradocraft_api_client::RebateSchedule>::new());
    let assignment = RwSignal::new(Option::<String>::None);
    let history = RwSignal::new(Vec::<tradocraft_api_client::RebateHistoricalTotal>::new());
    let review = RwSignal::new(Option::<tradocraft_api_client::RebateRateReview>::None);
    let load_err = RwSignal::new(Option::<String>::None);
    let nonce = RwSignal::new(0_u64);
    let guard = RequestGuard::new();
    let fb = Feedback::new();
    let busy = RwSignal::new(0_u32);

    let sched_in = RwSignal::new(String::new());
    let hist_year = RwSignal::new("2025".to_string());
    let hist_cutoff = RwSignal::new("2025-12-31".to_string());
    let hist_sales = RwSignal::new(String::new());
    let rate_year = RwSignal::new("2026".to_string());
    let rate_sales = RwSignal::new(String::new());
    let rate_proposed = RwSignal::new(String::new());

    let loaded = RwSignal::new(false);
    let review_guard = RequestGuard::new();

    Effect::new(move |_| {
        nonce.get();
        loaded.set(false);
        let token = guard.bump();
        spawn_api(
            ctx,
            move |c| async move {
                let s = c.list_rebate_schedules().await?;
                let a = c.get_customer_rebate_assignment(customer_id).await?;
                let h = c.list_customer_rebate_history(customer_id).await?;
                Ok::<_, tradocraft_api_client::ApiError>((s, a, h))
            },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                match res {
                    Ok((s, a, h)) => {
                        set_alive(schedules, s);
                        set_alive(sched_in, a.schedule_name.clone().unwrap_or_default());
                        set_alive(assignment, a.schedule_name);
                        set_alive(history, h);
                        set_alive(load_err, None);
                        set_alive(loaded, true);
                    }
                    Err(e) => {
                        set_alive(load_err, Some(e.user_message()));
                        set_alive(loaded, false);
                    }
                }
            },
        );
    });

    Effect::new(move |_| {
        nonce.get();
        let yr_raw = rate_year.get();
        review.set(None);
        let token = review_guard.bump();
        let Ok(yr) = yr_raw.trim().parse::<i32>() else {
            return;
        };
        spawn_api(
            ctx,
            move |c| async move { c.get_customer_rebate_rates(customer_id, yr).await },
            move |res| {
                if !review_guard.is_current(token) {
                    return;
                }
                set_alive(review, res.ok());
            },
        );
    });

    view! {
        <div style="margin-top: var(--space-md); padding-top: var(--space-md); border-top: 1px solid var(--outline-variant);" data-target="customer-annual-rebates">
            <h3>"Annual rebate schedule & rate review"</h3>
            {move || load_err.get().map(|m| view! { <div class="tc-alert-error" role="alert">{m}</div> })}
            <FeedbackView fb prefix="customer-annual-rebate" />
            <div class="tc-form-row">
                <label class="tc-field"><span>"Assigned schedule"</span>
                    <select class="tc-select" data-target="annual-rebate-schedule"
                        on:change=move |ev| sched_in.set(event_target_value(&ev))>
                        <option value="">"(None)"</option>
                        {move || schedules.get().into_iter().map(|s| {
                            let n = s.name.clone();
                            view! { <option value=n.clone() selected=move || sched_in.get() == n>{format!("{} ({})", s.name, s.effective_year)}</option> }
                        }).collect_view()}
                    </select></label>
                <div class="tc-form-actions tc-self-end">
                    <button type="button" class="tc-btn tc-btn-sm" data-target="annual-rebate-save-assignment"
                        disabled=move || { !loaded.get() || busy.get() > 0 }
                        on:click=move |_| {
                            let req = tradocraft_api_client::RebateAssignmentInput {
                                schedule_name: opt_trimmed(&sched_in.get_untracked()),
                            };
                            busy.update(|b| *b += 1);
                            spawn_api(
                                ctx,
                                move |c| async move { c.set_customer_rebate_assignment(customer_id, &req).await },
                                move |res| {
                                    busy.try_update(|b| *b = b.saturating_sub(1));
                                    match res {
                                        Ok(a) => {
                                            guard.bump();
                                            set_alive(assignment, a.schedule_name);
                                            fb.ok("Schedule assignment updated.");
                                        }
                                        Err(e) => { fb.fail(e.user_message()); }
                                    }
                                },
                            );
                        }>"Save schedule"</button>
                </div>
                <span class="tc-muted tc-self-end">
                    {move || format!("Current: {}", assignment.get().unwrap_or_else(|| "None".into()))}
                </span>
            </div>

            <div class="tc-form-row tc-mt-sm">
                <label class="tc-field"><span>"History year"</span>
                    <input class="tc-input" data-target="annual-hist-year" prop:value=move || hist_year.get()
                        on:input=move |ev| hist_year.set(event_target_value(&ev)) /></label>
                <label class="tc-field"><span>"Cutoff (YYYY-MM-DD)"</span>
                    <input class="tc-input" type="date" data-target="annual-hist-cutoff" prop:value=move || hist_cutoff.get()
                        on:input=move |ev| hist_cutoff.set(event_target_value(&ev)) /></label>
                <label class="tc-field"><span>"Eligible sales"</span>
                    <input class="tc-input" data-target="annual-hist-sales" prop:value=move || hist_sales.get()
                        on:input=move |ev| hist_sales.set(event_target_value(&ev)) /></label>
                <div class="tc-form-actions tc-self-end">
                    <button type="button" class="tc-btn tc-btn-sm" data-target="annual-hist-save"
                        disabled={move || busy.get() > 0}
                        on:click=move |_| {
                            match (
                                hist_year.get_untracked().trim().parse::<i32>(),
                                parse_opt_date(&hist_cutoff.get_untracked()),
                                parse_decimal_input(&hist_sales.get_untracked()),
                            ) {
                                (Err(_), _, _) => {
                                    fb.fail("Invalid history year.");
                                }
                                (_, Ok(None) | Err(_), _) => {
                                    fb.fail("Valid cutoff date is required.");
                                }
                                (_, _, None) => {
                                    fb.fail("Valid eligible sales amount is required.");
                                }
                                (Ok(year), Ok(Some(cutoff)), Some(eligible_sales)) => {
                                    let req = tradocraft_api_client::RebateHistoricalInput {
                                        year,
                                        cutoff,
                                        eligible_sales,
                                    };
                                    busy.update(|b| *b += 1);
                                    spawn_api(
                                        ctx,
                                        move |c| async move {
                                            c.upsert_customer_rebate_history(customer_id, &req).await
                                        },
                                        move |res| {
                                            busy.try_update(|b| *b = b.saturating_sub(1));
                                            match res {
                                                Ok(_) => {
                                                    fb.ok("Historical total saved.");
                                                    nonce.try_update(|n| *n = n.wrapping_add(1));
                                                }
                                                Err(e) => {
                                                    fb.fail(e.user_message());
                                                }
                                            }
                                        },
                                    );
                                }
                            }
                        }>"Record history"</button>
                </div>
            </div>
            {move || (!history.get().is_empty()).then(|| view! {
                <table class="tc-table tc-mt-xs">
                    <thead><tr><th>"Year"</th><th>"Cutoff"</th><th>"Eligible sales"</th></tr></thead>
                    <tbody>
                        {history.get().into_iter().map(|h| view! {
                            <tr><td>{h.year}</td><td>{h.cutoff.to_string()}</td><td class="tc-num">{h.eligible_sales.to_string()}</td></tr>
                        }).collect_view()}
                    </tbody>
                </table>
            })}

            <div class="tc-form-row tc-mt-sm">
                <label class="tc-field"><span>"Rate year"</span>
                    <input class="tc-input" data-target="annual-rate-year" prop:value=move || rate_year.get()
                        on:input=move |ev| rate_year.set(event_target_value(&ev)) /></label>
                <label class="tc-field"><span>"Eligible sales (optional)"</span>
                    <input class="tc-input" data-target="annual-rate-sales" prop:value=move || rate_sales.get()
                        on:input=move |ev| rate_sales.set(event_target_value(&ev)) /></label>
                <label class="tc-field"><span>"Proposed rate % (optional)"</span>
                    <input class="tc-input" data-target="annual-rate-proposed" prop:value=move || rate_proposed.get()
                        on:input=move |ev| rate_proposed.set(event_target_value(&ev)) /></label>
                <div class="tc-form-actions tc-self-end">
                    <button type="button" class="tc-btn tc-btn-sm tc-btn-primary" data-target="annual-rate-approve"
                        disabled=move || { busy.get() > 0 }
                        on:click=move |_| {
                            let Ok(yr) = rate_year.get_untracked().trim().parse::<i32>() else {
                                fb.fail("Invalid rate year.");
                                return;
                            };
                            let sales_raw = rate_sales.get_untracked();
                            let eligible_sales = if sales_raw.trim().is_empty() {
                                None
                            } else if let Some(v) = parse_decimal_input(&sales_raw) {
                                Some(v)
                            } else {
                                fb.fail("Invalid eligible sales amount.");
                                return;
                            };
                            let prop_raw = rate_proposed.get_untracked();
                            let proposed_rate = if prop_raw.trim().is_empty() {
                                None
                            } else if let Some(v) = parse_decimal_input(&prop_raw) {
                                Some(v)
                            } else {
                                fb.fail("Invalid proposed rate %.");
                                return;
                            };
                            let req = tradocraft_api_client::RebateRateApprovalInput {
                                rate_year: yr,
                                eligible_sales,
                                proposed_rate,
                            };
                            busy.update(|b| *b += 1);
                            spawn_api(
                                ctx,
                                move |c| async move { c.approve_customer_rebate_rate(customer_id, &req).await },
                                move |res| {
                                    busy.try_update(|b| *b = b.saturating_sub(1));
                                    match res {
                                        Ok(r) => {
                                            if rate_year.try_get_untracked().and_then(|s| s.trim().parse::<i32>().ok()) == Some(yr) {
                                                review_guard.bump();
                                                set_alive(review, Some(r));
                                            }
                                            fb.ok("Rate approved.");
                                        }
                                        Err(e) => { fb.fail(e.user_message()); }
                                    }
                                },
                            );
                        }>"Approve rate"</button>
                </div>
            </div>
            {move || review.get().map(|r| view! {
                <p class="tc-muted" data-target="annual-rate-review">
                    {format!(
                        "Year {}: proposed {}% · approved {}% · eligible sales {}",
                        r.rate_year,
                        r.proposed_rate.map(|v| v.to_string()).unwrap_or_else(|| "—".into()),
                        r.approved_rate.map(|v| v.to_string()).unwrap_or_else(|| "—".into()),
                        r.eligible_sales.map(|v| v.to_string()).unwrap_or_else(|| "—".into()),
                    )}
                </p>
            })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contacts_offer_additional_fields_also_when_all_are_retired() {
        use tradocraft_api_client::custom_fields::CustomFieldKind;
        let def = |active| CustomFieldDefinition {
            id: Uuid::nil(),
            entity: CustomFieldEntity::Contact,
            key: "badge".into(),
            labels: Default::default(),
            kind: CustomFieldKind::Text,
            options: Vec::new(),
            sort_order: 0,
            active,
        };
        assert!(!contact_fields_action(Some(&[])));
        assert!(contact_fields_action(Some(&[def(true)])));
        // Stored values of a retired field stay reachable.
        assert!(contact_fields_action(Some(&[def(false)])));
        // A failed read keeps the action, for the error and its Retry.
        assert!(contact_fields_action(None));
    }

    #[test]
    fn splits_lists() {
        assert_eq!(
            split_list("a@x.be, b@x.be;\n c "),
            vec!["a@x.be", "b@x.be", "c"]
        );
        assert!(split_list("  ,; ").is_empty());
    }

    #[test]
    fn contact_input_requires_last_name() {
        assert!(build_contact_input("A", " ", "", "", "").is_err());
        let ok = build_contact_input("", "Peeters", "", "a@x.be", "+32 1").unwrap();
        assert_eq!(ok.emails, vec!["a@x.be"]);
        assert_eq!(ok.phones.len(), 1);
        assert!(ok.first_name.is_none());
    }

    #[test]
    fn rebate_input_validates() {
        let id = "00000000-0000-0000-0000-000000000009";
        assert!(build_rebate_input("product", id, "101", "", "", "").is_err());
        assert!(build_rebate_input("product", "nope", "5", "", "", "").is_err());
        assert!(build_rebate_input("product", id, "5", "2026-02-01", "2026-01-01", "").is_err());
        let fam = build_rebate_input("family", id, "7.5", "", "", "").unwrap();
        assert!(fam.family_id.is_some() && fam.product_id.is_none());
    }
}
