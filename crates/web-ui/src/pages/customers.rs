use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use rust_decimal::Decimal;
use tradocraft_api_client::custom_fields::CustomFieldEntity;
use uuid::Uuid;

use crate::components::custom_fields_section::CustomFieldsSection;
use crate::i18n::{tr, trs};

use crate::api::{
    ApiClient, ConnectionMode, CreateCustomerRequest, Customer, ListCustomersParams,
    UpdateCustomerRequest, WebApiClient,
};
use crate::pages::{fmt_opt_display, opt_trimmed, parse_decimal, parse_i32, parse_uuid};
use crate::state::AppContext;

const DEFAULT_PRICE_ZONE_ID: &str = "00000000-0000-7000-8000-000000000201";

#[derive(Debug, Clone, PartialEq, Eq)]
struct CustomerTab {
    instance_id: u64,
    edit_generation: u64,
    tab_id: String,
    customer_id: Option<Uuid>,
    version: Option<i64>,
    title: String,
    loading_detail: bool,
    saving: bool,
    dirty: bool,
    error: Option<String>,
    notice: Option<String>,
    code: String,
    name: String,
    vat_number: String,
    vat_regime: String,
    email: String,
    phone: String,
    street: String,
    postal_code: String,
    city: String,
    country_code: String,
    website: String,
    mobile: String,
    fax: String,
    /// On when the delivery address is the main address: the four delivery fields are empty.
    delivery_same: bool,
    delivery_street: String,
    delivery_postal_code: String,
    delivery_city: String,
    delivery_country_code: String,
    blocked: bool,
    blocked_reason: String,
    language: String,
    active: bool,
    price_zone_id: String,
    discount_percent: String,
    payment_terms_days: String,
}

impl CustomerTab {
    fn new_draft(default_zone_id: &str, instance_id: u64) -> Self {
        Self {
            instance_id,
            edit_generation: 0,
            tab_id: "new".to_string(),
            customer_id: None,
            version: None,
            title: "New Customer".to_string(),
            loading_detail: false,
            saving: false,
            dirty: false,
            error: None,
            notice: None,
            code: String::new(),
            name: String::new(),
            vat_number: String::new(),
            vat_regime: String::new(),
            email: String::new(),
            phone: String::new(),
            street: String::new(),
            postal_code: String::new(),
            city: String::new(),
            country_code: "BE".to_string(),
            website: String::new(),
            mobile: String::new(),
            fax: String::new(),
            delivery_same: true,
            delivery_street: String::new(),
            delivery_postal_code: String::new(),
            delivery_city: String::new(),
            delivery_country_code: String::new(),
            blocked: false,
            blocked_reason: String::new(),
            language: "nl".to_string(),
            active: true,
            price_zone_id: default_zone_id.to_string(),
            discount_percent: "0".to_string(),
            payment_terms_days: "30".to_string(),
        }
    }

    fn from_customer(
        c: &Customer,
        loading_detail: bool,
        default_zone_id: &str,
        instance_id: u64,
    ) -> Self {
        Self {
            instance_id,
            edit_generation: 0,
            tab_id: format!("edit:{}", c.id),
            customer_id: Some(c.id),
            version: Some(c.version),
            title: format!("{} · {}", c.code, c.name),
            loading_detail,
            saving: false,
            dirty: false,
            error: None,
            notice: None,
            code: c.code.clone(),
            name: c.name.clone(),
            vat_number: c.vat_number.clone().unwrap_or_default(),
            vat_regime: c.vat_regime.clone(),
            email: c.email.clone().unwrap_or_default(),
            phone: c.phone.clone().unwrap_or_default(),
            street: c.street.clone(),
            postal_code: c.postal_code.clone(),
            city: c.city.clone(),
            country_code: c.country_code.clone(),
            website: c.website.clone(),
            mobile: c.mobile.clone(),
            fax: c.fax.clone(),
            delivery_same: c.delivery_street.trim().is_empty()
                && c.delivery_postal_code.trim().is_empty()
                && c.delivery_city.trim().is_empty()
                && c.delivery_country_code
                    .as_deref()
                    .is_none_or(|v| v.trim().is_empty()),
            delivery_street: c.delivery_street.clone(),
            delivery_postal_code: c.delivery_postal_code.clone(),
            delivery_city: c.delivery_city.clone(),
            delivery_country_code: c.delivery_country_code.clone().unwrap_or_default(),
            blocked: c.blocked,
            blocked_reason: c.blocked_reason.clone(),
            language: c.language.clone(),
            active: c.active,
            price_zone_id: c
                .price_zone_id
                .map(|id| id.to_string())
                .unwrap_or_else(|| default_zone_id.to_string()),
            discount_percent: c
                .discount_percent
                .map(|d| d.to_string())
                .unwrap_or_else(|| "0".to_string()),
            payment_terms_days: fmt_opt_display(c.payment_terms_days.or(Some(30))),
        }
    }

    fn mark_dirty(&mut self) {
        self.dirty = true;
        self.edit_generation += 1;
    }

    fn apply_saved(&mut self, saved: &Customer, notice: Option<String>, default_zone_id: &str) {
        let mut updated = Self::from_customer(saved, false, default_zone_id, self.instance_id);
        updated.notice = notice;
        *self = updated;
    }

    fn apply_saved_preserving_edits(&mut self, saved: &Customer, notice: Option<String>) {
        self.tab_id = format!("edit:{}", saved.id);
        self.customer_id = Some(saved.id);
        self.version = Some(saved.version);
        self.title = format!("{} · {}", self.code, self.name);
        self.loading_detail = false;
        self.saving = false;
        self.dirty = true;
        self.error = None;
        self.notice = notice;
    }

    /// Errors of the new fields, mirroring the server: `(field target, i18n key, English text)`.
    fn field_errors(&self) -> Vec<(&'static str, &'static str, &'static str)> {
        let mut errors = Vec::new();
        let too_long = |v: &str, max: usize| v.trim().chars().count() > max;
        if too_long(&self.website, 200) {
            errors.push((
                "customer-form-website",
                "customers.err.website_long",
                "Website is at most 200 characters.",
            ));
        }
        if too_long(&self.mobile, 50) {
            errors.push((
                "customer-form-mobile",
                "customers.err.mobile_long",
                "Mobile is at most 50 characters.",
            ));
        }
        if too_long(&self.fax, 50) {
            errors.push((
                "customer-form-fax",
                "customers.err.fax_long",
                "Fax is at most 50 characters.",
            ));
        }
        if self.blocked && too_long(&self.blocked_reason, 500) {
            errors.push((
                "customer-form-blocked-reason",
                "customers.err.reason_long",
                "The reason is at most 500 characters.",
            ));
        }
        if !self.delivery_same {
            if too_long(&self.delivery_street, 200) {
                errors.push((
                    "customer-form-delivery-street",
                    "customers.err.delivery_street_long",
                    "Street is at most 200 characters.",
                ));
            }
            if too_long(&self.delivery_postal_code, 30) {
                errors.push((
                    "customer-form-delivery-postal-code",
                    "customers.err.delivery_postal_long",
                    "Postal code is at most 30 characters.",
                ));
            }
            if too_long(&self.delivery_city, 100) {
                errors.push((
                    "customer-form-delivery-city",
                    "customers.err.delivery_city_long",
                    "City is at most 100 characters.",
                ));
            }
            let country = self.delivery_country_code.trim();
            let any_line = !self.delivery_street.trim().is_empty()
                || !self.delivery_postal_code.trim().is_empty()
                || !self.delivery_city.trim().is_empty();
            if any_line && country.is_empty() {
                errors.push((
                    "customer-form-delivery-country-code",
                    "customers.err.delivery_country_required",
                    "A delivery country is required when a delivery address is given.",
                ));
            } else if !country.is_empty()
                && (country.len() != 2 || !country.bytes().all(|b| b.is_ascii_alphabetic()))
            {
                errors.push((
                    "customer-form-delivery-country-code",
                    "customers.err.delivery_country_code",
                    "Delivery country must be a 2-letter ISO code (e.g. BE).",
                ));
            }
        }
        errors
    }

