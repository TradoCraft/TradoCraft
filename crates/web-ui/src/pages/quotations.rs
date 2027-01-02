use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use rust_decimal::Decimal;
use tradocraft_api_client::sales::{
    ConvertQuotationRequest, CreateQuotationRequest, ListQuotationsParams, PercentBase, Quotation,
    QuotationLine, QuotationLineInput, QuotationPage, QuotationStatus, QuotationSummary,
    UpdateQuotationRequest,
};
use tradocraft_api_client::ApiError;
use uuid::Uuid;

use crate::api::{
    ApiClient, ConnectionMode, Customer, ListCustomersParams, ListProductsParams, Product,
    WebApiClient,
};
use crate::components::async_ops::live_client;
use crate::components::editor_drafts::DraftLocation;
use crate::pages::{opt_trimmed, parse_decimal, parse_i32, parse_opt_decimal, parse_uuid};
use crate::state::AppContext;

/// Rows per list page.
const PAGE_SIZE: i64 = 50;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct QuotationLineDraft {
    key: u64,
    product_id: String,
    description: String,
    quantity: String,
    line_discount_percent: String,
    unit_price: String,
    customer_remark: String,
    production_remark: String,
    favorite_item_id: Option<Uuid>,
    add_options: bool,
    #[serde(default)]
    delivery_date: Option<chrono::NaiveDate>,
    // Not shown in the form, but a save replaces all lines, so they are sent back as loaded.
    #[serde(default)]
    section: Option<String>,
    #[serde(default)]
    comment: Option<String>,
    #[serde(default)]
    parent_key: Option<u64>,
    #[serde(default)]
    percent_of_parent: Option<Decimal>,
    #[serde(default)]
    percent_base: Option<PercentBase>,
    #[serde(default)]
    customer_remark_language: Option<String>,
}

impl QuotationLineDraft {
    fn new_blank(key: u64, default_product_id: &str) -> Self {
        Self {
            key,
            product_id: default_product_id.to_string(),
            description: String::new(),
            quantity: "1".to_string(),
            line_discount_percent: "0".to_string(),
            unit_price: String::new(),
            customer_remark: String::new(),
            production_remark: String::new(),
            favorite_item_id: None,
            add_options: false,
            delivery_date: None,
            section: None,
            comment: None,
            parent_key: None,
            percent_of_parent: None,
            percent_base: None,
            customer_remark_language: None,
        }
    }

    fn from_line(line: &QuotationLine) -> Self {
        Self {
            key: line.position.unsigned_abs().into(),
            product_id: line.product_id.map(|id| id.to_string()).unwrap_or_default(),
            description: line.description.clone(),
            quantity: line.quantity.to_string(),
            line_discount_percent: line.line_discount_percent.to_string(),
            // The server refuses a price on a line priced as a percentage of its parent.
            unit_price: if line.price_on_request
                && line.price_confirmed
                && line.percent_of_parent.is_none()
            {
                line.list_unit_price.to_string()
            } else {
                String::new()
            },
            customer_remark: line.customer_remark.clone(),
            production_remark: line.production_remark.clone(),
            favorite_item_id: line.favorite_item_id,
            add_options: false,
            delivery_date: line.delivery_date,
            section: line.section.clone(),
            comment: line.comment.clone(),
            parent_key: line.parent_position.map(|p| p.unsigned_abs().into()),
            percent_of_parent: line.percent_of_parent,
            percent_base: line.percent_base,
            customer_remark_language: line.customer_remark_language.clone(),
        }
    }

