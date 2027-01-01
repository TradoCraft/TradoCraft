use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use rust_decimal::Decimal;
use tradocraft_api_client::custom_fields::CustomFieldEntity;
use tradocraft_api_client::suppliers::{
    ListSuppliersParams, Supplier, SupplierClosure, SupplierClosureInput, SupplierInput,
    SupplierProduct, SupplierProductInput, UpdateSupplierInput, VatCheck, VatCheckParams,
    VatStatus, ViesState,
};
use uuid::Uuid;

use crate::api::{ApiClient, ConnectionMode, ListProductsParams, Product, WebApiClient};
use crate::components::async_ops::live_client;
use crate::components::custom_fields_section::CustomFieldsSection;
use crate::pages::customer_details::parse_opt_date;
use crate::pages::supplier_price_sets::SupplierPriceSets;
use crate::pages::{opt_trimmed, parse_i32, parse_opt_decimal, parse_opt_i32, parse_uuid};
use crate::state::AppContext;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DrawerSection {
    Details,
    Products,
    Calendar,
}

const WEEKDAY_LABELS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

#[derive(Debug, Clone, PartialEq, Eq)]
struct SupplierTab {
    instance_id: u64,
    edit_generation: u64,
    /// `edit_generation` at the last edit of anything but the order days.
    details_edit_generation: u64,
    /// The only unsaved edit is the order-day selection, so saving the order days leaves the tab clean.
    only_order_days_dirty: bool,
    tab_id: String,
    supplier_id: Option<Uuid>,
    version: Option<i64>,
    title: String,
    section: DrawerSection,
    loading_detail: bool,
    saving: bool,
    dirty: bool,
    error: Option<String>,
    notice: Option<String>,
    code: String,
    name: String,
    country: String,
    currency: String,
    email: String,
    phone: String,
    contact_person: String,
    payment_terms_days: String,
    tax_id: String,
    active: bool,
    notes: String,
    vat_checking: bool,
    vat_check: Option<VatCheck>,
    vat_error: Option<String>,
    products_generation: u64,
    products_loading: bool,
    products_loaded: bool,
    products_error: Option<String>,
    products: Vec<SupplierProduct>,
    price_form_open: bool,
    price_saving: bool,
    price_product_id: String,
    price_supplier_product_code: String,
    price_supplier_product_name: String,
    price_currency: String,
    price_unit_price: String,
    price_moq: String,
    price_lead_time_days: String,
    price_is_preferred: bool,
    price_order_multiple: String,
    price_url: String,
    price_on_request: bool,
    price_is_indicative: bool,
    price_non_discountable: bool,
    /// The product whose price sets are shown.
    price_sets_for: Option<Uuid>,
    order_weekdays: Vec<i32>,
    calendar_saving: bool,
    calendar_error: Option<String>,
    calendar_notice: Option<String>,
    closures_generation: u64,
    closures_loading: bool,
    closures_loaded: bool,
    closures_busy: bool,
    closures_error: Option<String>,
    closures: Vec<SupplierClosure>,
    closure_from: String,
    closure_to: String,
    closure_reason: String,
}

impl SupplierTab {
    fn new_draft(instance_id: u64) -> Self {
        Self {
            instance_id,
            edit_generation: 0,
            details_edit_generation: 0,
            only_order_days_dirty: false,
            tab_id: "new".to_string(),
            supplier_id: None,
            version: None,
            title: "New Supplier".to_string(),
            section: DrawerSection::Details,
            loading_detail: false,
            saving: false,
            dirty: false,
            error: None,
            notice: None,
            code: String::new(),
            name: String::new(),
            country: "BE".to_string(),
            currency: "EUR".to_string(),
            email: String::new(),
            phone: String::new(),
            contact_person: String::new(),
            payment_terms_days: "30".to_string(),
            tax_id: String::new(),
            active: true,
            notes: String::new(),
            vat_checking: false,
            vat_check: None,
            vat_error: None,
            products_generation: 0,
            products_loading: false,
            products_loaded: false,
            products_error: None,
            products: Vec::new(),
            price_form_open: false,
            price_saving: false,
            price_product_id: String::new(),
            price_supplier_product_code: String::new(),
            price_supplier_product_name: String::new(),
            price_currency: "EUR".to_string(),
            price_unit_price: String::new(),
            price_moq: "1".to_string(),
            price_lead_time_days: "0".to_string(),
            price_is_preferred: false,
            price_order_multiple: String::new(),
            price_url: String::new(),
            price_on_request: false,
            price_is_indicative: false,
            price_non_discountable: false,
            price_sets_for: None,
            order_weekdays: Vec::new(),
            calendar_saving: false,
            calendar_error: None,
            calendar_notice: None,
            closures_generation: 0,
            closures_loading: false,
            closures_loaded: false,
            closures_busy: false,
            closures_error: None,
            closures: Vec::new(),
            closure_from: String::new(),
            closure_to: String::new(),
            closure_reason: String::new(),
        }
    }

    fn from_supplier(s: &Supplier, loading_detail: bool, instance_id: u64) -> Self {
        let title = if s.code.trim().is_empty() {
            s.name.clone()
        } else {
            format!("{} · {}", s.code, s.name)
        };
        Self {
            instance_id,
            edit_generation: 0,
            details_edit_generation: 0,
            only_order_days_dirty: false,
            tab_id: format!("edit:{}", s.id),
            supplier_id: Some(s.id),
            version: Some(s.version),
            title,
            section: DrawerSection::Details,
            loading_detail,
            saving: false,
            dirty: false,
            error: None,
            notice: None,
            code: s.code.clone(),
            name: s.name.clone(),
            country: s.country.clone(),
            currency: s.currency.clone(),
            email: s.email.clone(),
            phone: s.phone.clone(),
            contact_person: s.contact_person.clone(),
            payment_terms_days: s.payment_terms_days.to_string(),
            tax_id: s.tax_id.clone(),
            active: s.active,
            notes: s.notes.clone(),
            vat_checking: false,
            vat_check: None,
            vat_error: None,
            products_generation: 0,
            products_loading: false,
            products_loaded: false,
            products_error: None,
            products: Vec::new(),
            price_form_open: false,
            price_saving: false,
            price_product_id: String::new(),
            price_supplier_product_code: String::new(),
            price_supplier_product_name: String::new(),
            price_currency: s.currency.clone(),
            price_unit_price: String::new(),
            price_moq: "1".to_string(),
            price_lead_time_days: "0".to_string(),
            price_is_preferred: false,
            price_order_multiple: String::new(),
            price_url: String::new(),
            price_on_request: false,
            price_is_indicative: false,
            price_non_discountable: false,
            price_sets_for: None,
            order_weekdays: s.order_weekdays.clone(),
            calendar_saving: false,
            calendar_error: None,
            calendar_notice: None,
            closures_generation: 0,
            closures_loading: false,
            closures_loaded: false,
            closures_busy: false,
            closures_error: None,
            closures: Vec::new(),
            closure_from: String::new(),
            closure_to: String::new(),
            closure_reason: String::new(),
        }
    }

    /// Details and order days both update the supplier with its version, so one waits for the other.
    fn supplier_update_pending(&self) -> bool {
        self.saving || self.calendar_saving
    }

    fn mark_dirty(&mut self) {
        self.dirty = true;
        self.only_order_days_dirty = false;
        self.edit_generation += 1;
        self.details_edit_generation = self.edit_generation;
    }

    /// After a details save submitted at `submitted_generation` that left later edits unsaved:
    /// notes whether those are order days only.
    fn reclassify_after_details_save(&mut self, submitted_generation: u64) {
        self.only_order_days_dirty = self.details_edit_generation <= submitted_generation;
    }

    /// Takes the answer to an order-day save submitted at `submitted_generation`. A selection
    /// changed since then is kept as an unsaved edit.
    fn apply_order_days_saved(&mut self, saved: &Supplier, submitted_generation: u64) {
        self.version = Some(saved.version);
        if self.edit_generation != submitted_generation {
            return;
        }
        self.order_weekdays = saved.order_weekdays.clone();
        if self.only_order_days_dirty {
            self.dirty = false;
            self.only_order_days_dirty = false;
        }
    }

    fn apply_saved(&mut self, saved: &Supplier, notice: Option<String>) {
        let title = if saved.code.trim().is_empty() {
            saved.name.clone()
        } else {
            format!("{} · {}", saved.code, saved.name)
        };
        self.tab_id = format!("edit:{}", saved.id);
        self.supplier_id = Some(saved.id);
        self.version = Some(saved.version);
        self.title = title;
        self.loading_detail = false;
        self.saving = false;
        self.dirty = false;
        self.error = None;
        self.notice = notice;
        self.code = saved.code.clone();
        self.name = saved.name.clone();
        self.country = saved.country.clone();
        self.currency = saved.currency.clone();
        self.email = saved.email.clone();
        self.phone = saved.phone.clone();
        self.contact_person = saved.contact_person.clone();
        self.payment_terms_days = saved.payment_terms_days.to_string();
        self.tax_id = saved.tax_id.clone();
        self.active = saved.active;
        self.notes = saved.notes.clone();
        self.order_weekdays = saved.order_weekdays.clone();
        self.vat_checking = false;
        self.vat_check = None;
        self.vat_error = None;
        if self.price_currency.trim().is_empty() {
            self.price_currency = saved.currency.clone();
        }
    }

    fn apply_saved_preserving_edits(&mut self, saved: &Supplier, notice: Option<String>) {
        let title = if self.code.trim().is_empty() {
            self.name.clone()
        } else {
            format!("{} · {}", self.code, self.name)
        };
        self.tab_id = format!("edit:{}", saved.id);
        self.supplier_id = Some(saved.id);
        self.version = Some(saved.version);
        self.title = title;
        self.loading_detail = false;
        self.saving = false;
        self.dirty = true;
        self.error = None;
        self.notice = notice;
    }

    /// Selects or deselects an order weekday (1 = Monday .. 7 = Sunday), keeping the list sorted.
    fn set_order_weekday(&mut self, day: i32, on: bool) {
        self.order_weekdays.retain(|d| *d != day);
        if on {
            self.order_weekdays.push(day);
            self.order_weekdays.sort_unstable();
        }
        let only_days = !self.dirty || self.only_order_days_dirty;
        let details_generation = self.details_edit_generation;
        self.mark_dirty();
        self.details_edit_generation = details_generation;
        self.only_order_days_dirty = only_days;
        self.calendar_notice = None;
    }

    /// The selected order days; both save paths refuse an empty selection.
    fn selected_order_weekdays(&self) -> Result<Vec<i32>, String> {
        if self.order_weekdays.is_empty() {
            return Err("Select at least one order day.".to_string());
        }
        Ok(self.order_weekdays.clone())
    }

    fn to_order_days_request(&self) -> Result<UpdateSupplierInput, String> {
        Ok(UpdateSupplierInput {
            // Not on this form yet; the server keeps the stored discount.
            discount_percent: None,
            order_weekdays: Some(self.selected_order_weekdays()?),
            expected_version: self.version,
            ..UpdateSupplierInput::default()
        })
    }