    fn field_error(&self, target: &str) -> Option<(&'static str, &'static str)> {
        self.field_errors()
            .into_iter()
            .find(|(t, _, _)| *t == target)
            .map(|(_, key, english)| (key, english))
    }

    /// A delivery value as sent: empty when the delivery address is the main address.
    fn delivery_line(&self, value: &str) -> String {
        if self.delivery_same {
            String::new()
        } else {
            value.trim().to_string()
        }
    }

    fn to_request(&self) -> Result<CreateCustomerRequest, String> {
        if let Some((key, english)) = self.field_errors().first().map(|(_, k, e)| (*k, *e)) {
            return Err(crate::i18n::tr(key, english));
        }
        let code = self.code.trim();
        let name = self.name.trim();
        if code.is_empty() || name.is_empty() {
            return Err("Code and name are required.".to_string());
        }
        let country_code = self.country_code.trim();
        if country_code.len() != 2 {
            return Err("Country code must be a 2-letter ISO code (e.g. BE).".to_string());
        }
        let language = self.language.trim();
        Ok(UpdateCustomerRequest {
            code: code.to_string(),
            name: name.to_string(),
            vat_number: opt_trimmed(&self.vat_number),
            vat_regime: opt_trimmed(&self.vat_regime),
            email: opt_trimmed(&self.email),
            phone: opt_trimmed(&self.phone),
            street: self.street.trim().to_string(),
            postal_code: self.postal_code.trim().to_string(),
            city: self.city.trim().to_string(),
            country_code: country_code.to_ascii_uppercase(),
            language: if language.is_empty() {
                "nl".to_string()
            } else {
                language.to_ascii_lowercase()
            },
            active: self.active,
            price_zone_id: parse_uuid("Price zone ID", &self.price_zone_id)?,
            discount_percent: parse_decimal("Discount %", &self.discount_percent, Decimal::ZERO)?,
            payment_terms_days: parse_i32("Payment terms (days)", &self.payment_terms_days, 30)?,
            expected_version: self.version,
            // Always sent: an omitted field would keep the stored value, so "same as the main
            // address" and "not blocked" must say so with empty values.
            delivery_street: Some(self.delivery_line(&self.delivery_street)),
            delivery_postal_code: Some(self.delivery_line(&self.delivery_postal_code)),
            delivery_city: Some(self.delivery_line(&self.delivery_city)),
            delivery_country_code: Some(
                self.delivery_line(&self.delivery_country_code)
                    .to_ascii_uppercase(),
            ),
            blocked: Some(self.blocked),
            blocked_reason: Some(if self.blocked {
                self.blocked_reason.trim().to_string()
            } else {
                String::new()
            }),
            website: Some(self.website.trim().to_string()),
            mobile: Some(self.mobile.trim().to_string()),
            fax: Some(self.fax.trim().to_string()),
            // Not on this form: left out, the stored values are kept.
            peppol_id: None,
            invoice_reference: None,
        })
    }
}

fn read_customer_tab<R>(
    tabs: &RwSignal<Vec<CustomerTab>>,
    tab_id: &str,
    f: impl FnOnce(&CustomerTab) -> R,
) -> Option<R> {
    tabs.with(|list| list.iter().find(|t| t.tab_id == tab_id).map(f))
}

fn update_customer_tab(
    tabs: &RwSignal<Vec<CustomerTab>>,
    tab_id: &str,
    f: impl FnOnce(&mut CustomerTab),
) {
    tabs.update(|list| {
        if let Some(tab) = list.iter_mut().find(|t| t.tab_id == tab_id) {
            f(tab);
        }
    });
}

fn update_customer_tab_instance(
    tabs: &RwSignal<Vec<CustomerTab>>,
    tab_id: &str,
    instance_id: u64,
    f: impl FnOnce(&mut CustomerTab),
) {
    tabs.update(|list| {
        if let Some(tab) = list
            .iter_mut()
            .find(|t| t.tab_id == tab_id && t.instance_id == instance_id)
        {
            f(tab);
        }
    });
}

fn close_customer_tab(
    tabs: &RwSignal<Vec<CustomerTab>>,
    active_tab_id: &RwSignal<Option<String>>,
    tab_id: &str,
) {
    let mut next_active = None;
    tabs.update(|list| {
        if let Some(idx) = list.iter().position(|t| t.tab_id == tab_id) {
            list.remove(idx);
            if !list.is_empty() {
                let pick = idx.min(list.len() - 1);
                next_active = Some(list[pick].tab_id.clone());
            }
        }
    });
    if active_tab_id.get_untracked().as_deref() == Some(tab_id) {
        active_tab_id.set(next_active);
    }
}

