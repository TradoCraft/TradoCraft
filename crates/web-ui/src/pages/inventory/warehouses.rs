//! Warehouses, service vans, storage locations, and Units of Measure (`/stock/warehouses`).

use std::str::FromStr;

use leptos::prelude::*;
use leptos_router::components::A;
use rust_decimal::Decimal;
use tradocraft_api_client::admin::AdminUser;
use tradocraft_api_client::inventory::{
    Location, LocationInput, Uom, UomInput, Warehouse, WarehouseInput,
};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::inputs::{format_decimal_clean, parse_decimal_input, DecimalInput};
use crate::components::modal::Modal;
use crate::components::shell::app_href;
use crate::components::tabs::{resolve_active_segment, SegmentTab, SegmentedTabs};
use crate::pages::desk::{label_of, options};
use crate::pages::{opt_trimmed, parse_i32};
use crate::state::AppContext;

pub fn warehouse_segments() -> Vec<SegmentTab> {
    vec![
        SegmentTab::new("warehouses", "Warehouses & Locations"),
        SegmentTab::new("uoms", "Units of Measure"),
    ]
}

pub const UOM_CATEGORIES: &[(&str, &str)] = &[
    ("unit", "Unit"),
    ("weight", "Weight"),
    ("length", "Length"),
    ("area", "Area"),
    ("volume", "Volume"),
    ("time", "Time"),
];

/// What a location is for (ADR 0154).
const PURPOSES: &[(&str, &str)] = &[
    ("receiving", "Receiving"),
    ("storage", "Storage"),
    ("picking", "Picking"),
    ("packing", "Packing"),
    ("shipping", "Shipping"),
    ("quarantine", "Quarantine"),
];

fn purpose_help(purpose: &str) -> &'static str {
    match purpose {
        "receiving" => "Goods arrive here and wait to be put away.",
        "quarantine" => "Stock here cannot be reserved, shipped or used.",
        _ => "",
    }
}

/// A limit as the server takes it: 0 is no limit. `None` when it is not a number above 0.
fn location_limit(typed: &str) -> Option<Decimal> {
    if typed.trim().is_empty() {
        return Some(Decimal::ZERO);
    }
    parse_decimal_input(typed).filter(|n| *n > Decimal::ZERO)
}

