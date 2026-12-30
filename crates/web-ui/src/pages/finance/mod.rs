//! Finance & Customer Billing hub (`/finance`): permission-gated segments for Supplier
//! Invoices (+ 3-way match detail), Customer Billing, Annual Rebates, and 3-way Match Settings.

pub mod customer_billing;
pub mod rebates;
pub mod settings;
pub mod supplier_invoice_detail;

use chrono::NaiveDate;
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_query_map};
use leptos_router::NavigateOptions;
use rust_decimal::Decimal;
use tradocraft_api_client::finance::{
    InvoiceLineInput, InvoiceSummary, ListSupplierInvoicesParams, NewInvoiceInput,
};
use tradocraft_api_client::suppliers::{ListPurchaseOrdersParams, ListSuppliersParams, Supplier};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::inputs::{api_picker_search, DecimalInput, SearchPicker};
use crate::components::modal::Modal;
use crate::components::shell::app_href;
use crate::components::tabs::{
    resolve_active_segment, visible_segments, SegmentTab, SegmentedTabs,
};
use crate::pages::finance::customer_billing::CustomerBillingSection;
use crate::pages::finance::rebates::RebatesSection;
use crate::pages::finance::settings::FinanceSettingsSection;
use crate::pages::{opt_trimmed, parse_decimal};
use crate::state::AppContext;

const INVOICES_PAGE_LIMIT: i64 = 25;

pub const INVOICE_STATUSES: &[(&str, &str)] = &[
    ("draft", "Draft"),
    ("matched", "Matched"),
    ("disputed", "Disputed"),
    ("approved", "Approved"),
];

pub fn invoice_status_badge_class(status: &str) -> &'static str {
    match status {
        "draft" => "tc-badge",
        "matched" => "tc-badge tc-badge-primary",
        "disputed" => "tc-badge tc-badge-error",
        "approved" => "tc-badge tc-badge-primary",
        _ => "tc-badge",
    }
}

pub fn invoice_status_label(status: &str) -> &str {
    match status {
        "draft" => "Draft",
        "matched" => "Matched",
        "disputed" => "Disputed",
        "approved" => "Approved",
        other => other,
    }
}

/// Label of a payment state from the ledger (ADR 0135).
pub fn payment_state_label(state: &str) -> &str {
    match state {
        "not_paid" => "Not paid",
        "partial" => "Partly paid",
        "in_payment" => "In payment",
        "paid" => "Paid",
        other => other,
    }
}

/// Today's date as `YYYY-MM-DD`, using browser clock on wasm32.
#[cfg(target_arch = "wasm32")]
pub fn today_iso() -> String {
    let d = js_sys::Date::new_0();
    format!(
        "{:04}-{:02}-{:02}",
        d.get_full_year(),
        d.get_month() + 1,
        d.get_date()
    )
}

#[cfg(not(target_arch = "wasm32"))]
pub fn today_iso() -> String {
    "2026-11-28".to_string()
}

/// Current calendar year, using browser clock on wasm32.
#[cfg(target_arch = "wasm32")]
pub fn current_year() -> i32 {
    js_sys::Date::new_0().get_full_year() as i32
}

#[cfg(not(target_arch = "wasm32"))]
pub fn current_year() -> i32 {
    2026
}

/// Builds the permission-gated segments of `/finance`.
pub fn finance_segments(
    can_invoices: bool,
    can_billing: bool,
    can_rebates: bool,
    can_settings: bool,
) -> Vec<SegmentTab> {
    visible_segments(vec![
        (
            SegmentTab::new("invoices", "Supplier Invoices"),
            can_invoices,
        ),
        (
            SegmentTab::new("customer-invoices", "Customer Invoices"),
            can_billing,
        ),
        (
            SegmentTab::new("customer-rebates", "Annual Rebates"),
            can_rebates,
        ),
        (SegmentTab::new("settings", "Settings"), can_settings),
    ])
}

#[derive(Clone, Copy)]
struct NewLineDraft {
    key: u64,
    description: RwSignal<String>,
    quantity: RwSignal<String>,
    unit_price: RwSignal<String>,
    vat_rate: RwSignal<String>,
}