    fn to_closure_request(&self) -> Result<SupplierClosureInput, String> {
        let starts_on = parse_opt_date(&self.closure_from)?
            .ok_or_else(|| "Start date is required.".to_string())?;
        let ends_on = parse_opt_date(&self.closure_to)?.unwrap_or(starts_on);
        if ends_on < starts_on {
            return Err("End date must not be before the start date.".to_string());
        }
        Ok(SupplierClosureInput {
            starts_on,
            ends_on,
            reason: opt_trimmed(&self.closure_reason),
        })
    }

    fn reset_price_form(&mut self, default_product_id: &str) {
        self.price_form_open = true;
        self.price_saving = false;
        self.products_error = None;
        self.price_product_id = default_product_id.to_string();
        self.price_supplier_product_code.clear();
        self.price_supplier_product_name.clear();
        self.price_currency = if self.currency.trim().is_empty() {
            "EUR".to_string()
        } else {
            self.currency.trim().to_ascii_uppercase()
        };
        self.price_unit_price.clear();
        self.price_moq = "1".to_string();
        self.price_lead_time_days = "0".to_string();
        self.price_is_preferred = false;
        self.price_order_multiple.clear();
        self.price_url.clear();
        self.price_on_request = false;
        self.price_is_indicative = false;
        self.price_non_discountable = false;
    }

    fn populate_price_form(&mut self, entry: &SupplierProduct) {
        self.price_form_open = true;
        self.price_saving = false;
        self.products_error = None;
        self.price_product_id = entry.product_id.to_string();
        self.price_supplier_product_code = entry.supplier_product_code.clone();
        self.price_supplier_product_name = entry.supplier_product_name.clone();
        self.price_currency = entry.currency.clone();
        self.price_unit_price = entry
            .unit_price
            .map(|price| price.to_string())
            .unwrap_or_default();
        self.price_moq = entry.moq.to_string();
        self.price_lead_time_days = entry.lead_time_days.to_string();
        self.price_is_preferred = entry.is_preferred;
        self.price_order_multiple = entry
            .order_multiple
            .map(|m| m.normalize().to_string())
            .unwrap_or_default();
        self.price_url = entry.url.clone();
        self.price_on_request = entry.price_on_request;
        self.price_is_indicative = entry.price_is_indicative;
        self.price_non_discountable = entry.non_discountable;
    }

    fn validate_common(&self) -> Result<(String, String, String, i32), String> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err("Supplier name is required.".to_string());
        }
        let country = self.country.trim().to_ascii_uppercase();
        if country.len() != 2 || !country.chars().all(|ch| ch.is_ascii_alphabetic()) {
            return Err("Country must be a 2-letter ISO code (e.g. BE).".to_string());
        }
        let currency = {
            let trimmed = self.currency.trim();
            if trimmed.is_empty() {
                "EUR".to_string()
            } else {
                trimmed.to_ascii_uppercase()
            }
        };
        if currency.len() != 3 || !currency.chars().all(|ch| ch.is_ascii_alphabetic()) {
            return Err("Currency must be a 3-letter ISO code (e.g. EUR).".to_string());
        }
        let payment_terms_days = parse_i32("Payment terms (days)", &self.payment_terms_days, 30)?;
        if payment_terms_days < 0 {
            return Err("Payment terms (days) cannot be negative.".to_string());
        }
        Ok((name.to_string(), country, currency, payment_terms_days))
    }

    fn to_create_request(&self) -> Result<SupplierInput, String> {
        let (name, country, currency, payment_terms_days) = self.validate_common()?;
        Ok(SupplierInput {
            // The discount (ADR 0112) is not on this form yet: a new supplier has none.
            discount_percent: None,
            name,
            code: opt_trimmed(&self.code).map(|c| c.to_ascii_uppercase()),
            country,
            currency: Some(currency),
            email: opt_trimmed(&self.email),
            phone: opt_trimmed(&self.phone),
            contact_person: opt_trimmed(&self.contact_person),
            payment_terms_days: Some(payment_terms_days),
            tax_id: opt_trimmed(&self.tax_id),
            notes: opt_trimmed(&self.notes),
            order_weekdays: None,
        })
    }

    fn to_update_request(&self) -> Result<UpdateSupplierInput, String> {
        let (name, country, currency, payment_terms_days) = self.validate_common()?;
        Ok(UpdateSupplierInput {
            // Not on this form yet; the server keeps the stored discount.
            discount_percent: None,
            name: Some(name),
            code: Some(self.code.trim().to_ascii_uppercase()),
            country: Some(country),
            currency: Some(currency),
            email: Some(self.email.trim().to_string()),
            phone: Some(self.phone.trim().to_string()),
            contact_person: Some(self.contact_person.trim().to_string()),
            payment_terms_days: Some(payment_terms_days),
            tax_id: Some(self.tax_id.trim().to_string()),
            active: Some(self.active),
            notes: Some(self.notes.trim().to_string()),
            order_weekdays: Some(self.selected_order_weekdays()?),
            expected_version: self.version,
        })
    }

    fn to_price_request(&self) -> Result<(Uuid, SupplierProductInput), String> {
        let product_id = parse_uuid("Product", &self.price_product_id)?;
        // Blank: the prices are left alone; they are kept as dated price sets.
        let unit_price = parse_opt_decimal("Unit price", &self.price_unit_price)?;
        if unit_price.is_some_and(|p| p < Decimal::ZERO) {
            return Err("Unit price cannot be negative.".to_string());
        }
        // Blank clears the multiple: the server reads zero as none.
        let order_multiple =
            parse_opt_decimal("Order multiple", &self.price_order_multiple)?.unwrap_or_default();
        if order_multiple < Decimal::ZERO {
            return Err("Order multiple cannot be negative.".to_string());
        }
        let url = self.price_url.trim();
        if !url.is_empty() && !url.starts_with("https://") {
            return Err("The link must start with https://".to_string());
        }
        let moq = parse_opt_decimal("MOQ", &self.price_moq)?;
        if let Some(m) = moq
            && m <= Decimal::ZERO
        {
            return Err("MOQ must be greater than zero.".to_string());
        }
        let lead_time_days = parse_opt_i32("Lead time (days)", &self.price_lead_time_days)?;
        if let Some(days) = lead_time_days
            && days < 0
        {
            return Err("Lead time (days) cannot be negative.".to_string());
        }
        let currency = opt_trimmed(&self.price_currency).map(|c| c.to_ascii_uppercase());
        if let Some(ref curr) = currency
            && (curr.len() != 3 || !curr.chars().all(|ch| ch.is_ascii_alphabetic()))
        {
            return Err("Currency must be a 3-letter ISO code (e.g. EUR).".to_string());
        }
        Ok((
            product_id,
            SupplierProductInput {
                supplier_product_code: Some(self.price_supplier_product_code.trim().to_string()),
                supplier_product_name: Some(self.price_supplier_product_name.trim().to_string()),
                currency,
                unit_price,
                moq,
                lead_time_days,
                is_preferred: Some(self.price_is_preferred),
                order_multiple: Some(order_multiple),
                price_on_request: Some(self.price_on_request),
                price_is_indicative: Some(self.price_is_indicative),
                non_discountable: Some(self.price_non_discountable),
                url: Some(url.to_string()),
            },
        ))
    }
}

fn read_supplier_tab<R>(
    tabs: &RwSignal<Vec<SupplierTab>>,
    tab_id: &str,
    f: impl FnOnce(&SupplierTab) -> R,
) -> Option<R> {
    tabs.with(|list| list.iter().find(|t| t.tab_id == tab_id).map(f))
}

fn update_supplier_tab(
    tabs: &RwSignal<Vec<SupplierTab>>,
    tab_id: &str,
    f: impl FnOnce(&mut SupplierTab),
) {
    tabs.update(|list| {
        if let Some(tab) = list.iter_mut().find(|t| t.tab_id == tab_id) {
            f(tab);
        }
    });
}