    /// `lines` are all lines of the quotation, to find the current position of the parent.
    fn to_input(&self, idx: usize, lines: &[Self]) -> Result<QuotationLineInput, String> {
        let row = idx + 1;
        let product_id = parse_uuid(&format!("Line {row} product"), &self.product_id)?;
        let quantity = parse_decimal(
            &format!("Line {row} quantity"),
            &self.quantity,
            Decimal::ONE,
        )?;
        if quantity <= Decimal::ZERO {
            return Err(format!("Line {row} quantity must be greater than zero."));
        }
        let line_discount_percent = parse_decimal(
            &format!("Line {row} discount %"),
            &self.line_discount_percent,
            Decimal::ZERO,
        )?;
        let unit_price = parse_opt_decimal(&format!("Line {row} unit price"), &self.unit_price)?;
        Ok(QuotationLineInput {
            product_id,
            description: opt_trimmed(&self.description),
            quantity,
            line_discount_percent,
            unit_price,
            customer_remark: self.customer_remark.trim().to_string(),
            production_remark: self.production_remark.trim().to_string(),
            favorite_item_id: self.favorite_item_id,
            add_options: self.add_options,
            delivery_date: self.delivery_date,
            section: self.section.clone(),
            comment: self.comment.clone(),
            parent_position: self
                .parent_key
                .and_then(|key| (1..).zip(lines).find(|(_, line)| line.key == key))
                .map(|(position, _)| position),
            percent_of_parent: self.percent_of_parent,
            percent_base: self.percent_base,
            customer_remark_language: self.customer_remark_language.clone(),
            ..QuotationLineInput::default()
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
struct QuotationTab {
    instance_id: u64,
    tab_id: String,
    quotation_id: Option<Uuid>,
    version: Option<i64>,
    title: String,
    status: QuotationStatus,
    shipping_status: String,
    loading_detail: bool,
    busy: bool,
    dirty: bool,
    error: Option<String>,
    notice: Option<String>,
    recovered_remarks: Option<String>,
    customer_id: String,
    purpose: String,
    delivery_country_code: String,
    valid_days: String,
    quote_date: String,
    notes: String,
    override_shipping: bool,
    convert_reference: String,
    convert_notes: String,
    line_drafts: Vec<QuotationLineDraft>,
    next_line_key: u64,
    detail: Option<Quotation>,
}

impl QuotationTab {
    fn new_draft(instance_id: u64, default_customer_id: &str, default_product_id: &str) -> Self {
        Self {
            instance_id,
            tab_id: "new".to_string(),
            quotation_id: None,
            version: None,
            title: "New Quotation".to_string(),
            status: QuotationStatus::Draft,
            shipping_status: "not_required".to_string(),
            loading_detail: false,
            busy: false,
            dirty: false,
            error: None,
            notice: None,
            recovered_remarks: None,
            customer_id: default_customer_id.to_string(),
            purpose: "installation".to_string(),
            delivery_country_code: String::new(),
            valid_days: "30".to_string(),
            quote_date: String::new(),
            notes: String::new(),
            override_shipping: false,
            convert_reference: String::new(),
            convert_notes: String::new(),
            line_drafts: vec![QuotationLineDraft::new_blank(1, default_product_id)],
            next_line_key: 2,
            detail: None,
        }
    }

    fn from_summary(instance_id: u64, summary: &QuotationSummary, loading_detail: bool) -> Self {
        Self {
            instance_id,
            tab_id: format!("edit:{}", summary.id),
            quotation_id: Some(summary.id),
            version: None,
            title: format!("{} · {}", summary.number, summary.customer_name),
            status: summary.status,
            shipping_status: summary.shipping_status.clone(),
            loading_detail,
            busy: false,
            dirty: false,
            error: None,
            notice: None,
            recovered_remarks: None,
            customer_id: summary.customer_id.to_string(),
            purpose: summary.purpose.clone(),
            delivery_country_code: String::new(),
            valid_days: "30".to_string(),
            quote_date: summary.quote_date.to_string(),
            notes: String::new(),
            override_shipping: false,
            convert_reference: String::new(),
            convert_notes: String::new(),
            line_drafts: Vec::new(),
            next_line_key: 1,
            detail: None,
        }
    }

    fn apply_quotation(&mut self, q: &Quotation, notice: Option<String>) {
        let line_drafts: Vec<QuotationLineDraft> = q
            .lines
            .iter()
            // The server keeps the shipping line, the only one without a product.
            .filter(|line| line.product_id.is_some())
            .map(QuotationLineDraft::from_line)
            .collect();
        let next_key = line_drafts
            .iter()
            .map(|line| line.key)
            .max()
            .unwrap_or_default()
            + 1;
        let valid_days = (q.valid_until - q.quote_date).num_days().clamp(1, 365);
        self.tab_id = format!("edit:{}", q.id);
        self.quotation_id = Some(q.id);
        self.version = Some(q.version);
        self.title = format!("{} (r{}) · {}", q.number, q.revision, q.customer_name);
        self.status = q.status;
        self.shipping_status = q.shipping_status.clone();
        self.loading_detail = false;
        self.busy = false;
        self.dirty = false;
        self.error = None;
        self.notice = notice;
        self.recovered_remarks = None;
        self.customer_id = q.customer_id.to_string();
        self.purpose = q.purpose.clone();
        self.delivery_country_code = q.delivery_country_code.clone().unwrap_or_default();
        self.valid_days = valid_days.to_string();
        self.quote_date = q.quote_date.to_string();
        self.notes = q.notes.clone();
        self.line_drafts = line_drafts;
        self.next_line_key = next_key;
        self.detail = Some(q.clone());
    }

    fn restore_remarks(&mut self, draft: tradocraft_api_client::editor_drafts::EditorDraft) {
        let Ok(lines) = serde_json::from_value::<Vec<QuotationLineDraft>>(draft.content) else {
            return;
        };
        if Some(draft.record_version) != self.version.map(|version| version.to_string()) {
            self.recovered_remarks = Some(
                lines
                    .iter()
                    .enumerate()
                    .filter(|(_, line)| {
                        !line.customer_remark.is_empty() || !line.production_remark.is_empty()
                    })
                    .map(|(position, line)| {
                        format!(
                            "Line {} ({})\nCustomer remark: {}\nProduction remark: {}",
                            position + 1,
                            line.description,
                            line.customer_remark,
                            line.production_remark
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n\n"),
            );
            return;
        }
        self.next_line_key = lines.iter().map(|line| line.key).max().unwrap_or_default() + 1;
        self.line_drafts = lines;
        self.dirty = true;
        self.notice = Some("Recovered unsaved quotation lines.".into());
    }

    fn remark_draft_location(&self, ctx: AppContext) -> Option<DraftLocation> {
        DraftLocation::new(
            &ctx.session.get_untracked()?,
            "quotation_remarks",
            self.quotation_id?,
        )
    }

    fn autosave_remarks(&self, ctx: AppContext) {
        if let (Some(location), Some(version), Ok(content)) = (
            self.remark_draft_location(ctx),
            self.version,
            serde_json::to_value(&self.line_drafts),
        ) {
            location.edit(version.to_string(), content);
        }
    }

    fn is_editable(&self) -> bool {
        self.quotation_id.is_none()
            || (self.status == QuotationStatus::Draft && self.detail.is_some())
    }

    fn can_edit(&self) -> bool {
        self.is_editable() && !self.busy
    }

    /// The linked opportunity. It belongs to one customer, so another customer drops it. Without it
    /// the server also forgets the building year, which decides the VAT rate of a renovation.
    fn opportunity_id(&self) -> Option<Uuid> {
        let stored = self.detail.as_ref()?;
        stored
            .opportunity_id
            .filter(|_| stored.customer_id.to_string() == self.customer_id)
    }

    /// Removes a line with its options and sub-lines; a parent always comes before its children.
    fn remove_line(&mut self, key: u64) {
        let mut removed = vec![key];
        self.line_drafts.retain(|line| {
            let gone = line.key == key || line.parent_key.is_some_and(|p| removed.contains(&p));
            if gone {
                removed.push(line.key);
            }
            !gone
        });
    }

    fn to_request(&self) -> Result<CreateQuotationRequest, String> {
        let customer_id = parse_uuid("Customer", &self.customer_id)?;
        if self.line_drafts.is_empty() {
            return Err("Add at least one line before saving the quotation.".to_string());
        }
        let mut lines = Vec::with_capacity(self.line_drafts.len());
        for (idx, draft) in self.line_drafts.iter().enumerate() {
            lines.push(draft.to_input(idx, &self.line_drafts)?);
        }
        let delivery_country_code =
            opt_trimmed(&self.delivery_country_code).map(|code| code.to_ascii_uppercase());
        if let Some(ref cc) = delivery_country_code
            && cc.len() != 2
        {
            return Err("Delivery country must be a 2-letter ISO code (e.g. BE).".to_string());
        }
        let quote_date = match opt_trimmed(&self.quote_date) {
            Some(raw) => Some(
                raw.parse()
                    .map_err(|_| "Quote date must be YYYY-MM-DD.".to_string())?,
            ),
            None => None,
        };
        let valid_days = if self.valid_days.trim().is_empty() {
            None
        } else {
            let days = parse_i32("Valid days", &self.valid_days, 30)?;
            if days <= 0 {
                return Err("Valid days must be positive.".to_string());
            }
            Some(i64::from(days))
        };

        Ok(UpdateQuotationRequest {
            customer_id,
            opportunity_id: self.opportunity_id(),
            quote_date,
            valid_days,
            purpose: opt_trimmed(&self.purpose),
            delivery_country_code,
            notes: self.notes.trim().to_string(),
            expected_version: self.version,
            lines,
            ..CreateQuotationRequest::default()
        })
    }
}

fn read_quotation_tab<R>(
    tabs: &RwSignal<Vec<QuotationTab>>,
    tab_id: &str,
    f: impl FnOnce(&QuotationTab) -> R,
) -> Option<R> {
    tabs.with(|list| list.iter().find(|t| t.tab_id == tab_id).map(f))
}

fn update_quotation_tab(
    tabs: &RwSignal<Vec<QuotationTab>>,
    tab_id: &str,
    f: impl FnOnce(&mut QuotationTab),
) {
    tabs.update(|list| {
        if let Some(tab) = list.iter_mut().find(|t| t.tab_id == tab_id) {
            f(tab);
        }
    });
}

fn update_quotation_tab_by_instance(
    tabs: &RwSignal<Vec<QuotationTab>>,
    instance_id: u64,
    f: impl FnOnce(&mut QuotationTab),
) {
    tabs.update(|list| {
        if let Some(tab) = list.iter_mut().find(|t| t.instance_id == instance_id) {
            f(tab);
        }
    });
}

fn close_quotation_tab(
    ctx: AppContext,
    tabs: &RwSignal<Vec<QuotationTab>>,
    active_tab_id: &RwSignal<Option<String>>,
    tab_id: &str,
) {
    let mut next_active = None;
    tabs.update(|list| {
        if let Some(idx) = list.iter().position(|t| t.tab_id == tab_id) {
            if let Some(location) = list.remove(idx).remark_draft_location(ctx) {
                location.flush();
            }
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

fn quotation_status_badge_class(status: QuotationStatus) -> &'static str {
    match status {
        QuotationStatus::Draft => "tc-badge",
        QuotationStatus::Sent => "tc-badge tc-badge-primary",
        QuotationStatus::Accepted => "tc-badge tc-badge-success",
        QuotationStatus::Rejected => "tc-badge tc-badge-error",
        QuotationStatus::Superseded => "tc-badge tc-badge-warning",
    }
}

#[component]
pub fn QuotationsPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();

    let search = RwSignal::new(String::new());
    let status_filter = RwSignal::new(String::new());
    // First row of the page shown; reset to 0 when the search or status filter changes.
    let offset = RwSignal::new(0_i64);

    let loading = RwSignal::new(false);
    let error = RwSignal::new(Option::<String>::None);
    let page_notice = RwSignal::new(Option::<String>::None);
    let items = RwSignal::new(Vec::<QuotationSummary>::new());
    let total = RwSignal::new(0_i64);
    let reload_nonce = RwSignal::new(0_u64);

    let customers = RwSignal::new(Vec::<Customer>::new());
    let products = RwSignal::new(Vec::<Product>::new());

    let open_tabs = RwSignal::new(Vec::<QuotationTab>::new());
    let active_tab_id = RwSignal::new(Option::<String>::None);
    let fetch_gen = StoredValue::new(0_u64);
    let next_tab_instance_id = StoredValue::new(0_u64);

    let alloc_tab_instance_id = move || {
        let id = next_tab_instance_id.get_value().wrapping_add(1);
        next_tab_instance_id.set_value(id);
        id
    };

    let fetch_quotations = move |connection: ConnectionMode, params: ListQuotationsParams| {
        let req_gen = fetch_gen.get_value().wrapping_add(1);
        fetch_gen.set_value(req_gen);
        loading.set(true);
        error.set(None);
        spawn_local(async move {
            let result: Result<QuotationPage, ApiError> = match live_client(&connection) {
                Ok(client) => client.list_quotations(&params).await,
                Err(err) => Err(err),
            };
            if fetch_gen.try_get_value() != Some(req_gen) {
                return;
            }
            match result {
                Ok(page) => {
                    items.set(page.items);
                    total.set(page.total);
                    loading.set(false);
                }
                Err(err) => {
                    loading.set(false);
                    error.set(Some(err.user_message()));
                }
            }
        });
    };

    // Load lookup lists for the quotation builder whenever a live session starts.
    Effect::new(move |_| {
        let Some(session) = ctx.session.get() else {
            customers.set(Vec::new());
            products.set(Vec::new());
            return;
        };
        let connection = session.connection;
        spawn_local(async move {
            let cust_params = ListCustomersParams::new().active(true).limit(200);
            if let Ok(page) = WebApiClient.list_customers(&connection, &cust_params).await {
                customers.set(page.items);
            }
            let prod_params = ListProductsParams::new().active(true).limit(200);
            if let Ok(page) = WebApiClient.list_products(&connection, &prod_params).await {
                products.set(page.items);
            }
        });
    });

    Effect::new(move |_| {
        let _ = reload_nonce.get();
        let active_session = ctx.session.get();
        let q = search.get();
        let status = status_filter.get();

        let Some(session) = active_session else {
            fetch_gen.set_value(fetch_gen.get_value().wrapping_add(1));
            loading.set(false);
            items.set(Vec::new());
            total.set(0);
            error.set(None);
            page_notice.set(None);
            open_tabs.set(Vec::new());
            active_tab_id.set(None);
            return;
        };

        let params = ListQuotationsParams {
            q: (!q.trim().is_empty()).then_some(q),
            status: (!status.trim().is_empty()).then_some(status),
            limit: Some(PAGE_SIZE),
            offset: Some(offset.get()),
            ..ListQuotationsParams::default()
        };
        fetch_quotations(session.connection, params);
    });

    let is_signed_in = Memo::new(move |_| ctx.session.with(|s| s.is_some()));

    let on_create_click = move |_| {
        let default_customer = customers
            .with_untracked(|list| {
                list.iter()
                    .find(|c| !c.blocked)
                    .or_else(|| list.first())
                    .map(|c| c.id.to_string())
            })
            .unwrap_or_default();
        let default_product = products
            .with_untracked(|list| list.first().map(|p| p.id.to_string()))
            .unwrap_or_default();
        open_tabs.update(|list| {
            if !list.iter().any(|t| t.tab_id == "new") {
                let instance_id = alloc_tab_instance_id();
                list.push(QuotationTab::new_draft(
                    instance_id,
                    &default_customer,
                    &default_product,
                ));
            }
        });
        active_tab_id.set(Some("new".to_string()));
    };

    let open_quotation_row = move |summary: QuotationSummary| {
        let tab_id = format!("edit:{}", summary.id);
        let mut target_instance: Option<u64> = None;
        open_tabs.update(|list| {
            if let Some(tab) = list.iter_mut().find(|t| t.tab_id == tab_id) {
                if !tab.busy {
                    tab.loading_detail = true;
                    target_instance = Some(tab.instance_id);
                }
            } else {
                let instance_id = alloc_tab_instance_id();
                list.push(QuotationTab::from_summary(instance_id, &summary, true));
                target_instance = Some(instance_id);
            }
        });
        active_tab_id.set(Some(tab_id.clone()));

        let Some(instance_id) = target_instance else {
            return;
        };
        if let Some(session) = ctx.session.get_untracked() {
            let draft = DraftLocation::new(&session, "quotation_remarks", summary.id);
            let connection = session.connection;
            let quotation_id = summary.id;
            spawn_local(async move {
                let res = match live_client(&connection) {
                    Ok(client) => client.get_quotation(quotation_id).await,
                    Err(err) => Err(err),
                };
                match res {
                    Ok(fresh) => {
                        let recovered = match draft {
                            Some(location) => location.recover().await,
                            None => None,
                        };
                        if open_tabs.try_get_untracked().is_none() {
                            return;
                        }
                        update_quotation_tab_by_instance(&open_tabs, instance_id, |tab| {
                            if tab.busy {
                                return;
                            }
                            if !tab.dirty {
                                tab.apply_quotation(&fresh, None);
                                if let Some(draft) = recovered {
                                    tab.restore_remarks(draft);
                                }
                            } else {
                                tab.loading_detail = false;
                                if tab.version.is_none() {
                                    tab.version = Some(fresh.version);
                                }
                                tab.detail = Some(fresh);
                            }
                        });
                    }
                    Err(err) => {
                        update_quotation_tab_by_instance(&open_tabs, instance_id, |tab| {
                            if tab.busy {
                                return;
                            }
                            tab.loading_detail = false;
                            if tab.error.is_none() {
                                tab.error = Some(err.user_message());
                            }
                        });
                    }
                }
            });
        } else {
            update_quotation_tab_by_instance(&open_tabs, instance_id, |tab| {
                tab.loading_detail = false;
            });
        }
    };

    view! {
        <div data-target="quotations-page">
            <div class="tc-page-header">
                <div>
                    <h1 class="tc-page-title">"Quotations"</h1>
                    <p class="tc-page-subtitle" data-target="quotations-total">
                        {move || format!("Sales quotations ({} total)", total.get())}
                    </p>
                </div>
                <div class="tc-header-actions">
                    <A href=crate::components::shell::app_href("/favorites") attr:class="tc-btn" attr:data-target="quotations-favorites-link">
                        "Favorites"
                    </A>
                    <button
                        type="button"
                        data-target="quotations-create"
                        class="tc-btn tc-btn-primary"
                        disabled=move || !is_signed_in.get()
                        on:click=on_create_click
                    >
                        "+ New Quotation"
                    </button>
                    <button
                        type="button"
                        data-target="quotations-refresh"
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
                            "Sign in to load quotations from GET /api/v1/quotations."
                        </p>
                        <A href=crate::components::shell::app_href("/login") attr:class="tc-btn tc-btn-primary" attr:data-target="quotations-go-login">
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
                                data-target="quotations-search"
                                class="tc-input tc-minw-240"
                                type="search"
                                placeholder="Search number or customer..."
                                prop:value=move || search.get()
                                on:input=move |ev| {
                                    offset.set(0);
                                    search.set(event_target_value(&ev));
                                }
                            />
                            <select
                                data-target="quotations-status-filter"
                                class="tc-select"
                                prop:value=move || status_filter.get()
                                on:change=move |ev| {
                                    offset.set(0);
                                    status_filter.set(event_target_value(&ev));
                                }
                            >
                                <option value="">"All statuses"</option>
                                <option value="draft">"Draft"</option>
                                <option value="sent">"Sent"</option>
                                <option value="accepted">"Accepted"</option>
                                <option value="rejected">"Rejected"</option>
                                <option value="superseded">"Superseded"</option>
                            </select>
                        </div>

                        {move || error.get().map(|msg| view! {
                            <div class="tc-alert-error tc-mb-md" role="alert" data-target="quotations-error">
                                {msg}
                            </div>
                        })}

                        {move || page_notice.get().map(|msg| view! {
                            <div class="tc-alert-success tc-mb-md" role="status" data-target="quotations-notice">
                                {msg}
                            </div>
                        })}

                        <div class="tc-table-wrap">
                            <table class="tc-table" data-target="quotations-table">
                                <thead>
                                    <tr>
                                        <th>"Number"</th>
                                        <th>"Customer"</th>
                                        <th>"Quote date"</th>
                                        <th>"Valid until"</th>
                                        <th>"Purpose"</th>
                                        <th>"Shipping"</th>
                                        <th class="tc-num">"Total"</th>
                                        <th>"Status"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    <Show
                                        when=move || !items.with(Vec::is_empty)
                                        fallback=move || view! {
                                            <tr>
                                                <td colspan="8" class="tc-empty">
                                                    {move || if loading.get() {
                                                        "Loading quotations..."
                                                    } else {
                                                        "No quotations match the current filter."
                                                    }}
                                                </td>
                                            </tr>
                                        }
                                    >
                                        <For
                                            each=move || items.get()
                                            key=|q| (q.id, q.revision, q.status.as_str(), q.total)
                                            children=move |summary| {
                                                let open_summary = summary.clone();
                                                let row_tab_id = format!("edit:{}", summary.id);
                                                let row_target = format!("quotation-row-{}", summary.number);
                                                let badge_class = quotation_status_badge_class(summary.status);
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
                                                        title="Open quotation detail & lines"
                                                        on:click=move |_| open_quotation_row(open_summary.clone())
                                                    >
                                                        <td class="tc-mono">{format!("{} r{}", summary.number, summary.revision)}</td>
                                                        <td>{summary.customer_name}</td>
                                                        <td class="tc-mono">{summary.quote_date.to_string()}</td>
                                                        <td class="tc-mono">{summary.valid_until.to_string()}</td>
                                                        <td>{summary.purpose}</td>
                                                        <td>{summary.shipping_status}</td>
                                                        <td class="tc-num tc-mono">{format!("{} {}", summary.total, summary.currency)}</td>
                                                        <td><span class=badge_class>{summary.status.as_str()}</span></td>
                                                    </tr>
                                                }
                                            }
                                        />
                                    </Show>
                                </tbody>
                            </table>
                        </div>
                        {move || {
                            let total = total.get();
                            (total > PAGE_SIZE || offset.get() > 0)
                                .then(|| super::phase2::pager(offset, PAGE_SIZE, total))
                        }}
                    </div>

                    {move || active_tab_id.get().map(move |current_tab_id| {
                        let tab_id_sv = StoredValue::new(current_tab_id.clone());
                        let tab_id_submit = current_tab_id.clone();
                        let tab_id_send = current_tab_id.clone();
                        let tab_id_accept = current_tab_id.clone();
                        let tab_id_convert = current_tab_id.clone();
                        let tab_id_cancel = current_tab_id.clone();
                        let tab_id_header = current_tab_id.clone();
                        let tab_id_subtitle = current_tab_id.clone();
                        let tab_id_error = current_tab_id.clone();
                        let tab_id_notice = current_tab_id.clone();
                        let tab_id_status = current_tab_id.clone();
                        let tab_id_editable = current_tab_id.clone();
                        let tab_id_lines_ro = current_tab_id.clone();
                        let tab_id_lines_edit = current_tab_id.clone();
                        let tab_id_totals = current_tab_id.clone();
                        let tab_id_convert_ui = current_tab_id.clone();
                        let tab_id_ship_override = current_tab_id.clone();
                        let tab_id_actions = current_tab_id.clone();

                        let on_save = move |ev: SubmitEvent| {
                            ev.prevent_default();
                            let Some(session) = ctx.session.get_untracked() else {
                                return;
                            };
                            let Some(snapshot) = read_quotation_tab(&open_tabs, &tab_id_submit, Clone::clone) else {
                                return;
                            };
                            if snapshot.busy || !snapshot.is_editable() {
                                return;
                            }
                            let instance_id = snapshot.instance_id;
                            let req = match snapshot.to_request() {
                                Ok(req) => req,
                                Err(msg) => {
                                    update_quotation_tab_by_instance(&open_tabs, instance_id, |tab| {
                                        tab.error = Some(msg);
                                        tab.notice = None;
                                    });
                                    return;
                                }
                            };

                            update_quotation_tab_by_instance(&open_tabs, instance_id, |tab| {
                                tab.busy = true;
                                tab.error = None;
                                tab.notice = None;
                            });

                            let current_id = tab_id_submit.clone();
                            let expected_content = serde_json::to_value(&snapshot.line_drafts).ok();
                            let pending = snapshot.quotation_id
                                .and_then(|id| DraftLocation::new(&session, "quotation_remarks", id))
                                .and_then(|location| {
                                    location
                                        .local_draft()
                                        .filter(|draft| expected_content.as_ref() == Some(&draft.content))
                                        .map(|draft| (location, draft))
                                });
                            let connection = session.connection;
                            let quotation_id = snapshot.quotation_id;
                            spawn_local(async move {
                                let res = match live_client(&connection) {
                                    Ok(client) => match quotation_id {
                                        Some(id) => client.update_quotation(id, &req).await,
                                        None => client.create_quotation(&req).await,
                                    },
                                    Err(err) => Err(err),
                                };
                                match res {
                                    Ok(saved) => {
                                        if let Some((location, draft)) = pending {
                                            location.submitted(&draft);
                                        }
                                        let next_id = format!("edit:{}", saved.id);
                                        let mut updated_current_tab = false;
                                        open_tabs.update(|list| {
                                            if list.iter().any(|t| t.instance_id == instance_id) {
                                                list.retain(|t| t.instance_id == instance_id || t.tab_id != next_id);
                                                if let Some(tab) = list.iter_mut().find(|t| t.instance_id == instance_id) {
                                                    tab.apply_quotation(&saved, Some("Quotation saved.".to_string()));
                                                    updated_current_tab = true;
                                                }
                                            }
                                        });
                                        if updated_current_tab
                                            && active_tab_id.get_untracked().as_deref() == Some(current_id.as_str())
                                        {
                                            active_tab_id.set(Some(next_id));
                                        }
                                        reload_nonce.update(|n| *n += 1);
                                    }
                                    Err(err) => {
                                        update_quotation_tab_by_instance(&open_tabs, instance_id, |tab| {
                                            tab.busy = false;
                                            tab.error = Some(err.user_message());
                                        });
                                    }
                                }
                            });
                        };

                        let on_send = move |_| {
                            let Some(session) = ctx.session.get_untracked() else {
                                return;
                            };
                            let Some(snapshot) = read_quotation_tab(&open_tabs, &tab_id_send, Clone::clone) else {
                                return;
                            };
                            let Some(qid) = snapshot.quotation_id else {
                                return;
                            };
                            if snapshot.busy || snapshot.detail.is_none() {
                                return;
                            }
                            let instance_id = snapshot.instance_id;
                            if snapshot.dirty {
                                update_quotation_tab_by_instance(&open_tabs, instance_id, |tab| {
                                    tab.error = Some("Save changes before sending the quotation.".to_string());
                                    tab.notice = None;
                                });
                                return;
                            }
                            update_quotation_tab_by_instance(&open_tabs, instance_id, |tab| {
                                tab.busy = true;
                                tab.error = None;
                                tab.notice = None;
                            });
                            let connection = session.connection;
                            let override_shipping = snapshot.override_shipping;
                            spawn_local(async move {
                                let res = match live_client(&connection) {
                                    Ok(client) => client.send_quotation(qid, override_shipping).await,
                                    Err(err) => Err(err),
                                };
                                match res {
                                    Ok(updated) => {
                                        update_quotation_tab_by_instance(&open_tabs, instance_id, |tab| {
                                            tab.apply_quotation(&updated, Some("Quotation sent.".to_string()));
                                        });
                                        reload_nonce.update(|n| *n += 1);
                                    }
                                    Err(err) => {
                                        update_quotation_tab_by_instance(&open_tabs, instance_id, |tab| {
                                            tab.busy = false;
                                            tab.error = Some(err.user_message());
                                        });
                                    }
                                }
                            });
                        };

                        let on_accept = move |_| {
                            let Some(session) = ctx.session.get_untracked() else {
                                return;
                            };
                            let Some(snapshot) = read_quotation_tab(&open_tabs, &tab_id_accept, Clone::clone) else {
                                return;
                            };
                            let Some(qid) = snapshot.quotation_id else {
                                return;
                            };
                            if snapshot.busy {
                                return;
                            }
                            let instance_id = snapshot.instance_id;
                            update_quotation_tab_by_instance(&open_tabs, instance_id, |tab| {
                                tab.busy = true;
                                tab.error = None;
                                tab.notice = None;
                            });
                            let connection = session.connection;
                            spawn_local(async move {
                                let res = match live_client(&connection) {
                                    Ok(client) => client.accept_quotation(qid).await,
                                    Err(err) => Err(err),
                                };
                                match res {
                                    Ok(updated) => {
                                        update_quotation_tab_by_instance(&open_tabs, instance_id, |tab| {
                                            tab.apply_quotation(&updated, Some("Quotation accepted.".to_string()));
                                        });
                                        reload_nonce.update(|n| *n += 1);
                                    }
                                    Err(err) => {
                                        update_quotation_tab_by_instance(&open_tabs, instance_id, |tab| {
                                            tab.busy = false;
                                            tab.error = Some(err.user_message());
                                        });
                                    }
                                }
                            });
                        };

                        let on_convert = move |_| {
                            let Some(session) = ctx.session.get_untracked() else {
                                return;
                            };
                            let Some(snapshot) = read_quotation_tab(&open_tabs, &tab_id_convert, Clone::clone) else {
                                return;
                            };
                            let Some(qid) = snapshot.quotation_id else {
                                return;
                            };
                            if snapshot.busy {
                                return;
                            }
                            let instance_id = snapshot.instance_id;
                            update_quotation_tab_by_instance(&open_tabs, instance_id, |tab| {
                                tab.busy = true;
                                tab.error = None;
                                tab.notice = None;
                            });
                            let req = ConvertQuotationRequest {
                                customer_reference: snapshot.convert_reference.trim().to_string(),
                                notes: snapshot.convert_notes.trim().to_string(),
                            };
                            let connection = session.connection;
                            spawn_local(async move {
                                let res = match live_client(&connection) {
                                    Ok(client) => client.convert_quotation(qid, &req).await,
                                    Err(err) => Err(err),
                                };
                                match res {
                                    Ok(order) => {
                                        let msg = format!(
                                            "Converted to sales order {} (rev {}).",
                                            order.order.number, order.revision
                                        );
                                        update_quotation_tab_by_instance(&open_tabs, instance_id, |tab| {
                                            tab.busy = false;
                                            tab.notice = Some(msg.clone());
                                        });
                                        page_notice.set(Some(msg));
                                        reload_nonce.update(|n| *n += 1);
                                    }
                                    Err(err) => {
                                        update_quotation_tab_by_instance(&open_tabs, instance_id, |tab| {
                                            tab.busy = false;
                                            tab.error = Some(err.user_message());
                                        });
                                    }
                                }
                            });
                        };

                        view! {
                            <aside class="tc-card tc-detail-drawer" data-target="quotation-detail-drawer">
                                <div class="tc-inline-tabs" data-target="quotation-detail-tabs">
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
                                                        on:click=move |_| close_quotation_tab(ctx, &open_tabs, &active_tab_id, &close_id)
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
                                            {
                                                let tab_id_title = tab_id_header.clone();
                                                move || {
                                                    read_quotation_tab(&open_tabs, &tab_id_title, |t| t.title.clone())
                                                        .unwrap_or_else(|| "Quotation".to_string())
                                                }
                                            }
                                        </h2>
                                        <p class="tc-page-subtitle tc-mono">
                                            {move || {
                                                read_quotation_tab(&open_tabs, &tab_id_subtitle, |t| {
                                                    match (t.quotation_id, t.version) {
                                                        (Some(id), Some(v)) if t.loading_detail => format!("{id} · v{v} (loading...)"),
                                                        (Some(id), Some(v)) => format!("{id} · v{v}"),
                                                        (Some(id), None) => id.to_string(),
                                                        (None, _) => "POST /api/v1/quotations".to_string(),
                                                    }
                                                })
                                                .unwrap_or_default()
                                            }}
                                        </p>
                                    </div>
                                    <div class="tc-header-actions">
                                        {
                                            let tab_id_open = tab_id_header.clone();
                                            move || {
                                                read_quotation_tab(&open_tabs, &tab_id_open, |t| {
                                                    t.quotation_id.map(|qid| {
                                                        (
                                                            qid,
                                                            t.title.clone(),
                                                            t.detail
                                                                .as_ref()
                                                                .map(|d| d.customer_name.clone())
                                                                .unwrap_or_default(),
                                                        )
                                                    })
                                                })
                                                .flatten()
                                                .map(|(qid, title, subtitle)| view! {
                                                    <button
                                                        type="button"
                                                        class="tc-btn tc-btn-sm"
                                                        data-target="open-workspace-tab"
                                                        on:click=move |_| {
                                                            ctx.open_tab(crate::state::WorkspaceTab {
                                                                id: crate::pages::record_detail::DetailKind::Quotation.tab_id(qid),
                                                                title: title.clone(),
                                                                route: crate::pages::record_detail::DetailKind::Quotation.route(qid),
                                                                subtitle: subtitle.clone(),
                                                            });
                                                        }
                                                    >
                                                        "Open tab"
                                                    </button>
                                                })
                                            }
                                        }
                                        {move || read_quotation_tab(&open_tabs, &tab_id_status, |t| t.status).map(|st| {
                                            view! { <span class=quotation_status_badge_class(st)>{st.as_str()}</span> }
                                        })}
                                    </div>
                                </div>

                                {move || {
                                    read_quotation_tab(&open_tabs, &tab_id_error, |t| t.error.clone())
                                        .flatten()
                                        .map(|msg| view! {
                                            <div class="tc-alert-error" role="alert" data-target="quotation-form-error">
                                                {msg}
                                            </div>
                                        })
                                }}

                                {move || {
                                    read_quotation_tab(&open_tabs, &tab_id_notice, |t| t.notice.clone())
                                        .flatten()
                                        .map(|msg| view! {
                                            <div class="tc-alert-success" role="status" data-target="quotation-form-notice">
                                                {msg}
                                            </div>
                                        })
                                }}

                                {move || {
                                    let id = tab_id_sv.get_value();
                                    read_quotation_tab(&open_tabs, &id, |t| t.recovered_remarks.clone())
                                        .flatten()
                                        .map(|remarks| view! {
                                            <details class="tc-card" data-target="quotation-recovered-remarks">
                                                <summary>"Copy remarks from an earlier quotation version"</summary>
                                                <pre style="white-space: pre-wrap;">{remarks}</pre>
                                            </details>
                                        })
                                }}

                                <form data-target="quotation-form" on:submit=on_save class="tc-stack-md">
                                    <div class="tc-form-grid">
                                        <div class="tc-field tc-form-span-2">
                                            <label class="tc-label" for="quotation-form-customer">"Customer *"</label>
                                            <Show
                                                when=move || !customers.with(Vec::is_empty)
                                                fallback=move || {
                                                    view! {
                                                        <input
                                                            id="quotation-form-customer"
                                                            data-target="quotation-form-customer"
                                                            class="tc-input tc-mono"
                                                            type="text"
                                                            placeholder="Customer UUID"
                                                            disabled=move || !tab_id_sv.with_value(|tid| read_quotation_tab(&open_tabs, tid, QuotationTab::can_edit).unwrap_or(false))
                                                            prop:value=move || tab_id_sv.with_value(|tid| read_quotation_tab(&open_tabs, tid, |t| t.customer_id.clone()).unwrap_or_default())
                                                            on:input=move |ev| {
                                                                let v = event_target_value(&ev);
                                                                tab_id_sv.with_value(|tid| {
                                                                    update_quotation_tab(&open_tabs, tid, |t| {
                                                                        if !t.can_edit() {
                                                                            return;
                                                                        }
                                                                        t.customer_id = v;
                                                                        t.dirty = true;
                                                                    });
                                                                });
                                                            }
                                                        />
                                                    }
                                                }
                                            >
                                                <select
                                                    id="quotation-form-customer"
                                                    data-target="quotation-form-customer"
                                                    class="tc-select"
                                                    disabled=move || !tab_id_sv.with_value(|tid| read_quotation_tab(&open_tabs, tid, QuotationTab::can_edit).unwrap_or(false))
                                                    prop:value=move || tab_id_sv.with_value(|tid| read_quotation_tab(&open_tabs, tid, |t| t.customer_id.clone()).unwrap_or_default())
                                                    on:change=move |ev| {
                                                        let v = event_target_value(&ev);
                                                        tab_id_sv.with_value(|tid| {
                                                            update_quotation_tab(&open_tabs, tid, |t| {
                                                                if !t.can_edit() {
                                                                    return;
                                                                }
                                                                t.customer_id = v;
                                                                t.dirty = true;
                                                            });
                                                        });
                                                    }
                                                >
                                                    <option value="">"Select customer..."</option>
                                                    {move || customers.get().into_iter().map(|c| {
                                                        let id = c.id.to_string();
                                                        let label = move || if c.blocked {
                                                            format!("{} · {} ({})", c.code, c.name, crate::i18n::tr("customers.blocked_lower", "blocked"))
                                                        } else {
                                                            format!("{} · {}", c.code, c.name)
                                                        };
                                                        view! { <option value=id>{label}</option> }
                                                    }).collect_view()}
                                                </select>
                                            </Show>
                                        </div>

                                        {quotation_select_field(
                                            &open_tabs,
                                            &current_tab_id,
                                            "Purpose",
                                            "quotation-form-purpose",
                                            &[("installation", "Installation"), ("stock", "Stock")],
                                            |t| t.purpose.clone(),
                                            |t, v| t.purpose = v,
                                        )}
                                        {quotation_text_field(
                                            &open_tabs,
                                            &current_tab_id,
                                            "Delivery country",
                                            "quotation-form-delivery-country",
                                            "BE (optional)",
                                            false,
                                            |t| t.delivery_country_code.clone(),
                                            |t, v| t.delivery_country_code = v,
                                        )}
                                        {quotation_text_field(
                                            &open_tabs,
                                            &current_tab_id,
                                            "Quote date",
                                            "quotation-form-quote-date",
                                            "YYYY-MM-DD",
                                            false,
                                            |t| t.quote_date.clone(),
                                            |t, v| t.quote_date = v,
                                        )}
                                        {quotation_text_field(
                                            &open_tabs,
                                            &current_tab_id,
                                            "Valid days",
                                            "quotation-form-valid-days",
                                            "30",
                                            false,
                                            |t| t.valid_days.clone(),
                                            |t, v| t.valid_days = v,
                                        )}
                                        {quotation_text_field(
                                            &open_tabs,
                                            &current_tab_id,
                                            "Notes",
                                            "quotation-form-notes",
                                            "Quotation notes",
                                            true,
                                            |t| t.notes.clone(),
                                            |t, v| t.notes = v,
                                        )}
                                    </div>

                                    <div class="tc-between">
                                        <span class="tc-label">"Lines"</span>
                                        <Show when=move || read_quotation_tab(&open_tabs, &tab_id_editable, QuotationTab::is_editable).unwrap_or(false)>
                                            <button
                                                type="button"
                                                data-target="quotation-add-line"
                                                class="tc-btn tc-btn-sm"
                                                disabled=move || !tab_id_sv.with_value(|tid| read_quotation_tab(&open_tabs, tid, QuotationTab::can_edit).unwrap_or(false))
                                                on:click=move |_| {
                                                    let default_prod = products
                                                        .with_untracked(|list| list.first().map(|p| p.id.to_string()))
                                                        .unwrap_or_default();
                                                    tab_id_sv.with_value(|tid| {
                                                        update_quotation_tab(&open_tabs, tid, |tab| {
                                                            if !tab.can_edit() {
                                                                return;
                                                            }
                                                            let key = tab.next_line_key;
                                                            tab.next_line_key += 1;
                                                            tab.line_drafts.push(QuotationLineDraft::new_blank(key, &default_prod));
                                                            tab.dirty = true;
                                                            tab.autosave_remarks(ctx);
                                                        });
                                                    });
                                                }
                                            >
                                                "+ Add Line"
                                            </button>
                                        </Show>
                                    </div>

                                    {move || {
                                        let editable = read_quotation_tab(&open_tabs, &tab_id_lines_edit, QuotationTab::is_editable).unwrap_or(false);
                                        if editable {
                                            let tid_list = tab_id_lines_edit.clone();
                                            let tid_item = tab_id_lines_edit.clone();
                                            view! {
                                                <div class="tc-stack-sm" data-target="quotation-lines-editor">
                                                    <For
                                                        each=move || {
                                                            read_quotation_tab(&open_tabs, &tid_list, |t| t.line_drafts.clone())
                                                                .unwrap_or_default()
                                                        }
                                                        key=|line| line.key
                                                        children=move |line| {
                                                            let line_key = line.key;
                                                            let tid = tid_item.clone();
                                                            view! {
                                                                <div class="tc-card" style="padding: var(--space-sm); display: flex; flex-direction: column; gap: var(--space-xs);">
                                                                    <div class="tc-form-grid">
                                                                        <div class="tc-field tc-form-span-2">
                                                                            <label class="tc-label">"Product *"</label>
                                                                            <Show
                                                                                when=move || !products.with(Vec::is_empty)
                                                                                fallback=move || {
                                                                                    view! {
                                                                                        <input
                                                                                            class="tc-input tc-mono"
                                                                                            type="text"
                                                                                            placeholder="Product UUID"
                                                                                            disabled=move || !tab_id_sv.with_value(|tid_d| read_quotation_tab(&open_tabs, tid_d, QuotationTab::can_edit).unwrap_or(false))
                                                                                            prop:value=move || {
                                                                                                tab_id_sv.with_value(|tid_r| {
                                                                                                    read_quotation_tab(&open_tabs, tid_r, |t| {
                                                                                                        t.line_drafts.iter().find(|l| l.key == line_key).map(|l| l.product_id.clone()).unwrap_or_default()
                                                                                                    }).unwrap_or_default()
                                                                                                })
                                                                                            }
                                                                                            on:input=move |ev| {
                                                                                                let v = event_target_value(&ev);
                                                                                                tab_id_sv.with_value(|tid_w| {
                                                                                                    update_quotation_tab(&open_tabs, tid_w, |t| {
                                                                                                        if !t.can_edit() {
                                                                                                            return;
                                                                                                        }
                                                                                                        if let Some(l) = t.line_drafts.iter_mut().find(|l| l.key == line_key) {
                                                                                                            l.product_id = v;
                                                                                                        }
                                                                                                        t.dirty = true;
                                                                                                        t.autosave_remarks(ctx);
                                                                                                    });
                                                                                                });
                                                                                            }
                                                                                        />
                                                                                    }
                                                                                }
                                                                            >
                                                                                <select
                                                                                    class="tc-select"
                                                                                    disabled=move || !tab_id_sv.with_value(|tid_d| read_quotation_tab(&open_tabs, tid_d, QuotationTab::can_edit).unwrap_or(false))
                                                                                    prop:value=move || {
                                                                                        tab_id_sv.with_value(|tid_r| {
                                                                                            read_quotation_tab(&open_tabs, tid_r, |t| {
                                                                                                t.line_drafts.iter().find(|l| l.key == line_key).map(|l| l.product_id.clone()).unwrap_or_default()
                                                                                            }).unwrap_or_default()
                                                                                        })
                                                                                    }
                                                                                    on:change=move |ev| {
                                                                                        let v = event_target_value(&ev);
                                                                                        tab_id_sv.with_value(|tid_w| {
                                                                                            update_quotation_tab(&open_tabs, tid_w, |t| {
                                                                                                if !t.can_edit() {
                                                                                                    return;
                                                                                                }
                                                                                                if let Some(l) = t.line_drafts.iter_mut().find(|l| l.key == line_key) {
                                                                                                    l.product_id = v;
                                                                                                }
                                                                                                t.dirty = true;
                                                                                                t.autosave_remarks(ctx);
                                                                                            });
                                                                                        });
                                                                                    }
                                                                                >
                                                                                    <option value="">"Select product..."</option>
                                                                                    {move || products.get().into_iter().map(|p| {
                                                                                        let id = p.id.to_string();
                                                                                        let label = format!("{} · {}", p.code, p.name);
                                                                                        view! { <option value=id>{label}</option> }
                                                                                    }).collect_view()}
                                                                                </select>
                                                                            </Show>
                                                                        </div>

                                                                        <div class="tc-field">
                                                                            <label class="tc-label">"Qty *"</label>
                                                                            <input
                                                                                class="tc-input tc-num"
                                                                                type="text"
                                                                                disabled={
                                                                                    let tid_d = tid.clone();
                                                                                    move || !read_quotation_tab(&open_tabs, &tid_d, QuotationTab::can_edit).unwrap_or(false)
                                                                                }
                                                                                prop:value={
                                                                                    let tid_r = tid.clone();
                                                                                    move || read_quotation_tab(&open_tabs, &tid_r, |t| {
                                                                                        t.line_drafts.iter().find(|l| l.key == line_key).map(|l| l.quantity.clone()).unwrap_or_default()
                                                                                    }).unwrap_or_default()
                                                                                }
                                                                                on:input={
                                                                                    let tid_w = tid.clone();
                                                                                    move |ev| {
                                                                                        let v = event_target_value(&ev);
                                                                                        update_quotation_tab(&open_tabs, &tid_w, |t| {
                                                                                            if !t.can_edit() {
                                                                                                return;
                                                                                            }
                                                                                            if let Some(l) = t.line_drafts.iter_mut().find(|l| l.key == line_key) {
                                                                                                l.quantity = v;
                                                                                            }
                                                                                            t.dirty = true;
                                                                                            t.autosave_remarks(ctx);
                                                                                        });
                                                                                    }
                                                                                }
                                                                            />
                                                                        </div>

                                                                        <div class="tc-field">
                                                                            <label class="tc-label">"Discount %"</label>
                                                                            <input
                                                                                class="tc-input tc-num"
                                                                                type="text"
                                                                                disabled={
                                                                                    let tid_d = tid.clone();
                                                                                    move || !read_quotation_tab(&open_tabs, &tid_d, QuotationTab::can_edit).unwrap_or(false)
                                                                                }
                                                                                prop:value={
                                                                                    let tid_r = tid.clone();
                                                                                    move || read_quotation_tab(&open_tabs, &tid_r, |t| {
                                                                                        t.line_drafts.iter().find(|l| l.key == line_key).map(|l| l.line_discount_percent.clone()).unwrap_or_default()
                                                                                    }).unwrap_or_default()
                                                                                }
                                                                                on:input={
                                                                                    let tid_w = tid.clone();
                                                                                    move |ev| {
                                                                                        let v = event_target_value(&ev);
                                                                                        update_quotation_tab(&open_tabs, &tid_w, |t| {
                                                                                            if !t.can_edit() {
                                                                                                return;
                                                                                            }
                                                                                            if let Some(l) = t.line_drafts.iter_mut().find(|l| l.key == line_key) {
                                                                                                l.line_discount_percent = v;
                                                                                            }
                                                                                            t.dirty = true;
                                                                                            t.autosave_remarks(ctx);
                                                                                        });
                                                                                    }
                                                                                }
                                                                            />
                                                                        </div>

                                                                        <label class="tc-field">
                                                                            <span class="tc-label">"Delivery date"</span>
                                                                            <input
                                                                                class="tc-input"
                                                                                data-target="quotation-line-delivery-date"
                                                                                title="Empty: the line follows the order"
                                                                                type="date"
                                                                                disabled={
                                                                                    let tid_d = tid.clone();
                                                                                    move || !read_quotation_tab(&open_tabs, &tid_d, QuotationTab::can_edit).unwrap_or(false)
                                                                                }
                                                                                prop:value={
                                                                                    let tid_r = tid.clone();
                                                                                    move || read_quotation_tab(&open_tabs, &tid_r, |t| {
                                                                                        t.line_drafts.iter().find(|l| l.key == line_key).and_then(|l| l.delivery_date).map(|d| d.to_string()).unwrap_or_default()
                                                                                    }).unwrap_or_default()
                                                                                }
                                                                                on:input={
                                                                                    let tid_w = tid.clone();
                                                                                    move |ev| {
                                                                                        let v = event_target_value(&ev);
                                                                                        update_quotation_tab(&open_tabs, &tid_w, |t| {
                                                                                            if !t.can_edit() {
                                                                                                return;
                                                                                            }
                                                                                            if let Some(l) = t.line_drafts.iter_mut().find(|l| l.key == line_key) {
                                                                                                l.delivery_date = v.parse().ok();
                                                                                            }
                                                                                            t.dirty = true;
                                                                                            t.autosave_remarks(ctx);
                                                                                        });
                                                                                    }
                                                                                }
                                                                            />
                                                                        </label>

                                                                        <div class="tc-field tc-form-span-2">
                                                                            <label class="tc-label">"Description override"</label>
                                                                            <input
                                                                                class="tc-input"
                                                                                type="text"
                                                                                placeholder="Optional custom description"
                                                                                disabled={
                                                                                    let tid_d = tid.clone();
                                                                                    move || !read_quotation_tab(&open_tabs, &tid_d, QuotationTab::can_edit).unwrap_or(false)
                                                                                }
                                                                                prop:value={
                                                                                    let tid_r = tid.clone();
                                                                                    move || read_quotation_tab(&open_tabs, &tid_r, |t| {
                                                                                        t.line_drafts.iter().find(|l| l.key == line_key).map(|l| l.description.clone()).unwrap_or_default()
                                                                                    }).unwrap_or_default()
                                                                                }
                                                                                on:input={
                                                                                    let tid_w = tid.clone();
                                                                                    move |ev| {
                                                                                        let v = event_target_value(&ev);
                                                                                        update_quotation_tab(&open_tabs, &tid_w, |t| {
                                                                                            if !t.can_edit() {
                                                                                                return;
                                                                                            }
                                                                                            if let Some(l) = t.line_drafts.iter_mut().find(|l| l.key == line_key) {
                                                                                                l.description = v;
                                                                                            }
                                                                                            t.dirty = true;
                                                                                            t.autosave_remarks(ctx);
                                                                                        });
                                                                                    }
                                                                                }
                                                                            />
                                                                        </div>
                                                                        <div class="tc-field tc-form-span-2">
                                                                            <label class="tc-label">"Customer remark"</label>
                                                                            <input
                                                                                class="tc-input"
                                                                                type="text"
                                                                                placeholder="Customer-facing remark"
                                                                                disabled={
                                                                                    let tid_d = tid.clone();
                                                                                    move || !read_quotation_tab(&open_tabs, &tid_d, QuotationTab::can_edit).unwrap_or(false)
                                                                                }
                                                                                prop:value={
                                                                                    let tid_r = tid.clone();
                                                                                    move || read_quotation_tab(&open_tabs, &tid_r, |t| {
                                                                                        t.line_drafts.iter().find(|l| l.key == line_key).map(|l| l.customer_remark.clone()).unwrap_or_default()
                                                                                    }).unwrap_or_default()
                                                                                }
                                                                                on:input={
                                                                                    let tid_w = tid.clone();
                                                                                    move |ev| {
                                                                                        let v = event_target_value(&ev);
                                                                                        update_quotation_tab(&open_tabs, &tid_w, |t| {
                                                                                            if !t.can_edit() { return; }
                                                                                            if let Some(l) = t.line_drafts.iter_mut().find(|l| l.key == line_key) {
                                                                                                l.customer_remark = v;
                                                                                            }
                                                                                            t.dirty = true;
                                                                                        t.autosave_remarks(ctx);
                                                                                        });
                                                                                    }
                                                                                }
                                                                            />
                                                                        </div>
                                                                        <div class="tc-field tc-form-span-2">
                                                                            <label class="tc-label">"Production remark"</label>
                                                                            <input
                                                                                class="tc-input"
                                                                                type="text"
                                                                                placeholder="Internal production remark"
                                                                                disabled={
                                                                                    let tid_d = tid.clone();
                                                                                    move || !read_quotation_tab(&open_tabs, &tid_d, QuotationTab::can_edit).unwrap_or(false)
                                                                                }
                                                                                prop:value={
                                                                                    let tid_r = tid.clone();
                                                                                    move || read_quotation_tab(&open_tabs, &tid_r, |t| {
                                                                                        t.line_drafts.iter().find(|l| l.key == line_key).map(|l| l.production_remark.clone()).unwrap_or_default()
                                                                                    }).unwrap_or_default()
                                                                                }
                                                                                on:input={
                                                                                    let tid_w = tid.clone();
                                                                                    move |ev| {
                                                                                        let v = event_target_value(&ev);
                                                                                        update_quotation_tab(&open_tabs, &tid_w, |t| {
                                                                                            if !t.can_edit() { return; }
                                                                                            if let Some(l) = t.line_drafts.iter_mut().find(|l| l.key == line_key) {
                                                                                                l.production_remark = v;
                                                                                            }
                                                                                            t.dirty = true;
                                                                                        t.autosave_remarks(ctx);
                                                                                        });
                                                                                    }
                                                                                }
                                                                            />
                                                                        </div>
                                                                    </div>

                                                                    <div style="display: flex; justify-content: flex-end;">
                                                                        <button
                                                                            type="button"
                                                                            class="tc-btn tc-btn-ghost tc-btn-sm"
                                                                            disabled={
                                                                                let tid_d = tid.clone();
                                                                                move || !read_quotation_tab(&open_tabs, &tid_d, QuotationTab::can_edit).unwrap_or(false)
                                                                            }
                                                                            on:click={
                                                                                let tid_rm = tid.clone();
                                                                                move |_| {
                                                                                    update_quotation_tab(&open_tabs, &tid_rm, |t| {
                                                                                        if !t.can_edit() {
                                                                                            return;
                                                                                        }
                                                                                        t.remove_line(line_key);
                                                                                        t.dirty = true;
                                                                                        t.autosave_remarks(ctx);
                                                                                    });
                                                                                }
                                                                            }
                                                                        >
                                                                            "Remove line"
                                                                        </button>
                                                                    </div>
                                                                </div>
                                                            }
                                                        }
                                                    />
                                                </div>
                                            }.into_any()
                                        } else {
                                            let detail_lines = read_quotation_tab(&open_tabs, &tab_id_lines_ro, |t| {
                                                t.detail.as_ref().map(|d| d.lines.clone()).unwrap_or_default()
                                            })
                                            .unwrap_or_default();
                                            view! {
                                                <div class="tc-table-wrap" data-target="quotation-lines-table">
                                                    <table class="tc-table">
                                                        <thead>
                                                            <tr>
                                                                <th>"#"</th>
                                                                <th>"Product"</th>
                                                                <th class="tc-num">"Qty"</th>
                                                                <th>"Delivery"</th>
                                                                <th class="tc-num">"Net"</th>
                                                                <th class="tc-num">"Total"</th>
                                                            </tr>
                                                        </thead>
                                                        <tbody>
                                                            {detail_lines.into_iter().map(|line| view! {
                                                                <tr>
                                                                    <td class="tc-mono">{line.position}</td>
                                                                    <td>
                                                                        <div class="tc-mono">{line.product_code}</div>
                                                                        <div class="tc-text-xs">{line.description}</div>
                                                                    </td>
                                                                    <td class="tc-num tc-mono">{format!("{} {}", line.quantity, line.unit)}</td>
                                                                    <td class="tc-mono">{line.delivery_date.map(|d| d.to_string()).unwrap_or_default()}</td>
                                                                    <td class="tc-num tc-mono">{line.net_unit_price.to_string()}</td>
                                                                    <td class="tc-num tc-mono">{line.line_total.to_string()}</td>
                                                                </tr>
                                                            }).collect_view()}
                                                        </tbody>
                                                    </table>
                                                </div>
                                            }.into_any()
                                        }
                                    }}

                                    {move || read_quotation_tab(&open_tabs, &tab_id_totals, |t| t.detail.clone()).flatten().map(|d| view! {
                                        <div class="tc-card" style="padding: var(--space-sm); display: flex; justify-content: space-between; font-size: 12px;" data-target="quotation-totals">
                                            <span>{format!("Subtotal: {} {}", d.subtotal, d.currency)}</span>
                                            <span>{format!("VAT: {} {}", d.vat_total, d.currency)}</span>
                                            <strong>{format!("Total: {} {}", d.total, d.currency)}</strong>
                                        </div>
                                    })}

                                    {move || {
                                        let build_req = Signal::derive(move || {
                                            tab_id_sv.with_value(|tid| {
                                                read_quotation_tab(&open_tabs, tid, |t| {
                                                    let cid = Uuid::parse_str(t.customer_id.trim())
                                                        .map_err(|_| "Select a valid customer first.".to_string())?;
                                                    let parsed_lines = t
                                                        .line_drafts
                                                        .iter()
                                                        .enumerate()
                                                        .map(|(i, l)| l.to_input(i, &t.line_drafts))
                                                        .collect::<Result<Vec<_>, _>>()?;
                                                    let quote_date = (!t.quote_date.trim().is_empty())
                                                        .then(|| {
                                                            chrono::NaiveDate::parse_from_str(t.quote_date.trim(), "%Y-%m-%d")
                                                                .map_err(|_| "Quote date must be YYYY-MM-DD.".to_string())
                                                        })
                                                        .transpose()?;
                                                    Ok(tradocraft_api_client::PricingPreviewInput {
                                                        customer_id: cid,
                                                        lines: parsed_lines,
                                                        quotation_id: t.quotation_id,
                                                        delivery_country_code: (!t.delivery_country_code.trim().is_empty())
                                                            .then(|| t.delivery_country_code.trim().to_string()),
                                                        purpose: (!t.purpose.trim().is_empty())
                                                            .then(|| t.purpose.trim().to_string()),
                                                        quote_date,
                                                        opportunity_id: t.opportunity_id(),
                                                        vat_regime_override: t.detail.as_ref().filter(|d| d.customer_id == cid).and_then(|d| d.vat_regime_override.clone()),
                                                        building_construction_year: t.detail.as_ref()
                                                            // Saving forgets the year together with the opportunity.
                                                            .filter(|d| d.opportunity_id == t.opportunity_id())
                                                            .and_then(|d| d.building_construction_year),
                                                        power_grid_id: t.detail.as_ref().filter(|d| {
                                                            t.delivery_country_code.trim()
                                                                == d.delivery_country_code.as_deref().unwrap_or("")
                                                        }).and_then(|d| d.power_grid_id),
                                                        price_date: t.detail.as_ref().map(|d| d.price_date),
                                                        ..Default::default()
                                                    })
                                                })
                                                .unwrap_or_else(|| Err("Quotation tab not found.".to_string()))
                                            })
                                        });
                                        let editable = tab_id_sv.with_value(|tid| read_quotation_tab(&open_tabs, tid, QuotationTab::is_editable)).unwrap_or(false);
                                        editable.then(|| view! {
                                            <crate::pages::quotation_extras::QuotationPricingPreview
                                                build_request=build_req
                                            />
                                        })
                                    }}

                                    {move || {
                                        let tid_up = tab_id_sv.get_value();
                                        read_quotation_tab(&open_tabs, &tab_id_sv.get_value(), |t| t.detail.clone()).flatten().map(|d| view! {
                                            <crate::pages::quotation_extras::QuotationDetailExtras
                                                quotation_id=d.id
                                                number=d.number.clone()
                                                status=d.status
                                                on_updated=Callback::new(move |updated: Quotation| {
                                                    let mut next_tid = None;
                                                    update_quotation_tab(&open_tabs, &tid_up, |tab| {
                                                        tab.apply_quotation(&updated, None);
                                                        if tab.tab_id != tid_up {
                                                            next_tid = Some(tab.tab_id.clone());
                                                        }
                                                    });
                                                    if let Some(nt) = next_tid {
                                                        active_tab_id.set(Some(nt));
                                                    }
                                                    reload_nonce.update(|n| *n += 1);
                                                })
                                            />
                                        })
                                    }}

                                    <Show when=move || {
                                        read_quotation_tab(&open_tabs, &tab_id_ship_override, |t| {
                                            t.quotation_id.is_some()
                                                && t.status == QuotationStatus::Draft
                                                && t.shipping_status == "pending"
                                        })
                                        .unwrap_or(false)
                                    }>
                                        <label class="tc-checkbox-row" for="quotation-override-shipping">
                                            <input
                                                id="quotation-override-shipping"
                                                data-target="quotation-override-shipping"
                                                type="checkbox"
                                                disabled=move || !tab_id_sv.with_value(|tid| read_quotation_tab(&open_tabs, tid, QuotationTab::can_edit).unwrap_or(false))
                                                prop:checked=move || tab_id_sv.with_value(|tid| read_quotation_tab(&open_tabs, tid, |t| t.override_shipping).unwrap_or(false))
                                                on:change=move |ev| {
                                                    let checked = event_target_checked(&ev);
                                                    tab_id_sv.with_value(|tid| {
                                                        update_quotation_tab(&open_tabs, tid, |t| {
                                                            if !t.can_edit() {
                                                                return;
                                                            }
                                                            t.override_shipping = checked;
                                                        });
                                                    });
                                                }
                                            />
                                            <span>"Override pending shipping quote when sending"</span>
                                        </label>
                                    </Show>

                                    <Show when=move || {
                                        read_quotation_tab(&open_tabs, &tab_id_convert_ui, |t| {
                                            t.quotation_id.is_some()
                                                && matches!(t.status, QuotationStatus::Sent | QuotationStatus::Accepted)
                                        })
                                        .unwrap_or(false)
                                    }>
                                        {move || {
                                            let tid = tab_id_sv.get_value();
                                            view! {
                                                <div class="tc-form-grid">
                                                    {quotation_text_field_always_editable(
                                                        &open_tabs,
                                                        &tid,
                                                        "Customer PO reference",
                                                        "quotation-convert-ref",
                                                        "PO-2026-001",
                                                        false,
                                                        |t| t.convert_reference.clone(),
                                                        |t, v| t.convert_reference = v,
                                                    )}
                                                    {quotation_text_field_always_editable(
                                                        &open_tabs,
                                                        &tid,
                                                        "Order notes",
                                                        "quotation-convert-notes",
                                                        "Optional notes",
                                                        false,
                                                        |t| t.convert_notes.clone(),
                                                        |t, v| t.convert_notes = v,
                                                    )}
                                                </div>
                                            }
                                        }}
                                    </Show>

                                    <div class="tc-form-actions">
                                        <button
                                            type="button"
                                            data-target="quotation-cancel"
                                            class="tc-btn"
                                            on:click=move |_| close_quotation_tab(ctx, &open_tabs, &active_tab_id, &tab_id_cancel)
                                        >
                                            "Close"
                                        </button>

                                        {move || {
                                            let state = read_quotation_tab(&open_tabs, &tab_id_actions, |t| {
                                                (t.quotation_id.is_some(), t.status, t.busy, t.detail.is_some())
                                            });
                                            let Some((has_id, status, busy, has_detail)) = state else {
                                                return view! { <span></span> }.into_any();
                                            };
                                            let waiting_detail = has_id && !has_detail;
                                            view! {
                                                <>
                                                    {(!has_id || status == QuotationStatus::Draft).then(|| view! {
                                                        <button
                                                            type="submit"
                                                            data-target="quotation-save"
                                                            class="tc-btn tc-btn-primary"
                                                            disabled=busy || waiting_detail
                                                        >
                                                            {if busy { "Saving..." } else { "Save" }}
                                                        </button>
                                                    })}
                                                    {(has_id && status == QuotationStatus::Draft).then(|| view! {
                                                        <button
                                                            type="button"
                                                            data-target="quotation-send"
                                                            class="tc-btn"
                                                            disabled=busy || waiting_detail
                                                            on:click=on_send.clone()
                                                        >
                                                            "Send"
                                                        </button>
                                                    })}
                                                    {(has_id && status == QuotationStatus::Sent).then(|| view! {
                                                        <button
                                                            type="button"
                                                            data-target="quotation-accept"
                                                            class="tc-btn"
                                                            disabled=busy
                                                            on:click=on_accept.clone()
                                                        >
                                                            "Accept"
                                                        </button>
                                                    })}
                                                    {(has_id && matches!(status, QuotationStatus::Sent | QuotationStatus::Accepted)).then(|| view! {
                                                        <button
                                                            type="button"
                                                            data-target="quotation-convert"
                                                            class="tc-btn tc-btn-primary"
                                                            disabled=busy
                                                            on:click=on_convert.clone()
                                                        >
                                                            "Convert to Order"
                                                        </button>
                                                    })}
                                                </>
                                            }.into_any()
                                        }}
                                    </div>
                                </form>
                            </aside>
                        }
                    })}
                </div>
            </Show>
        </div>
    }
}

#[allow(clippy::too_many_arguments)]
fn quotation_select_field(
    tabs: &RwSignal<Vec<QuotationTab>>,
    tab_id: &str,
    label: &'static str,
    target: &'static str,
    options: &'static [(&'static str, &'static str)],
    get: fn(&QuotationTab) -> String,
    set: fn(&mut QuotationTab, String),
) -> impl IntoView + use<> {
    let tabs = *tabs;
    let tid_read = tab_id.to_string();
    let tid_write = tab_id.to_string();
    let tid_dis = tab_id.to_string();
    view! {
        <div class="tc-field">
            <label class="tc-label" for=target>{label}</label>
            <select
                id=target
                data-target=target
                class="tc-select"
                disabled=move || !read_quotation_tab(&tabs, &tid_dis, QuotationTab::can_edit).unwrap_or(false)
                prop:value=move || read_quotation_tab(&tabs, &tid_read, get).unwrap_or_default()
                on:change=move |ev| {
                    let val = event_target_value(&ev);
                    update_quotation_tab(&tabs, &tid_write, |tab| {
                        if !tab.can_edit() {
                            return;
                        }
                        set(tab, val);
                        tab.dirty = true;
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
fn quotation_text_field(
    tabs: &RwSignal<Vec<QuotationTab>>,
    tab_id: &str,
    label: &'static str,
    target: &'static str,
    placeholder: &'static str,
    span_two: bool,
    get: fn(&QuotationTab) -> String,
    set: fn(&mut QuotationTab, String),
) -> impl IntoView + use<> {
    let tabs = *tabs;
    let tid_read = tab_id.to_string();
    let tid_write = tab_id.to_string();
    let tid_dis = tab_id.to_string();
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
                disabled=move || !read_quotation_tab(&tabs, &tid_dis, QuotationTab::can_edit).unwrap_or(false)
                prop:value=move || read_quotation_tab(&tabs, &tid_read, get).unwrap_or_default()
                on:input=move |ev| {
                    let val = event_target_value(&ev);
                    update_quotation_tab(&tabs, &tid_write, |tab| {
                        if !tab.can_edit() {
                            return;
                        }
                        set(tab, val);
                        tab.dirty = true;
                    });
                }
            />
        </div>
    }
}

#[allow(clippy::too_many_arguments)]
fn quotation_text_field_always_editable(
    tabs: &RwSignal<Vec<QuotationTab>>,
    tab_id: &str,
    label: &'static str,
    target: &'static str,
    placeholder: &'static str,
    span_two: bool,
    get: fn(&QuotationTab) -> String,
    set: fn(&mut QuotationTab, String),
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
                prop:value=move || read_quotation_tab(&tabs, &tid_read, get).unwrap_or_default()
                on:input=move |ev| {
                    let val = event_target_value(&ev);
                    update_quotation_tab(&tabs, &tid_write, |tab| {
                        set(tab, val);
                    });
                }
            />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_edited_line_leaves_the_vat_rate_to_the_server() {
        let line: QuotationLine = serde_json::from_value(serde_json::json!({
            "position": 1, "product_id": Uuid::from_u128(2), "product_code": "BOILER",
            "description": "Boiler", "unit": "pcs", "quantity": "1", "list_unit_price": "100",
            "non_discountable": false, "price_on_request": false, "price_is_indicative": false,
            "rebate_percent": "0", "rebate_source": "general", "line_discount_percent": "0",
            "net_unit_price": "100", "line_total": "100", "vat_rate": "0", "price_confirmed": true
        }))
        .unwrap();
        let input = QuotationLineDraft::from_line(&line)
            .to_input(0, &[])
            .unwrap();
        // The stored 0 of a reverse charge would stay after the purpose or regime changes.
        assert_eq!(input.vat_rate, None);
    }

    fn quotation() -> Quotation {
        serde_json::from_value(serde_json::json!({
            "id": Uuid::from_u128(1), "company_id": Uuid::from_u128(2), "number": "Q-1", "revision": 1,
            "status": "draft", "customer_id": Uuid::from_u128(3), "customer_name": "Alpha",
            "vat_regime": "domestic", "customer_street": "", "customer_postal_code": "",
            "customer_city": "", "customer_country_code": "BE", "customer_language": "nl",
            "price_zone_code": "Z1", "customer_discount_percent": "0",
            "opportunity_id": Uuid::from_u128(4), "purpose": "installation",
            "building_construction_year": 1980, "shipping_status": "not_required",
            "currency": "EUR", "quote_date": "2026-11-20", "price_date": "2026-11-20",
            "valid_until": "2026-12-20", "notes": "", "subtotal": "0", "vat_total": "0",
            "total": "0", "version": 1, "created_by": Uuid::from_u128(5),
            "created_at": "2026-11-20T09:00:00Z", "updated_at": "2026-11-20T09:00:00Z",
            "lines": [], "vat_groups": []
        }))
        .unwrap()
    }

    #[test]
    fn the_opportunity_is_sent_along_until_the_customer_changes() {
        let quotation = quotation();
        let mut tab = QuotationTab::new_draft(1, "", "");
        assert_eq!(tab.opportunity_id(), None);
        tab.apply_quotation(&quotation, None);
        tab.line_drafts = vec![QuotationLineDraft::new_blank(
            1,
            &Uuid::from_u128(6).to_string(),
        )];
        let sent = |tab: &QuotationTab| tab.to_request().unwrap().opportunity_id;
        assert_eq!(sent(&tab), Some(Uuid::from_u128(4)));
        tab.customer_id = Uuid::from_u128(7).to_string();
        assert_eq!(sent(&tab), None);
    }

    #[test]
    fn a_save_without_edits_sends_the_structure_of_the_lines_back() {
        let line = |position: i32, extra: serde_json::Value| -> QuotationLine {
            let mut line = serde_json::json!({
                "position": position, "product_id": Uuid::from_u128(6), "product_code": "P",
                "description": "Product", "unit": "pcs", "quantity": "1", "list_unit_price": "100",
                "non_discountable": false, "price_on_request": true, "price_is_indicative": false,
                "rebate_percent": "0", "rebate_source": "general", "line_discount_percent": "0",
                "net_unit_price": "100", "line_total": "100", "vat_rate": "21",
                "price_confirmed": true
            });
            line.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            serde_json::from_value(line).unwrap()
        };
        let mut quotation = quotation();
        quotation.lines = vec![
            line(1, serde_json::json!({})),
            line(
                2,
                serde_json::json!({ "section": "Roof", "comment": "Two parts",
                    "customer_remark": "Groen", "customer_remark_language": "nl" }),
            ),
            line(
                3,
                serde_json::json!({ "parent_position": 2, "percent_of_parent": "20",
                    "percent_base": "parent_net_unit_price" }),
            ),
            line(
                4,
                serde_json::json!({ "product_id": null, "product_code": "SHIPPING" }),
            ),
        ];
        let mut tab = QuotationTab::new_draft(1, "", "");
        tab.apply_quotation(&quotation, None);

        let sent = tab.to_request().unwrap().lines;
        assert_eq!(sent.len(), 3);
        assert_eq!(sent[1].section.as_deref(), Some("Roof"));
        assert_eq!(sent[1].comment.as_deref(), Some("Two parts"));
        assert_eq!(sent[1].customer_remark_language.as_deref(), Some("nl"));
        assert_eq!(sent[1].unit_price, Some(Decimal::from(100)));
        assert_eq!(sent[2].parent_position, Some(2));
        assert_eq!(sent[2].percent_of_parent, Some(Decimal::from(20)));
        assert_eq!(sent[2].percent_base, Some(PercentBase::ParentNetUnitPrice));
        assert_eq!(sent[2].unit_price, None);

        // The parent moves up when a line before it goes, and takes its sub-line along when removed.
        tab.remove_line(1);
        assert_eq!(tab.to_request().unwrap().lines[1].parent_position, Some(1));
        tab.remove_line(2);
        assert!(tab.line_drafts.is_empty());
    }
}