impl NewLineDraft {
    fn new(key: u64) -> Self {
        Self {
            key,
            description: RwSignal::new(String::new()),
            quantity: RwSignal::new("1".to_string()),
            unit_price: RwSignal::new("0".to_string()),
            vat_rate: RwSignal::new("21".to_string()),
        }
    }
}

#[component]
pub fn FinancePage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let query = use_query_map();

    let selected_tab = RwSignal::new(Option::<String>::None);

    let is_signed_in = Memo::new(move |_| ctx.session.with(|s| s.is_some()));
    let can_invoices = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("finance.read"))
        })
    });
    let can_billing = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("billing.read"))
        })
    });
    let can_rebates = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("rebates.admin"))
        })
    });
    let can_settings = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("finance.approve"))
        })
    });

    let segments = Signal::derive(move || {
        finance_segments(
            can_invoices.get(),
            can_billing.get(),
            can_rebates.get(),
            can_settings.get(),
        )
    });

    let query_tab = Memo::new(move |_| query.with(|q| q.get("tab")));
    let query_po = Memo::new(move |_| {
        query.with(|q| {
            q.get("po")
                .or_else(|| q.get("purchase_order_id"))
                .and_then(|raw| Uuid::parse_str(&raw).ok())
        })
    });

    Effect::new(move |_| {
        if query_tab.get().is_some() {
            selected_tab.set(None);
        }
    });

    let active_tab = Signal::derive(move || {
        let visible = segments.get();
        let requested = selected_tab.get().or_else(|| query_tab.get());
        resolve_active_segment(requested.as_deref(), &visible).unwrap_or_default()
    });

    view! {
        <div data-target="finance-page">
            <div class="tc-page-header">
                <div>
                    <h1 class="tc-page-title">"Finance"</h1>
                    <p class="tc-page-subtitle">
                        "Supplier invoice 3-way matching, customer billing, annual rebates, and match tolerances."
                    </p>
                </div>
            </div>

            <Show
                when=move || is_signed_in.get()
                fallback=|| view! {
                    <div class="tc-card">
                        <p class="tc-m-0 tc-mb-md">"Sign in to access Finance."</p>
                        <A href=app_href("/login") attr:class="tc-btn tc-btn-primary">"Go to sign in"</A>
                    </div>
                }
            >
                <Show
                    when=move || segments.with(|s| !s.is_empty())
                    fallback=|| view! {
                        <div class="tc-card" data-target="finance-no-permission">
                            <p class="tc-muted">"You do not have permission to view any Finance section."</p>
                        </div>
                    }
                >
                    <SegmentedTabs
                        tabs=segments
                        active=active_tab
                        on_select=Callback::new(move |tab| selected_tab.set(Some(tab)))
                        aria_label="Finance sections"
                        target="finance-segments"
                    />

                    <Show when=move || active_tab.get() == "invoices">
                        <SupplierInvoicesSection initial_po_id=query_po />
                    </Show>
                    <Show when=move || active_tab.get() == "customer-invoices">
                        <CustomerBillingSection />
                    </Show>
                    <Show when=move || active_tab.get() == "customer-rebates">
                        <RebatesSection />
                    </Show>
                    <Show when=move || active_tab.get() == "settings">
                        <FinanceSettingsSection />
                    </Show>
                </Show>
            </Show>
        </div>
    }
}

