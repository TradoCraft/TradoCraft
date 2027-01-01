//! Purchasing hub (`/purchasing`: Suppliers & Purchase Orders) plus Purchase Order creation
//! and shared line editors.

pub mod order_detail;
pub mod receipt_detail;

use std::collections::HashMap;
use std::str::FromStr;

use chrono::NaiveDate;
use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_query_map};
use leptos_router::NavigateOptions;
use rust_decimal::Decimal;
use tradocraft_api_client::products::{ListProductsParams, Product};
use tradocraft_api_client::suppliers::{
    ListPurchaseOrdersParams, ListSuppliersParams, NewPoLineInput, NewPurchaseOrderInput,
    PurchaseOrderSummary, Supplier, SupplierProduct,
};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::inputs::{api_picker_search, DecimalInput, SearchPicker};
use crate::components::modal::Modal;
use crate::components::tabs::{resolve_active_segment, SegmentTab, SegmentedTabs};
use crate::pages::suppliers::SuppliersPage;
use crate::state::AppContext;

pub const PO_STATUSES: &[(&str, &str)] = &[
    ("draft", "Draft"),
    ("approved", "Approved"),
    ("sent", "Sent"),
    ("partially_received", "Partially received"),
    ("received", "Received"),
    ("cancelled", "Cancelled"),
];

pub fn po_status_badge_class(status: &str) -> &'static str {
    match status {
        "draft" => "tc-badge",
        "approved" | "sent" => "tc-badge tc-badge-primary",
        "partially_received" => "tc-badge tc-badge-warning",
        "received" => "tc-badge tc-badge-success",
        "cancelled" => "tc-badge tc-badge-error",
        _ => "tc-badge",
    }
}

pub fn po_status_label(status: &str) -> &str {
    match status {
        "draft" => "Draft",
        "approved" => "Approved",
        "sent" => "Sent",
        "partially_received" => "Partially received",
        "received" => "Received",
        "cancelled" => "Cancelled",
        other => other,
    }
}

/// Editable draft state of one purchase order line, reusable in create and edit forms.
#[derive(Clone, Copy)]
pub struct PoLineDraft {
    pub key: u64,
    pub product: RwSignal<Option<Product>>,
    pub quantity: RwSignal<String>,
    pub unit_price: RwSignal<String>,
    pub vat_rate: RwSignal<String>,
    pub supplier_product_code: RwSignal<String>,
    pub description: RwSignal<String>,
}

impl PoLineDraft {
    pub fn empty(key: u64) -> Self {
        Self {
            key,
            product: RwSignal::new(None),
            quantity: RwSignal::new("1".to_string()),
            unit_price: RwSignal::new(String::new()),
            vat_rate: RwSignal::new(String::new()),
            supplier_product_code: RwSignal::new(String::new()),
            description: RwSignal::new(String::new()),
        }
    }

    pub fn from_po_line(
        key: u64,
        line: &tradocraft_api_client::suppliers::PurchaseOrderLine,
    ) -> Self {
        let placeholder_product = Product {
            id: line.product_id,
            code: line.product_code.clone(),
            name: line.product_name.clone(),
            description: line.description.clone(),
            unit: "pcs".to_string(),
            product_type: "purchased".to_string(),
            vat_rate: line.vat_rate.unwrap_or(Decimal::ZERO),
            vat_category: String::new(),
            vat_rate_override: line.vat_rate,
            tracking: "none".to_string(),
            family_id: None,
            family_code: None,
            non_discountable: false,
            price_on_request: false,
            price_is_indicative: false,
            included_in_turnover: None,
            active: true,
            default_media_id: None,
            default_media_kind: None,
            standard_cost: None,
            reorder_min: None,
            reorder_max: None,
            order_multiple: None,
            safety_stock: None,
            lead_time_days: None,
            barcodes: Vec::new(),
            packaging_category_id: None,
            packaging_category_code: None,
            length_mm: None,
            width_mm: None,
            height_mm: None,
            weight_g: None,
            default_production_remark: String::new(),
            version: 1,
        };
        Self {
            key,
            product: RwSignal::new(Some(placeholder_product)),
            quantity: RwSignal::new(line.quantity.normalize().to_string()),
            unit_price: RwSignal::new(line.unit_price.normalize().to_string()),
            vat_rate: RwSignal::new(
                line.vat_rate
                    .map(|v| v.normalize().to_string())
                    .unwrap_or_default(),
            ),
            supplier_product_code: RwSignal::new(line.supplier_product_code.clone()),
            description: RwSignal::new(line.description.clone()),
        }
    }
}