fn update_supplier_tab_instance(
    tabs: &RwSignal<Vec<SupplierTab>>,
    tab_id: &str,
    instance_id: u64,
    f: impl FnOnce(&mut SupplierTab),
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

fn close_supplier_tab(
    tabs: &RwSignal<Vec<SupplierTab>>,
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
pub fn SuppliersPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();

    let search = RwSignal::new(String::new());
    let active_filter = RwSignal::new("all".to_string());

    let loading = RwSignal::new(false);
    let error = RwSignal::new(Option::<String>::None);
    let items = RwSignal::new(Vec::<Supplier>::new());
    let reload_nonce = RwSignal::new(0_u64);

    let catalog_products = RwSignal::new(Vec::<Product>::new());

    let open_tabs = RwSignal::new(Vec::<SupplierTab>::new());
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

    let fetch_suppliers =
        move |connection: ConnectionMode, params: ListSuppliersParams, only_inactive: bool| {
            let req_gen = fetch_generation
                .try_update_value(|g| {
                    *g += 1;
                    *g
                })
                .unwrap_or(0);
            loading.set(true);
            error.set(None);
            spawn_local(async move {
                let res = match live_client(&connection) {
                    Ok(client) => client.list_suppliers(&params).await,
                    Err(err) => Err(err),
                };
                if fetch_generation.try_get_value() != Some(req_gen) {
                    return;
                }
                match res {
                    Ok(mut list) => {
                        if only_inactive {
                            list.retain(|s| !s.active);
                        }
                        items.set(list);
                        loading.set(false);
                    }
                    Err(err) => {
                        loading.set(false);
                        error.set(Some(err.user_message()));
                    }
                }
            });
        };

    // Load active products once per session to populate the supplier price picker.
    Effect::new(move |_| {
        let Some(session) = ctx.session.get() else {
            catalog_products.set(Vec::new());
            return;
        };
        let connection = session.connection;
        spawn_local(async move {
            let params = ListProductsParams::new().active(true).limit(200);
            if let Ok(page) = WebApiClient.list_products(&connection, &params).await {
                catalog_products.set(page.items);
            }
        });
    });

    Effect::new(move |_| {
        let _ = reload_nonce.get();
        let active_session = ctx.session.get();
        let q = search.get();
        let af = active_filter.get();

        // Invalidate any in-flight list request whenever session or filters re-run.
        fetch_generation.try_update_value(|g| *g += 1);

        let Some(session) = active_session else {
            loading.set(false);
            items.set(Vec::new());
            error.set(None);
            open_tabs.set(Vec::new());
            active_tab_id.set(None);
            return;
        };

        let (active_only, only_inactive) = match af.as_str() {
            "active" => (Some(true), false),
            "inactive" => (None, true),
            _ => (None, false),
        };
        let params = ListSuppliersParams {
            active_only,
            q: (!q.trim().is_empty()).then_some(q),
            limit: None,
        };
        fetch_suppliers(session.connection, params, only_inactive);
    });

    let is_signed_in = Memo::new(move |_| ctx.session.with(|s| s.is_some()));

    let load_supplier_products =
        move |connection: ConnectionMode, tab_id: String, instance_id: u64, supplier_id: Uuid| {
            let mut prod_gen = 0_u64;
            update_supplier_tab_instance(&open_tabs, &tab_id, instance_id, |tab| {
                tab.products_generation += 1;
                prod_gen = tab.products_generation;
                tab.products_loading = true;
                tab.products_error = None;
            });
            if prod_gen == 0 {
                return;
            }
            spawn_local(async move {
                let res = match live_client(&connection) {
                    Ok(client) => client.list_supplier_products(supplier_id).await,
                    Err(err) => Err(err),
                };
                update_supplier_tab_instance(&open_tabs, &tab_id, instance_id, |tab| {
                    if tab.products_generation != prod_gen {
                        return;
                    }
                    tab.products_loading = false;
                    match res {
                        Ok(list) => {
                            tab.products = list;
                            tab.products_loaded = true;
                            tab.products_error = None;
                        }
                        Err(err) => {
                            tab.products_error = Some(err.user_message());
                        }
                    }
                });
            });
        };

    let load_supplier_closures =
        move |connection: ConnectionMode, tab_id: String, instance_id: u64, supplier_id: Uuid| {
            let mut gen_ = 0_u64;
            update_supplier_tab_instance(&open_tabs, &tab_id, instance_id, |tab| {
                tab.closures_generation += 1;
                gen_ = tab.closures_generation;
                tab.closures_loading = true;
                tab.closures_error = None;
            });
            if gen_ == 0 {
                return;
            }
            spawn_local(async move {
                let res = match live_client(&connection) {
                    Ok(client) => client.list_supplier_closures(supplier_id).await,
                    Err(err) => Err(err),
                };
                update_supplier_tab_instance(&open_tabs, &tab_id, instance_id, |tab| {
                    if tab.closures_generation != gen_ {
                        return;
                    }
                    tab.closures_loading = false;
                    match res {
                        Ok(list) => {
                            tab.closures = list;
                            tab.closures_loaded = true;
                            tab.closures_error = None;
                        }
                        Err(err) => {
                            // Let the next visit to the Calendar tab try again.
                            tab.closures_loaded = false;
                            tab.closures_error = Some(err.user_message());
                        }
                    }
                });
            });
        };

    let on_create_click = move |_| {
        open_tabs.update(|list| {
            if !list.iter().any(|t| t.tab_id == "new") {
                list.push(SupplierTab::new_draft(alloc_instance_id()));
            }
        });
        active_tab_id.set(Some("new".to_string()));
    };

    let open_supplier_row = move |supplier: Supplier| {
        let tab_id = format!("edit:{}", supplier.id);
        let mut tab_instance_id = open_tabs.with_untracked(|list| {
            list.iter()
                .find(|t| t.tab_id == tab_id)
                .map(|t| t.instance_id)
        });
        if tab_instance_id.is_none() {
            let instance_id = alloc_instance_id();
            open_tabs.update(|list| {
                list.push(SupplierTab::from_supplier(&supplier, true, instance_id));
            });
            tab_instance_id = Some(instance_id);
        }
        let Some(tab_instance_id) = tab_instance_id else {
            return;
        };
        active_tab_id.set(Some(tab_id.clone()));

        if let Some(session) = ctx.session.get_untracked() {
            let connection = session.connection;
            let supplier_id = supplier.id;
            let detail_connection = connection.clone();
            let detail_tab_id = tab_id.clone();
            spawn_local(async move {
                let res = match live_client(&detail_connection) {
                    Ok(client) => client.get_supplier(supplier_id).await,
                    Err(err) => Err(err),
                };
                match res {
                    Ok(fresh) => {
                        update_supplier_tab_instance(
                            &open_tabs,
                            &detail_tab_id,
                            tab_instance_id,
                            |tab| {
                                if !tab.dirty {
                                    tab.apply_saved(&fresh, None);
                                } else {
                                    tab.loading_detail = false;
                                }
                            },
                        );
                    }
                    Err(err) => {
                        update_supplier_tab_instance(
                            &open_tabs,
                            &detail_tab_id,
                            tab_instance_id,
                            |tab| {
                                tab.loading_detail = false;
                                if tab.error.is_none() {
                                    tab.error = Some(err.user_message());
                                }
                            },
                        );
                    }
                }
            });

            load_supplier_products(connection, tab_id, tab_instance_id, supplier_id);
        }
    };

    view! {
        <div data-target="suppliers-page">
            <div class="tc-page-header">
                <div>
                    <h1 class="tc-page-title">"Suppliers"</h1>
                    <p class="tc-page-subtitle" data-target="suppliers-total">
                        {move || format!("Purchasing directory ({} shown)", items.with(Vec::len))}
                    </p>
                </div>
                <div class="tc-header-actions">
                    <button
                        type="button"
                        data-target="suppliers-create"
                        class="tc-btn tc-btn-primary"
                        disabled=move || !is_signed_in.get()
                        on:click=on_create_click
                    >
                        "+ New Supplier"
                    </button>
                    <button
                        type="button"
                        data-target="suppliers-refresh"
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
                            "Sign in to load suppliers from GET /api/v1/suppliers."
                        </p>
                        <A href=crate::components::shell::app_href("/login") attr:class="tc-btn tc-btn-primary" attr:data-target="suppliers-go-login">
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
                                data-target="suppliers-search"
                                class="tc-input tc-minw-240"
                                type="search"
                                placeholder="Search code, name, email or contact..."
                                prop:value=move || search.get()
                                on:input=move |ev| search.set(event_target_value(&ev))
                            />
                            <select
                                data-target="suppliers-active-filter"
                                class="tc-select"
                                prop:value=move || active_filter.get()
                                on:change=move |ev| active_filter.set(event_target_value(&ev))
                            >
                                <option value="all">"All statuses"</option>
                                <option value="active">"Active only"</option>
                                <option value="inactive">"Inactive only"</option>
                            </select>
                        </div>

                        {move || error.get().map(|msg| view! {
                            <div class="tc-alert-error tc-mb-md" role="alert" data-target="suppliers-error">
                                {msg}
                            </div>
                        })}

                        <div class="tc-table-wrap">
                            <table class="tc-table" data-target="suppliers-table">
                                <thead>
                                    <tr>
                                        <th>"Code"</th>
                                        <th>"Name"</th>
                                        <th>"Contact"</th>
                                        <th>"Country"</th>
                                        <th>"Currency"</th>
                                        <th>"Terms"</th>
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
                                                        "Loading suppliers..."
                                                    } else {
                                                        "No suppliers match the current filter."
                                                    }}
                                                </td>
                                            </tr>
                                        }
                                    >
                                        <For
                                            each=move || items.get()
                                            key=|s| (s.id, s.code.clone(), s.name.clone(), s.active, s.currency.clone())
                                            children=move |supplier| {
                                                let open_supplier = supplier.clone();
                                                let open_supplier_btn = supplier.clone();
                                                let row_tab_id = format!("edit:{}", supplier.id);
                                                let row_target = if supplier.code.trim().is_empty() {
                                                    format!("supplier-row-{}", supplier.id)
                                                } else {
                                                    format!("supplier-row-{}", supplier.code)
                                                };
                                                let code_label = if supplier.code.trim().is_empty() {
                                                    "—".to_string()
                                                } else {
                                                    supplier.code.clone()
                                                };
                                                let aria_label = format!("Open supplier {}", supplier.name);
                                                let contact_label = if supplier.contact_person.trim().is_empty() {
                                                    if supplier.email.trim().is_empty() {
                                                        "—".to_string()
                                                    } else {
                                                        supplier.email.clone()
                                                    }
                                                } else {
                                                    supplier.contact_person.clone()
                                                };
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
                                                        title="Open supplier detail & product prices"
                                                        on:click=move |_| open_supplier_row(open_supplier.clone())
                                                    >
                                                        <td class="tc-mono">
                                                            <button
                                                                type="button"
                                                                class="tc-inline-tab-btn"
                                                                style="text-align: left;"
                                                                aria-label=aria_label
                                                                on:click=move |ev| {
                                                                    ev.stop_propagation();
                                                                    open_supplier_row(open_supplier_btn.clone());
                                                                }
                                                            >
                                                                {code_label}
                                                            </button>
                                                        </td>
                                                        <td>{supplier.name}</td>
                                                        <td>{contact_label}</td>
                                                        <td>{supplier.country}</td>
                                                        <td class="tc-mono">{supplier.currency}</td>
                                                        <td class="tc-mono">{format!("{}d", supplier.payment_terms_days)}</td>
                                                        <td>
                                                            {if supplier.active {
                                                                view! { <span class="tc-badge tc-badge-success">"Active"</span> }.into_any()
                                                            } else {
                                                                view! { <span class="tc-badge">"Inactive"</span> }.into_any()
                                                            }}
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
                        let tab_id_sv = StoredValue::new(current_tab_id.clone());
                        // Memoized so keystrokes in the form (which update `open_tabs`) do not rebuild
                        // the section body and its additional fields.
                        let section_memo = Memo::new({
                            let tid = current_tab_id.clone();
                            move |_| {
                                read_supplier_tab(&open_tabs, &tid, |t| t.section)
                                    .unwrap_or(DrawerSection::Details)
                            }
                        });

                        let on_submit = move |ev: SubmitEvent| {
                            ev.prevent_default();
                            let Some(session) = ctx.session.get_untracked() else {
                                return;
                            };
                            let current_id = tab_id_sv.get_value();
                            let Some(snapshot) = read_supplier_tab(&open_tabs, &current_id, Clone::clone) else {
                                return;
                            };
                            if snapshot.supplier_update_pending() {
                                return;
                            }

                            let create_or_update = match snapshot.supplier_id {
                                Some(id) => snapshot.to_update_request().map(|req| (Some(id), None, Some(req))),
                                None => snapshot.to_create_request().map(|req| (None, Some(req), None)),
                            };
                            let (supplier_id, create_req, update_req) = match create_or_update {
                                Ok(parsed) => parsed,
                                Err(msg) => {
                                    update_supplier_tab(&open_tabs, &current_id, |tab| {
                                        tab.error = Some(msg);
                                        tab.notice = None;
                                    });
                                    return;
                                }
                            };

                            update_supplier_tab(&open_tabs, &current_id, |tab| {
                                tab.saving = true;
                                tab.error = None;
                                tab.notice = None;
                            });

                            let tab_instance_id = snapshot.instance_id;
                            let snapshot_edit_gen = snapshot.edit_generation;
                            let connection = session.connection;
                            spawn_local(async move {
                                let res = match live_client(&connection) {
                                    Ok(client) => match (supplier_id, create_req, update_req) {
                                        (Some(id), _, Some(ref req)) => client.update_supplier(id, req).await,
                                        (None, Some(ref req), _) => client.create_supplier(req).await,
                                        _ => unreachable!(),
                                    },
                                    Err(err) => Err(err),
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
                                                    tab.apply_saved(&saved, Some("Saved".to_string()));
                                                } else {
                                                    tab.apply_saved_preserving_edits(
                                                        &saved,
                                                        Some("Saved".to_string()),
                                                    );
                                                    tab.reclassify_after_details_save(snapshot_edit_gen);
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
                                        update_supplier_tab_instance(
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

                        let on_order_days_save = move |ev: SubmitEvent| {
                            ev.prevent_default();
                            let Some(session) = ctx.session.get_untracked() else {
                                return;
                            };
                            let tid = tab_id_sv.get_value();
                            let Some(snapshot) = read_supplier_tab(&open_tabs, &tid, Clone::clone) else {
                                return;
                            };
                            let Some(supplier_id) = snapshot.supplier_id else {
                                return;
                            };
                            if snapshot.supplier_update_pending() {
                                return;
                            }
                            let req = match snapshot.to_order_days_request() {
                                Ok(req) => req,
                                Err(msg) => {
                                    update_supplier_tab(&open_tabs, &tid, |t| {
                                        t.calendar_error = Some(msg);
                                        t.calendar_notice = None;
                                    });
                                    return;
                                }
                            };
                            update_supplier_tab(&open_tabs, &tid, |t| {
                                t.calendar_saving = true;
                                t.calendar_error = None;
                                t.calendar_notice = None;
                            });
                            let inst = snapshot.instance_id;
                            let connection = session.connection;
                            spawn_local(async move {
                                let res = match live_client(&connection) {
                                    Ok(client) => client.update_supplier(supplier_id, &req).await,
                                    Err(err) => Err(err),
                                };
                                update_supplier_tab_instance(&open_tabs, &tid, inst, |t| {
                                    t.calendar_saving = false;
                                    match res {
                                        Ok(saved) => {
                                            t.apply_order_days_saved(&saved, snapshot.edit_generation);
                                            t.calendar_notice = Some("Order days saved.".to_string());
                                        }
                                        Err(err) => {
                                            t.calendar_error = Some(err.user_message());
                                        }
                                    }
                                });
                                reload_nonce.update(|n| *n += 1);
                            });
                        };

                        let on_closure_add = move |ev: SubmitEvent| {
                            ev.prevent_default();
                            let Some(session) = ctx.session.get_untracked() else {
                                return;
                            };
                            let tid = tab_id_sv.get_value();
                            let Some(snapshot) = read_supplier_tab(&open_tabs, &tid, Clone::clone) else {
                                return;
                            };
                            let Some(supplier_id) = snapshot.supplier_id else {
                                return;
                            };
                            if snapshot.closures_busy {
                                return;
                            }
                            let req = match snapshot.to_closure_request() {
                                Ok(req) => req,
                                Err(msg) => {
                                    update_supplier_tab(&open_tabs, &tid, |t| {
                                        t.calendar_error = Some(msg);
                                        t.calendar_notice = None;
                                    });
                                    return;
                                }
                            };
                            update_supplier_tab(&open_tabs, &tid, |t| {
                                t.closures_busy = true;
                                t.calendar_error = None;
                                t.calendar_notice = None;
                            });
                            let inst = snapshot.instance_id;
                            let connection = session.connection;
                            spawn_local(async move {
                                let res = match live_client(&connection) {
                                    Ok(client) => client.add_supplier_closure(supplier_id, &req).await,
                                    Err(err) => Err(err),
                                };
                                let ok = res.is_ok();
                                update_supplier_tab_instance(&open_tabs, &tid, inst, |t| {
                                    t.closures_busy = false;
                                    match res {
                                        Ok(_) => {
                                            // Keep a next closure typed while this one was saving.
                                            if t.closure_from == snapshot.closure_from
                                                && t.closure_to == snapshot.closure_to
                                                && t.closure_reason == snapshot.closure_reason
                                            {
                                                t.closure_from.clear();
                                                t.closure_to.clear();
                                                t.closure_reason.clear();
                                            }
                                            t.calendar_notice = Some("Closure added.".to_string());
                                        }
                                        Err(err) => {
                                            t.calendar_error = Some(err.user_message());
                                        }
                                    }
                                });
                                if ok {
                                    load_supplier_closures(connection, tid, inst, supplier_id);
                                }
                            });
                        };

                        let on_price_submit = move |ev: SubmitEvent| {
                            ev.prevent_default();
                            let Some(session) = ctx.session.get_untracked() else {
                                return;
                            };
                            let tid = tab_id_sv.get_value();
                            let Some(snapshot) = read_supplier_tab(&open_tabs, &tid, Clone::clone) else {
                                return;
                            };
                            let Some(supplier_id) = snapshot.supplier_id else {
                                return;
                            };
                            if snapshot.price_saving {
                                return;
                            }
                            let (product_id, req) = match snapshot.to_price_request() {
                                Ok(parsed) => parsed,
                                Err(msg) => {
                                    update_supplier_tab(&open_tabs, &tid, |tab| {
                                        tab.products_error = Some(msg);
                                        tab.notice = None;
                                    });
                                    return;
                                }
                            };

                            update_supplier_tab(&open_tabs, &tid, |tab| {
                                tab.price_saving = true;
                                tab.products_error = None;
                                tab.notice = None;
                            });

                            let tab_instance_id = snapshot.instance_id;
                            let connection = session.connection;
                            spawn_local(async move {
                                let res = match live_client(&connection) {
                                    Ok(client) => {
                                        client.set_supplier_product(supplier_id, product_id, &req).await
                                    }
                                    Err(err) => Err(err),
                                };
                                update_supplier_tab_instance(
                                    &open_tabs,
                                    &tid,
                                    tab_instance_id,
                                    |tab| {
                                        tab.price_saving = false;
                                        match res {
                                            Ok(saved) => {
                                                if let Some(existing) = tab
                                                    .products
                                                    .iter_mut()
                                                    .find(|p| p.product_id == saved.product_id)
                                                {
                                                    *existing = saved;
                                                } else {
                                                    tab.products.push(saved);
                                                }
                                                tab.products_loaded = true;
                                                tab.price_form_open = false;
                                                tab.products_error = None;
                                                tab.notice = Some("Supplier price saved.".to_string());
                                            }
                                            Err(err) => {
                                                tab.products_error = Some(err.user_message());
                                            }
                                        }
                                    },
                                );
                            });
                        };

                        view! {
                            <aside class="tc-card tc-detail-drawer" data-target="supplier-detail-drawer">
                                <div class="tc-inline-tabs" data-target="supplier-detail-tabs">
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
                                                        on:click=move |_| close_supplier_tab(&open_tabs, &active_tab_id, &close_id)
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
                                        <h2 class="tc-page-title tc-fs-16">
                                            {move || {
                                                tab_id_sv.with_value(|tid| {
                                                    read_supplier_tab(&open_tabs, tid, |t| t.title.clone())
                                                })
                                                .unwrap_or_else(|| "Supplier".to_string())
                                            }}
                                        </h2>
                                        <p class="tc-page-subtitle tc-mono">
                                            {move || {
                                                tab_id_sv.with_value(|tid| {
                                                    read_supplier_tab(&open_tabs, tid, |t| {
                                                        match t.supplier_id {
                                                            Some(id) if t.loading_detail => format!("{id} (loading...)"),
                                                            Some(id) => id.to_string(),
                                                            None => "POST /api/v1/suppliers".to_string(),
                                                        }
                                                    })
                                                })
                                                .unwrap_or_default()
                                            }}
                                        </p>
                                    </div>
                                </div>

                                {move || {
                                    tab_id_sv.with_value(|tid| {
                                        read_supplier_tab(&open_tabs, tid, |t| t.error.clone())
                                    })
                                    .flatten()
                                    .map(|msg| view! {
                                        <div class="tc-alert-error" role="alert" data-target="supplier-form-error">
                                            {msg}
                                        </div>
                                    })
                                }}

                                {move || {
                                    tab_id_sv.with_value(|tid| {
                                        read_supplier_tab(&open_tabs, tid, |t| t.notice.clone())
                                    })
                                    .flatten()
                                    .map(|msg| view! {
                                        <div class="tc-alert-success" role="status" data-target="supplier-form-notice">
                                            {msg}
                                        </div>
                                    })
                                }}

                                <div class="tc-inline-tabs" data-target="supplier-drawer-subtabs">
                                    {
                                        [
                                            (DrawerSection::Details, "Details", "supplier-tab-details"),
                                            (DrawerSection::Products, "Products & Prices", "supplier-tab-products"),
                                            (DrawerSection::Calendar, "Calendar", "supplier-tab-calendar"),
                                        ]
                                        .into_iter()
                                        .map(|(sec, label, target)| {
                                            view! {
                                                <button
                                                    type="button"
                                                    data-target=target
                                                    class=move || {
                                                        let active = tab_id_sv
                                                            .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.section == sec))
                                                            .unwrap_or(false);
                                                        if active {
                                                            "tc-inline-tab tc-inline-tab-active"
                                                        } else {
                                                            "tc-inline-tab"
                                                        }
                                                    }
                                                    on:click=move |_| {
                                                        let tid = tab_id_sv.get_value();
                                                        let mut should_load: Option<(u64, Uuid)> = None;
                                                        let mut should_load_closures: Option<(u64, Uuid)> = None;
                                                        update_supplier_tab(&open_tabs, &tid, |t| {
                                                            t.section = sec;
                                                            if sec == DrawerSection::Products
                                                                && !t.products_loaded
                                                                && !t.products_loading
                                                                && let Some(sid) = t.supplier_id {
                                                                    should_load = Some((t.instance_id, sid));
                                                                }
                                                            if sec == DrawerSection::Calendar
                                                                && !t.closures_loaded
                                                                && !t.closures_loading
                                                                && let Some(sid) = t.supplier_id {
                                                                    should_load_closures = Some((t.instance_id, sid));
                                                                }
                                                        });
                                                        if let Some((inst_id, sid)) = should_load_closures
                                                            && let Some(session) = ctx.session.get_untracked() {
                                                                load_supplier_closures(
                                                                    session.connection,
                                                                    tid.clone(),
                                                                    inst_id,
                                                                    sid,
                                                                );
                                                            }
                                                        if let Some((inst_id, sid)) = should_load
                                                            && let Some(session) = ctx.session.get_untracked() {
                                                                load_supplier_products(
                                                                    session.connection,
                                                                    tid,
                                                                    inst_id,
                                                                    sid,
                                                                );
                                                            }
                                                    }
                                                >
                                                    {label}
                                                </button>
                                            }
                                        })
                                        .collect_view()
                                    }
                                </div>

                                {move || {
                                    let section = section_memo.get();
                                    let tid_for_fields = tab_id_sv.get_value();
                                    match section {
                                        DrawerSection::Details => view! {
                                            <form data-target="supplier-form" on:submit=on_submit class="tc-stack-md">
                                                <div class="tc-form-grid">
                                                    {supplier_text_field(&open_tabs, &tid_for_fields, "Code", "supplier-form-code", "SUP-001", false, true, |t| t.code.clone(), |t, v| t.code = v)}
                                                    {supplier_text_field(&open_tabs, &tid_for_fields, "Country *", "supplier-form-country", "BE", false, true, |t| t.country.clone(), |t, v| t.country = v)}
                                                    {supplier_text_field(&open_tabs, &tid_for_fields, "Name *", "supplier-form-name", "Nordic Components GmbH", true, true, |t| t.name.clone(), |t, v| t.name = v)}
                                                    {supplier_text_field(&open_tabs, &tid_for_fields, "Currency", "supplier-form-currency", "EUR", false, true, |t| t.currency.clone(), |t, v| t.currency = v)}
                                                    {supplier_text_field(&open_tabs, &tid_for_fields, "Payment terms (days)", "supplier-form-payment-terms", "30", false, true, |t| t.payment_terms_days.clone(), |t, v| t.payment_terms_days = v)}
                                                    {supplier_text_field(&open_tabs, &tid_for_fields, "Contact person", "supplier-form-contact-person", "Jan Weber", false, true, |t| t.contact_person.clone(), |t, v| t.contact_person = v)}
                                                    {supplier_text_field(&open_tabs, &tid_for_fields, "Tax / VAT ID", "supplier-form-tax-id", "BE0412345678", false, true, |t| t.tax_id.clone(), |t, v| t.tax_id = v)}
                                                    {supplier_text_field(&open_tabs, &tid_for_fields, "Email", "supplier-form-email", "purchasing@example.com", false, true, |t| t.email.clone(), |t, v| t.email = v)}
                                                    {supplier_text_field(&open_tabs, &tid_for_fields, "Phone", "supplier-form-phone", "+32 3 555 01 00", false, true, |t| t.phone.clone(), |t, v| t.phone = v)}

                                                    <div class="tc-form-span-2 tc-stack-xs">
                                                        <div class="tc-header-actions">
                                                            <button
                                                                type="button"
                                                                class="tc-btn tc-btn-sm"
                                                                data-target="supplier-vat-check"
                                                                disabled=move || {
                                                                    tab_id_sv
                                                                        .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.vat_checking))
                                                                        .unwrap_or(false)
                                                                }
                                                                on:click=move |_| {
                                                                    let Some(session) = ctx.session.get_untracked() else { return; };
                                                                    let tid = tab_id_sv.get_value();
                                                                    let Some(snap) = read_supplier_tab(&open_tabs, &tid, Clone::clone) else { return; };
                                                                    update_supplier_tab_instance(&open_tabs, &tid, snap.instance_id, |t| {
                                                                        t.vat_checking = true;
                                                                        t.vat_error = None;
                                                                    });
                                                                    let req = VatCheckParams {
                                                                        vat_number: snap.tax_id.trim().to_string(),
                                                                        country_code: opt_trimmed(&snap.country),
                                                                        exclude_id: snap.supplier_id,
                                                                        lookup: Some(false),
                                                                    };
                                                                    let inst = snap.instance_id;
                                                                    let conn = session.connection;
                                                                    spawn_local(async move {
                                                                        let res = match live_client(&conn) {
                                                                            Ok(c) => c.check_supplier_vat(&req).await,
                                                                            Err(e) => Err(e),
                                                                        };
                                                                        update_supplier_tab_instance(&open_tabs, &tid, inst, |t| {
                                                                            t.vat_checking = false;
                                                                            match res {
                                                                                Ok(chk) => { t.vat_check = Some(chk); }
                                                                                Err(e) => { t.vat_error = Some(e.user_message()); }
                                                                            }
                                                                        });
                                                                    });
                                                                }
                                                            >
                                                                "Check VAT"
                                                            </button>
                                                            <button
                                                                type="button"
                                                                class="tc-btn tc-btn-sm"
                                                                data-target="supplier-vat-vies"
                                                                disabled=move || {
                                                                    tab_id_sv
                                                                        .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.vat_checking))
                                                                        .unwrap_or(false)
                                                                }
                                                                on:click=move |_| {
                                                                    let Some(session) = ctx.session.get_untracked() else { return; };
                                                                    let tid = tab_id_sv.get_value();
                                                                    let Some(snap) = read_supplier_tab(&open_tabs, &tid, Clone::clone) else { return; };
                                                                    update_supplier_tab_instance(&open_tabs, &tid, snap.instance_id, |t| {
                                                                        t.vat_checking = true;
                                                                        t.vat_error = None;
                                                                    });
                                                                    let req = VatCheckParams {
                                                                        vat_number: snap.tax_id.trim().to_string(),
                                                                        country_code: opt_trimmed(&snap.country),
                                                                        exclude_id: snap.supplier_id,
                                                                        lookup: Some(true),
                                                                    };
                                                                    let inst = snap.instance_id;
                                                                    let conn = session.connection;
                                                                    spawn_local(async move {
                                                                        let res = match live_client(&conn) {
                                                                            Ok(c) => c.check_supplier_vat(&req).await,
                                                                            Err(e) => Err(e),
                                                                        };
                                                                        update_supplier_tab_instance(&open_tabs, &tid, inst, |t| {
                                                                            t.vat_checking = false;
                                                                            match res {
                                                                                Ok(chk) => { t.vat_check = Some(chk); }
                                                                                Err(e) => { t.vat_error = Some(e.user_message()); }
                                                                            }
                                                                        });
                                                                    });
                                                                }
                                                            >
                                                                "VIES Lookup"
                                                            </button>
                                                        </div>
                                                        {move || {
                                                            tab_id_sv
                                                                .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.vat_error.clone()))
                                                                .flatten()
                                                                .map(|msg| view! { <div class="tc-alert-error">{msg}</div> })
                                                        }}
                                                        {move || {
                                                            tab_id_sv
                                                                .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.vat_check.clone()))
                                                                .flatten()
                                                                .map(|chk| {
                                                                    let badge_cls = match chk.status {
                                                                        VatStatus::Valid | VatStatus::FormatOk => "tc-badge tc-badge-success",
                                                                        VatStatus::BadFormat | VatStatus::BadChecksum => "tc-badge tc-badge-error",
                                                                        _ => "tc-badge",
                                                                    };
                                                                    let status_txt = chk.status.as_str().to_string();
                                                                    let norm = chk.normalized.clone();
                                                                    let dup_count = chk.duplicates.len();
                                                                    let vies_info = chk.vies.clone();
                                                                    view! {
                                                                        <div class="tc-card" style="padding: var(--space-sm); font-size: 12px;" data-target="supplier-vat-result">
                                                                            <div class="tc-header-actions">
                                                                                <span class=badge_cls>{status_txt}</span>
                                                                                {norm.map(|n| view! { <span class="tc-mono">{n}</span> })}
                                                                                {chk.message.map(|m| view! { <span>{m}</span> })}
                                                                                {(dup_count > 0).then(|| view! {
                                                                                    <span class="tc-badge tc-badge-warning">{format!("{dup_count} duplicate(s)")}</span>
                                                                                })}
                                                                            </div>
                                                                            {vies_info.map(|v| {
                                                                                let can_apply = v.state == ViesState::Valid && v.name.as_ref().is_some_and(|n| !n.trim().is_empty());
                                                                                let v_name = v.name.clone().unwrap_or_default();
                                                                                let v_addr = v.address.clone().unwrap_or_default();
                                                                                view! {
                                                                                    <div style="margin-top: 6px; display: flex; justify-content: space-between; align-items: center; gap: var(--space-xs);">
                                                                                        <span>{format!("VIES ({}): {} {}", v.state.as_str(), v_name, v_addr)}</span>
                                                                                        {can_apply.then(|| view! {
                                                                                            <button
                                                                                                type="button"
                                                                                                class="tc-btn tc-btn-sm"
                                                                                                data-target="supplier-vat-apply"
                                                                                                on:click=move |_| {
                                                                                                    let apply_name = v_name.clone();
                                                                                                    let tid = tab_id_sv.get_value();
                                                                                                    update_supplier_tab(&open_tabs, &tid, |t| {
                                                                                                        if !apply_name.trim().is_empty() {
                                                                                                            t.name = apply_name;
                                                                                                            t.mark_dirty();
                                                                                                        }
                                                                                                    });
                                                                                                }
                                                                                            >
                                                                                                "Use registered name"
                                                                                            </button>
                                                                                        })}
                                                                                    </div>
                                                                                }
                                                                            })}
                                                                        </div>
                                                                    }
                                                                })
                                                        }}
                                                    </div>

                                                    <div class="tc-field tc-form-span-2">
                                                        <label class="tc-label" for="supplier-form-notes">"Notes"</label>
                                                        <textarea
                                                            id="supplier-form-notes"
                                                            data-target="supplier-form-notes"
                                                            class="tc-input"
                                                            rows="3"
                                                            placeholder="Internal purchasing notes..."
                                                            prop:value=move || {
                                                                tab_id_sv
                                                                    .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.notes.clone()))
                                                                    .unwrap_or_default()
                                                            }
                                                            on:input=move |ev| {
                                                                let val = event_target_value(&ev);
                                                                tab_id_sv.with_value(|tid| {
                                                                    update_supplier_tab(&open_tabs, tid, |t| {
                                                                        t.notes = val;
                                                                        t.mark_dirty();
                                                                    });
                                                                });
                                                            }
                                                        />
                                                    </div>
                                                </div>

                                                <Show when=move || {
                                                    tab_id_sv
                                                        .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.supplier_id.is_some()))
                                                        .unwrap_or(false)
                                                }>
                                                    <label class="tc-checkbox-row" for="supplier-form-active">
                                                        <input
                                                            id="supplier-form-active"
                                                            data-target="supplier-form-active"
                                                            type="checkbox"
                                                            prop:checked=move || {
                                                                tab_id_sv
                                                                    .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.active))
                                                                    .unwrap_or(true)
                                                            }
                                                            on:change=move |ev| {
                                                                let checked = event_target_checked(&ev);
                                                                tab_id_sv.with_value(|tid| {
                                                                    update_supplier_tab(&open_tabs, tid, |t| {
                                                                        t.active = checked;
                                                                        t.mark_dirty();
                                                                    });
                                                                });
                                                            }
                                                        />
                                                        <span>"Active"</span>
                                                    </label>
                                                </Show>

                                                <div class="tc-form-actions">
                                                    <button
                                                        type="button"
                                                        data-target="supplier-form-cancel"
                                                        class="tc-btn"
                                                        on:click=move |_| {
                                                            tab_id_sv.with_value(|tid| close_supplier_tab(&open_tabs, &active_tab_id, tid));
                                                        }
                                                    >
                                                        "Cancel"
                                                    </button>
                                                    <button
                                                        type="submit"
                                                        data-target="supplier-form-save"
                                                        class="tc-btn tc-btn-primary"
                                                        disabled=move || {
                                                            tab_id_sv
                                                                .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.supplier_update_pending()))
                                                                .unwrap_or(false)
                                                        }
                                                    >
                                                        {move || {
                                                            if tab_id_sv
                                                                .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.saving))
                                                                .unwrap_or(false)
                                                            {
                                                                "Saving..."
                                                            } else {
                                                                "Save"
                                                            }
                                                        }}
                                                    </button>
                                                </div>
                                            </form>
                                            <CustomFieldsSection
                                                entity=CustomFieldEntity::Supplier
                                                record_id=Signal::derive({
                                                    let tid = tab_id_sv.get_value();
                                                    move || read_supplier_tab(&open_tabs, &tid, |t| t.supplier_id).flatten()
                                                })
                                            />
                                        }.into_any(),
                                        DrawerSection::Calendar => {
                                            let tid_cal = tab_id_sv.get_value();
                                            view! {
                                                <div data-target="supplier-calendar-panel" class="tc-stack-md">
                                                    <Show
                                                        when=move || {
                                                            tab_id_sv
                                                                .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.supplier_id.is_some()))
                                                                .unwrap_or(false)
                                                        }
                                                        fallback=|| view! {
                                                            <div class="tc-muted tc-fs-13" data-target="supplier-calendar-hint">
                                                                "Save the supplier details first before managing its calendar."
                                                            </div>
                                                        }
                                                    >
                                                        {move || {
                                                            tab_id_sv
                                                                .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.calendar_error.clone()))
                                                                .flatten()
                                                                .map(|msg| view! {
                                                                    <div class="tc-alert-error" role="alert" data-target="supplier-calendar-error">{msg}</div>
                                                                })
                                                        }}
                                                        {move || {
                                                            tab_id_sv
                                                                .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.calendar_notice.clone()))
                                                                .flatten()
                                                                .map(|msg| view! {
                                                                    <div class="tc-alert-success" role="status" data-target="supplier-calendar-notice">{msg}</div>
                                                                })
                                                        }}

                                                        <form class="tc-stack-sm" data-target="supplier-order-days-form" on:submit=on_order_days_save>
                                                            <span class="tc-text-sm">"Order days (days on which orders are placed with this supplier)"</span>
                                                            <div class="tc-header-actions">
                                                                {(1..=7_i32).map(|day| {
                                                                    let label = WEEKDAY_LABELS[(day - 1) as usize];
                                                                    let cb_id = format!("supplier-order-day-{day}");
                                                                    view! {
                                                                        <label class="tc-checkbox-row" for=cb_id.clone()>
                                                                            <input
                                                                                id=cb_id.clone()
                                                                                data-target=cb_id.clone()
                                                                                type="checkbox"
                                                                                prop:checked=move || {
                                                                                    tab_id_sv
                                                                                        .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.order_weekdays.contains(&day)))
                                                                                        .unwrap_or(false)
                                                                                }
                                                                                on:change=move |ev| {
                                                                                    let checked = event_target_checked(&ev);
                                                                                    tab_id_sv.with_value(|tid| {
                                                                                        update_supplier_tab(&open_tabs, tid, |t| {
                                                                                            t.set_order_weekday(day, checked);
                                                                                        });
                                                                                    });
                                                                                }
                                                                            />
                                                                            <span>{label}</span>
                                                                        </label>
                                                                    }
                                                                }).collect_view()}
                                                            </div>
                                                            <div class="tc-form-actions">
                                                                <button
                                                                    type="submit"
                                                                    data-target="supplier-order-days-save"
                                                                    class="tc-btn tc-btn-sm tc-btn-primary"
                                                                    disabled=move || {
                                                                        tab_id_sv
                                                                            .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.supplier_update_pending()))
                                                                            .unwrap_or(false)
                                                                    }
                                                                >
                                                                    "Save order days"
                                                                </button>
                                                            </div>
                                                        </form>

                                                        <span class="tc-text-sm">"Closures (supplier cannot accept or ship orders)"</span>
                                                        {move || {
                                                            tab_id_sv
                                                                .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.closures_error.clone()))
                                                                .flatten()
                                                                .map(|msg| view! {
                                                                    <div class="tc-alert-error" role="alert" data-target="supplier-closures-error">{msg}</div>
                                                                })
                                                        }}
                                                        <table class="tc-table" data-target="supplier-closures-table">
                                                            <thead><tr><th>"From"</th><th>"To"</th><th>"Reason"</th><th>"Actions"</th></tr></thead>
                                                            <tbody>
                                                                {move || {
                                                                    let rows = tab_id_sv
                                                                        .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.closures.clone()))
                                                                        .unwrap_or_default();
                                                                    rows.into_iter().map(|c| {
                                                                        let cid = c.id;
                                                                        view! {
                                                                            <tr>
                                                                                <td>{c.starts_on.to_string()}</td>
                                                                                <td>{c.ends_on.to_string()}</td>
                                                                                <td>{c.reason.clone()}</td>
                                                                                <td>
                                                                                    <button
                                                                                        type="button"
                                                                                        class="tc-btn tc-btn-sm tc-btn-danger"
                                                                                        data-target=format!("supplier-closure-delete-{cid}")
                                                                                        disabled=move || {
                                                                                            tab_id_sv
                                                                                                .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.closures_busy))
                                                                                                .unwrap_or(false)
                                                                                        }
                                                                                        on:click=move |_| {
                                                                                            let Some(session) = ctx.session.get_untracked() else { return; };
                                                                                            let tid = tab_id_sv.get_value();
                                                                                            let Some(snap) = read_supplier_tab(&open_tabs, &tid, Clone::clone) else { return; };
                                                                                            let Some(sid) = snap.supplier_id else { return; };
                                                                                            let inst = snap.instance_id;
                                                                                            update_supplier_tab(&open_tabs, &tid, |t| {
                                                                                                t.closures_busy = true;
                                                                                                t.calendar_error = None;
                                                                                                t.calendar_notice = None;
                                                                                            });
                                                                                            let connection = session.connection;
                                                                                            spawn_local(async move {
                                                                                                let res = match live_client(&connection) {
                                                                                                    Ok(client) => client.delete_supplier_closure(sid, cid).await,
                                                                                                    Err(err) => Err(err),
                                                                                                };
                                                                                                let ok = res.is_ok();
                                                                                                update_supplier_tab_instance(&open_tabs, &tid, inst, |t| {
                                                                                                    t.closures_busy = false;
                                                                                                    match res {
                                                                                                        Ok(()) => t.calendar_notice = Some("Closure deleted.".to_string()),
                                                                                                        Err(err) => t.calendar_error = Some(err.user_message()),
                                                                                                    }
                                                                                                });
                                                                                                if ok {
                                                                                                    load_supplier_closures(connection, tid, inst, sid);
                                                                                                }
                                                                                            });
                                                                                        }
                                                                                    >
                                                                                        "Delete"
                                                                                    </button>
                                                                                </td>
                                                                            </tr>
                                                                        }
                                                                    }).collect_view()
                                                                }}
                                                            </tbody>
                                                        </table>
                                                        <Show when=move || {
                                                            tab_id_sv
                                                                .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.closures_loaded && t.closures.is_empty() && t.closures_error.is_none()))
                                                                .unwrap_or(false)
                                                        }>
                                                            <p class="tc-muted" data-target="supplier-closures-empty">"No closures registered."</p>
                                                        </Show>

                                                        <form class="tc-form" data-target="supplier-closure-form" on:submit=on_closure_add>
                                                            <div class="tc-form-row">
                                                                <label class="tc-field"><span>"From *"</span>
                                                                    <input class="tc-input" type="date" data-target="supplier-closure-from"
                                                                        prop:value=move || tab_id_sv.with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.closure_from.clone())).unwrap_or_default()
                                                                        on:input=move |ev| {
                                                                            let v = event_target_value(&ev);
                                                                            tab_id_sv.with_value(|tid| update_supplier_tab(&open_tabs, tid, |t| t.closure_from = v));
                                                                        } /></label>
                                                                <label class="tc-field"><span>"To (blank = single day)"</span>
                                                                    <input class="tc-input" type="date" data-target="supplier-closure-to"
                                                                        prop:value=move || tab_id_sv.with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.closure_to.clone())).unwrap_or_default()
                                                                        on:input=move |ev| {
                                                                            let v = event_target_value(&ev);
                                                                            tab_id_sv.with_value(|tid| update_supplier_tab(&open_tabs, tid, |t| t.closure_to = v));
                                                                        } /></label>
                                                                {supplier_text_field(&open_tabs, &tid_cal, "Reason", "supplier-closure-reason", "Summer shutdown", false, false, |t| t.closure_reason.clone(), |t, v| t.closure_reason = v)}
                                                            </div>
                                                            <div class="tc-form-actions">
                                                                <button
                                                                    type="submit"
                                                                    data-target="supplier-closure-add"
                                                                    class="tc-btn tc-btn-sm tc-btn-primary"
                                                                    disabled=move || {
                                                                        tab_id_sv
                                                                            .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.closures_busy))
                                                                            .unwrap_or(false)
                                                                    }
                                                                >
                                                                    "Add closure"
                                                                </button>
                                                            </div>
                                                        </form>
                                                    </Show>
                                                </div>
                                            }.into_any()
                                        }
                                        DrawerSection::Products => {
                                            view! {
                                                <div data-target="supplier-products-panel" class="tc-stack-md">
                                                    <Show
                                                        when=move || {
                                                            tab_id_sv
                                                                .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.supplier_id.is_some()))
                                                                .unwrap_or(false)
                                                        }
                                                        fallback=|| view! {
                                                            <div class="tc-muted tc-fs-13">
                                                                "Save the supplier details first before adding product prices."
                                                            </div>
                                                        }
                                                    >
                                                        <div style="display: flex; justify-content: space-between; align-items: center; gap: var(--space-sm);">
                                                            <span class="tc-text-sm">
                                                                "Supplier price list entries"
                                                            </span>
                                                            <button
                                                                type="button"
                                                                data-target="supplier-price-add"
                                                                class="tc-btn tc-btn-sm tc-btn-primary"
                                                                on:click=move |_| {
                                                                    let default_pid = catalog_products
                                                                        .with_untracked(|list| list.first().map(|p| p.id.to_string()))
                                                                        .unwrap_or_default();
                                                                    tab_id_sv.with_value(|tid| {
                                                                        update_supplier_tab(&open_tabs, tid, |t| {
                                                                            t.reset_price_form(&default_pid);
                                                                        });
                                                                    });
                                                                }
                                                            >
                                                                "+ Add Price"
                                                            </button>
                                                        </div>

                                                        {move || {
                                                            tab_id_sv
                                                                .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.products_error.clone()))
                                                                .flatten()
                                                                .map(|msg| view! {
                                                                    <div class="tc-alert-error" role="alert" data-target="supplier-products-error">
                                                                        {msg}
                                                                    </div>
                                                                })
                                                        }}

                                                        <div class="tc-table-wrap" data-target="supplier-products-table">
                                                            <table class="tc-table">
                                                                <thead>
                                                                    <tr>
                                                                        <th>"Product"</th>
                                                                        <th class="tc-num">"Price"</th>
                                                                        <th class="tc-num">"MOQ"</th>
                                                                        <th class="tc-num">"Lead"</th>
                                                                        <th>""</th>
                                                                    </tr>
                                                                </thead>
                                                                <tbody>
                                                                    {move || {
                                                                        let state = tab_id_sv.with_value(|tid| {
                                                                            read_supplier_tab(&open_tabs, tid, |t| {
                                                                                (t.products_loading, t.products.clone())
                                                                            })
                                                                        });
                                                                        let Some((prod_loading, products)) = state else {
                                                                            return view! { <tr><td colspan="5"></td></tr> }.into_any();
                                                                        };
                                                                        if prod_loading && products.is_empty() {
                                                                            return view! {
                                                                                <tr>
                                                                                    <td colspan="5" class="tc-text-center tc-muted">
                                                                                        "Loading supplier prices..."
                                                                                    </td>
                                                                                </tr>
                                                                            }.into_any();
                                                                        }
                                                                        if products.is_empty() {
                                                                            return view! {
                                                                                <tr>
                                                                                    <td colspan="5" class="tc-text-center tc-muted">
                                                                                        "No product prices configured yet."
                                                                                    </td>
                                                                                </tr>
                                                                            }.into_any();
                                                                        }
                                                                        products.into_iter().map(|entry| {
                                                                            let edit_entry = entry.clone();
                                                                            let del_pid = entry.product_id;
                                                                            let del_code = entry.product_code.clone();
                                                                            let row_target = format!("supplier-product-row-{}", entry.product_code);
                                                                            view! {
                                                                                <tr data-target=row_target>
                                                                                    <td>
                                                                                        <div class="tc-mono">{entry.product_code}</div>
                                                                                        <div class="tc-text-xs">
                                                                                            {entry.product_name}
                                                                                            {if entry.is_preferred { " · Preferred" } else { "" }}
                                                                                            {if entry.price_on_request { " · On request" } else { "" }}
                                                                                            {if entry.price_is_indicative { " · Indicative" } else { "" }}
                                                                                        </div>
                                                                                    </td>
                                                                                    <td class="tc-num tc-mono">{match entry.unit_price { Some(price) => format!("{} {}", price, entry.currency), None => "—".to_string() }}</td>
                                                                                    <td class="tc-num tc-mono">{entry.moq.to_string()}</td>
                                                                                    <td class="tc-num tc-mono">{format!("{}d", entry.lead_time_days)}</td>
                                                                                    <td>
                                                                                        <div class="tc-header-actions">
                                                                                            <button
                                                                                                type="button"
                                                                                                class="tc-btn tc-btn-sm"
                                                                                                data-target=format!("supplier-price-sets-open-{del_code}")
                                                                                                aria-expanded=move || {
                                                                                                    tab_id_sv
                                                                                                        .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.price_sets_for == Some(del_pid)))
                                                                                                        .unwrap_or(false)
                                                                                                        .to_string()
                                                                                                }
                                                                                                on:click=move |_| {
                                                                                                    tab_id_sv.with_value(|tid| {
                                                                                                        update_supplier_tab(&open_tabs, tid, |t| {
                                                                                                            t.price_sets_for = (t.price_sets_for != Some(del_pid)).then_some(del_pid);
                                                                                                        });
                                                                                                    });
                                                                                                }
                                                                                            >
                                                                                                "Prices"
                                                                                            </button>
                                                                                            <button
                                                                                                type="button"
                                                                                                class="tc-btn tc-btn-sm"
                                                                                                on:click=move |_| {
                                                                                                    tab_id_sv.with_value(|tid| {
                                                                                                        update_supplier_tab(&open_tabs, tid, |t| {
                                                                                                            t.populate_price_form(&edit_entry);
                                                                                                        });
                                                                                                    });
                                                                                                }
                                                                                            >
                                                                                                "Edit"
                                                                                            </button>
                                                                                            <button
                                                                                                type="button"
                                                                                                class="tc-btn tc-btn-sm tc-btn-danger"
                                                                                                data-target=format!("supplier-price-delete-{del_code}")
                                                                                                on:click=move |_| {
                                                                                                    let Some(session) = ctx.session.get_untracked() else { return; };
                                                                                                    let tid = tab_id_sv.get_value();
                                                                                                    let Some(snap) = read_supplier_tab(&open_tabs, &tid, Clone::clone) else { return; };
                                                                                                    let Some(sid) = snap.supplier_id else { return; };
                                                                                                    let inst = snap.instance_id;
                                                                                                    let conn = session.connection;
                                                                                                    spawn_local(async move {
                                                                                                        let res = match live_client(&conn) {
                                                                                                            Ok(c) => c.delete_supplier_product(sid, del_pid).await,
                                                                                                            Err(e) => Err(e),
                                                                                                        };
                                                                                                        update_supplier_tab_instance(&open_tabs, &tid, inst, |t| {
                                                                                                            match res {
                                                                                                                Ok(()) => {
                                                                                                                    t.products.retain(|p| p.product_id != del_pid);
                                                                                                                    if t.price_sets_for == Some(del_pid) {
                                                                                                                        t.price_sets_for = None;
                                                                                                                    }
                                                                                                                    t.products_error = None;
                                                                                                                    t.notice = Some("Supplier price removed.".to_string());
                                                                                                                }
                                                                                                                Err(e) => {
                                                                                                                    t.products_error = Some(e.user_message());
                                                                                                                }
                                                                                                            }
                                                                                                        });
                                                                                                    });
                                                                                                }
                                                                                            >
                                                                                                "Remove"
                                                                                            </button>
                                                                                        </div>
                                                                                    </td>
                                                                                </tr>
                                                                            }
                                                                        }).collect_view().into_any()
                                                                    }}
                                                                </tbody>
                                                            </table>
                                                        </div>

                                                        {move || {
                                                            // Keyed by product: only the chosen product and the supplier are read.
                                                            let chosen = tab_id_sv.with_value(|tid| {
                                                                read_supplier_tab(&open_tabs, tid, |t| {
                                                                    let pid = t.price_sets_for?;
                                                                    let sid = t.supplier_id?;
                                                                    let entry = t.products.iter().find(|p| p.product_id == pid)?;
                                                                    Some((sid, pid, entry.product_code.clone(), entry.currency.clone(), entry.moq, t.instance_id))
                                                                })
                                                            }).flatten();
                                                            chosen.map(|(sid, pid, code, currency, moq, inst)| {
                                                                let on_changed = Callback::new(move |()| {
                                                                    if let Some(session) = ctx.session.get_untracked() {
                                                                        load_supplier_products(session.connection, tab_id_sv.get_value(), inst, sid);
                                                                    }
                                                                });
                                                                view! {
                                                                    <SupplierPriceSets supplier_id=sid product_id=pid product_code=code currency=currency moq=moq on_changed=on_changed />
                                                                }
                                                            })
                                                        }}

                                                        <Show when=move || {
                                                            tab_id_sv
                                                                .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.price_form_open))
                                                                .unwrap_or(false)
                                                        }>
                                                            {
                                                                let tid_price_fields = tab_id_sv.get_value();
                                                                view! {
                                                                    <form
                                                                        data-target="supplier-price-form"
                                                                        class="tc-card tc-stack-md"
                                                                        on:submit=on_price_submit
                                                                    >
                                                                        <div class="tc-form-grid">
                                                                            <Show when=move || !catalog_products.with(Vec::is_empty)>
                                                                                <div class="tc-field tc-form-span-2">
                                                                                    <label class="tc-label" for="supplier-price-product-select">"Product"</label>
                                                                                    <select
                                                                                        id="supplier-price-product-select"
                                                                                        data-target="supplier-price-product-select"
                                                                                        class="tc-select"
                                                                                        prop:value=move || {
                                                                                            tab_id_sv
                                                                                                .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.price_product_id.clone()))
                                                                                                .unwrap_or_default()
                                                                                        }
                                                                                        on:change=move |ev| {
                                                                                            let val = event_target_value(&ev);
                                                                                            tab_id_sv.with_value(|tid| {
                                                                                                update_supplier_tab(&open_tabs, tid, |t| {
                                                                                                    t.price_product_id = val;
                                                                                                });
                                                                                            });
                                                                                        }
                                                                                    >
                                                                                        <option value="">"Select product or enter UUID below..."</option>
                                                                                        {move || catalog_products.get().into_iter().map(|p| {
                                                                                            let pid = p.id.to_string();
                                                                                            let label = format!("{} · {}", p.code, p.name);
                                                                                            view! {
                                                                                                <option value=pid>{label}</option>
                                                                                            }
                                                                                        }).collect_view()}
                                                                                    </select>
                                                                                </div>
                                                                            </Show>

                                                                            {supplier_text_field(&open_tabs, &tid_price_fields, "Product ID *", "supplier-price-product-id", "01900000-0000-7000-8000-000000000000", true, false, |t| t.price_product_id.clone(), |t, v| t.price_product_id = v)}
                                                                            {supplier_text_field(&open_tabs, &tid_price_fields, "List price (starts today when changed)", "supplier-price-unit-price", "12.50", false, false, |t| t.price_unit_price.clone(), |t, v| t.price_unit_price = v)}
                                                                            {supplier_text_field(&open_tabs, &tid_price_fields, "Currency", "supplier-price-currency", "EUR", false, false, |t| t.price_currency.clone(), |t, v| t.price_currency = v)}
                                                                            {supplier_text_field(&open_tabs, &tid_price_fields, "MOQ", "supplier-price-moq", "1", false, false, |t| t.price_moq.clone(), |t, v| t.price_moq = v)}
                                                                            {supplier_text_field(&open_tabs, &tid_price_fields, "Lead time (days)", "supplier-price-lead-time", "0", false, false, |t| t.price_lead_time_days.clone(), |t, v| t.price_lead_time_days = v)}
                                                                            {supplier_text_field(&open_tabs, &tid_price_fields, "Supplier SKU", "supplier-price-code", "SUP-SKU", false, false, |t| t.price_supplier_product_code.clone(), |t, v| t.price_supplier_product_code = v)}
                                                                            {supplier_text_field(&open_tabs, &tid_price_fields, "Supplier item name", "supplier-price-name", "Vendor product name", false, false, |t| t.price_supplier_product_name.clone(), |t, v| t.price_supplier_product_name = v)}
                                                                            {supplier_text_field(&open_tabs, &tid_price_fields, "Order multiple", "supplier-price-order-multiple", "", false, false, |t| t.price_order_multiple.clone(), |t, v| t.price_order_multiple = v)}
                                                                            {supplier_text_field(&open_tabs, &tid_price_fields, "Link to the supplier's page", "supplier-price-url", "https://", true, false, |t| t.price_url.clone(), |t, v| t.price_url = v)}
                                                                        </div>

                                                                        <label class="tc-checkbox-row" for="supplier-price-preferred">
                                                                            <input
                                                                                id="supplier-price-preferred"
                                                                                data-target="supplier-price-preferred"
                                                                                type="checkbox"
                                                                                prop:checked=move || {
                                                                                    tab_id_sv
                                                                                        .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.price_is_preferred))
                                                                                        .unwrap_or(false)
                                                                                }
                                                                                on:change=move |ev| {
                                                                                    let checked = event_target_checked(&ev);
                                                                                    tab_id_sv.with_value(|tid| {
                                                                                        update_supplier_tab(&open_tabs, tid, |t| {
                                                                                            t.price_is_preferred = checked;
                                                                                        });
                                                                                    });
                                                                                }
                                                                            />
                                                                            <span>"Preferred supplier for this product"</span>
                                                                        </label>

                                                                        <label class="tc-checkbox-row" for="supplier-price-on-request">
                                                                            <input
                                                                                id="supplier-price-on-request"
                                                                                data-target="supplier-price-on-request"
                                                                                type="checkbox"
                                                                                prop:checked=move || {
                                                                                    tab_id_sv
                                                                                        .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.price_on_request))
                                                                                        .unwrap_or(false)
                                                                                }
                                                                                on:change=move |ev| {
                                                                                    let checked = event_target_checked(&ev);
                                                                                    tab_id_sv.with_value(|tid| {
                                                                                        update_supplier_tab(&open_tabs, tid, |t| {
                                                                                            t.price_on_request = checked;
                                                                                        });
                                                                                    });
                                                                                }
                                                                            />
                                                                            <span>"Price on request (no list price)"</span>
                                                                        </label>

                                                                        <label class="tc-checkbox-row" for="supplier-price-indicative">
                                                                            <input
                                                                                id="supplier-price-indicative"
                                                                                data-target="supplier-price-indicative"
                                                                                type="checkbox"
                                                                                prop:checked=move || {
                                                                                    tab_id_sv
                                                                                        .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.price_is_indicative))
                                                                                        .unwrap_or(false)
                                                                                }
                                                                                on:change=move |ev| {
                                                                                    let checked = event_target_checked(&ev);
                                                                                    tab_id_sv.with_value(|tid| {
                                                                                        update_supplier_tab(&open_tabs, tid, |t| {
                                                                                            t.price_is_indicative = checked;
                                                                                        });
                                                                                    });
                                                                                }
                                                                            />
                                                                            <span>"The list price is indicative"</span>
                                                                        </label>

                                                                        <label class="tc-checkbox-row" for="supplier-price-non-discountable">
                                                                            <input
                                                                                id="supplier-price-non-discountable"
                                                                                data-target="supplier-price-non-discountable"
                                                                                type="checkbox"
                                                                                prop:checked=move || {
                                                                                    tab_id_sv
                                                                                        .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.price_non_discountable))
                                                                                        .unwrap_or(false)
                                                                                }
                                                                                on:change=move |ev| {
                                                                                    let checked = event_target_checked(&ev);
                                                                                    tab_id_sv.with_value(|tid| {
                                                                                        update_supplier_tab(&open_tabs, tid, |t| {
                                                                                            t.price_non_discountable = checked;
                                                                                        });
                                                                                    });
                                                                                }
                                                                            />
                                                                            <span>"The supplier's discount does not apply"</span>
                                                                        </label>

                                                                        <div class="tc-form-actions">
                                                                            <button
                                                                                type="button"
                                                                                data-target="supplier-price-cancel"
                                                                                class="tc-btn tc-btn-sm"
                                                                                on:click=move |_| {
                                                                                    tab_id_sv.with_value(|tid| {
                                                                                        update_supplier_tab(&open_tabs, tid, |t| {
                                                                                            t.price_form_open = false;
                                                                                        });
                                                                                    });
                                                                                }
                                                                            >
                                                                                "Cancel"
                                                                            </button>
                                                                            <button
                                                                                type="submit"
                                                                                data-target="supplier-price-save"
                                                                                class="tc-btn tc-btn-sm tc-btn-primary"
                                                                                disabled=move || {
                                                                                    tab_id_sv
                                                                                        .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.price_saving))
                                                                                        .unwrap_or(false)
                                                                                }
                                                                            >
                                                                                {move || {
                                                                                    if tab_id_sv
                                                                                        .with_value(|tid| read_supplier_tab(&open_tabs, tid, |t| t.price_saving))
                                                                                        .unwrap_or(false)
                                                                                    {
                                                                                        "Saving..."
                                                                                    } else {
                                                                                        "Save Price"
                                                                                    }
                                                                                }}
                                                                            </button>
                                                                        </div>
                                                                    </form>
                                                                }
                                                            }
                                                        </Show>
                                                    </Show>
                                                </div>
                                            }.into_any()
                                        }
                                    }
                                }}
                            </aside>
                        }
                    })}
                </div>
            </Show>
        </div>
    }
}

