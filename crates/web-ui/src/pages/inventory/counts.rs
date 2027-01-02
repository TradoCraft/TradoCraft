//! Cycle counts list (`/stock/counts`) and count worksheet (`/stock/counts/:id`).

use std::str::FromStr;

use chrono::NaiveDate;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map};
use leptos_router::NavigateOptions;
use rust_decimal::Decimal;
use tradocraft_api_client::inventory::{
    Count, CountDetail, CountEntries, CountEntry, CountInput, CountLine, ListCountsParams,
    Warehouse,
};
use tradocraft_api_client::products::{ListProductsParams, Product};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::inputs::{api_picker_search, DecimalInput, SearchPicker};
use crate::components::modal::{ConfirmDialog, Modal};
use crate::components::shell::app_href;
use crate::pages::opt_trimmed;
use crate::state::AppContext;

pub fn count_status_badge_class(status: &str) -> &'static str {
    match status {
        "counting" => "tc-badge tc-badge-primary",
        "posted" => "tc-badge tc-badge-success",
        "cancelled" => "tc-badge tc-badge-error",
        _ => "tc-badge",
    }
}

/// Marks a count that the count plan of the warehouse made.
fn planned_badge() -> AnyView {
    view! { " " <span class="tc-badge">"Planned"</span> }.into_any()
}