#[component]
fn SupplierInvoicesSection(initial_po_id: Memo<Option<Uuid>>) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let navigate = use_navigate();

    let items = RwSignal::new(Vec::<InvoiceSummary>::new());
    let total = RwSignal::new(0_i64);
    let status_filter = RwSignal::new(String::new());
    let supplier_filter = RwSignal::new(Option::<Supplier>::None);
    let po_filter = RwSignal::new(Option::<Uuid>::None);
    let q = RwSignal::new(String::new());
    let offset = RwSignal::new(0_i64);
    let loading = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let reload = RwSignal::new(0_u64);
    let fb = Feedback::new();
    let guard = RequestGuard::new();

    // New supplier invoice modal
    let new_open = RwSignal::new(false);
    let new_po_id = RwSignal::new(String::new());
    let new_supplier = RwSignal::new(Option::<Supplier>::None);
    let new_inv_number = RwSignal::new(String::new());
    let new_inv_date = RwSignal::new(today_iso());
    let new_due_date = RwSignal::new(String::new());
    let new_currency = RwSignal::new(String::new());
    let new_notes = RwSignal::new(String::new());
    let po_choices =
        RwSignal::new(Vec::<tradocraft_api_client::suppliers::PurchaseOrderSummary>::new());
    let next_line_key = RwSignal::new(1_u64);
    let new_lines = RwSignal::new(Vec::<NewLineDraft>::new());
    let modal_fb = Feedback::new();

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

    Effect::new(move |_| {
        po_filter.set(initial_po_id.get());
        offset.set(0);
    });

    Effect::new(move |_| {
        let _tick = reload.get();
        let status = opt_trimmed(&status_filter.get());
        let sup_id = supplier_filter.get().map(|s| s.id);
        let po_id = po_filter.get();
        let search = opt_trimmed(&q.get());
        let off = offset.get();
        if !can_read.get() {
            return;
        }
        let token = guard.bump();
        loading.set(true);
        let params = ListSupplierInvoicesParams {
            status,
            supplier_id: sup_id,
            purchase_order_id: po_id,
            payment_state: None,
            q: search,
            limit: Some(INVOICES_PAGE_LIMIT),
            offset: Some(off),
        };
        spawn_api(
            ctx,
            move |client| async move { client.list_supplier_invoices(&params).await },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok(page) => {
                        if let Some(last) =
                            crate::pages::last_page(off, INVOICES_PAGE_LIMIT, page.total)
                        {
                            offset.set(last);
                        }
                        items.set(page.items);
                        total.set(page.total);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let open_new_modal = Callback::new(move |prefill_po: Option<Uuid>| {
        modal_fb.clear();
        new_po_id.set(prefill_po.map(|id| id.to_string()).unwrap_or_default());
        new_supplier.set(None);
        new_inv_number.set(String::new());
        new_inv_date.set(today_iso());
        new_due_date.set(String::new());
        new_currency.set(String::new());
        new_notes.set(String::new());
        new_lines.set(Vec::new());
        new_open.set(true);

        spawn_api(
            ctx,
            |client| async move {
                client
                    .list_purchase_orders(&ListPurchaseOrdersParams::default())
                    .await
            },
            move |res| {
                if let Ok(list) = res {
                    po_choices.set(list);
                }
            },
        );
    });

    let submit_new_invoice = {
        let navigate_sv = StoredValue::new(navigate.clone());
        Callback::new(move |ev: SubmitEvent| {
            ev.prevent_default();
            modal_fb.clear();
            let po_uuid = match opt_trimmed(&new_po_id.get_untracked()) {
                Some(raw) => match Uuid::parse_str(&raw) {
                    Ok(id) => Some(id),
                    Err(_) => {
                        modal_fb.fail("Purchase order ID must be a valid UUID.");
                        return;
                    }
                },
                None => None,
            };
            let sup_uuid = new_supplier.get_untracked().map(|s| s.id);
            if po_uuid.is_none() && sup_uuid.is_none() {
                modal_fb.fail("Select a purchase order or a supplier.");
                return;
            }
            let inv_num = new_inv_number.get_untracked().trim().to_string();
            if inv_num.is_empty() || inv_num.len() > 64 {
                modal_fb.fail("Supplier invoice number is required (max 64 characters).");
                return;
            }
            let inv_date =
                match NaiveDate::parse_from_str(new_inv_date.get_untracked().trim(), "%Y-%m-%d") {
                    Ok(d) => d,
                    Err(_) => {
                        modal_fb.fail("Invoice date must use YYYY-MM-DD format.");
                        return;
                    }
                };
            let due_date = match opt_trimmed(&new_due_date.get_untracked()) {
                Some(raw) => match NaiveDate::parse_from_str(&raw, "%Y-%m-%d") {
                    Ok(d) => Some(d),
                    Err(_) => {
                        modal_fb.fail("Due date must use YYYY-MM-DD format.");
                        return;
                    }
                },
                None => None,
            };
            let draft_lines = new_lines.get_untracked();
            let parsed_lines = if draft_lines.is_empty() {
                if po_uuid.is_none() {
                    modal_fb.fail("Add at least one line when not linking a purchase order.");
                    return;
                }
                None
            } else {
                let mut acc = Vec::with_capacity(draft_lines.len());
                for row in draft_lines {
                    let desc = row.description.get_untracked().trim().to_string();
                    if desc.is_empty() {
                        modal_fb.fail("Every manual line requires a description.");
                        return;
                    }
                    let qty = match parse_decimal(
                        "Line quantity",
                        &row.quantity.get_untracked(),
                        Decimal::ZERO,
                    ) {
                        Ok(v) if v > Decimal::ZERO => v,
                        Ok(_) => {
                            modal_fb.fail("Line quantity must be greater than zero.");
                            return;
                        }
                        Err(msg) => {
                            modal_fb.fail(msg);
                            return;
                        }
                    };
                    let price = match parse_decimal(
                        "Unit price",
                        &row.unit_price.get_untracked(),
                        Decimal::ZERO,
                    ) {
                        Ok(v) if v >= Decimal::ZERO => v,
                        Ok(_) => {
                            modal_fb.fail("Unit price cannot be negative.");
                            return;
                        }
                        Err(msg) => {
                            modal_fb.fail(msg);
                            return;
                        }
                    };
                    let vat = match opt_trimmed(&row.vat_rate.get_untracked()) {
                        Some(raw) => match parse_decimal("VAT rate (%)", &raw, Decimal::ZERO) {
                            Ok(v) if v >= Decimal::ZERO => Some(v),
                            Ok(_) => {
                                modal_fb.fail("VAT rate cannot be negative.");
                                return;
                            }
                            Err(msg) => {
                                modal_fb.fail(msg);
                                return;
                            }
                        },
                        None => None,
                    };
                    acc.push(InvoiceLineInput {
                        purchase_order_line_id: None,
                        product_id: None,
                        description: Some(desc),
                        quantity: qty,
                        unit_price: price,
                        vat_rate: vat,
                        reverse_charge_rate: None,
                        nature: None,
                        analytics: None,
                    });
                }
                Some(acc)
            };

            let body = NewInvoiceInput {
                supplier_id: sup_uuid,
                purchase_order_id: po_uuid,
                invoice_number: inv_num,
                invoice_date: inv_date,
                due_date,
                currency: opt_trimmed(&new_currency.get_untracked()),
                vat_regime: None,
                notes: opt_trimmed(&new_notes.get_untracked()),
                remittance_reference: None,
                lines: parsed_lines,
            };
            busy.set(true);
            spawn_api(
                ctx,
                move |client| async move { client.create_supplier_invoice(&body).await },
                move |res| {
                    set_alive(busy, false);
                    match res {
                        Ok(created) => {
                            new_open.set(false);
                            navigate_sv.with_value(|nav| {
                                nav(
                                    &format!("/supplier-invoices/{}", created.id),
                                    NavigateOptions::default(),
                                );
                            });
                        }
                        Err(err) => {
                            modal_fb.fail(err.user_message());
                        }
                    }
                },
            );
        })
    };

    let search_suppliers = api_picker_search(ctx, |client, q| async move {
        let mut params = ListSuppliersParams::default();
        if !q.trim().is_empty() {
            params = params.q(q);
        }
        client.list_suppliers(&params).await
    });

    view! {
        <div data-target="supplier-invoices-section">
            <div class="tc-card tc-mb-md">
                <div class="tc-card-header">
                    <div>
                        <h2 class="tc-page-title" style="font-size: 17px; margin: 0;">"Supplier Invoices"</h2>
                        <p class="tc-muted tc-m-0 tc-mt-xs">
                            "Register supplier bills, run 3-way matches against POs & goods receipts, approve, and mark paid."
                        </p>
                    </div>
                    <div class="tc-header-actions">
                        <Show when=move || can_write.get()>
                            <button
                                type="button"
                                class="tc-btn tc-btn-primary"
                                data-target="supplier-invoice-new-btn"
                                on:click=move |_| open_new_modal.run(po_filter.get_untracked())
                            >
                                "+ New supplier invoice"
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

                {move || po_filter.get().map(|po_id| view! {
                    <div class="tc-notice" style="margin-top: var(--space-sm); display: flex; justify-content: space-between; align-items: center; gap: 12px;" data-target="supplier-invoices-po-filter">
                        <span>
                            "Filtering by purchase order "
                            <strong>{po_id.to_string()}</strong>
                        </span>
                        <div class="tc-header-actions">
                            <Show when=move || can_write.get()>
                                <button
                                    type="button"
                                    class="tc-btn tc-btn-primary tc-btn-sm"
                                    data-target="supplier-invoice-new-for-po"
                                    on:click=move |_| open_new_modal.run(Some(po_id))
                                >
                                    "New invoice for this PO"
                                </button>
                            </Show>
                            <button
                                type="button"
                                class="tc-btn tc-btn-sm"
                                on:click=move |_| po_filter.set(None)
                            >
                                "Clear PO filter"
                            </button>
                        </div>
                    </div>
                })}

                <div class="tc-toolbar" style="margin-top: var(--space-sm); flex-wrap: wrap;">
                    <input
                        class="tc-input tc-minw-220"
                        type="search"
                        placeholder="Search invoice or PO number…"
                        data-target="supplier-invoices-search"
                        prop:value=move || q.get()
                        on:input=move |ev| {
                            offset.set(0);
                            q.set(event_target_value(&ev));
                        }
                    />
                    <div class="tc-minw-240">
                        <SearchPicker
                            search=search_suppliers
                            selected=supplier_filter
                            display=Callback::new(|s: Supplier| format!("{} · {}", s.code, s.name))
                            on_select=Callback::new(move |_| offset.set(0))
                            placeholder="Filter by supplier…"
                            target="supplier-invoices-supplier-filter"
                        />
                    </div>
                    <div class="tc-header-actions tc-wrap">
                        <button
                            type="button"
                            class=move || if status_filter.get().is_empty() { "tc-btn tc-btn-primary tc-btn-sm" } else { "tc-btn tc-btn-sm" }
                            data-target="supplier-invoices-status-all"
                            on:click=move |_| {
                                offset.set(0);
                                status_filter.set(String::new());
                            }
                        >
                            "All"
                        </button>
                        {INVOICE_STATUSES.iter().map(|(code, lbl)| {
                            let c = (*code).to_string();
                            let c_click = c.clone();
                            let c_cls = c.clone();
                            view! {
                                <button
                                    type="button"
                                    class=move || if status_filter.get() == c_cls { "tc-btn tc-btn-primary tc-btn-sm" } else { "tc-btn tc-btn-sm" }
                                    data-target=format!("supplier-invoices-status-{code}")
                                    on:click=move |_| {
                                        offset.set(0);
                                        status_filter.set(c_click.clone());
                                    }
                                >
                                    {*lbl}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>

                <FeedbackView fb prefix="supplier-invoices" />
            </div>

            <div class="tc-card">
                <Show
                    when=move || !loading.get()
                    fallback=|| view! { <p class="tc-muted">"Loading supplier invoices…"</p> }
                >
                    <Show
                        when=move || items.with(|list| !list.is_empty())
                        fallback=|| view! { <p class="tc-muted" data-target="supplier-invoices-empty">"No supplier invoices match the current filter."</p> }
                    >
                        <div class="tc-table-wrap">
                            <table class="tc-table" data-target="supplier-invoices-table">
                                <thead>
                                    <tr>
                                        <th>"Supplier Invoice #"</th>
                                        <th>"Internal #"</th>
                                        <th>"Supplier"</th>
                                        <th>"PO"</th>
                                        <th>"Status"</th>
                                        <th>"Invoice date"</th>
                                        <th>"Due date"</th>
                                        <th class="tc-text-right">"Gross total"</th>
                                        <th class="tc-text-right">"Amount due"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    <For
                                        each=move || items.get()
                                        key=|i| i.id
                                        children=move |i| {
                                            let id = i.id;
                                            let badge_cls = invoice_status_badge_class(&i.status);
                                            let credit_note = i.kind == "credit_note";
                                            let st_label = invoice_status_label(&i.status).to_string();
                                            let cur = i.currency.clone();
                                            let payment = i.payment_state.as_deref().map(|s| payment_state_label(s).to_string());
                                            let due = i.amount_due.map(|d| format!("{d} {}", i.currency));
                                            view! {
                                                <tr data-target=format!("supplier-invoice-row-{id}")>
                                                    <td>
                                                        <A href=app_href(&format!("/supplier-invoices/{id}")) attr:class="tc-link">
                                                            <strong>{i.invoice_number}</strong>
                                                        </A>
                                                    </td>
                                                    <td>{i.number}</td>
                                                    <td>{i.supplier_name}</td>
                                                    <td>
                                                        {match (i.purchase_order_id, i.purchase_order_number) {
                                                            (Some(po_id), Some(po_num)) => view! {
                                                                <A href=app_href(&format!("/purchase-orders/{po_id}")) attr:class="tc-link">{po_num}</A>
                                                            }.into_any(),
                                                            _ => view! { <span class="tc-muted">"-"</span> }.into_any(),
                                                        }}
                                                    </td>
                                                    <td>
                                                        {credit_note.then(|| view! { <span class="tc-badge" data-target=format!("supplier-invoice-kind-{id}")>"Credit note"</span> " " })}
                                                        <span class=badge_cls>{st_label}</span>
                                                        {payment.map(|p| view! { " " <span class="tc-badge" data-target=format!("supplier-invoice-payment-{id}")>{p}</span> })}
                                                    </td>
                                                    <td>{i.invoice_date.to_string()}</td>
                                                    <td>{i.due_date.to_string()}</td>
                                                    <td class="tc-text-right"><strong>{format!("{} {cur}", i.gross_total)}</strong></td>
                                                    <td class="tc-text-right">{due.unwrap_or_default()}</td>
                                                </tr>
                                            }
                                        }
                                    />
                                </tbody>
                            </table>
                        </div>
                        <div class="tc-toolbar" style="justify-content: space-between; margin-top: var(--space-sm);">
                            <span class="tc-muted tc-fs-13">
                                {move || format!("Total matching: {}", total.get())}
                            </span>
                            <div class="tc-header-actions">
                                <button
                                    type="button"
                                    class="tc-btn tc-btn-sm"
                                    disabled=move || offset.get() <= 0 || loading.get()
                                    on:click=move |_| offset.update(|o| *o = (*o - INVOICES_PAGE_LIMIT).max(0))
                                >
                                    "Previous"
                                </button>
                                <button
                                    type="button"
                                    class="tc-btn tc-btn-sm"
                                    disabled={move || offset.get() + INVOICES_PAGE_LIMIT >= total.get() || loading.get()}
                                    on:click=move |_| offset.update(|o| *o += INVOICES_PAGE_LIMIT)
                                >
                                    "Next"
                                </button>
                            </div>
                        </div>
                    </Show>
                </Show>
            </div>

            // Create Supplier Invoice Modal (outside Show)
            <Modal
                open=Signal::derive(move || new_open.get())
                title=Signal::derive(|| "New supplier invoice".to_string())
                on_close=Callback::new(move |()| new_open.set(false))
                target="new-supplier-invoice-modal"
            >
                <FeedbackView fb=modal_fb prefix="new-supplier-invoice" />
                <form class="tc-form" on:submit=move |ev| submit_new_invoice.run(ev)>
                    <label class="tc-field">
                        <span>"Purchase order (optional — prefills received uninvoiced lines)"</span>
                        <select
                            class="tc-input"
                            data-target="new-sinv-po-select"
                            prop:value=move || new_po_id.get()
                            on:change=move |ev| new_po_id.set(event_target_value(&ev))
                        >
                            <option value="">"None (manual supplier invoice)"</option>
                            {move || po_choices.get().into_iter().map(|po| {
                                let pid = po.id.to_string();
                                view! {
                                    <option value=pid>{format!("{} · {} ({})", po.number, po.supplier_name, po.status)}</option>
                                }
                            }).collect_view()}
                        </select>
                    </label>
                    <SearchPicker
                        search=search_suppliers
                        selected=new_supplier
                        display=Callback::new(|s: Supplier| format!("{} · {}", s.code, s.name))
                        label="Supplier (optional when PO selected)"
                        placeholder="Search supplier…"
                        target="new-sinv-supplier-picker"
                    />
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Supplier invoice number"</span>
                            <input
                                class="tc-input"
                                type="text"
                                required=true
                                data-target="new-sinv-number"
                                prop:value=move || new_inv_number.get()
                                on:input=move |ev| new_inv_number.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"Invoice date"</span>
                            <input
                                class="tc-input"
                                type="date"
                                required=true
                                data-target="new-sinv-date"
                                prop:value=move || new_inv_date.get()
                                on:input=move |ev| new_inv_date.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"Due date (optional)"</span>
                            <input
                                class="tc-input"
                                type="date"
                                prop:value=move || new_due_date.get()
                                on:input=move |ev| new_due_date.set(event_target_value(&ev))
                            />
                        </label>
                    </div>
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Currency (optional)"</span>
                            <input
                                class="tc-input"
                                type="text"
                                placeholder="EUR"
                                prop:value=move || new_currency.get()
                                on:input=move |ev| new_currency.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field" style="flex: 2;">
                            <span>"Notes (optional)"</span>
                            <input
                                class="tc-input"
                                type="text"
                                prop:value=move || new_notes.get()
                                on:input=move |ev| new_notes.set(event_target_value(&ev))
                            />
                        </label>
                    </div>

                    <div style="display: flex; justify-content: space-between; align-items: center; margin: var(--space-sm) 0;">
                        <strong>"Manual Lines (leave empty to prefill from PO receipts)"</strong>
                        <button
                            type="button"
                            class="tc-btn tc-btn-sm"
                            on:click=move |_| {
                                let k = next_line_key.get_untracked();
                                next_line_key.set(k + 1);
                                new_lines.update(|rows| rows.push(NewLineDraft::new(k)));
                            }
                        >
                            "+ Add line"
                        </button>
                    </div>
                    <For
                        each=move || new_lines.get()
                        key=|row| row.key
                        children=move |row| {
                            let row_key = row.key;
                            view! {
                                <div class="tc-form-row" style="align-items: flex-end; margin-bottom: 8px;">
                                    <label class="tc-field" style="flex: 2;">
                                        <span>"Description"</span>
                                        <input
                                            class="tc-input"
                                            type="text"
                                            prop:value=move || row.description.get()
                                            on:input=move |ev| row.description.set(event_target_value(&ev))
                                        />
                                    </label>
                                    <DecimalInput value=row.quantity scale=4 label="Qty" target=format!("new-sinv-qty-{row_key}") />
                                    <DecimalInput value=row.unit_price scale=4 label="Unit price" target=format!("new-sinv-price-{row_key}") />
                                    <DecimalInput value=row.vat_rate scale=2 label="VAT %" target=format!("new-sinv-vat-{row_key}") />
                                    <button
                                        type="button"
                                        class="tc-btn tc-btn-sm tc-btn-danger"
                                        on:click=move |_| new_lines.update(|rows| rows.retain(|r| r.key != row_key))
                                    >
                                        "Remove"
                                    </button>
                                </div>
                            }
                        }
                    />

                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| new_open.set(false)>"Cancel"</button>
                        <button
                            type="submit"
                            class="tc-btn tc-btn-primary"
                            disabled=move || busy.get()
                            data-target="new-sinv-submit"
                        >
                            {move || if busy.get() { "Creating…" } else { "Create supplier invoice" }}
                        </button>
                    </div>
                </form>
            </Modal>
        </div>
    }
}