#[component]
pub fn WarehousesPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let active_segment = RwSignal::new("warehouses".to_string());

    let warehouses = RwSignal::new(Vec::<Warehouse>::new());
    let uoms = RwSignal::new(Vec::<Uom>::new());
    let users = RwSignal::new(Vec::<AdminUser>::new());
    let show_inactive = RwSignal::new(false);
    let loading = RwSignal::new(false);
    let saving = RwSignal::new(false);
    let fb = Feedback::new();
    let reload = RwSignal::new(0_u64);
    let guard = RequestGuard::new();

    // Warehouse modal state
    let wh_modal_open = RwSignal::new(false);
    let editing_wh_id = RwSignal::new(Option::<Uuid>::None);
    let wh_code = RwSignal::new(String::new());
    let wh_name = RwSignal::new(String::new());
    let wh_kind = RwSignal::new("warehouse".to_string());
    let wh_assigned_user = RwSignal::new(String::new());
    let wh_active = RwSignal::new(true);

    // Location modal state
    let loc_modal_open = RwSignal::new(false);
    let editing_loc_id = RwSignal::new(Option::<Uuid>::None);
    let loc_wh_id = RwSignal::new(Option::<Uuid>::None);
    let loc_wh_label = RwSignal::new(String::new());
    let loc_code = RwSignal::new(String::new());
    let loc_name = RwSignal::new(String::new());
    let loc_zone = RwSignal::new(String::new());
    let loc_sequence = RwSignal::new(String::new());
    let loc_purpose = RwSignal::new("storage".to_string());
    // The most stock units, weight and volume; blank is no limit.
    let loc_limits = [(); 3].map(|()| RwSignal::new(String::new()));
    let loc_mixed_products = RwSignal::new(true);
    let loc_mixed_lots = RwSignal::new(true);
    let loc_active = RwSignal::new(true);

    // UoM create modal state
    let uom_modal_open = RwSignal::new(false);
    let uom_code = RwSignal::new(String::new());
    let uom_name = RwSignal::new(String::new());
    let uom_category = RwSignal::new("unit".to_string());
    let uom_factor = RwSignal::new("1".to_string());

    let is_signed_in = Memo::new(move |_| ctx.session.with(|s| s.is_some()));
    let can_read = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("inventory.read"))
        })
    });
    let can_admin = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("inventory.admin"))
        })
    });
    let can_users_admin = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("users.admin"))
        })
    });

    Effect::new(move |_| {
        let _tick = reload.get();
        if !can_read.get() {
            return;
        }
        let fetch_users = can_users_admin.get();
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            move |client| async move {
                let whs = client.list_warehouses().await?;
                let us = client.list_uoms().await?;
                let admin_users = if fetch_users {
                    client.list_admin_users().await.unwrap_or_default()
                } else {
                    Vec::new()
                };
                Ok::<_, tradocraft_api_client::ApiError>((whs, us, admin_users))
            },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok((whs, us, admin_users)) => {
                        warehouses.set(whs);
                        uoms.set(us);
                        users.set(admin_users);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let open_create_wh = Callback::new(move |()| {
        editing_wh_id.set(None);
        wh_code.set(String::new());
        wh_name.set(String::new());
        wh_kind.set("warehouse".to_string());
        wh_assigned_user.set(String::new());
        wh_active.set(true);
        wh_modal_open.set(true);
    });

    let open_edit_wh = Callback::new(move |w: Warehouse| {
        editing_wh_id.set(Some(w.id));
        wh_code.set(w.code);
        wh_name.set(w.name);
        wh_kind.set(w.kind);
        wh_assigned_user.set(
            w.assigned_user_id
                .map(|id| id.to_string())
                .unwrap_or_default(),
        );
        wh_active.set(w.active);
        wh_modal_open.set(true);
    });

    let save_wh = Callback::new(move |()| {
        let code = wh_code.get_untracked().trim().to_string();
        let name = wh_name.get_untracked().trim().to_string();
        if code.is_empty() || name.is_empty() {
            fb.fail("Warehouse code and name are required.");
            return;
        }
        let kind = wh_kind.get_untracked();
        let assigned_user_id = match opt_trimmed(&wh_assigned_user.get_untracked()) {
            Some(raw) => match Uuid::parse_str(&raw) {
                Ok(id) => Some(id),
                Err(_) => {
                    fb.fail("Assigned user must be a valid UUID.");
                    return;
                }
            },
            None => None,
        };
        let active = wh_active.get_untracked();
        let edit_id = editing_wh_id.get_untracked();
        saving.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                let req = WarehouseInput {
                    code,
                    name,
                    kind: Some(kind),
                    assigned_user_id,
                    active: Some(active),
                };
                match edit_id {
                    Some(id) => client.update_warehouse(id, &req).await,
                    None => client.create_warehouse(&req).await,
                }
            },
            move |res| {
                set_alive(saving, false);
                match res {
                    Ok(wh) => {
                        wh_modal_open.set(false);
                        fb.ok(format!("Saved warehouse {}.", wh.code));
                        reload.update(|n| *n += 1);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let toggle_wh_active = Callback::new(move |w: Warehouse| {
        saving.set(true);
        fb.clear();
        let next_active = !w.active;
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .update_warehouse(
                        w.id,
                        &WarehouseInput {
                            code: w.code,
                            name: w.name,
                            kind: Some(w.kind),
                            assigned_user_id: w.assigned_user_id,
                            active: Some(next_active),
                        },
                    )
                    .await
            },
            move |res| {
                set_alive(saving, false);
                match res {
                    Ok(wh) => {
                        fb.ok(if wh.active {
                            format!("Activated {}.", wh.code)
                        } else {
                            format!("Deactivated {}.", wh.code)
                        });
                        reload.update(|n| *n += 1);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let open_create_loc = Callback::new(move |w: Warehouse| {
        editing_loc_id.set(None);
        loc_wh_id.set(Some(w.id));
        loc_wh_label.set(format!("{} · {}", w.code, w.name));
        loc_code.set(String::new());
        loc_name.set(String::new());
        loc_zone.set(String::new());
        loc_sequence.set("0".to_string());
        loc_purpose.set("storage".to_string());
        loc_limits.iter().for_each(|l| l.set(String::new()));
        loc_mixed_products.set(true);
        loc_mixed_lots.set(true);
        loc_active.set(true);
        loc_modal_open.set(true);
    });

    let open_edit_loc = Callback::new(move |(w_label, l): (String, Location)| {
        editing_loc_id.set(Some(l.id));
        loc_wh_id.set(Some(l.warehouse_id));
        loc_wh_label.set(w_label);
        loc_code.set(l.code);
        loc_name.set(l.name);
        loc_zone.set(l.zone);
        loc_sequence.set(l.pick_sequence.to_string());
        loc_purpose.set(l.purpose);
        for (field, limit) in
            loc_limits
                .iter()
                .zip([l.max_quantity, l.max_weight_kg, l.max_volume_m3])
        {
            field.set(limit.map(format_decimal_clean).unwrap_or_default());
        }
        loc_mixed_products.set(l.mixed_products);
        loc_mixed_lots.set(l.mixed_lots);
        loc_active.set(l.active);
        loc_modal_open.set(true);
    });

    let save_loc = Callback::new(move |()| {
        let code = loc_code.get_untracked().trim().to_string();
        if code.is_empty() {
            fb.fail("Location code is required.");
            return;
        }
        let name = loc_name.get_untracked().trim().to_string();
        let zone = loc_zone.get_untracked().trim().to_string();
        let sequence = match parse_i32("Pick order", &loc_sequence.get_untracked(), 0) {
            Ok(n) if n >= 0 => n,
            _ => {
                fb.fail("Pick order must be a whole number of 0 or more.");
                return;
            }
        };
        let limits = loc_limits.map(|l| location_limit(&l.get_untracked()));
        let [Some(max_quantity), Some(max_weight_kg), Some(max_volume_m3)] = limits else {
            fb.fail("A limit is a number above 0, or empty for no limit.");
            return;
        };
        let purpose = loc_purpose.get_untracked();
        let mixed_products = loc_mixed_products.get_untracked();
        let mixed_lots = loc_mixed_lots.get_untracked();
        let active = loc_active.get_untracked();
        let edit_id = editing_loc_id.get_untracked();
        let wh_id = loc_wh_id.get_untracked();
        if edit_id.is_none() && wh_id.is_none() {
            fb.fail("Select a warehouse first.");
            return;
        }
        saving.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                let req = LocationInput {
                    warehouse_id: if edit_id.is_none() { wh_id } else { None },
                    code,
                    name,
                    active: Some(active),
                    barcode: None,
                    pick_sequence: Some(sequence),
                    zone: Some(zone),
                    purpose: Some(purpose),
                    max_quantity: Some(max_quantity),
                    max_weight_kg: Some(max_weight_kg),
                    max_volume_m3: Some(max_volume_m3),
                    mixed_products: Some(mixed_products),
                    mixed_lots: Some(mixed_lots),
                };
                match edit_id {
                    Some(id) => client.update_location(id, &req).await,
                    None => client.create_location(&req).await,
                }
            },
            move |res| {
                set_alive(saving, false);
                match res {
                    Ok(loc) => {
                        loc_modal_open.set(false);
                        fb.ok(format!("Saved location {}.", loc.code));
                        reload.update(|n| *n += 1);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let toggle_loc_active = Callback::new(move |l: Location| {
        saving.set(true);
        fb.clear();
        let next_active = !l.active;
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .update_location(
                        l.id,
                        &LocationInput {
                            warehouse_id: None,
                            code: l.code,
                            name: l.name,
                            active: Some(next_active),
                            barcode: None,
                            pick_sequence: None,
                            zone: None,
                            ..Default::default()
                        },
                    )
                    .await
            },
            move |res| {
                set_alive(saving, false);
                match res {
                    Ok(loc) => {
                        fb.ok(if loc.active {
                            format!("Activated location {}.", loc.code)
                        } else {
                            format!("Deactivated location {}.", loc.code)
                        });
                        reload.update(|n| *n += 1);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let save_uom = Callback::new(move |()| {
        let code = uom_code.get_untracked().trim().to_string();
        let name = uom_name.get_untracked().trim().to_string();
        if code.is_empty() || name.is_empty() {
            fb.fail("UoM code and name are required.");
            return;
        }
        let Ok(factor) = Decimal::from_str(uom_factor.get_untracked().trim()) else {
            fb.fail("Factor must be a positive number.");
            return;
        };
        if factor <= Decimal::ZERO {
            fb.fail("Factor must be greater than zero.");
            return;
        }
        let category = uom_category.get_untracked();
        saving.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .create_uom(&UomInput {
                        code,
                        name,
                        category,
                        factor,
                        unece_code: None,
                    })
                    .await
            },
            move |res| {
                set_alive(saving, false);
                match res {
                    Ok(u) => {
                        uom_modal_open.set(false);
                        fb.ok(format!("Created unit of measure {}.", u.code));
                        reload.update(|n| *n += 1);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let wh_modal_footer = ViewFn::from(move || {
        view! {
            <button
                type="button"
                class="tc-btn"
                on:click=move |_| wh_modal_open.set(false)
            >
                "Cancel"
            </button>
            <button
                type="button"
                class="tc-btn tc-btn-primary"
                data-target="warehouse-modal-submit"
                disabled=move || saving.get()
                on:click=move |_| save_wh.run(())
            >
                {move || if saving.get() { "Saving..." } else { "Save warehouse" }}
            </button>
        }
    });

    let loc_modal_footer = ViewFn::from(move || {
        view! {
            <button
                type="button"
                class="tc-btn"
                on:click=move |_| loc_modal_open.set(false)
            >
                "Cancel"
            </button>
            <button
                type="button"
                class="tc-btn tc-btn-primary"
                data-target="location-modal-submit"
                disabled=move || saving.get()
                on:click=move |_| save_loc.run(())
            >
                {move || if saving.get() { "Saving..." } else { "Save location" }}
            </button>
        }
    });

    let uom_modal_footer = ViewFn::from(move || {
        view! {
            <button
                type="button"
                class="tc-btn"
                on:click=move |_| uom_modal_open.set(false)
            >
                "Cancel"
            </button>
            <button
                type="button"
                class="tc-btn tc-btn-primary"
                data-target="uom-modal-submit"
                disabled=move || saving.get()
                on:click=move |_| save_uom.run(())
            >
                {move || if saving.get() { "Creating..." } else { "Create UoM" }}
            </button>
        }
    });

    view! {
        <div data-target="warehouses-page" class="tc-stack-md">
            <div class="tc-page-header">
                <div>
                    <div style="display: flex; align-items: center; gap: var(--space-sm); margin-bottom: var(--space-xs);">
                        <A href=app_href("/stock") attr:class="tc-btn tc-btn-ghost tc-btn-sm" attr:data-target="warehouses-back">
                            "← Inventory"
                        </A>
                    </div>
                    <h1 class="tc-page-title">"Warehouses & Units of Measure"</h1>
                    <p class="tc-page-subtitle">"Manage storage warehouses, technician vans, bin locations, and UoMs"</p>
                </div>
            </div>

            <FeedbackView fb=fb prefix="warehouses" dismissible=true />

            <Show
                when=move || is_signed_in.get() && can_read.get()
                fallback=move || view! {
                    <div class="tc-card">
                        <p class="tc-m-0 tc-muted">
                            "Sign in with inventory.read permission to view warehouses."
                        </p>
                    </div>
                }
            >
                <div style="display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: var(--space-sm);">
                    <SegmentedTabs
                        tabs=warehouse_segments()
                        active=Signal::derive(move || {
                            resolve_active_segment(Some(&active_segment.get()), &warehouse_segments())
                                .unwrap_or_else(|| "warehouses".to_string())
                        })
                        on_select=Callback::new(move |id: String| active_segment.set(id))
                        target="warehouses-segments"
                    />
                    <div class="tc-header-actions">
                        {move || match active_segment.get().as_str() {
                            "uoms" => can_admin.get().then(|| view! {
                                <button
                                    type="button"
                                    class="tc-btn tc-btn-primary tc-btn-sm"
                                    data-target="uom-create"
                                    on:click=move |_| {
                                        uom_code.set(String::new());
                                        uom_name.set(String::new());
                                        uom_category.set("unit".to_string());
                                        uom_factor.set("1".to_string());
                                        uom_modal_open.set(true);
                                    }
                                >
                                    "+ New UoM"
                                </button>
                            }).into_any(),
                            _ => view! {
                                <div class="tc-flex-center">
                                    <label class="tc-checkbox-row tc-m-0">
                                        <input
                                            type="checkbox"
                                            data-target="warehouses-show-inactive"
                                            prop:checked=move || show_inactive.get()
                                            on:change=move |ev| show_inactive.set(event_target_checked(&ev))
                                        />
                                        <span>"Show inactive"</span>
                                    </label>
                                    <Show when=move || can_admin.get()>
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-primary tc-btn-sm"
                                            data-target="warehouse-create"
                                            on:click=move |_| open_create_wh.run(())
                                        >
                                            "+ New warehouse"
                                        </button>
                                    </Show>
                                </div>
                            }
                            .into_any(),
                        }}
                    </div>
                </div>

                {move || match active_segment.get().as_str() {
                    "uoms" => view! {
                        <div class="tc-card" data-target="uoms-section">
                            <div class="tc-table-wrap">
                                <table class="tc-table">
                                    <thead>
                                        <tr>
                                            <th>"Code"</th>
                                            <th>"Name"</th>
                                            <th>"Category"</th>
                                            <th class="tc-num">"Factor"</th>
                                            <th>"Status"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {move || uoms.get().into_iter().map(|u| view! {
                                            <tr data-target=format!("uom-row-{}", u.code)>
                                                <td class="tc-mono">{u.code.clone()}</td>
                                                <td>{u.name}</td>
                                                <td><span class="tc-badge">{u.category}</span></td>
                                                <td class="tc-num">{u.factor.normalize().to_string()}</td>
                                                <td>
                                                    <span class=if u.active { "tc-badge tc-badge-success" } else { "tc-badge" }>
                                                        {if u.active { "Active" } else { "Inactive" }}
                                                    </span>
                                                </td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        </div>
                    }.into_any(),
                    _ => view! {
                        <div class="tc-stack-md" data-target="warehouses-list">
                            {move || {
                                let include_inactive = show_inactive.get();
                                let items: Vec<Warehouse> = warehouses
                                    .get()
                                    .into_iter()
                                    .filter(|w| include_inactive || w.active)
                                    .collect();
                                if items.is_empty() {
                                    return view! {
                                        <div class="tc-card">
                                            <p class="tc-m-0 tc-muted">
                                                {if loading.get() { "Loading warehouses..." } else { "No warehouses match the current filter." }}
                                            </p>
                                        </div>
                                    }.into_any();
                                }
                                items.into_iter().map(|w| {
                                    let w_id = w.id;
                                    let w_label = format!("{} · {}", w.code, w.name);
                                    let locs: Vec<Location> = w.locations
                                        .iter()
                                        .filter(|l| include_inactive || l.active)
                                        .cloned()
                                        .collect();
                                    let w_for_edit = StoredValue::new(w.clone());
                                    let w_for_toggle = StoredValue::new(w.clone());
                                    let w_for_add_loc = StoredValue::new(w.clone());
                                    let kind_cls = if w.kind == "van" { "tc-badge tc-badge-primary" } else { "tc-badge" };
                                    view! {
                                        <div class="tc-card" data-target=format!("warehouse-card-{w_id}")>
                                            <div class="tc-page-header tc-mb-sm">
                                                <div class="tc-row">
                                                    <strong class="tc-mono">{w.code.clone()}</strong>
                                                    <span>{w.name.clone()}</span>
                                                    <span class=kind_cls>{w.kind.clone()}</span>
                                                    <span class=if w.active { "tc-badge tc-badge-success" } else { "tc-badge tc-badge-error" }>
                                                        {if w.active { "Active" } else { "Inactive" }}
                                                    </span>
                                                    {w.assigned_user_name.clone().map(|u| view! {
                                                        <span class="tc-badge">{format!("Driver: {u}")}</span>
                                                    })}
                                                </div>
                                                <Show when=move || can_admin.get()>
                                                    <div class="tc-header-actions">
                                                        <button
                                                            type="button"
                                                            class="tc-btn tc-btn-sm tc-btn-primary"
                                                            data-target=format!("warehouse-add-loc-{w_id}")
                                                            on:click=move |_| open_create_loc.run(w_for_add_loc.get_value())
                                                        >
                                                            "+ Location"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="tc-btn tc-btn-sm"
                                                            data-target=format!("warehouse-edit-{w_id}")
                                                            on:click=move |_| open_edit_wh.run(w_for_edit.get_value())
                                                        >
                                                            "Edit"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="tc-btn tc-btn-sm tc-btn-ghost"
                                                            data-target=format!("warehouse-toggle-{w_id}")
                                                            disabled=move || saving.get()
                                                            on:click=move |_| toggle_wh_active.run(w_for_toggle.get_value())
                                                        >
                                                            {if w_for_toggle.with_value(|wh| wh.active) { "Deactivate" } else { "Activate" }}
                                                        </button>
                                                    </div>
                                                </Show>
                                            </div>

                                            <div class="tc-table-wrap">
                                                <table class="tc-table">
                                                    <thead>
                                                        <tr>
                                                            <th>"Code"</th>
                                                            <th>"Location Name"</th>
                                                            <th>"Type"</th>
                                                            <th>"Zone"</th>
                                                            <th>"Status"</th>
                                                            <Show when=move || can_admin.get()>
                                                                <th>"Actions"</th>
                                                            </Show>
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        {if locs.is_empty() {
                                                            view! {
                                                                <tr>
                                                                    <td colspan="6" class="tc-muted">"No locations."</td>
                                                                </tr>
                                                            }.into_any()
                                                        } else {
                                                            locs.into_iter().map(|loc| {
                                                                let loc_id = loc.id;
                                                                let loc_edit = StoredValue::new(loc.clone());
                                                                let loc_toggle = StoredValue::new(loc.clone());
                                                                let lbl = StoredValue::new(w_label.clone());
                                                                view! {
                                                                    <tr data-target=format!("location-row-{loc_id}")>
                                                                        <td class="tc-mono">{loc.code}</td>
                                                                        <td>{loc.name}</td>
                                                                        <td>{label_of(PURPOSES, &loc.purpose)}</td>
                                                                        <td>{loc.zone}</td>
                                                                        <td>
                                                                            <span class=if loc.active { "tc-badge tc-badge-success" } else { "tc-badge tc-badge-error" }>
                                                                                {if loc.active { "Active" } else { "Inactive" }}
                                                                            </span>
                                                                        </td>
                                                                        <Show when=move || can_admin.get()>
                                                                            <td>
                                                                                <div class="tc-flex-gap-xs">
                                                                                    <button
                                                                                        type="button"
                                                                                        class="tc-btn tc-btn-sm"
                                                                                        data-target=format!("location-edit-{loc_id}")
                                                                                        on:click=move |_| open_edit_loc.run((lbl.get_value(), loc_edit.get_value()))
                                                                                    >
                                                                                        "Edit"
                                                                                    </button>
                                                                                    <button
                                                                                        type="button"
                                                                                        class="tc-btn tc-btn-sm tc-btn-ghost"
                                                                                        data-target=format!("location-toggle-{loc_id}")
                                                                                        disabled=move || saving.get()
                                                                                        on:click=move |_| toggle_loc_active.run(loc_toggle.get_value())
                                                                                    >
                                                                                        {if loc_toggle.with_value(|l| l.active) { "Deactivate" } else { "Activate" }}
                                                                                    </button>
                                                                                </div>
                                                                            </td>
                                                                        </Show>
                                                                    </tr>
                                                                }
                                                            }).collect_view().into_any()
                                                        }}
                                                    </tbody>
                                                </table>
                                            </div>
                                        </div>
                                    }
                                }).collect_view().into_any()
                            }}
                        </div>
                    }.into_any(),
                }}
            </Show>

            <Modal
                open=wh_modal_open
                title=Signal::derive(move || {
                    if editing_wh_id.get().is_some() { "Edit warehouse".to_string() } else { "New warehouse".to_string() }
                })
                target="warehouse-modal"
                on_close=Callback::new(move |()| wh_modal_open.set(false))
                footer=wh_modal_footer
            >
                <div class="tc-form-grid">
                    <div class="tc-field">
                        <label class="tc-label" for="wh-code">"Code *"</label>
                        <input
                            id="wh-code"
                            data-target="warehouse-code"
                            class="tc-input"
                            type="text"
                            prop:value=move || wh_code.get()
                            on:input=move |ev| wh_code.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="wh-kind">"Kind"</label>
                        <select
                            id="wh-kind"
                            data-target="warehouse-kind"
                            class="tc-select"
                            prop:value=move || wh_kind.get()
                            on:change=move |ev| wh_kind.set(event_target_value(&ev))
                        >
                            <option value="warehouse">"Warehouse"</option>
                            <option value="van">"Service Van"</option>
                        </select>
                    </div>
                    <div class="tc-field tc-form-span-2">
                        <label class="tc-label" for="wh-name">"Name *"</label>
                        <input
                            id="wh-name"
                            data-target="warehouse-name"
                            class="tc-input"
                            type="text"
                            prop:value=move || wh_name.get()
                            on:input=move |ev| wh_name.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="tc-field tc-form-span-2">
                        <label class="tc-label" for="wh-user">"Assigned user (optional, for vans)"</label>
                        {move || {
                            let list = users.get();
                            if list.is_empty() {
                                view! {
                                    <input
                                        id="wh-user"
                                        data-target="warehouse-assigned-user"
                                        class="tc-input"
                                        type="text"
                                        placeholder="User UUID (optional)"
                                        prop:value=move || wh_assigned_user.get()
                                        on:input=move |ev| wh_assigned_user.set(event_target_value(&ev))
                                    />
                                }.into_any()
                            } else {
                                view! {
                                    <select
                                        id="wh-user"
                                        data-target="warehouse-assigned-user"
                                        class="tc-select"
                                        prop:value=move || wh_assigned_user.get()
                                        on:change=move |ev| wh_assigned_user.set(event_target_value(&ev))
                                    >
                                        <option value="">"— Unassigned —"</option>
                                        {list.into_iter().map(|u| {
                                            let uid = u.user_id.to_string();
                                            let label = if u.display_name.is_empty() { u.email } else { format!("{} ({})", u.display_name, u.email) };
                                            view! { <option value=uid>{label}</option> }
                                        }).collect_view()}
                                    </select>
                                }.into_any()
                            }
                        }}
                    </div>
                    <Show when=move || editing_wh_id.get().is_some()>
                        <div class="tc-field tc-form-span-2">
                            <label class="tc-checkbox-row">
                                <input
                                    type="checkbox"
                                    data-target="warehouse-active"
                                    prop:checked=move || wh_active.get()
                                    on:change=move |ev| wh_active.set(event_target_checked(&ev))
                                />
                                <span>"Active"</span>
                            </label>
                        </div>
                    </Show>
                </div>
            </Modal>

            <Modal
                open=loc_modal_open
                title=Signal::derive(move || {
                    if editing_loc_id.get().is_some() { "Edit location".to_string() } else { "New location".to_string() }
                })
                subtitle=Signal::derive(move || Some(loc_wh_label.get()))
                target="location-modal"
                on_close=Callback::new(move |()| loc_modal_open.set(false))
                footer=loc_modal_footer
            >
                <div class="tc-form-grid">
                    <div class="tc-field">
                        <label class="tc-label" for="loc-code">"Code *"</label>
                        <input
                            id="loc-code"
                            data-target="location-code"
                            class="tc-input"
                            type="text"
                            prop:value=move || loc_code.get()
                            on:input=move |ev| loc_code.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="loc-name">"Name"</label>
                        <input
                            id="loc-name"
                            data-target="location-name"
                            class="tc-input"
                            type="text"
                            prop:value=move || loc_name.get()
                            on:input=move |ev| loc_name.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="tc-field tc-form-span-2">
                        <label class="tc-label" for="loc-purpose">"Type"</label>
                        <select
                            id="loc-purpose"
                            data-target="location-purpose"
                            class="tc-select"
                            on:change=move |ev| loc_purpose.set(event_target_value(&ev))
                        >
                            {options(PURPOSES, loc_purpose)}
                        </select>
                        <small class="tc-muted">{move || loc_purpose.with(|p| purpose_help(p))}</small>
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="loc-zone">"Zone"</label>
                        <input
                            id="loc-zone"
                            data-target="location-zone"
                            class="tc-input"
                            type="text"
                            maxlength="40"
                            prop:value=move || loc_zone.get()
                            on:input=move |ev| loc_zone.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="loc-sequence">"Pick order"</label>
                        <input
                            id="loc-sequence"
                            data-target="location-sequence"
                            class="tc-input"
                            type="number"
                            min="0"
                            step="1"
                            prop:value=move || loc_sequence.get()
                            on:input=move |ev| loc_sequence.set(event_target_value(&ev))
                        />
                        <small class="tc-muted">"Pick lists follow these numbers from low to high; 0 comes last."</small>
                    </div>
                    <DecimalInput
                        value=loc_limits[0]
                        scale=4
                        label="Most stock units"
                        target="location-max-quantity"
                    />
                    <DecimalInput
                        value=loc_limits[1]
                        scale=3
                        label="Most weight (kg)"
                        target="location-max-weight"
                    />
                    <DecimalInput
                        value=loc_limits[2]
                        scale=4
                        label="Most volume (m³)"
                        target="location-max-volume"
                    />
                    <small class="tc-muted tc-form-span-2">
                        "Empty: no limit. Only put-away keeps to the limits. A product without a weight or size does not count for that limit, but always counts for the units."
                    </small>
                    <div class="tc-field tc-form-span-2">
                        <label class="tc-checkbox-row">
                            <input
                                type="checkbox"
                                data-target="location-mixed-products"
                                prop:checked=move || loc_mixed_products.get()
                                on:change=move |ev| loc_mixed_products.set(event_target_checked(&ev))
                            />
                            <span>"Takes different products"</span>
                        </label>
                        <label class="tc-checkbox-row">
                            <input
                                type="checkbox"
                                data-target="location-mixed-lots"
                                prop:checked=move || loc_mixed_lots.get()
                                on:change=move |ev| loc_mixed_lots.set(event_target_checked(&ev))
                            />
                            <span>"Takes different lots of a product"</span>
                        </label>
                    </div>
                    <Show when=move || editing_loc_id.get().is_some()>
                        <div class="tc-field tc-form-span-2">
                            <label class="tc-checkbox-row">
                                <input
                                    type="checkbox"
                                    data-target="location-active"
                                    prop:checked=move || loc_active.get()
                                    on:change=move |ev| loc_active.set(event_target_checked(&ev))
                                />
                                <span>"Active"</span>
                            </label>
                        </div>
                    </Show>
                </div>
            </Modal>

            <Modal
                open=uom_modal_open
                title="New unit of measure"
                target="uom-modal"
                on_close=Callback::new(move |()| uom_modal_open.set(false))
                footer=uom_modal_footer
            >
                <div class="tc-form-grid">
                    <div class="tc-field">
                        <label class="tc-label" for="uom-code">"Code *"</label>
                        <input
                            id="uom-code"
                            data-target="uom-code"
                            class="tc-input"
                            type="text"
                            placeholder="e.g. box"
                            prop:value=move || uom_code.get()
                            on:input=move |ev| uom_code.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="uom-cat">"Category"</label>
                        <select
                            id="uom-cat"
                            data-target="uom-category"
                            class="tc-select"
                            prop:value=move || uom_category.get()
                            on:change=move |ev| uom_category.set(event_target_value(&ev))
                        >
                            {UOM_CATEGORIES.iter().map(|(val, lbl)| view! {
                                <option value=*val>{*lbl}</option>
                            }).collect_view()}
                        </select>
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="uom-name">"Name *"</label>
                        <input
                            id="uom-name"
                            data-target="uom-name"
                            class="tc-input"
                            type="text"
                            prop:value=move || uom_name.get()
                            on:input=move |ev| uom_name.set(event_target_value(&ev))
                        />
                    </div>
                    <DecimalInput
                        value=uom_factor
                        scale=6
                        label="Base factor *"
                        target="uom-factor"
                        required=true
                    />
                </div>
            </Modal>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_limit_takes_it_away() {
        assert_eq!(location_limit("  "), Some(Decimal::ZERO));
        assert_eq!(location_limit("2,5"), Some(Decimal::new(25, 1)));
        for wrong in ["0", "-1", "ten"] {
            assert_eq!(location_limit(wrong), None, "{wrong}");
        }
    }
}