#[component]
pub fn StockCountsPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let navigate = use_navigate();

    let counts = RwSignal::new(Vec::<Count>::new());
    let total = RwSignal::new(0_i64);
    let warehouses = RwSignal::new(Vec::<Warehouse>::new());
    let filter_status = RwSignal::new(String::new());
    let filter_warehouse = RwSignal::new(String::new());
    let filter_q = RwSignal::new(String::new());
    let loading = RwSignal::new(false);
    let fb = Feedback::new();
    let reload = RwSignal::new(0_u64);
    let guard = RequestGuard::new();

    // New count dialog
    let create_open = RwSignal::new(false);
    let new_wh = RwSignal::new(String::new());
    let new_loc = RwSignal::new(String::new());
    let new_product = RwSignal::new(Option::<Product>::None);
    let new_note = RwSignal::new(String::new());
    let creating = RwSignal::new(false);

    let is_signed_in = Memo::new(move |_| ctx.session.with(|s| s.is_some()));
    let can_read = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("inventory.read"))
        })
    });
    let can_write = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("inventory.write"))
        })
    });

    Effect::new(move |_| {
        let _tick = reload.get();
        let status = opt_trimmed(&filter_status.get());
        let wh_id = filter_warehouse.get().trim().parse::<Uuid>().ok();
        let q = opt_trimmed(&filter_q.get());
        if !can_read.get() {
            return;
        }
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            move |client| async move {
                let page = client
                    .list_counts(&ListCountsParams {
                        status,
                        warehouse_id: wh_id,
                        q,
                        limit: Some(100),
                        offset: Some(0),
                    })
                    .await?;
                let whs = client.list_warehouses().await.unwrap_or_default();
                Ok::<_, tradocraft_api_client::ApiError>((page, whs))
            },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok((page, whs)) => {
                        counts.set(page.items);
                        total.set(page.total);
                        if new_wh.get_untracked().is_empty()
                            && let Some(first) = whs.iter().find(|w| w.active)
                        {
                            new_wh.set(first.id.to_string());
                        }
                        warehouses.set(whs);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let product_search = api_picker_search(ctx, |client, query| async move {
        let page = client
            .list_products(&ListProductsParams::new().q(query).active(true).limit(20))
            .await?;
        Ok(page.items)
    });

    let submit_create = Callback::new(move |()| {
        let Ok(warehouse_id) = Uuid::parse_str(new_wh.get_untracked().trim()) else {
            fb.fail("Select a warehouse.");
            return;
        };
        let location_id = new_loc.get_untracked().trim().parse::<Uuid>().ok();
        let product_id = new_product.get_untracked().map(|p| p.id);
        let note = new_note.get_untracked().trim().to_string();
        creating.set(true);
        fb.clear();
        let nav = navigate.clone();
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .create_count(&CountInput {
                        warehouse_id,
                        location_id,
                        product_id,
                        note,
                    })
                    .await
            },
            move |res| {
                set_alive(creating, false);
                match res {
                    Ok(detail) => {
                        create_open.set(false);
                        let id = detail.count.id;
                        nav(&format!("/stock/counts/{id}"), NavigateOptions::default());
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let create_footer = ViewFn::from(move || {
        view! {
            <button type="button" class="tc-btn" on:click=move |_| create_open.set(false)>"Cancel"</button>
            <button
                type="button"
                class="tc-btn tc-btn-primary"
                data-target="count-create-submit"
                disabled=move || creating.get()
                on:click=move |_| submit_create.run(())
            >
                {move || if creating.get() { "Starting..." } else { "Start cycle count" }}
            </button>
        }
    });

    view! {
        <div data-target="stock-counts-page" class="tc-stack-md">
            <div class="tc-page-header">
                <div>
                    <div style="display: flex; align-items: center; gap: var(--space-sm); margin-bottom: var(--space-xs);">
                        <A href=app_href("/stock") attr:class="tc-btn tc-btn-ghost tc-btn-sm" attr:data-target="counts-back">
                            "← Inventory"
                        </A>
                    </div>
                    <h1 class="tc-page-title">"Cycle Counts"</h1>
                    <p class="tc-page-subtitle">{move || format!("{} cycle counts", total.get())}</p>
                </div>
                <div class="tc-header-actions tc-wrap">
                    <Show when=move || can_read.get()>
                        <A href=app_href("/stock/counts/plan") attr:class="tc-btn" attr:data-target="counts-plan">
                            "Planned counts"
                        </A>
                        <A href=app_href("/stock/counts/accuracy") attr:class="tc-btn" attr:data-target="counts-accuracy">
                            "Stock accuracy"
                        </A>
                        <A href=app_href("/stock/serial-counts") attr:class="tc-btn" attr:data-target="counts-serial">
                            "Serial numbers"
                        </A>
                    </Show>
                    <Show when=move || can_write.get()>
                        <button
                            type="button"
                            class="tc-btn tc-btn-primary"
                            data-target="count-create"
                            on:click=move |_| {
                                new_loc.set(String::new());
                                new_product.set(None);
                                new_note.set(String::new());
                                create_open.set(true);
                            }
                        >
                            "+ New cycle count"
                        </button>
                    </Show>
                </div>
            </div>

            <FeedbackView fb=fb prefix="counts" dismissible=true />

            <Show
                when=move || is_signed_in.get() && can_read.get()
                fallback=move || view! {
                    <div class="tc-card">
                        <p class="tc-m-0 tc-muted">
                            "Sign in with inventory.read permission to view cycle counts."
                        </p>
                    </div>
                }
            >
                <div class="tc-toolbar">
                    <input
                        type="search"
                        class="tc-input tc-maxw-240"
                        placeholder="Search counts..."
                        data-target="counts-search"
                        prop:value=move || filter_q.get()
                        on:input=move |ev| filter_q.set(event_target_value(&ev))
                    />
                    <select
                        class="tc-select"
                        style="max-width: 180px;"
                        data-target="counts-status-filter"
                        prop:value=move || filter_status.get()
                        on:change=move |ev| filter_status.set(event_target_value(&ev))
                    >
                        <option value="">"All statuses"</option>
                        <option value="counting">"Counting"</option>
                        <option value="posted">"Posted"</option>
                        <option value="cancelled">"Cancelled"</option>
                    </select>
                    <select
                        class="tc-select"
                        style="max-width: 220px;"
                        data-target="counts-warehouse-filter"
                        prop:value=move || filter_warehouse.get()
                        on:change=move |ev| filter_warehouse.set(event_target_value(&ev))
                    >
                        <option value="">"All warehouses"</option>
                        {move || warehouses.get().into_iter().map(|w| {
                            let id = w.id.to_string();
                            view! { <option value=id>{format!("{} · {}", w.code, w.name)}</option> }
                        }).collect_view()}
                    </select>
                </div>

                <div class="tc-card">
                    <div class="tc-table-wrap">
                        <table class="tc-table">
                            <thead>
                                <tr>
                                    <th>"Number"</th>
                                    <th>"Warehouse / Location"</th>
                                    <th>"Status"</th>
                                    <th class="tc-num">"Progress"</th>
                                    <th>"Started by"</th>
                                    <th>"Started"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {move || {
                                    let items = counts.get();
                                    if items.is_empty() {
                                        return view! {
                                            <tr>
                                                <td colspan="6" class="tc-muted">
                                                    {if loading.get() { "Loading cycle counts..." } else { "No cycle counts match." }}
                                                </td>
                                            </tr>
                                        }.into_any();
                                    }
                                    items.into_iter().map(|c| {
                                        let id = c.id;
                                        let badge = count_status_badge_class(&c.status);
                                        let wh_loc = match &c.location_code {
                                            Some(loc) => format!("{} / {}", c.warehouse_code, loc),
                                            None => c.warehouse_code.clone(),
                                        };
                                        view! {
                                            <tr data-target=format!("count-row-{id}")>
                                                <td>
                                                    <A href=app_href(&format!("/stock/counts/{id}")) attr:class="tc-mono" attr:data-target=format!("count-open-{id}")>
                                                        {c.number}
                                                    </A>
                                                </td>
                                                <td>{wh_loc}</td>
                                                <td>
                                                    <span class=badge>{c.status}</span>
                                                    {c.planned.then(planned_badge)}
                                                </td>
                                                <td class="tc-num">{format!("{} / {}", c.counted_count, c.line_count)}</td>
                                                <td>{c.created_by_name}</td>
                                                <td class="tc-mono">{format_timestamp(c.created_at)}</td>
                                            </tr>
                                        }
                                    }).collect_view().into_any()
                                }}
                            </tbody>
                        </table>
                    </div>
                </div>
            </Show>

            <Modal
                open=create_open
                title="New cycle count"
                target="count-create-modal"
                on_close=Callback::new(move |()| create_open.set(false))
                footer=create_footer
            >
                <div class="tc-form-grid">
                    <div class="tc-field">
                        <label class="tc-label" for="new-count-wh">"Warehouse *"</label>
                        <select
                            id="new-count-wh"
                            data-target="count-create-warehouse"
                            class="tc-select"
                            prop:value=move || new_wh.get()
                            on:change=move |ev| {
                                new_wh.set(event_target_value(&ev));
                                new_loc.set(String::new());
                            }
                        >
                            {move || warehouses.get().into_iter().filter(|w| w.active).map(|w| {
                                let id = w.id.to_string();
                                view! { <option value=id>{format!("{} · {}", w.code, w.name)}</option> }
                            }).collect_view()}
                        </select>
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="new-count-loc">"Location (optional)"</label>
                        <select
                            id="new-count-loc"
                            data-target="count-create-location"
                            class="tc-select"
                            prop:value=move || new_loc.get()
                            on:change=move |ev| new_loc.set(event_target_value(&ev))
                        >
                            <option value="">"All locations"</option>
                            {move || {
                                let wh_uuid = new_wh.get().trim().parse::<Uuid>().ok();
                                warehouses
                                    .get()
                                    .into_iter()
                                    .find(|w| Some(w.id) == wh_uuid)
                                    .into_iter()
                                    .flat_map(|w| w.locations)
                                    .filter(|l| l.active)
                                    .map(|l| {
                                        let id = l.id.to_string();
                                        view! { <option value=id>{format!("{} · {}", l.code, l.name)}</option> }
                                    })
                                    .collect_view()
                            }}
                        </select>
                    </div>
                    <div class="tc-field tc-form-span-2">
                        <SearchPicker<Product>
                            search=product_search
                            selected=new_product
                            display=Callback::new(|p: Product| format!("{} · {}", p.code, p.name))
                            label="Product filter (optional)"
                            placeholder="All products in scope..."
                            target="count-create-product"
                        />
                    </div>
                    <div class="tc-field tc-form-span-2">
                        <label class="tc-label" for="new-count-note">"Note"</label>
                        <input
                            id="new-count-note"
                            data-target="count-create-note"
                            class="tc-input"
                            type="text"
                            prop:value=move || new_note.get()
                            on:input=move |ev| new_note.set(event_target_value(&ev))
                        />
                    </div>
                </div>
            </Modal>
        </div>
    }
}

#[derive(Clone)]
struct EditableCountRow {
    line: CountLine,
    counted_text: RwSignal<String>,
}

#[component]
pub fn StockCountDetailPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let params = use_params_map();

    let count_id = Memo::new(move |_| {
        params.with(|p| p.get("id").and_then(|raw| Uuid::parse_str(raw.trim()).ok()))
    });

    let detail = RwSignal::new(Option::<CountDetail>::None);
    let rows = RwSignal::new(Vec::<EditableCountRow>::new());
    let warehouses = RwSignal::new(Vec::<Warehouse>::new());
    let loading = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let fb = Feedback::new();
    let reload = RwSignal::new(0_u64);
    let guard = RequestGuard::new();

    let confirm_post = RwSignal::new(false);
    let confirm_cancel = RwSignal::new(false);

    // Add count line modal
    let add_open = RwSignal::new(false);
    let add_product = RwSignal::new(Option::<Product>::None);
    let add_loc_id = RwSignal::new(String::new());
    let add_lot = RwSignal::new(String::new());
    let add_expiry = RwSignal::new(String::new());
    let add_qty = RwSignal::new("0".to_string());

    let can_read = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("inventory.read"))
        })
    });
    let can_write = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("inventory.write"))
        })
    });
    let can_admin = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("inventory.admin"))
        })
    });

    let apply_detail = move |d: CountDetail| {
        let mapped = d
            .lines
            .iter()
            .cloned()
            .map(|line| {
                let counted_text = RwSignal::new(
                    line.counted_quantity
                        .map(|q| q.normalize().to_string())
                        .unwrap_or_default(),
                );
                EditableCountRow { line, counted_text }
            })
            .collect();
        rows.set(mapped);
        detail.set(Some(d));
    };

    Effect::new(move |_| {
        let Some(cid) = count_id.get() else {
            return;
        };
        let _tick = reload.get();
        if !can_read.get() {
            return;
        }
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            move |client| async move {
                let d = client.get_count(cid).await?;
                let whs = client.list_warehouses().await.unwrap_or_default();
                Ok::<_, tradocraft_api_client::ApiError>((d, whs))
            },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok((d, whs)) => {
                        warehouses.set(whs);
                        apply_detail(d);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    // What is typed, or a message and nothing when a quantity is wrong.
    let typed_entries = move || {
        let current_rows = rows.get_untracked();
        let mut entries = Vec::new();
        for r in current_rows {
            let raw = r.counted_text.get_untracked();
            let trimmed = raw.trim();
            let counted_quantity = if trimmed.is_empty() {
                None
            } else {
                match Decimal::from_str(trimmed) {
                    Ok(v) if v >= Decimal::ZERO => Some(v),
                    _ => {
                        fb.fail(format!(
                            "Counted quantity for {} must be zero or greater.",
                            r.line.product_code
                        ));
                        return None;
                    }
                }
            };
            entries.push(CountEntry {
                line_id: Some(r.line.id),
                counted_quantity,
                round: Some(r.line.round),
                ..Default::default()
            });
        }
        Some(entries)
    };

    let save_lines = Callback::new(move |()| {
        let Some(cid) = count_id.get_untracked() else {
            return;
        };
        let Some(entries) = typed_entries() else {
            return;
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.enter_counts(cid, &CountEntries { entries }).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(d) => {
                        apply_detail(d);
                        fb.ok("Saved counted quantities.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let do_post = Callback::new(move |()| {
        let Some(cid) = count_id.get_untracked() else {
            return;
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.post_count(cid).await },
            move |res| {
                set_alive(busy, false);
                confirm_post.set(false);
                match res {
                    Ok(d) => {
                        apply_detail(d);
                        fb.ok("Cycle count posted and adjustments booked.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    // Saves first: the answer replaces what is typed.
    let do_check = Callback::new(move |()| {
        let Some(cid) = count_id.get_untracked() else {
            return;
        };
        let Some(entries) = typed_entries() else {
            return;
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                client.enter_counts(cid, &CountEntries { entries }).await?;
                client.check_count(cid).await
            },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(d) => {
                        let again = d.count.recount_count;
                        apply_detail(d);
                        fb.ok(if again > 0 {
                            format!("{again} line(s) differ too much: count them again.")
                        } else {
                            "Checked: nothing has to be counted again.".to_string()
                        });
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let do_cancel = Callback::new(move |()| {
        let Some(cid) = count_id.get_untracked() else {
            return;
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.cancel_count(cid).await },
            move |res| {
                set_alive(busy, false);
                confirm_cancel.set(false);
                match res {
                    Ok(d) => {
                        apply_detail(d);
                        fb.ok("Cycle count cancelled.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let product_search = api_picker_search(ctx, |client, query| async move {
        let page = client
            .list_products(&ListProductsParams::new().q(query).active(true).limit(20))
            .await?;
        Ok(page.items)
    });

    let submit_add_line = Callback::new(move |()| {
        let Some(cid) = count_id.get_untracked() else {
            return;
        };
        let Some(prod) = add_product.get_untracked() else {
            fb.fail("Select a product.");
            return;
        };
        let Ok(location_id) = Uuid::parse_str(add_loc_id.get_untracked().trim()) else {
            fb.fail("Select a location.");
            return;
        };
        let Ok(counted) = Decimal::from_str(add_qty.get_untracked().trim()) else {
            fb.fail("Counted quantity must be a valid decimal.");
            return;
        };
        let expiry_date = match opt_trimmed(&add_expiry.get_untracked()) {
            Some(raw) => match NaiveDate::parse_from_str(&raw, "%Y-%m-%d") {
                Ok(d) => Some(d),
                Err(_) => {
                    fb.fail("Expiry date must use YYYY-MM-DD format.");
                    return;
                }
            },
            None => None,
        };
        let lot_number = opt_trimmed(&add_lot.get_untracked());
        // The line may be there already, waiting to be counted again.
        let round = rows
            .get_untracked()
            .iter()
            .find(|r| {
                r.line.product_id == prod.id
                    && r.line.location_id == location_id
                    && r.line.lot_number == lot_number
            })
            .map(|r| r.line.round);
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .enter_counts(
                        cid,
                        &CountEntries {
                            entries: vec![CountEntry {
                                product_id: Some(prod.id),
                                location_id: Some(location_id),
                                lot_number,
                                expiry_date,
                                counted_quantity: Some(counted),
                                round,
                                ..Default::default()
                            }],
                        },
                    )
                    .await
            },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(d) => {
                        add_open.set(false);
                        apply_detail(d);
                        fb.ok("Added line to cycle count.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let add_footer = ViewFn::from(move || {
        view! {
            <button type="button" class="tc-btn" on:click=move |_| add_open.set(false)>"Cancel"</button>
            <button
                type="button"
                class="tc-btn tc-btn-primary"
                data-target="count-add-line-submit"
                disabled=move || busy.get()
                on:click=move |_| submit_add_line.run(())
            >
                "Add count line"
            </button>
        }
    });

    view! {
        <div data-target="count-detail-page" class="tc-stack-md">
            <div class="tc-flex-center">
                <A href=app_href("/stock/counts") attr:class="tc-btn tc-btn-ghost tc-btn-sm" attr:data-target="count-back-list">
                    "← Cycle counts"
                </A>
            </div>

            <FeedbackView fb=fb prefix="count-detail" dismissible=true />

            {move || match detail.get() {
                None => view! {
                    <div class="tc-card">
                        <p class="tc-m-0 tc-muted">
                            {if loading.get() { "Loading cycle count..." } else { "Cycle count not found or inaccessible." }}
                        </p>
                    </div>
                }.into_any(),
                Some(d) => {
                    let is_open = d.count.status == "counting";
                    let badge = count_status_badge_class(&d.count.status);
                    let wh_id = d.count.warehouse_id;
                    let wh_loc = match &d.count.location_code {
                        Some(loc) => format!("{} / {}", d.count.warehouse_code, loc),
                        None => d.count.warehouse_code.clone(),
                    };
                    view! {
                        <>
                            <div class="tc-page-header">
                                <div>
                                    <div class="tc-flex-center">
                                        <h1 class="tc-page-title tc-mono">{d.count.number}</h1>
                                        <span class=badge data-target="count-status-badge">{d.count.status}</span>
                                        {d.count.planned.then(planned_badge)}
                                    </div>
                                    <p class="tc-page-subtitle">
                                        {format!("{wh_loc} · {}/{} counted · {}", d.count.counted_count, d.count.line_count, format_timestamp(d.count.created_at))}
                                    </p>
                                </div>
                                <div class="tc-header-actions">
                                    <Show when=move || is_open && can_write.get()>
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-sm"
                                            data-target="count-add-line"
                                            on:click=move |_| {
                                                add_product.set(None);
                                                let first_loc = warehouses
                                                    .get_untracked()
                                                    .into_iter()
                                                    .find(|w| w.id == wh_id)
                                                    .and_then(|w| w.locations.into_iter().find(|l| l.active))
                                                    .map(|l| l.id.to_string())
                                                    .unwrap_or_default();
                                                add_loc_id.set(first_loc);
                                                add_lot.set(String::new());
                                                add_expiry.set(String::new());
                                                add_qty.set("0".to_string());
                                                add_open.set(true);
                                            }
                                        >
                                            "+ Add line"
                                        </button>
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-primary tc-btn-sm"
                                            data-target="count-save"
                                            disabled=move || busy.get()
                                            on:click=move |_| save_lines.run(())
                                        >
                                            "Save counts"
                                        </button>
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-sm"
                                            data-target="count-check"
                                            disabled=move || busy.get()
                                            on:click=move |_| do_check.run(())
                                        >
                                            "Save and check"
                                        </button>
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-danger tc-btn-sm"
                                            data-target="count-cancel"
                                            disabled=move || busy.get()
                                            on:click=move |_| confirm_cancel.set(true)
                                        >
                                            "Cancel count"
                                        </button>
                                    </Show>
                                    <Show when=move || is_open && can_admin.get()>
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-primary tc-btn-sm"
                                            data-target="count-post"
                                            disabled=move || busy.get()
                                            on:click=move |_| confirm_post.set(true)
                                        >
                                            "Post count"
                                        </button>
                                    </Show>
                                </div>
                            </div>

                            {(!d.count.note.is_empty()).then(|| view! {
                                <div class="tc-card" style="padding: var(--space-sm) var(--space-md);">
                                    <strong>"Note: "</strong>{d.count.note}
                                </div>
                            })}

                            {(d.moved_during_count > 0 && !is_open).then(|| view! {
                                <div class="tc-alert-error" role="status" data-target="count-moved-warning">
                                    {format!("{} stock moves occurred during this count. They are kept.", d.moved_during_count)}
                                </div>
                            })}

                            <div class="tc-card">
                                <div class="tc-table-wrap">
                                    <table class="tc-table">
                                        <thead>
                                            <tr>
                                                <th>"Product"</th>
                                                <th>"Location"</th>
                                                <th>"Lot"</th>
                                                <th class="tc-num">"Expected"</th>
                                                <th class="tc-num">"Counted"</th>
                                                <th class="tc-num">"Difference"</th>
                                                <th class="tc-num">"At post"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {move || {
                                                let list = rows.get();
                                                if list.is_empty() {
                                                    return view! {
                                                        <tr>
                                                            <td colspan="7" class="tc-muted">"No lines in this count."</td>
                                                        </tr>
                                                    }.into_any();
                                                }
                                                list.into_iter().map(|r| {
                                                    let lid = r.line.id;
                                                    let pid = r.line.product_id;
                                                    let unit = r.line.unit.clone();
                                                    let exp = r.line.expected_quantity;
                                                    let qty_sig = r.counted_text;
                                                    view! {
                                                        <tr data-target=format!("count-line-row-{lid}")>
                                                            <td>
                                                                <A href=app_href(&format!("/stock/products/{pid}"))>
                                                                    <span class="tc-mono">{r.line.product_code}</span>
                                                                    " · "
                                                                    {r.line.product_name}
                                                                </A>
                                                            </td>
                                                            <td>
                                                                {r.line.location}
                                                                {r.line.recount.then(|| {
                                                                     let label = if is_open && r.line.counted_quantity.is_none() {
                                                                         "Count again"
                                                                     } else {
                                                                         "Counted twice"
                                                                     };
                                                                     view! { " "<span class="tc-badge">{label}</span> }
                                                                 })}
                                                            </td>
                                                            <td class="tc-mono">{r.line.lot_number.unwrap_or_else(|| "—".to_string())}</td>
                                                            <td class="tc-num">{exp.map(|v| format!("{v} {unit}")).unwrap_or_else(|| "—".to_string())}</td>
                                                            <td class="tc-num">
                                                                {if is_open && can_write.get() {
                                                                    view! {
                                                                        <input
                                                                            type="text"
                                                                            inputmode="decimal"
                                                                            class="tc-input tc-num"
                                                                            style="width: 96px; padding: 4px 6px;"
                                                                            data-target=format!("count-line-input-{lid}")
                                                                            prop:value=move || qty_sig.get()
                                                                            on:input=move |ev| qty_sig.set(event_target_value(&ev))
                                                                        />
                                                                    }.into_any()
                                                                } else {
                                                                    view! {
                                                                        <span>{r.line.counted_quantity.map(|v| v.to_string()).unwrap_or_else(|| "—".to_string())}</span>
                                                                    }.into_any()
                                                                }}
                                                            </td>
                                                            <td class="tc-num">
                                                                {r.line.difference.map(|v| v.to_string()).unwrap_or_else(|| "—".to_string())}
                                                            </td>
                                                            <td class="tc-num">
                                                                {r.line.quantity_at_post.map(|v| v.to_string()).unwrap_or_else(|| "—".to_string())}
                                                            </td>
                                                        </tr>
                                                    }
                                                }).collect_view().into_any()
                                            }}
                                        </tbody>
                                    </table>
                                </div>
                            </div>
                        </>
                    }.into_any()
                }
            }}

            <ConfirmDialog
                open=confirm_post
                title="Post cycle count"
                message="Book inventory adjustments for counted lines and close this count?"
                confirm_label="Post count"
                busy=busy
                target="count-post-confirm"
                on_confirm=do_post
                on_cancel=Callback::new(move |()| confirm_post.set(false))
            />

            <ConfirmDialog
                open=confirm_cancel
                title="Cancel cycle count"
                message="Cancel this cycle count without booking any stock adjustments?"
                confirm_label="Cancel count"
                destructive=true
                busy=busy
                target="count-cancel-confirm"
                on_confirm=do_cancel
                on_cancel=Callback::new(move |()| confirm_cancel.set(false))
            />

            <Modal
                open=add_open
                title="Add count line"
                target="count-add-line-modal"
                on_close=Callback::new(move |()| add_open.set(false))
                footer=add_footer
            >
                <div class="tc-form-grid">
                    <div class="tc-field tc-form-span-2">
                        <SearchPicker<Product>
                            search=product_search
                            selected=add_product
                            display=Callback::new(|p: Product| format!("{} · {}", p.code, p.name))
                            label="Product *"
                            target="count-add-line-product"
                        />
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="add-line-loc">"Location *"</label>
                        <select
                            id="add-line-loc"
                            data-target="count-add-line-location"
                            class="tc-select"
                            prop:value=move || add_loc_id.get()
                            on:change=move |ev| add_loc_id.set(event_target_value(&ev))
                        >
                            {move || {
                                let wh_id = detail.get().map(|d| d.count.warehouse_id);
                                warehouses
                                    .get()
                                    .into_iter()
                                    .find(|w| Some(w.id) == wh_id)
                                    .into_iter()
                                    .flat_map(|w| w.locations)
                                    .filter(|l| l.active)
                                    .map(|l| {
                                        let id = l.id.to_string();
                                        view! { <option value=id>{format!("{} · {}", l.code, l.name)}</option> }
                                    })
                                    .collect_view()
                            }}
                        </select>
                    </div>
                    <DecimalInput
                        value=add_qty
                        scale=4
                        label="Counted quantity *"
                        target="count-add-line-qty"
                        required=true
                    />
                    <div class="tc-field">
                        <label class="tc-label" for="add-line-lot">"Lot number"</label>
                        <input
                            id="add-line-lot"
                            data-target="count-add-line-lot"
                            class="tc-input"
                            type="text"
                            prop:value=move || add_lot.get()
                            on:input=move |ev| add_lot.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="add-line-exp">"Expiry (YYYY-MM-DD)"</label>
                        <input
                            id="add-line-exp"
                            data-target="count-add-line-expiry"
                            class="tc-input"
                            type="text"
                            placeholder="YYYY-MM-DD"
                            prop:value=move || add_expiry.get()
                            on:input=move |ev| add_expiry.set(event_target_value(&ev))
                        />
                    </div>
                </div>
            </Modal>
        </div>
    }
}