pub fn build_po_lines(lines: &[PoLineDraft]) -> Result<Vec<NewPoLineInput>, String> {
    if lines.is_empty() {
        return Err("Add at least one purchase order line.".to_string());
    }
    let mut out = Vec::with_capacity(lines.len());
    for (idx, line) in lines.iter().enumerate() {
        let Some(prod) = line.product.get_untracked() else {
            return Err(format!("Line {}: choose a product.", idx + 1));
        };
        let qty_raw = line.quantity.get_untracked();
        let qty = Decimal::from_str(qty_raw.trim().replace(',', ".").as_str())
            .map_err(|_| format!("Line {}: invalid quantity.", idx + 1))?;
        if qty <= Decimal::ZERO || qty.scale() > 4 {
            return Err(format!(
                "Line {}: quantity must be > 0 (up to 4 decimals).",
                idx + 1
            ));
        }
        let price_raw = line.unit_price.get_untracked();
        let price = Decimal::from_str(price_raw.trim().replace(',', ".").as_str())
            .map_err(|_| format!("Line {}: invalid unit price.", idx + 1))?;
        if price < Decimal::ZERO || price.scale() > 4 {
            return Err(format!(
                "Line {}: unit price must be >= 0 (up to 4 decimals).",
                idx + 1
            ));
        }
        let vat_raw = line.vat_rate.get_untracked();
        let vat_rate = if vat_raw.trim().is_empty() {
            None
        } else {
            let v = Decimal::from_str(vat_raw.trim().replace(',', ".").as_str())
                .map_err(|_| format!("Line {}: invalid VAT %.", idx + 1))?;
            if v < Decimal::ZERO || v > Decimal::from(100) {
                return Err(format!("Line {}: VAT % must be 0..=100.", idx + 1));
            }
            Some(v)
        };
        let sp_code = line.supplier_product_code.get_untracked();
        let desc = line.description.get_untracked();
        out.push(NewPoLineInput {
            product_id: prod.id,
            supplier_product_code: (!sp_code.trim().is_empty()).then(|| sp_code.trim().to_string()),
            description: (!desc.trim().is_empty()).then(|| desc.trim().to_string()),
            quantity: qty,
            unit_price: price,
            vat_rate,
        });
    }
    Ok(out)
}