#[allow(clippy::too_many_arguments)]
fn supplier_text_field(
    tabs: &RwSignal<Vec<SupplierTab>>,
    tab_id: &str,
    label: &'static str,
    target: &'static str,
    placeholder: &'static str,
    span_two: bool,
    mark_dirty: bool,
    get: fn(&SupplierTab) -> String,
    set: fn(&mut SupplierTab, String),
) -> impl IntoView + use<> {
    let tabs = *tabs;
    let tid_read = tab_id.to_string();
    let tid_write = tab_id.to_string();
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
                prop:value=move || read_supplier_tab(&tabs, &tid_read, get).unwrap_or_default()
                on:input=move |ev| {
                    let val = event_target_value(&ev);
                    update_supplier_tab(&tabs, &tid_write, |tab| {
                        set(tab, val);
                        if mark_dirty {
                            tab.mark_dirty();
                        }
                    });
                }
            />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tab_with_days(days: &[i32]) -> SupplierTab {
        let mut tab = SupplierTab::new_draft(1);
        tab.name = "Acme".to_string();
        tab.supplier_id = Some(Uuid::nil());
        tab.version = Some(3);
        tab.order_weekdays = days.to_vec();
        tab
    }

    #[test]
    fn the_product_form_sends_the_terms_and_may_leave_the_price() {
        let mut tab = SupplierTab::new_draft(1);
        tab.reset_price_form(&Uuid::nil().to_string());
        tab.price_order_multiple = "5".into();
        tab.price_url = " https://acme.example/p ".into();
        tab.price_is_indicative = true;
        let (_, req) = tab.to_price_request().unwrap();
        assert_eq!(req.unit_price, None, "an empty price keeps the prices");
        assert_eq!(req.order_multiple.unwrap().to_string(), "5");
        assert_eq!(req.url.as_deref(), Some("https://acme.example/p"));
        assert_eq!(
            (
                req.price_on_request,
                req.price_is_indicative,
                req.non_discountable
            ),
            (Some(false), Some(true), Some(false))
        );

        tab.price_order_multiple.clear();
        tab.price_unit_price = "12.5".into();
        let (_, req) = tab.to_price_request().unwrap();
        assert_eq!(req.unit_price.unwrap().to_string(), "12.5");
        assert!(req.order_multiple.unwrap().is_zero(), "empty removes it");

        tab.price_url = "http://acme.example".into();
        assert!(tab.to_price_request().is_err());
    }

    #[test]
    fn order_day_edits_count_as_unsaved_until_saved() {
        let mut tab = SupplierTab::new_draft(1);
        tab.set_order_weekday(2, true);
        assert!(tab.dirty);
        let submitted = tab.edit_generation;
        let saved: Supplier = serde_json::from_value(serde_json::json!({
            "id": Uuid::nil(), "company_id": Uuid::nil(), "code": "S1", "name": "Supplier", "country": "BE", "currency": "EUR",
            "email": "", "phone": "", "contact_person": "", "payment_terms_days": 30, "tax_id": "",
            "active": true, "notes": "", "order_weekdays": [2], "version": 7,
            "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-01-01T00:00:00Z"
        }))
        .unwrap();

        // A day picked while the save was pending stays selected and unsaved.
        tab.set_order_weekday(4, true);
        tab.apply_order_days_saved(&saved, submitted);
        assert_eq!(tab.order_weekdays, vec![2, 4]);
        assert!(tab.dirty);
        assert_eq!(tab.version, Some(7));

        tab.apply_order_days_saved(&saved, tab.edit_generation);
        assert!(!tab.dirty);

        // Days changed while a details save was pending are all that is left to save.
        tab.mark_dirty();
        let details_submitted = tab.edit_generation;
        tab.set_order_weekday(5, true);
        tab.reclassify_after_details_save(details_submitted);
        tab.apply_order_days_saved(&saved, tab.edit_generation);
        assert!(!tab.dirty);

        // An unsaved details edit keeps the tab dirty.
        tab.mark_dirty();
        tab.set_order_weekday(2, true);
        tab.apply_order_days_saved(&saved, tab.edit_generation);
        assert!(tab.dirty);
    }

    #[test]
    fn set_order_weekday_keeps_sorted_unique() {
        let mut tab = tab_with_days(&[1, 3]);
        tab.set_order_weekday(2, true);
        tab.set_order_weekday(2, true);
        assert_eq!(tab.order_weekdays, vec![1, 2, 3]);
        tab.set_order_weekday(1, false);
        assert_eq!(tab.order_weekdays, vec![2, 3]);
    }

    #[test]
    fn order_days_request_requires_a_day_and_carries_version() {
        assert!(tab_with_days(&[]).to_order_days_request().is_err());
        let req = tab_with_days(&[5, 1]).to_order_days_request().unwrap();
        assert_eq!(req.order_weekdays, Some(vec![5, 1]));
        assert_eq!(req.expected_version, Some(3));
        assert!(req.name.is_none());
    }

    #[test]
    fn details_requests_send_selected_days_or_keep_current() {
        let update = tab_with_days(&[2, 4]).to_update_request().unwrap();
        assert_eq!(update.order_weekdays, Some(vec![2, 4]));
        assert!(tab_with_days(&[]).to_update_request().is_err());
        let create = tab_with_days(&[2, 4]).to_create_request().unwrap();
        assert_eq!(create.order_weekdays, None);
    }

    #[test]
    fn one_supplier_update_at_a_time() {
        let mut tab = tab_with_days(&[1]);
        assert!(!tab.supplier_update_pending());
        tab.saving = true;
        assert!(tab.supplier_update_pending());
        tab.saving = false;
        tab.calendar_saving = true;
        assert!(tab.supplier_update_pending());
    }

    #[test]
    fn closure_request_validates_dates() {
        let mut tab = tab_with_days(&[1]);
        assert!(tab.to_closure_request().is_err());
        tab.closure_from = "2026-08-10".to_string();
        tab.closure_to = "2026-08-01".to_string();
        assert!(tab.to_closure_request().is_err());
        tab.closure_to.clear();
        tab.closure_reason = "  Summer ".to_string();
        let req = tab.to_closure_request().unwrap();
        assert_eq!(req.starts_on, req.ends_on);
        assert_eq!(req.reason.as_deref(), Some("Summer"));
    }
}