#[component]
pub fn CustomersPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();

    let search = RwSignal::new(String::new());
    let active_filter = RwSignal::new("all".to_string());
    let blocked_filter = RwSignal::new("all".to_string());
    let group_by = RwSignal::new("none".to_string());
    let country_filter = RwSignal::new(String::new());
    let groups = RwSignal::new(Vec::<tradocraft_api_client::GroupCount>::new());
    let groups_guard = crate::components::async_ops::RequestGuard::new();

    let loading = RwSignal::new(false);
    let error = RwSignal::new(Option::<String>::None);
    let items = RwSignal::new(Vec::<Customer>::new());
    let total = RwSignal::new(0_i64);
    let reload_nonce = RwSignal::new(0_u64);

    let open_tabs = RwSignal::new(Vec::<CustomerTab>::new());
    let active_tab_id = RwSignal::new(Option::<String>::None);
    let fetch_generation = StoredValue::new(0_u64);
    let next_tab_instance_id = StoredValue::new(1_u64);
    let alloc_instance_id = move || {
        next_tab_instance_id
            .try_update_value(|n| {
                let id = *n;
                *n += 1;
                id
            })
            .unwrap_or(0)
    };

    let fetch_customers = move |connection: ConnectionMode, params: ListCustomersParams| {
        let req_gen = fetch_generation
            .try_update_value(|g| {
                *g += 1;
                *g
            })
            .unwrap_or(0);
        loading.set(true);
        error.set(None);
        spawn_local(async move {
            match WebApiClient.list_customers(&connection, &params).await {
                Ok(page) => {
                    if fetch_generation.try_get_value() != Some(req_gen) {
                        return;
                    }
                    items.set(page.items);
                    total.set(page.total);
                    loading.set(false);
                }
                Err(err) => {
                    if fetch_generation.try_get_value() != Some(req_gen) {
                        return;
                    }
                    loading.set(false);
                    error.set(Some(err.user_message()));
                }
            }
        });
    };

    Effect::new(move |_| {
        let _ = reload_nonce.get();
        let active_session = ctx.session.get();
        let q = search.get();
        let af = active_filter.get();
        let bf = blocked_filter.get();

        // Invalidate any in-flight list request whenever session or filters re-run.
        fetch_generation.update_value(|g| *g += 1);

        let Some(session) = active_session else {
            loading.set(false);
            items.set(Vec::new());
            total.set(0);
            error.set(None);
            open_tabs.set(Vec::new());
            active_tab_id.set(None);
            return;
        };

        let active = match af.as_str() {
            "active" => Some(true),
            "inactive" => Some(false),
            _ => None,
        };
        let blocked = match bf.as_str() {
            "blocked" => Some(true),
            "not_blocked" => Some(false),
            _ => None,
        };
        let cc = country_filter.get();
        let params = ListCustomersParams {
            q: (!q.trim().is_empty()).then_some(q.clone()),
            active,
            blocked,
            country_code: (!cc.trim().is_empty()).then_some(cc.clone()),
            limit: Some(50),
            offset: Some(0),
            ..ListCustomersParams::default()
        };
        fetch_customers(session.connection.clone(), params);

        let gb = group_by.get();
        groups.set(Vec::new());
        if gb == "none" {
            groups_guard.bump();
        } else {
            let gtoken = groups_guard.bump();
            let gparams = tradocraft_api_client::CustomerGroupsParams {
                group_by: gb,
                q: (!q.trim().is_empty()).then_some(q),
                active,
                blocked,
                country_code: (!cc.trim().is_empty()).then_some(cc),
            };
            crate::components::async_ops::spawn_api(
                ctx,
                move |c| async move { c.customer_groups(&gparams).await },
                move |res| {
                    if groups_guard.is_current(gtoken)
                        && let Ok(page) = res
                    {
                        crate::components::async_ops::set_alive(groups, page.groups);
                    }
                },
            );
        }
    });

    let is_signed_in = Memo::new(move |_| ctx.session.with(|s| s.is_some()));

    let inferred_default_zone = move || -> String {
        items.with_untracked(|list| {
            list.iter()
                .find_map(|c| c.price_zone_id)
                .map(|id| id.to_string())
                .unwrap_or_else(|| DEFAULT_PRICE_ZONE_ID.to_string())
        })
    };

    let known_zones = Memo::new(move |_| {
        items.with(|list| {
            let mut zones: Vec<(String, String)> = Vec::new();
            for c in list {
                if let Some(zid) = c.price_zone_id {
                    let id_str = zid.to_string();
                    if !zones.iter().any(|(existing, _)| existing == &id_str) {
                        let label = c
                            .price_zone_code
                            .clone()
                            .unwrap_or_else(|| id_str[..8].to_string());
                        zones.push((id_str, label));
                    }
                }
            }
            zones
        })
    });

    let on_create_click = move |_| {
        let default_zone = inferred_default_zone();
        open_tabs.update(|list| {
            if !list.iter().any(|t| t.tab_id == "new") {
                list.push(CustomerTab::new_draft(&default_zone, alloc_instance_id()));
            }
        });
        active_tab_id.set(Some("new".to_string()));
    };

    let open_customer_row = move |customer: Customer| {
        let default_zone = inferred_default_zone();
        let tab_id = format!("edit:{}", customer.id);
        let mut tab_instance_id = open_tabs.with_untracked(|list| {
            list.iter()
                .find(|t| t.tab_id == tab_id)
                .map(|t| t.instance_id)
        });
        if tab_instance_id.is_none() {
            let instance_id = alloc_instance_id();
            open_tabs.update(|list| {
                list.push(CustomerTab::from_customer(
                    &customer,
                    true,
                    &default_zone,
                    instance_id,
                ));
            });
            tab_instance_id = Some(instance_id);
        }
        let Some(tab_instance_id) = tab_instance_id else {
            return;
        };
        active_tab_id.set(Some(tab_id.clone()));

        if let Some(session) = ctx.session.get_untracked() {
            let connection = session.connection;
            let customer_id = customer.id;
            spawn_local(async move {
                match WebApiClient.get_customer(&connection, customer_id).await {
                    Ok(fresh) => {
                        update_customer_tab_instance(&open_tabs, &tab_id, tab_instance_id, |tab| {
                            if !tab.dirty {
                                tab.apply_saved(&fresh, None, &default_zone);
                            } else {
                                // Keep the snapshot version aligned with retained unedited fields.
                                tab.loading_detail = false;
                            }
                        });
                    }
                    Err(err) => {
                        update_customer_tab_instance(&open_tabs, &tab_id, tab_instance_id, |tab| {
                            tab.loading_detail = false;
                            if tab.error.is_none() {
                                tab.error = Some(err.user_message());
                            }
                        });
                    }
                }
            });
        }
    };

    let export_fb = crate::components::feedback::Feedback::new();
    view! {
        <div data-target="customers-page">
            <crate::components::feedback::FeedbackView fb=export_fb prefix="customers-export" />
            <div class="tc-page-header">
                <div>
                    <h1 class="tc-page-title">"Customers"</h1>
                    <p class="tc-page-subtitle" data-target="customers-total">
                        {move || format!("CRM directory ({} total)", total.get())}
                    </p>
                </div>
                <div class="tc-header-actions">
                    <button
                        type="button"
                        data-target="customers-create"
                        class="tc-btn tc-btn-primary"
                        disabled=move || !is_signed_in.get()
                        on:click=on_create_click
                    >
                        "+ New Customer"
                    </button>
                    <button
                        type="button"
                        data-target="customers-export"
                        class="tc-btn"
                        disabled=move || !is_signed_in.get()
                        on:click=move |_| {
                            crate::components::files::download_api_file(
                                ctx,
                                export_fb,
                                "customers.csv".to_string(),
                                "text/csv",
                                move |c| async move {
                                    c.export_customers(&tradocraft_api_client::CustomerExportParams {
                                        format: Some("csv".to_string()),
                                    })
                                    .await
                                },
                            );
                        }
                    >
                        "Export CSV"
                    </button>
                    <A href=crate::components::shell::app_href("/customers/mail-merge") attr:class="tc-btn" attr:data-target="customers-mail-merge-link">
                        "Mail merge"
                    </A>
                    <button
                        type="button"
                        data-target="customers-refresh"
                        class="tc-btn"
                        disabled=move || loading.get() || !is_signed_in.get()
                        on:click=move |_| reload_nonce.update(|n| *n += 1)
                    >
                        {move || if loading.get() { "Loading..." } else { "Refresh" }}
                    </button>
                </div>
            </div>

            <Show
                when=move || is_signed_in.get()
                fallback=|| view! {
                    <div class="tc-card">
                        <p class="tc-m-0 tc-mb-md">
                            "Sign in to load customers from GET /api/v1/customers (or pick Offline Mock on the sign-in screen)."
                        </p>
                        <A href=crate::components::shell::app_href("/login") attr:class="tc-btn tc-btn-primary" attr:data-target="customers-go-login">
                            "Go to sign in"
                        </A>
                    </div>
                }
            >
                <div class=move || {
                    if active_tab_id.get().is_some() {
                        "tc-workspace-split"
                    } else {
                        ""
                    }
                }>
                    <div>
                        <div class="tc-toolbar">
                            <input
                                data-target="customers-search"
                                class="tc-input tc-minw-240"
                                type="search"
                                placeholder="Search code, name, VAT or city..."
                                prop:value=move || search.get()
                                on:input=move |ev| search.set(event_target_value(&ev))
                            />
                            <select
                                data-target="customers-active-filter"
                                class="tc-select"
                                prop:value=move || active_filter.get()
                                on:change=move |ev| active_filter.set(event_target_value(&ev))
                            >
                                <option value="all">"All statuses"</option>
                                <option value="active">"Active only"</option>
                                <option value="inactive">"Inactive only"</option>
                            </select>
                            <select
                                data-target="customers-blocked-filter"
                                class="tc-select"
                                aria-label=move || tr("customers.blocked", "Blocked")
                                prop:value=move || blocked_filter.get()
                                on:change=move |ev| blocked_filter.set(event_target_value(&ev))
                            >
                                <option value="all">{move || tr("customers.blocked_all", "Blocked or not")}</option>
                                <option value="blocked">{move || tr("customers.blocked_only", "Blocked only")}</option>
                                <option value="not_blocked">{move || tr("customers.not_blocked_only", "Not blocked only")}</option>
                            </select>
                            <select
                                data-target="customers-group-by"
                                class="tc-select"
                                prop:value=move || group_by.get()
                                on:change=move |ev| {
                                    let v = event_target_value(&ev);
                                    if v == "none" {
                                        country_filter.set(String::new());
                                    }
                                    group_by.set(v);
                                }
                            >
                                <option value="none">"No grouping"</option>
                                <option value="country_code">"Group by country"</option>
                                <option value="language">"Group by language"</option>
                                <option value="vat_regime">"Group by VAT regime"</option>
                                <option value="blocked">{move || tr("customers.group_blocked", "Group by blocked")}</option>
                            </select>
                            {move || (!country_filter.get().is_empty()).then(|| view! {
                                <button type="button" class="tc-btn tc-btn-sm" data-target="customers-clear-country"
                                    on:click=move |_| country_filter.set(String::new())>
                                    {format!("Country: {} ×", country_filter.get())}
                                </button>
                            })}
                        </div>
                        {move || (!groups.get().is_empty()).then(|| view! {
                            <div class="tc-toolbar tc-wrap" data-target="customers-groups">
                                {groups.get().into_iter().map(|g| {
                                    let val = g.value.clone();
                                    let label = format!("{} ({})", g.value, g.count);
                                    if group_by.get_untracked() == "country_code" {
                                        view! {
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-sm"
                                                on:click=move |_| country_filter.set(val.clone())
                                            >
                                                {label}
                                            </button>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <span class="tc-badge">{label}</span>
                                        }.into_any()
                                    }
                                }).collect_view()}
                            </div>
                        })}

                        {move || error.get().map(|msg| view! {
                            <div class="tc-alert-error tc-mb-md" role="alert" data-target="customers-error">
                                {msg}
                            </div>
                        })}

                        <div class="tc-table-wrap">
                            <table class="tc-table" data-target="customers-table">
                                <thead>
                                    <tr>
                                        <th>"Code"</th>
                                        <th>"Name"</th>
                                        <th>"VAT"</th>
                                        <th>"City"</th>
                                        <th>"Country"</th>
                                        <th>"Zone"</th>
                                        <th>"Status"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    <Show
                                        when=move || !items.with(Vec::is_empty)
                                        fallback=move || view! {
                                            <tr>
                                                <td colspan="7" class="tc-empty">
                                                    {move || if loading.get() {
                                                        "Loading customers..."
                                                    } else {
                                                        "No customers match the current filter."
                                                    }}
                                                </td>
                                            </tr>
                                        }
                                    >
                                        <For
                                            each=move || items.get()
                                            key=|c| (c.id, c.version, c.code.clone(), c.name.clone(), c.active, c.blocked)
                                            children=move |customer| {
                                                let open_customer = customer.clone();
                                                let open_customer_btn = customer.clone();
                                                let row_tab_id = format!("edit:{}", customer.id);
                                                let row_target = format!("customer-row-{}", customer.code);
                                                let aria_label = format!("Open customer {}", customer.code);
                                                view! {
                                                    <tr
                                                        class=move || {
                                                            if active_tab_id.get().as_deref() == Some(row_tab_id.as_str()) {
                                                                "tc-row-clickable tc-row-selected"
                                                            } else {
                                                                "tc-row-clickable"
                                                            }
                                                        }
                                                        data-target=row_target
                                                        title="Open customer detail & edit form"
                                                        on:click=move |_| open_customer_row(open_customer.clone())
                                                    >
                                                        <td class="tc-mono">
                                                            <button
                                                                type="button"
                                                                class="tc-inline-tab-btn"
                                                                style="text-align: left;"
                                                                aria-label=aria_label
                                                                on:click=move |ev| {
                                                                    ev.stop_propagation();
                                                                    open_customer_row(open_customer_btn.clone());
                                                                }
                                                            >
                                                                {customer.code}
                                                            </button>
                                                        </td>
                                                        <td>{customer.name}</td>
                                                        <td class="tc-mono">{customer.vat_number.unwrap_or_else(|| "—".to_string())}</td>
                                                        <td>{customer.city}</td>
                                                        <td>{customer.country_code}</td>
                                                        <td class="tc-mono">{customer.price_zone_code.unwrap_or_else(|| "—".to_string())}</td>
                                                        <td>
                                                            {if customer.active {
                                                                view! { <span class="tc-badge tc-badge-success">"Active"</span> }.into_any()
                                                            } else {
                                                                view! { <span class="tc-badge">"Inactive"</span> }.into_any()
                                                            }}
                                                            {blocked_badge(customer.blocked, &customer.blocked_reason)}
                                                        </td>
                                                    </tr>
                                                }
                                            }
                                        />
                                    </Show>
                                </tbody>
                            </table>
                        </div>
                    </div>

                    {move || active_tab_id.get().map(move |current_tab_id| {
                        let tab_id_for_submit = current_tab_id.clone();
                        let tab_id_for_cancel = current_tab_id.clone();
                        let tab_id_for_header = current_tab_id.clone();
                        let tab_id_for_badge = current_tab_id.clone();
                        let tab_id_for_error = current_tab_id.clone();
                        let tab_id_for_notice = current_tab_id.clone();
                        let tab_id_for_saving = current_tab_id.clone();
                        let tab_id_for_zones = StoredValue::new(current_tab_id.clone());
                        let tab_id_for_zone_input = current_tab_id.clone();
                        let tab_id_for_active = current_tab_id.clone();
                        let tab_id_for_delivery = current_tab_id.clone();
                        let tab_id_for_blocked = current_tab_id.clone();
                        let tab_id_for_delivery_fields = current_tab_id.clone();
                        let tab_id_for_blocked_fields = current_tab_id.clone();
                        let tab_id_for_custom_fields = current_tab_id.clone();

                        let on_submit = move |ev: SubmitEvent| {
                            ev.prevent_default();
                            let Some(session) = ctx.session.get_untracked() else {
                                return;
                            };
                            let Some(snapshot) = read_customer_tab(&open_tabs, &tab_id_for_submit, Clone::clone) else {
                                return;
                            };
                            if snapshot.saving {
                                return;
                            }
                            let req = match snapshot.to_request() {
                                Ok(req) => req,
                                Err(msg) => {
                                    update_customer_tab(&open_tabs, &tab_id_for_submit, |tab| {
                                        tab.error = Some(msg);
                                        tab.notice = None;
                                    });
                                    return;
                                }
                            };

                            update_customer_tab(&open_tabs, &tab_id_for_submit, |tab| {
                                tab.saving = true;
                                tab.error = None;
                                tab.notice = None;
                            });

                            let current_id = tab_id_for_submit.clone();
                            let tab_instance_id = snapshot.instance_id;
                            let snapshot_edit_gen = snapshot.edit_generation;
                            let connection = session.connection;
                            let customer_id = snapshot.customer_id;
                            let default_zone = inferred_default_zone();
                            spawn_local(async move {
                                let res = match customer_id {
                                    Some(id) => WebApiClient.update_customer(&connection, id, &req).await,
                                    None => WebApiClient.create_customer(&connection, &req).await,
                                };
                                match res {
                                    Ok(saved) => {
                                        let next_id = format!("edit:{}", saved.id);
                                        let mut updated_matching_tab = false;
                                        open_tabs.update(|list| {
                                            let has_match = list.iter().any(|t| {
                                                t.tab_id == current_id && t.instance_id == tab_instance_id
                                            });
                                            if !has_match {
                                                return;
                                            }
                                            if current_id != next_id {
                                                list.retain(|t| t.tab_id != next_id);
                                            }
                                            if let Some(tab) = list.iter_mut().find(|t| {
                                                t.tab_id == current_id && t.instance_id == tab_instance_id
                                            }) {
                                                if tab.edit_generation == snapshot_edit_gen {
                                                    tab.apply_saved(
                                                        &saved,
                                                        Some("Saved".to_string()),
                                                        &default_zone,
                                                    );
                                                } else {
                                                    tab.apply_saved_preserving_edits(
                                                        &saved,
                                                        Some("Saved".to_string()),
                                                    );
                                                }
                                                updated_matching_tab = true;
                                            }
                                        });
                                        if updated_matching_tab
                                            && active_tab_id.get_untracked().as_deref()
                                                == Some(current_id.as_str())
                                        {
                                            active_tab_id.set(Some(next_id));
                                        }
                                        reload_nonce.update(|n| *n += 1);
                                    }
                                    Err(err) => {
                                        update_customer_tab_instance(
                                            &open_tabs,
                                            &current_id,
                                            tab_instance_id,
                                            |tab| {
                                                tab.saving = false;
                                                tab.error = Some(err.user_message());
                                            },
                                        );
                                    }
                                }
                            });
                        };

                        view! {
                            <aside class="tc-card tc-detail-drawer" data-target="customer-detail-drawer">
                                <div class="tc-inline-tabs" data-target="customer-detail-tabs">
                                    <For
                                        each=move || open_tabs.get()
                                        key=|t| (t.tab_id.clone(), t.title.clone())
                                        children=move |tab| {
                                            let select_id = tab.tab_id.clone();
                                            let active_check_id = tab.tab_id.clone();
                                            let close_id = tab.tab_id.clone();
                                            view! {
                                                <div class=move || {
                                                    if active_tab_id.get().as_deref() == Some(active_check_id.as_str()) {
                                                        "tc-inline-tab tc-inline-tab-active"
                                                    } else {
                                                        "tc-inline-tab"
                                                    }
                                                }>
                                                    <button
                                                        type="button"
                                                        class="tc-inline-tab-btn"
                                                        on:click=move |_| active_tab_id.set(Some(select_id.clone()))
                                                    >
                                                        {tab.title}
                                                    </button>
                                                    <button
                                                        type="button"
                                                        class="tc-tab-close"
                                                        aria-label="Close tab"
                                                        on:click=move |_| close_customer_tab(&open_tabs, &active_tab_id, &close_id)
                                                    >
                                                        "×"
                                                    </button>
                                                </div>
                                            }
                                        }
                                    />
                                </div>

                                <div class="tc-page-header tc-mb-0">
                                    <div>
                                        {
                                            let tid = tab_id_for_blocked.clone();
                                            move || read_customer_tab(&open_tabs, &tid, |t| (t.blocked, t.blocked_reason.clone()))
                                                .and_then(|(b, r)| blocked_badge(b, &r))
                                        }
                                        <h2 class="tc-page-title tc-fs-16">
                                            {
                                                let tab_id_title = tab_id_for_header.clone();
                                                move || {
                                                    read_customer_tab(&open_tabs, &tab_id_title, |t| t.title.clone())
                                                        .unwrap_or_else(|| "Customer".to_string())
                                                }
                                            }
                                        </h2>
                                        <p class="tc-page-subtitle tc-mono">
                                            {move || {
                                                read_customer_tab(&open_tabs, &tab_id_for_badge, |t| {
                                                    match (t.customer_id, t.version) {
                                                        (Some(id), Some(v)) if t.loading_detail => format!("{id} · v{v} (loading...)"),
                                                        (Some(id), Some(v)) => format!("{id} · v{v}"),
                                                        (Some(id), None) => id.to_string(),
                                                        (None, _) => "POST /api/v1/customers".to_string(),
                                                    }
                                                })
                                                .unwrap_or_default()
                                            }}
                                        </p>
                                    </div>
                                    {
                                        let tab_id_open = tab_id_for_header.clone();
                                        move || {
                                            read_customer_tab(&open_tabs, &tab_id_open, |t| {
                                                t.customer_id.map(|cid| (cid, t.title.clone(), t.code.clone()))
                                            })
                                            .flatten()
                                            .map(|(cid, title, subtitle)| view! {
                                                <button
                                                    type="button"
                                                    class="tc-btn tc-btn-sm"
                                                    data-target="open-workspace-tab"
                                                    on:click=move |_| {
                                                        ctx.open_tab(crate::state::WorkspaceTab {
                                                            id: crate::pages::record_detail::DetailKind::Customer.tab_id(cid),
                                                            title: title.clone(),
                                                            route: crate::pages::record_detail::DetailKind::Customer.route(cid),
                                                            subtitle: subtitle.clone(),
                                                        });
                                                    }
                                                >
                                                    "Open tab"
                                                </button>
                                            })
                                        }
                                    }
                                </div>

                                {move || {
                                    read_customer_tab(&open_tabs, &tab_id_for_error, |t| t.error.clone())
                                        .flatten()
                                        .map(|msg| view! {
                                            <div class="tc-alert-error" role="alert" data-target="customer-form-error">
                                                {msg}
                                            </div>
                                        })
                                }}

                                {move || {
                                    read_customer_tab(&open_tabs, &tab_id_for_notice, |t| t.notice.clone())
                                        .flatten()
                                        .map(|msg| view! {
                                            <div class="tc-alert-success" role="status" data-target="customer-form-notice">
                                                {msg}
                                            </div>
                                        })
                                }}

                                <form data-target="customer-form" on:submit=on_submit class="tc-stack-md">
                                    <div class="tc-form-grid">
                                        {customer_text_field(&open_tabs, &current_tab_id, "Code *", "customer-form-code", "C0001", false, |t| t.code.clone(), |t, v| t.code = v)}
                                        {customer_text_field(&open_tabs, &current_tab_id, "Country *", "customer-form-country-code", "BE", false, |t| t.country_code.clone(), |t, v| t.country_code = v)}
                                        {customer_text_field(&open_tabs, &current_tab_id, "Name *", "customer-form-name", "Customer BV", true, |t| t.name.clone(), |t, v| t.name = v)}
                                        {customer_text_field(&open_tabs, &current_tab_id, "VAT number", "customer-form-vat-number", "BE0412345678", false, |t| t.vat_number.clone(), |t, v| t.vat_number = v)}

                                        {customer_select_field(
                                            &open_tabs,
                                            &current_tab_id,
                                            "VAT regime",
                                            "customer-form-vat-regime",
                                            &[
                                                ("", "Auto-derive"),
                                                ("domestic", "Domestic"),
                                                ("domestic_reverse_charge", "Domestic reverse charge"),
                                                ("intra_eu", "Intra-EU"),
                                                ("outside_eu", "Outside EU"),
                                            ],
                                            |t| t.vat_regime.clone(),
                                            |t, val| t.vat_regime = val,
                                        )}

                                        {customer_text_field(&open_tabs, &current_tab_id, "Email", "customer-form-email", "orders@example.com", false, |t| t.email.clone(), |t, v| t.email = v)}
                                        {customer_text_field(&open_tabs, &current_tab_id, "Phone", "customer-form-phone", "+32 3 555 01 00", false, |t| t.phone.clone(), |t, v| t.phone = v)}
                                        {customer_text_field(&open_tabs, &current_tab_id, trs("customers.mobile", "Mobile"), "customer-form-mobile", "+32 470 00 00 00", false, |t| t.mobile.clone(), |t, v| t.mobile = v)}
                                        {customer_text_field(&open_tabs, &current_tab_id, trs("customers.fax", "Fax"), "customer-form-fax", "+32 3 555 01 01", false, |t| t.fax.clone(), |t, v| t.fax = v)}
                                        {customer_text_field(&open_tabs, &current_tab_id, trs("customers.website", "Website"), "customer-form-website", "www.example.com", false, |t| t.website.clone(), |t, v| t.website = v)}
                                        {customer_text_field(&open_tabs, &current_tab_id, "Street", "customer-form-street", "Meir 10", true, |t| t.street.clone(), |t, v| t.street = v)}
                                        {customer_text_field(&open_tabs, &current_tab_id, "Postal code", "customer-form-postal-code", "2000", false, |t| t.postal_code.clone(), |t, v| t.postal_code = v)}
                                        {customer_text_field(&open_tabs, &current_tab_id, "City", "customer-form-city", "Antwerpen", false, |t| t.city.clone(), |t, v| t.city = v)}

                                        {customer_select_field(
                                            &open_tabs,
                                            &current_tab_id,
                                            "Language",
                                            "customer-form-language",
                                            &[
                                                ("nl", "nl"),
                                                ("fr", "fr"),
                                                ("en", "en"),
                                                ("de", "de"),
                                                ("es", "es"),
                                            ],
                                            |t| t.language.clone(),
                                            |t, val| t.language = val,
                                        )}

                                        {customer_text_field(&open_tabs, &current_tab_id, "Discount %", "customer-form-discount-percent", "0", false, |t| t.discount_percent.clone(), |t, v| t.discount_percent = v)}
                                        {customer_text_field(&open_tabs, &current_tab_id, "Payment terms (days)", "customer-form-payment-terms", "30", false, |t| t.payment_terms_days.clone(), |t, v| t.payment_terms_days = v)}

                                        <div class="tc-field tc-form-span-2">
                                            <label class="tc-label" for="customer-form-price-zone-id">"Price zone ID *"</label>
                                            <input
                                                id="customer-form-price-zone-id"
                                                data-target="customer-form-price-zone-id"
                                                class="tc-input tc-mono"
                                                type="text"
                                                placeholder=DEFAULT_PRICE_ZONE_ID
                                                prop:value={
                                                    let tid = tab_id_for_zone_input.clone();
                                                    move || read_customer_tab(&open_tabs, &tid, |t| t.price_zone_id.clone()).unwrap_or_default()
                                                }
                                                on:input={
                                                    let tid = tab_id_for_zone_input;
                                                    move |ev| {
                                                        let val = event_target_value(&ev);
                                                        update_customer_tab(&open_tabs, &tid, |t| {
                                                            t.price_zone_id = val;
                                                            t.mark_dirty();
                                                        });
                                                    }
                                                }
                                            />
                                            <Show when=move || !known_zones.with(Vec::is_empty)>
                                                <div class="tc-chip-row">
                                                    {move || {
                                                        let tid = tab_id_for_zones.get_value();
                                                        known_zones.get().into_iter().map(move |(zid, label)| {
                                                            let tid = tid.clone();
                                                            view! {
                                                                <button
                                                                    type="button"
                                                                    class="tc-chip"
                                                                    on:click=move |_| {
                                                                        let zone_id = zid.clone();
                                                                        update_customer_tab(&open_tabs, &tid, |t| {
                                                                            t.price_zone_id = zone_id;
                                                                            t.mark_dirty();
                                                                        });
                                                                    }
                                                                >
                                                                    {label}
                                                                </button>
                                                            }
                                                        }).collect_view()
                                                    }}
                                                </div>
                                            </Show>
                                        </div>
                                    </div>

                                    <fieldset class="tc-stack-md" style="border: none; padding: 0; margin: 0; min-width: 0;" data-target="customer-form-delivery">
                                        <legend class="tc-label">{trs("customers.delivery_address", "Delivery address")}</legend>
                                        <label class="tc-checkbox-row" for="customer-form-delivery-same">
                                            <input
                                                id="customer-form-delivery-same"
                                                data-target="customer-form-delivery-same"
                                                type="checkbox"
                                                prop:checked={
                                                    let tid = tab_id_for_delivery.clone();
                                                    move || read_customer_tab(&open_tabs, &tid, |t| t.delivery_same).unwrap_or(true)
                                                }
                                                on:change={
                                                    let tid = tab_id_for_delivery.clone();
                                                    move |ev| {
                                                        let checked = event_target_checked(&ev);
                                                        update_customer_tab(&open_tabs, &tid, |t| {
                                                            t.delivery_same = checked;
                                                            if !checked && t.delivery_country_code.trim().is_empty() {
                                                                t.delivery_country_code = t.country_code.trim().to_ascii_uppercase();
                                                            }
                                                            t.mark_dirty();
                                                        });
                                                    }
                                                }
                                            />
                                            <span>{trs("customers.delivery_same", "Same as the main address")}</span>
                                        </label>
                                        <Show when={
                                            let tid = tab_id_for_delivery.clone();
                                            move || !read_customer_tab(&open_tabs, &tid, |t| t.delivery_same).unwrap_or(true)
                                        }>
                                            <div class="tc-form-grid">
                                                {customer_text_field(&open_tabs, &tab_id_for_delivery_fields, trs("customers.street", "Street"), "customer-form-delivery-street", "Industrielaan 5", true, |t| t.delivery_street.clone(), |t, v| t.delivery_street = v)}
                                                {customer_text_field(&open_tabs, &tab_id_for_delivery_fields, trs("customers.postal_code", "Postal code"), "customer-form-delivery-postal-code", "9000", false, |t| t.delivery_postal_code.clone(), |t, v| t.delivery_postal_code = v)}
                                                {customer_text_field(&open_tabs, &tab_id_for_delivery_fields, trs("customers.city", "City"), "customer-form-delivery-city", "Gent", false, |t| t.delivery_city.clone(), |t, v| t.delivery_city = v)}
                                                {customer_text_field(&open_tabs, &tab_id_for_delivery_fields, trs("customers.country", "Country"), "customer-form-delivery-country-code", "BE", false, |t| t.delivery_country_code.clone(), |t, v| t.delivery_country_code = v)}
                                            </div>
                                        </Show>
                                    </fieldset>

                                    <div class="tc-stack-md">
                                        <label class="tc-checkbox-row" for="customer-form-blocked">
                                            <input
                                                id="customer-form-blocked"
                                                data-target="customer-form-blocked"
                                                type="checkbox"
                                                aria-describedby="customer-form-blocked-help"
                                                prop:checked={
                                                    let tid = tab_id_for_blocked.clone();
                                                    move || read_customer_tab(&open_tabs, &tid, |t| t.blocked).unwrap_or(false)
                                                }
                                                on:change={
                                                    let tid = tab_id_for_blocked.clone();
                                                    move |ev| {
                                                        let checked = event_target_checked(&ev);
                                                        update_customer_tab(&open_tabs, &tid, |t| {
                                                            t.blocked = checked;
                                                            t.mark_dirty();
                                                        });
                                                    }
                                                }
                                            />
                                            <span>{trs("customers.blocked", "Blocked")}</span>
                                        </label>
                                        <p class="tc-muted tc-m-0" id="customer-form-blocked-help" data-target="customer-form-blocked-help">
                                            {trs(
                                                "customers.blocked_help",
                                                "No new quotations or orders. Existing documents stay available.",
                                            )}
                                        </p>
                                        <Show when={
                                            let tid = tab_id_for_blocked.clone();
                                            move || read_customer_tab(&open_tabs, &tid, |t| t.blocked).unwrap_or(false)
                                        }>
                                            {customer_text_field(&open_tabs, &tab_id_for_blocked_fields, trs("customers.blocked_reason", "Reason for blocking"), "customer-form-blocked-reason", "Unpaid invoices", true, |t| t.blocked_reason.clone(), |t, v| t.blocked_reason = v)}
                                        </Show>
                                    </div>

                                    <label class="tc-checkbox-row" for="customer-form-active">
                                        <input
                                            id="customer-form-active"
                                            data-target="customer-form-active"
                                            type="checkbox"
                                            prop:checked={
                                                let tid = tab_id_for_active.clone();
                                                move || read_customer_tab(&open_tabs, &tid, |t| t.active).unwrap_or(true)
                                            }
                                            on:change={
                                                let tid = tab_id_for_active;
                                                move |ev| {
                                                    let checked = event_target_checked(&ev);
                                                    update_customer_tab(&open_tabs, &tid, |t| {
                                                        t.active = checked;
                                                        t.mark_dirty();
                                                    });
                                                }
                                            }
                                        />
                                        <span>"Active"</span>
                                    </label>

                                    <div class="tc-form-actions">
                                        <button
                                            type="button"
                                            data-target="customer-form-cancel"
                                            class="tc-btn"
                                            on:click=move |_| close_customer_tab(&open_tabs, &active_tab_id, &tab_id_for_cancel)
                                        >
                                            "Cancel"
                                        </button>
                                        <button
                                            type="submit"
                                            data-target="customer-form-save"
                                            class="tc-btn tc-btn-primary"
                                            disabled=move || read_customer_tab(&open_tabs, &tab_id_for_saving, |t| t.saving).unwrap_or(false)
                                        >
                                            {move || {
                                                if read_customer_tab(&open_tabs, &current_tab_id, |t| t.saving).unwrap_or(false) {
                                                    "Saving..."
                                                } else {
                                                    "Save"
                                                }
                                            }}
                                        </button>
                                    </div>
                                </form>
                                <CustomFieldsSection
                                    entity=CustomFieldEntity::Customer
                                    record_id=Signal::derive({
                                        let tid = tab_id_for_custom_fields.clone();
                                        move || read_customer_tab(&open_tabs, &tid, |t| t.customer_id).flatten()
                                    })
                                />
                            </aside>
                        }
                    })}
                </div>
            </Show>
        </div>
    }
}