#[component]
pub fn PoLinesEditor(
    lines: RwSignal<Vec<PoLineDraft>>,
    next_key: RwSignal<u64>,
    prices: Signal<HashMap<Uuid, SupplierProduct>>,
    #[prop(into, default = "po-lines-editor".to_string())] target: String,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let target_sv = StoredValue::new(target);

    let product_search = api_picker_search(ctx, |client, query| async move {
        let params = ListProductsParams {
            q: (!query.trim().is_empty()).then_some(query),
            active: Some(true),
            limit: Some(20),
            ..ListProductsParams::default()
        };
        client.list_products(&params).await.map(|p| p.items)
    });

    let on_add_line = move |_| {
        let key = next_key
            .try_update(|k| {
                let id = *k;
                *k += 1;
                id
            })
            .unwrap_or(1);
        lines.update(|list| list.push(PoLineDraft::empty(key)));
    };

    view! {
        <div class="tc-stack-sm" data-target=move || target_sv.get_value()>
            <div style="display: flex; justify-content: flex-end;">
                <button
                    type="button"
                    class="tc-btn tc-btn-sm"
                    data-target="po-line-add"
                    on:click=on_add_line
                >
                    "+ Add line"
                </button>
            </div>
            <div class="tc-stack-sm">
                <For
                    each=move || lines.get()
                    key=|d| d.key
                    children=move |draft| {
                        let key = draft.key;
                        let on_pick_product = Callback::new(move |opt: Option<Product>| {
                            if let Some(prod) = opt {
                                let entry = prices.with_untracked(|map| map.get(&prod.id).cloned());
                                if let Some(sp) = entry {
                                    // The supplier's price after its discount (ADR 0112).
                                    if draft.unit_price.get_untracked().trim().is_empty()
                                        && let Some(price) = sp.net_unit_price.or(sp.unit_price)
                                    {
                                        draft.unit_price.set(price.normalize().to_string());
                                    }
                                    if draft.supplier_product_code.get_untracked().trim().is_empty()
                                        && !sp.supplier_product_code.trim().is_empty()
                                    {
                                        draft.supplier_product_code.set(sp.supplier_product_code);
                                    }
                                    if draft.quantity.get_untracked().trim().is_empty() {
                                        let qty = if sp.moq > Decimal::ZERO { sp.moq } else { Decimal::ONE };
                                        draft.quantity.set(qty.normalize().to_string());
                                    }
                                } else if draft.unit_price.get_untracked().trim().is_empty()
                                    && let Some(cost) = prod.standard_cost {
                                        draft.unit_price.set(cost.normalize().to_string());
                                    }
                            }
                        });
                        view! {
                            <div class="tc-card" style="padding: var(--space-sm); display: flex; flex-direction: column; gap: var(--space-xs);" data-target=format!("po-draft-line-{key}")>
                                <div class="tc-form-grid">
                                    <div class="tc-form-span-2">
                                        <SearchPicker<Product>
                                            search=product_search
                                            selected=draft.product
                                            display=Callback::new(|p: Product| format!("{} · {}", p.code, p.name))
                                            subtitle=Callback::new(|p: Product| Some(format!("{} · {}", p.product_type, p.unit)))
                                            on_select=on_pick_product
                                            label="Product *"
                                            placeholder="Search product…"
                                            target=format!("po-line-product-{key}")
                                        />
                                    </div>
                                    <DecimalInput
                                        value=draft.quantity
                                        label="Quantity *"
                                        placeholder="1"
                                        target=format!("po-line-qty-{key}")
                                        required=true
                                    />
                                    <DecimalInput
                                        value=draft.unit_price
                                        label="Unit price *"
                                        placeholder="0.00"
                                        target=format!("po-line-price-{key}")
                                        required=true
                                    />
                                    <DecimalInput
                                        value=draft.vat_rate
                                        scale=2
                                        percentage_points=true
                                        label="VAT % (optional)"
                                        placeholder="Auto"
                                        target=format!("po-line-vat-{key}")
                                    />
                                    <div class="tc-field">
                                        <label class="tc-label">"Supplier code"</label>
                                        <input
                                            type="text"
                                            class="tc-input"
                                            data-target=format!("po-line-spcode-{key}")
                                            prop:value=move || draft.supplier_product_code.get()
                                            on:input=move |ev| draft.supplier_product_code.set(event_target_value(&ev))
                                        />
                                    </div>
                                </div>
                                <div style="display: flex; justify-content: flex-end;">
                                    <button
                                        type="button"
                                        class="tc-btn tc-btn-sm tc-btn-ghost"
                                        data-target=format!("po-line-remove-{key}")
                                        on:click=move |_| {
                                            lines.update(|list| list.retain(|l| l.key != key));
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
        </div>
    }
}

/// Purchasing section hub: segmented between Suppliers and Purchase Orders.
#[component]
pub fn PurchasingPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let query = use_query_map();

    let requested_tab = RwSignal::new(
        query
            .with_untracked(|q| q.get("tab"))
            .unwrap_or_else(|| "suppliers".to_string()),
    );

    Effect::new(move |_| {
        if let Some(tab) = query.with(|q| q.get("tab")) {
            requested_tab.set(tab);
        }
    });

    let is_signed_in = Memo::new(move |_| ctx.session.with(|s| s.is_some()));
    let can_read = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("purchasing.read"))
        })
    });

    let visible_tabs = Signal::derive(move || {
        if !can_read.get() {
            return Vec::new();
        }
        vec![
            SegmentTab::new("suppliers", "Suppliers"),
            SegmentTab::new("orders", "Purchase Orders"),
        ]
    });

    let active_tab = Signal::derive(move || {
        let tabs = visible_tabs.get();
        let req = requested_tab.get();
        resolve_active_segment(Some(req.as_str()), &tabs).unwrap_or_else(|| "suppliers".to_string())
    });

    view! {
        <div data-target="purchasing-hub">
            <Show when=move || is_signed_in.get() && can_read.get()>
                <div class="tc-mb-md">
                    <SegmentedTabs
                        tabs=visible_tabs
                        active=active_tab
                        on_select=Callback::new(move |key: String| requested_tab.set(key))
                        aria_label="Purchasing sections"
                        target="purchasing-segments"
                    />
                </div>
            </Show>

            <Show
                when=move || !is_signed_in.get() || can_read.get()
                fallback=|| view! {
                    <div class="tc-card" data-target="purchasing-no-access">
                        <h2 class="tc-page-title tc-fs-16">"Purchasing"</h2>
                        <p style="margin: var(--space-xs) 0 0; color: var(--on-surface-variant);">
                            "You do not have permission (purchasing.read) to view Purchasing."
                        </p>
                    </div>
                }
            >
                {move || match active_tab.get().as_str() {
                    "orders" => view! { <PurchaseOrdersList /> }.into_any(),
                    _ => view! { <SuppliersPage /> }.into_any(),
                }}
            </Show>
        </div>
    }
}