/// The "Blocked" badge, with the reason as its tooltip; nothing for a customer that is not blocked.
fn blocked_badge(blocked: bool, reason: &str) -> Option<impl IntoView + use<>> {
    blocked.then(|| {
        let title = reason.trim().to_string();
        view! {
            <span
                class="tc-badge tc-badge-error"
                data-target="customer-blocked-badge"
                title=title
            >
                {trs("customers.blocked", "Blocked")}
            </span>
        }
    })
}

#[allow(clippy::too_many_arguments)]
fn customer_select_field(
    tabs: &RwSignal<Vec<CustomerTab>>,
    tab_id: &str,
    label: &'static str,
    target: &'static str,
    options: &'static [(&'static str, &'static str)],
    get: fn(&CustomerTab) -> String,
    set: fn(&mut CustomerTab, String),
) -> impl IntoView + use<> {
    let tabs = *tabs;
    let tid_read = tab_id.to_string();
    let tid_write = tab_id.to_string();
    view! {
        <div class="tc-field">
            <label class="tc-label" for=target>{label}</label>
            <select
                id=target
                data-target=target
                class="tc-select"
                prop:value=move || read_customer_tab(&tabs, &tid_read, get).unwrap_or_default()
                on:change=move |ev| {
                    let val = event_target_value(&ev);
                    update_customer_tab(&tabs, &tid_write, |tab| {
                        set(tab, val);
                        tab.mark_dirty();
                    });
                }
            >
                {options.iter().map(|(value, text)| {
                    view! { <option value=*value>{*text}</option> }
                }).collect_view()}
            </select>
        </div>
    }
}