#[derive(Clone)]
struct CatalogPickRow {
    entry: SupplierProduct,
    chosen: RwSignal<bool>,
    qty: RwSignal<String>,
}

/// Filterable Purchase Orders table with creation modal + goods picker.
#[component]
pub fn PurchaseOrdersList() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let navigate = use_navigate();

    let search = RwSignal::new(String::new());
    let status_filter = RwSignal::new(Option::<String>::None);
    let supplier_filter = RwSignal::new(String::new());
    let reload = RwSignal::new(0_u64);

    let loading = RwSignal::new(false);
    let fb = Feedback::new();
    let orders = RwSignal::new(Vec::<PurchaseOrderSummary>::new());
    let suppliers = RwSignal::new(Vec::<Supplier>::new());
    let guard = RequestGuard::new();

    let new_modal_open = RwSignal::new(false);

    let can_write = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("purchasing.write"))
        })
    });

    Effect::new(move |_| {
        if ctx.session.with(Option::is_none) {
            suppliers.set(Vec::new());
            return;
        }
        spawn_api(
            ctx,
            |client| async move { client.list_suppliers(&ListSuppliersParams::default()).await },
            move |res| {
                if let Ok(list) = res {
                    let _ = set_alive(suppliers, list);
                }
            },
        );
    });

    Effect::new(move |_| {
        let _ = reload.get();
        let st = status_filter.get();
        let sup_raw = supplier_filter.get();
        let sup_id = Uuid::parse_str(sup_raw.trim()).ok();

        if ctx.session.with(Option::is_none) {
            let _ = guard.bump();
            loading.set(false);
            orders.set(Vec::new());
            return;
        }

        let generation = guard.bump();
        loading.set(true);
        fb.clear();
        let params = ListPurchaseOrdersParams {
            supplier_id: sup_id,
            status: st,
        };
        spawn_api(
            ctx,
            move |client| async move { client.list_purchase_orders(&params).await },
            move |res| {
                if !guard.is_current(generation) {
                    return;
                }
                let _ = set_alive(loading, false);
                match res {
                    Ok(list) => {
                        let _ = set_alive(orders, list);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let filtered_orders = Memo::new(move |_| {
        let needle = search.get().trim().to_lowercase();
        orders.with(|list| {
            if needle.is_empty() {
                list.clone()
            } else {
                list.iter()
                    .filter(|o| {
                        o.number.to_lowercase().contains(&needle)
                            || o.supplier_name.to_lowercase().contains(&needle)
                    })
                    .cloned()
                    .collect()
            }
        })
    });

    let open_po = Callback::new(move |id: Uuid| {
        ctx.active_tab.set(None);
        navigate(
            &format!("/purchase-orders/{id}"),
            NavigateOptions::default(),
        );
    });

    view! {
        <div data-target="po-list-page">
            <div class="tc-page-header">
                <div>
                    <h1 class="tc-page-title">"Purchase Orders"</h1>
                    <p class="tc-page-subtitle" data-target="po-total">
                        {move || format!("{} orders shown", filtered_orders.with(Vec::len))}
                    </p>
                </div>
                <div class="tc-header-actions">
                    <Show when=move || can_write.get()>
                        <button
                            type="button"
                            class="tc-btn tc-btn-primary"
                            data-target="po-create"
                            on:click=move |_| new_modal_open.set(true)
                        >
                            "+ New Purchase Order"
                        </button>
                    </Show>
                    <button
                        type="button"
                        class="tc-btn"
                        data-target="po-refresh"
                        disabled=move || loading.get()
                        on:click=move |_| reload.update(|n| *n = n.wrapping_add(1))
                    >
                        {move || if loading.get() { "Loading..." } else { "Refresh" }}
                    </button>
                </div>
            </div>

            <div class="tc-toolbar">
                <input
                    type="search"
                    class="tc-input tc-minw-220"
                    placeholder="Search PO number or supplier…"
                    data-target="po-search"
                    prop:value=move || search.get()
                    on:input=move |ev| search.set(event_target_value(&ev))
                />
                <select
                    class="tc-select"
                    data-target="po-filter-supplier"
                    prop:value=move || supplier_filter.get()
                    on:change=move |ev| supplier_filter.set(event_target_value(&ev))
                >
                    <option value="">"All suppliers"</option>
                    {move || suppliers.get().into_iter().map(|s| {
                        let id_str = s.id.to_string();
                        view! { <option value=id_str>{format!("{} · {}", s.code, s.name)}</option> }
                    }).collect_view()}
                </select>
                <div class="tc-filter-chips">
                    <button
                        type="button"
                        data-target="po-filter-all"
                        class=move || if status_filter.with(Option::is_none) { "tc-btn tc-btn-sm tc-chip-active" } else { "tc-btn tc-btn-sm" }
                        on:click=move |_| status_filter.set(None)
                    >
                        "All"
                    </button>
                    {PO_STATUSES.iter().map(|(key, label)| {
                        let k = (*key).to_string();
                        let k_active = k.clone();
                        let k_click = k.clone();
                        view! {
                            <button
                                type="button"
                                data-target=format!("po-filter-{k}")
                                class=move || {
                                    if status_filter.with(|s| s.as_deref() == Some(k_active.as_str())) {
                                        "tc-btn tc-btn-sm tc-chip-active"
                                    } else {
                                        "tc-btn tc-btn-sm"
                                    }
                                }
                                on:click=move |_| status_filter.set(Some(k_click.clone()))
                            >
                                {*label}
                            </button>
                        }
                    }).collect_view()}
                </div>
            </div>

            <FeedbackView fb prefix="po-list" />

            <div class="tc-table-wrap">
                <table class="tc-table" data-target="po-table">
                    <thead>
                        <tr>
                            <th>"PO Number"</th>
                            <th>"Supplier"</th>
                            <th>"Status"</th>
                            <th>"Order date"</th>
                            <th>"Expected"</th>
                            <th class="tc-num">"Total"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {move || {
                            let rows = filtered_orders.get();
                            if rows.is_empty() {
                                let msg = if loading.get() { "Loading…" } else { "No purchase orders match these filters." };
                                return view! {
                                    <tr>
                                        <td colspan="6" class="tc-text-center tc-muted">
                                            {msg}
                                        </td>
                                    </tr>
                                }
                                .into_any();
                            }
                            rows.into_iter().map(|po| {
                                let id = po.id;
                                let number = po.number.clone();
                                let expected = po.expected_delivery_date.map(|d| d.to_string()).unwrap_or_else(|| "—".to_string());
                                view! {
                                    <tr
                                        class="tc-clickable-row"
                                        data-target=format!("po-row-{number}")
                                        on:click=move |_| open_po.run(id)
                                    >
                                        <td class="tc-mono">{po.number}</td>
                                        <td>{po.supplier_name}</td>
                                        <td>
                                            <span class=po_status_badge_class(&po.status)>
                                                {po_status_label(&po.status).to_string()}
                                            </span>
                                        </td>
                                        <td class="tc-mono">{po.order_date.to_string()}</td>
                                        <td class="tc-mono">{expected}</td>
                                        <td class="tc-num tc-mono">{format!("{} {}", po.currency, po.total)}</td>
                                    </tr>
                                }
                            }).collect_view().into_any()
                        }}
                    </tbody>
                </table>
            </div>

            <NewPurchaseOrderModal
                open=new_modal_open
                on_created=Callback::new(move |id: Uuid| {
                    new_modal_open.set(false);
                    reload.update(|n| *n = n.wrapping_add(1));
                    open_po.run(id);
                })
            />
        </div>
    }
}

#[component]
fn NewPurchaseOrderModal(open: RwSignal<bool>, on_created: Callback<Uuid>) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let selected_supplier = RwSignal::new(Option::<Supplier>::None);
    let expected_date = RwSignal::new(String::new());
    let currency = RwSignal::new(String::new());
    let notes = RwSignal::new(String::new());

    let catalog_rows = RwSignal::new(Vec::<CatalogPickRow>::new());
    let loading_catalog = RwSignal::new(false);
    let catalog_guard = RequestGuard::new();

    let extra_lines = RwSignal::new(Vec::<PoLineDraft>::new());
    let next_key = RwSignal::new(1_u64);
    let fb = Feedback::new();
    let saving = RwSignal::new(false);

    Effect::new(move |_| {
        if !open.get() {
            let _ = catalog_guard.bump();
            selected_supplier.set(None);
            expected_date.set(String::new());
            currency.set(String::new());
            notes.set(String::new());
            catalog_rows.set(Vec::new());
            extra_lines.set(Vec::new());
            fb.clear();
            saving.set(false);
        }
    });

    let supplier_search = api_picker_search(ctx, |client, q| async move {
        let params = ListSuppliersParams {
            active_only: Some(true),
            q: (!q.trim().is_empty()).then_some(q),
            limit: None,
        };
        client.list_suppliers(&params).await
    });

    let on_pick_supplier = Callback::new(move |opt: Option<Supplier>| {
        catalog_rows.set(Vec::new());
        extra_lines.set(Vec::new());
        fb.clear();
        let Some(sup) = opt else {
            return;
        };
        if currency.get_untracked().trim().is_empty() {
            currency.set(sup.currency.clone());
        }
        let generation = catalog_guard.bump();
        loading_catalog.set(true);
        let sid = sup.id;
        spawn_api(
            ctx,
            move |client| async move { client.list_supplier_products(sid).await },
            move |res| {
                if !catalog_guard.is_current(generation) {
                    return;
                }
                let _ = set_alive(loading_catalog, false);
                match res {
                    Ok(entries) => {
                        let rows = entries
                            .into_iter()
                            .map(|entry| {
                                let default_qty = if entry.moq > Decimal::ZERO {
                                    entry.moq.normalize().to_string()
                                } else {
                                    "1".to_string()
                                };
                                CatalogPickRow {
                                    entry,
                                    chosen: RwSignal::new(false),
                                    qty: RwSignal::new(default_qty),
                                }
                            })
                            .collect();
                        let _ = set_alive(catalog_rows, rows);
                    }
                    Err(err) => {
                        fb.fail(format!(
                            "Could not load supplier catalog: {}",
                            err.user_message()
                        ));
                    }
                }
            },
        );
    });

    let prices_map = Signal::derive(move || {
        catalog_rows.with(|rows| {
            rows.iter()
                .map(|r| (r.entry.product_id, r.entry.clone()))
                .collect::<HashMap<_, _>>()
        })
    });

    let on_submit = Callback::new(move |()| {
        if saving.get_untracked() {
            return;
        }
        let Some(sup) = selected_supplier.get_untracked() else {
            fb.fail("Choose a supplier first.");
            return;
        };
        let exp_raw = expected_date.get_untracked();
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

        let mut lines_input = Vec::new();
        let picked_snapshot = catalog_rows.get_untracked();
        for row in picked_snapshot {
            if !row.chosen.get_untracked() {
                continue;
            }
            let raw_qty = row.qty.get_untracked();
            let qty = match Decimal::from_str(raw_qty.trim().replace(',', ".").as_str()) {
                Ok(q) if q > Decimal::ZERO && q.scale() <= 4 => q,
                _ => {
                    fb.fail(format!("{}: quantity must be > 0.", row.entry.product_code));
                    return;
                }
            };
            lines_input.push(NewPoLineInput {
                product_id: row.entry.product_id,
                supplier_product_code: (!row.entry.supplier_product_code.trim().is_empty())
                    .then(|| row.entry.supplier_product_code.clone()),
                description: (!row.entry.supplier_product_name.trim().is_empty())
                    .then(|| row.entry.supplier_product_name.clone()),
                quantity: qty,
                unit_price: row
                    .entry
                    .net_unit_price
                    .or(row.entry.unit_price)
                    .unwrap_or_default(),
                vat_rate: None,
            });
        }

        let extras = extra_lines.get_untracked();
        if !extras.is_empty() {
            match build_po_lines(&extras) {
                Ok(extra_built) => lines_input.extend(extra_built),
                Err(msg) => {
                    fb.fail(msg);
                    return;
                }
            }
        }
        if lines_input.is_empty() {
            fb.fail("Select at least one supplier item or add a product line.");
            return;
        }

        let cur = currency.get_untracked().trim().to_ascii_uppercase();
        let notes_val = notes.get_untracked();
        let req = NewPurchaseOrderInput {
            supplier_id: sup.id,
            order_date: None,
            expected_delivery_date,
            currency: (!cur.is_empty()).then_some(cur),
            notes: (!notes_val.trim().is_empty()).then(|| notes_val.trim().to_string()),
            lines: lines_input,
            analytics: vec![],
        };

        saving.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.create_purchase_order(&req).await },
            move |res| {
                let _ = set_alive(saving, false);
                match res {
                    Ok(created) => on_created.run(created.id),
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let footer = ViewFn::from(move || {
        view! {
            <button
                type="button"
                class="tc-btn"
                data-target="po-new-cancel"
                disabled=move || saving.get()
                on:click=move |_| open.set(false)
            >
                "Cancel"
            </button>
            <button
                type="button"
                class="tc-btn tc-btn-primary"
                data-target="po-new-submit"
                disabled=move || saving.get()
                on:click=move |_| on_submit.run(())
            >
                {move || if saving.get() { "Creating…" } else { "Create Draft PO" }}
            </button>
        }
    });

    let title = Signal::derive(|| "New Purchase Order".to_string());

    view! {
        <Modal
            open=open
            title=title
            on_close=Callback::new(move |()| open.set(false))
            target="po-new-modal"
            footer=footer
        >
            <div class="tc-stack-md">
                <FeedbackView fb prefix="po-new" />

                <SearchPicker<Supplier>
                    search=supplier_search
                    selected=selected_supplier
                    display=Callback::new(|s: Supplier| format!("{} · {}", s.code, s.name))
                    subtitle=Callback::new(|s: Supplier| Some(format!("{} · {}", s.country, s.currency)))
                    on_select=on_pick_supplier
                    label="Supplier *"
                    placeholder="Search active supplier…"
                    target="po-new-supplier"
                />

                <div class="tc-form-grid">
                    <div class="tc-field">
                        <label class="tc-label" for="po-new-expected">"Expected delivery date"</label>
                        <input
                            id="po-new-expected"
                            type="date"
                            class="tc-input"
                            data-target="po-new-expected"
                            prop:value=move || expected_date.get()
                            on:input=move |ev| expected_date.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="po-new-currency">"Currency"</label>
                        <input
                            id="po-new-currency"
                            type="text"
                            class="tc-input"
                            placeholder="EUR"
                            data-target="po-new-currency"
                            prop:value=move || currency.get()
                            on:input=move |ev| currency.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="tc-field tc-form-span-2">
                        <label class="tc-label" for="po-new-notes">"Notes"</label>
                        <textarea
                            id="po-new-notes"
                            rows="2"
                            class="tc-input"
                            data-target="po-new-notes"
                            prop:value=move || notes.get()
                            on:input=move |ev| notes.set(event_target_value(&ev))
                        />
                    </div>
                </div>

                {move || {
                    if selected_supplier.with(Option::is_none) {
                        return view! {
                            <p class="tc-m-0 tc-text-sm" data-target="po-goods-pick-supplier">
                                "Choose a supplier above to load its catalog prices or add lines."
                            </p>
                        }.into_any();
                    }
                    view! {
                        <div class="tc-stack-sm">
                            <div class="tc-label">"Supplier catalog items"</div>
                            {move || {
                                if loading_catalog.get() {
                                    return view! { <div class="tc-text-sm">"Loading supplier catalog…"</div> }.into_any();
                                }
                                let rows = catalog_rows.get();
                                if rows.is_empty() {
                                    return view! { <div class="tc-text-sm">"No supplier price entries configured; add lines below."</div> }.into_any();
                                }
                                view! {
                                    <div class="tc-table-wrap" data-target="po-goods-picker">
                                        <table class="tc-table">
                                            <thead>
                                                <tr>
                                                    <th>""</th>
                                                    <th>"Product"</th>
                                                    <th class="tc-num">"Price"</th>
                                                    <th class="tc-num">"Qty"</th>
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {rows.into_iter().map(|row| {
                                                    let code = row.entry.product_code.clone();
                                                    let name = row.entry.product_name.clone();
                                                    let price_label = match row.entry.unit_price {
                                                        Some(price) => format!("{} {}", price, row.entry.currency),
                                                        None => "—".to_string(),
                                                    };
                                                    let row_target = format!("po-goods-row-{code}");
                                                    view! {
                                                        <tr data-target=row_target>
                                                            <td>
                                                                <input
                                                                    type="checkbox"
                                                                    data-target=format!("po-goods-check-{code}")
                                                                    prop:checked=move || row.chosen.get()
                                                                    on:change=move |ev| row.chosen.set(event_target_checked(&ev))
                                                                />
                                                            </td>
                                                            <td>
                                                                <div class="tc-mono">{code}</div>
                                                                <div class="tc-text-xs">{name}</div>
                                                            </td>
                                                            <td class="tc-num tc-mono">{price_label}</td>
                                                            <td style="width: 110px;">
                                                                <DecimalInput
                                                                    value=row.qty
                                                                    target=format!("po-goods-qty-{}", row.entry.product_code)
                                                                />
                                                            </td>
                                                        </tr>
                                                    }
                                                }).collect_view()}
                                            </tbody>
                                        </table>
                                    </div>
                                }.into_any()
                            }}

                            <div class="tc-label tc-mt-sm">"Additional product lines"</div>
                            <PoLinesEditor
                                lines=extra_lines
                                next_key=next_key
                                prices=prices_map
                                target="po-new-extra-lines"
                            />
                        </div>
                    }.into_any()
                }}
            </div>
        </Modal>
    }
}