#[allow(clippy::too_many_arguments)]
fn customer_text_field<L: Into<Signal<String>>>(
    tabs: &RwSignal<Vec<CustomerTab>>,
    tab_id: &str,
    label: L,
    target: &'static str,
    placeholder: &'static str,
    span_two: bool,
    get: fn(&CustomerTab) -> String,
    set: fn(&mut CustomerTab, String),
) -> impl IntoView + use<L> {
    let tabs = *tabs;
    let tid_read = tab_id.to_string();
    let tid_write = tab_id.to_string();
    let tid_invalid = tab_id.to_string();
    let tid_describe = tab_id.to_string();
    let tid_error = tab_id.to_string();
    let label: Signal<String> = label.into();
    let field_class = if span_two {
        "tc-field tc-form-span-2"
    } else {
        "tc-field"
    };
    view! {
        <div class=field_class>
            <label class="tc-label" for=target>{label}</label>
            <input
                id=target
                data-target=target
                class="tc-input"
                type="text"
                placeholder=placeholder
                aria-invalid=move || {
                    read_customer_tab(&tabs, &tid_invalid, |t| t.field_error(target).is_some())
                        .unwrap_or(false)
                        .to_string()
                }
                aria-describedby=move || {
                    read_customer_tab(&tabs, &tid_describe, |t| t.field_error(target).is_some())
                        .unwrap_or(false)
                        .then(|| format!("{target}-error"))
                }
                prop:value=move || read_customer_tab(&tabs, &tid_read, get).unwrap_or_default()
                on:input=move |ev| {
                    let val = event_target_value(&ev);
                    update_customer_tab(&tabs, &tid_write, |tab| {
                        set(tab, val);
                        tab.mark_dirty();
                    });
                }
            />
            {move || {
                read_customer_tab(&tabs, &tid_error, |t| t.field_error(target))
                    .flatten()
                    .map(|(key, english)| view! {
                        <p class="tc-field-error" id=format!("{target}-error") data-target=format!("{target}-error")>
                            {crate::i18n::tr(key, english)}
                        </p>
                    })
            }}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn customer(extra: serde_json::Value) -> Customer {
        let mut base = serde_json::json!({
            "id": "00000000-0000-7000-8000-000000000001",
            "version": 3,
            "code": "C0001",
            "name": "Acme",
            "vat_regime": "domestic",
            "street": "Meir 10",
            "postal_code": "2000",
            "city": "Antwerpen",
            "country_code": "BE",
            "language": "nl",
            "active": true,
            "price_zone_id": "00000000-0000-7000-8000-000000000201",
            "discount_percent": "0",
            "payment_terms_days": 30
        });
        if let (Some(b), Some(e)) = (base.as_object_mut(), extra.as_object()) {
            b.extend(e.clone());
        }
        serde_json::from_value(base).expect("customer json")
    }

    fn tab(c: &Customer) -> CustomerTab {
        CustomerTab::from_customer(c, false, "00000000-0000-7000-8000-000000000201", 1)
    }

    #[test]
    fn a_new_draft_sends_the_new_fields_empty() {
        let draft = CustomerTab::new_draft("00000000-0000-7000-8000-000000000201", 1);
        assert!(draft.delivery_same);
        let mut draft = draft;
        draft.code = "C9".into();
        draft.name = "New".into();
        let req = draft.to_request().expect("valid");
        assert_eq!(req.delivery_street.as_deref(), Some(""));
        assert_eq!(req.delivery_country_code.as_deref(), Some(""));
        assert_eq!(req.blocked, Some(false));
        assert_eq!(req.blocked_reason.as_deref(), Some(""));
        assert_eq!(req.website.as_deref(), Some(""));
        assert_eq!(req.mobile.as_deref(), Some(""));
        assert_eq!(req.fax.as_deref(), Some(""));
    }

    #[test]
    fn an_untouched_save_sends_the_stored_values() {
        let c = customer(serde_json::json!({
            "delivery_street": "Industrielaan 5",
            "delivery_postal_code": "9000",
            "delivery_city": "Gent",
            "delivery_country_code": "BE",
            "blocked": true,
            "blocked_reason": "Unpaid invoices",
            "website": "www.example.com",
            "mobile": "+32 470 00 00 00",
            "fax": "+32 3 555 01 01"
        }));
        let t = tab(&c);
        assert!(!t.delivery_same);
        let req = t.to_request().expect("valid");
        assert_eq!(req.delivery_street.as_deref(), Some("Industrielaan 5"));
        assert_eq!(req.delivery_postal_code.as_deref(), Some("9000"));
        assert_eq!(req.delivery_city.as_deref(), Some("Gent"));
        assert_eq!(req.delivery_country_code.as_deref(), Some("BE"));
        assert_eq!(req.blocked, Some(true));
        assert_eq!(req.blocked_reason.as_deref(), Some("Unpaid invoices"));
        assert_eq!(req.website.as_deref(), Some("www.example.com"));
        assert_eq!(req.mobile.as_deref(), Some("+32 470 00 00 00"));
        assert_eq!(req.fax.as_deref(), Some("+32 3 555 01 01"));
    }

    #[test]
    fn a_customer_without_a_delivery_address_is_the_same_as_main() {
        let t = tab(&customer(serde_json::json!({})));
        assert!(t.delivery_same);
        assert!(t.field_errors().is_empty());
    }

    #[test]
    fn same_as_main_clears_the_delivery_address_on_save() {
        let c = customer(serde_json::json!({
            "delivery_street": "Industrielaan 5",
            "delivery_city": "Gent",
            "delivery_country_code": "BE"
        }));
        let mut t = tab(&c);
        t.delivery_same = true;
        let req = t.to_request().expect("valid");
        assert_eq!(req.delivery_street.as_deref(), Some(""));
        assert_eq!(req.delivery_postal_code.as_deref(), Some(""));
        assert_eq!(req.delivery_city.as_deref(), Some(""));
        assert_eq!(req.delivery_country_code.as_deref(), Some(""));
    }

    #[test]
    fn a_delivery_line_needs_a_country() {
        let mut t = tab(&customer(serde_json::json!({})));
        t.delivery_same = false;
        t.delivery_city = "Gent".into();
        let errors = t.field_errors();
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].0, "customer-form-delivery-country-code");
        assert!(t.to_request().is_err());
        t.delivery_country_code = "be".into();
        assert!(t.field_errors().is_empty());
        let req = t.to_request().expect("valid");
        assert_eq!(req.delivery_country_code.as_deref(), Some("BE"));
        t.delivery_country_code = "12".into();
        assert_eq!(t.field_errors().len(), 1);
        t.delivery_country_code = "BEL".into();
        assert_eq!(t.field_errors().len(), 1);
    }

    #[test]
    fn an_empty_delivery_group_needs_no_country() {
        let mut t = tab(&customer(serde_json::json!({})));
        t.delivery_same = false;
        assert!(t.field_errors().is_empty());
    }

    #[test]
    fn lengths_are_checked_like_the_server() {
        let mut t = tab(&customer(serde_json::json!({})));
        t.website = "w".repeat(201);
        t.mobile = "m".repeat(51);
        t.fax = "f".repeat(51);
        t.blocked = true;
        t.blocked_reason = "r".repeat(501);
        t.delivery_same = false;
        t.delivery_country_code = "BE".into();
        t.delivery_street = "s".repeat(201);
        t.delivery_postal_code = "p".repeat(31);
        t.delivery_city = "c".repeat(101);
        let targets: Vec<&str> = t.field_errors().iter().map(|e| e.0).collect();
        assert_eq!(targets.len(), 7, "{targets:?}");
        t.website = "w".repeat(200);
        assert!(t.field_error("customer-form-website").is_none());
    }

    #[test]
    fn a_reason_is_only_sent_while_blocked() {
        let mut t = tab(&customer(serde_json::json!({
            "blocked": true,
            "blocked_reason": "Credit hold"
        })));
        t.blocked = false;
        let req = t.to_request().expect("valid");
        assert_eq!(req.blocked, Some(false));
        assert_eq!(req.blocked_reason.as_deref(), Some(""));
    }
}
