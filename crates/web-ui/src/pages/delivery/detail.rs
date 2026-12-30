//! Delivery note detail view (`/delivery/:id`): picking quantities, serial unit assignment,
//! shipping address, closure policy override, Ship, Cancel, and PDF export.

use std::str::FromStr;

use chrono::NaiveDate;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;
use rust_decimal::Decimal;
use tradocraft_api_client::delivery::{
    CancelDeliveryInput, DeliveryLineInput, DeliveryNote, DeliveryNoteLine, DeliveryPdfParams,
    DeliveryShipToInput, SerialChoice, SerialUnitParams, ShipDeliveryInput, UpdateDeliveryInput,
};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::files::download_api_pdf;
use crate::components::modal::{ConfirmDialog, Modal};
use crate::components::shell::app_href;
use crate::pages::delivery::order_deliveries_panel::delivery_status_badge_class;
use crate::pages::opt_trimmed;
use crate::state::AppContext;

#[derive(Clone)]
struct PickLineDraft {
    line: DeliveryNoteLine,
    quantity: RwSignal<String>,
    serial_unit_id: RwSignal<Option<Uuid>>,
    serial_number: RwSignal<Option<String>>,
}

#[component]
pub fn DeliveryDetailPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let params = use_params_map();

    let delivery_id = Memo::new(move |_| {
        params.with(|p| p.get("id").and_then(|raw| Uuid::parse_str(raw.trim()).ok()))
    });

    let note = RwSignal::new(Option::<DeliveryNote>::None);
    let policy = RwSignal::new("warn".to_string());
    let picks = RwSignal::new(Vec::<PickLineDraft>::new());
    let planned_date = RwSignal::new(String::new());
    let carrier = RwSignal::new(String::new());
    let tracking_number = RwSignal::new(String::new());
    let notes = RwSignal::new(String::new());
    let override_reason = RwSignal::new(String::new());
    let ship_name = RwSignal::new(String::new());
    let ship_street = RwSignal::new(String::new());
    let ship_postal = RwSignal::new(String::new());
    let ship_city = RwSignal::new(String::new());
    let ship_country = RwSignal::new(String::new());
    let pdf_lang = RwSignal::new(String::new());

    let loading = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let fb = Feedback::new();
    let guard = RequestGuard::new();

    // Cancel dialog
    let cancel_open = RwSignal::new(false);
    let cancel_reason = RwSignal::new(String::new());

    // Serial picker modal
    let serial_line = RwSignal::new(Option::<PickLineDraft>::None);
    let serial_query = RwSignal::new(String::new());
    let serial_choices = RwSignal::new(Vec::<SerialChoice>::new());
    let serial_loading = RwSignal::new(false);

    // Ship confirm
    let ship_confirm = RwSignal::new(false);

    let can_read = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("delivery.read"))
        })
    });
    let can_write = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("delivery.write"))
        })
    });
    let can_ship = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("delivery.ship"))
        })
    });
    let can_override = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("delivery.override_closure"))
        })
    });

    let apply_note = move |dn: DeliveryNote| {
        planned_date.set(dn.planned_date.map(|d| d.to_string()).unwrap_or_default());
        carrier.set(dn.carrier.clone());
        tracking_number.set(dn.tracking_number.clone());
        notes.set(dn.notes.clone());
        override_reason.set(dn.closure_override_reason.clone().unwrap_or_default());
        ship_name.set(dn.ship_to.name.clone());
        ship_street.set(dn.ship_to.street.clone());
        ship_postal.set(dn.ship_to.postal_code.clone());
        ship_city.set(dn.ship_to.city.clone());
        ship_country.set(dn.ship_to.country_code.clone());
        let line_drafts = dn
            .lines
            .iter()
            .cloned()
            .map(|l| PickLineDraft {
                quantity: RwSignal::new(l.quantity.normalize().to_string()),
                serial_unit_id: RwSignal::new(l.serial_unit_id),
                serial_number: RwSignal::new(l.serial_number.clone()),
                line: l,
            })
            .collect();
        picks.set(line_drafts);
        note.set(Some(dn));
    };

    Effect::new(move |_| {
        let Some(id) = delivery_id.get() else {
            return;
        };
        if !can_read.get() {
            return;
        }
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            move |client| async move {
                let dn = client.get_delivery(id).await?;
                let st = client.get_delivery_settings().await.ok();
                Ok::<_, tradocraft_api_client::ApiError>((dn, st))
            },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok((dn, st)) => {
                        if let Some(s) = st {
                            policy.set(s.closure_policy);
                        }
                        apply_note(dn);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let build_update = move |dn: &DeliveryNote| -> Result<UpdateDeliveryInput, String> {
        let p_date = match opt_trimmed(&planned_date.get_untracked()) {
            Some(raw) => Some(
                NaiveDate::parse_from_str(&raw, "%Y-%m-%d")
                    .map_err(|_| "Planned date must use YYYY-MM-DD format.".to_string())?,
            ),
            None => None,
        };
        let to_name = ship_name.get_untracked().trim().to_string();
        let to_country = ship_country.get_untracked().trim().to_ascii_uppercase();
        if to_name.is_empty() || to_country.is_empty() {
            return Err("Ship-to name and country code are required.".to_string());
        }
        let current_picks = picks.get_untracked();
        let mut lines = Vec::with_capacity(current_picks.len());
        for p in current_picks {
            let q = Decimal::from_str(p.quantity.get_untracked().trim()).map_err(|_| {
                format!(
                    "Quantity for {} must be a valid decimal.",
                    p.line.product_code
                )
            })?;
            lines.push(DeliveryLineInput {
                order_line_id: p.line.order_line_id,
                quantity: q,
                location_id: p.line.location_id,
                lot_id: p.line.lot_id,
                serial_unit_id: p.serial_unit_id.get_untracked(),
            });
        }
        Ok(UpdateDeliveryInput {
            planned_date: p_date,
            carrier: carrier.get_untracked().trim().to_string(),
            tracking_number: tracking_number.get_untracked().trim().to_string(),
            notes: notes.get_untracked().trim().to_string(),
            closure_override_reason: opt_trimmed(&override_reason.get_untracked()),
            expected_updated_at: Some(dn.updated_at),
            ship_to: Some(DeliveryShipToInput {
                name: to_name,
                street: ship_street.get_untracked().trim().to_string(),
                postal_code: ship_postal.get_untracked().trim().to_string(),
                city: ship_city.get_untracked().trim().to_string(),
                country_code: to_country,
            }),
            lines: Some(lines),
        })
    };

    let save_delivery = Callback::new(move |()| {
        let Some(dn) = note.get_untracked() else {
            return;
        };
        let payload = match build_update(&dn) {
            Ok(p) => p,
            Err(msg) => {
                fb.fail(msg);
                return;
            }
        };
        busy.set(true);
        fb.clear();
        let id = dn.id;
        spawn_api(
            ctx,
            move |client| async move { client.update_delivery(id, &payload).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(saved) => {
                        apply_note(saved);
                        fb.ok("Saved delivery note.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let ship_now = Callback::new(move |()| {
        let Some(dn) = note.get_untracked() else {
            return;
        };
        let id = dn.id;
        let car = opt_trimmed(&carrier.get_untracked());
        let trk = opt_trimmed(&tracking_number.get_untracked());
        let maybe_update = if can_write.get_untracked() {
            match build_update(&dn) {
                Ok(u) => Some(u),
                Err(msg) => {
                    ship_confirm.set(false);
                    fb.fail(msg);
                    return;
                }
            }
        } else {
            None
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                if let Some(u) = maybe_update {
                    client.update_delivery(id, &u).await?;
                }
                client
                    .ship_delivery(
                        id,
                        &ShipDeliveryInput {
                            carrier: car,
                            tracking_number: trk,
                        },
                    )
                    .await
            },
            move |res| {
                set_alive(busy, false);
                ship_confirm.set(false);
                match res {
                    Ok(shipped) => {
                        apply_note(shipped);
                        fb.ok("Delivery shipped.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let cancel_now = Callback::new(move |()| {
        let Some(id) = delivery_id.get_untracked() else {
            return;
        };
        let reason = cancel_reason.get_untracked().trim().to_string();
        if reason.is_empty() {
            fb.fail("Provide a cancellation reason.");
            return;
        }
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .cancel_delivery(id, &CancelDeliveryInput { reason })
                    .await
            },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(cancelled) => {
                        cancel_open.set(false);
                        apply_note(cancelled);
                        fb.ok("Delivery cancelled.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let download_pdf = Callback::new(move |()| {
        let Some(dn) = note.get_untracked() else {
            return;
        };
        let lang = opt_trimmed(&pdf_lang.get_untracked());
        let id = dn.id;
        download_api_pdf(
            ctx,
            fb,
            format!("{}.pdf", dn.number),
            move |client| async move {
                client
                    .download_delivery_pdf(id, &DeliveryPdfParams { lang })
                    .await
            },
        );
    });

    // Serial unit search effect. Only the newest search is shown, so a late answer for another
    // line or an older query cannot offer its serials in the picker that is open now.
    let serial_guard = RequestGuard::new();
    Effect::new(move |_| {
        let token = serial_guard.bump();
        let Some(draft) = serial_line.get() else {
            serial_choices.set(Vec::new());
            serial_loading.set(false);
            return;
        };
        let Some(dn_id) = delivery_id.get() else {
            serial_loading.set(false);
            return;
        };
        let line_id = draft.line.id;
        let q = opt_trimmed(&serial_query.get());
        serial_loading.set(true);
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .list_delivery_line_serial_units(dn_id, line_id, &SerialUnitParams { q })
                    .await
            },
            move |res| {
                if !serial_guard.is_current(token) {
                    return;
                }
                set_alive(serial_loading, false);
                match res {
                    Ok(list) => serial_choices.set(list),
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let cancel_footer = ViewFn::from(move || {
        view! {
            <button type="button" class="tc-btn" on:click=move |_| cancel_open.set(false)>"Close"</button>
            <button
                type="button"
                class="tc-btn tc-btn-danger"
                data-target="delivery-cancel-submit"
                disabled=move || busy.get()
                on:click=move |_| cancel_now.run(())
            >
                "Cancel delivery"
            </button>
        }
    });

    view! {
        <div data-target="delivery-detail-page" class="tc-stack-md">
            <div class="tc-flex-center">
                <A href=app_href("/delivery") attr:class="tc-btn tc-btn-ghost tc-btn-sm" attr:data-target="delivery-back">
                    "← Deliveries"
                </A>
            </div>

            <FeedbackView fb=fb prefix="delivery-detail" dismissible=true />

            {move || match note.get() {
                None => view! {
                    <div class="tc-card">
                        <p class="tc-m-0 tc-muted">
                            {if loading.get() { "Loading delivery note..." } else { "Delivery note not found or inaccessible." }}
                        </p>
                    </div>
                }.into_any(),
                Some(dn) => {
                    let is_planned = dn.status == "planned";
                    let badge = delivery_status_badge_class(&dn.status);
                    let editable = is_planned && can_write.get();
                    // What is being picked from a list, or is in a package, stays as it is.
                    let (open_picks, packages) = (dn.open_picks, dn.package_count);
                    let lines_open = editable && open_picks == 0 && packages == 0;
                    let (note_id, oid) = (dn.id, dn.order_id);
                    let closure_warning = dn.closure_warning.clone();

                    view! {
                        <>
                            <div class="tc-page-header">
                                <div>
                                    <div class="tc-row">
                                        <h1 class="tc-page-title tc-mono">{dn.number}</h1>
                                        <span class=badge data-target="delivery-status-badge">{dn.status}</span>
                                        {dn.planned_on_closure.then(|| view! {
                                            <span class="tc-badge tc-badge-warning">"On closure"</span>
                                        })}
                                    </div>
                                    <p class="tc-page-subtitle">
                                        {dn.customer_name}
                                        " · Order "
                                        <A href=app_href(&format!("/orders/{oid}")) attr:class="tc-mono">{dn.order_number}</A>
                                        {format!(" rev {}", dn.order_revision)}
                                        {dn.shipped_at.map(|ts| format!(" · Shipped {}", format_timestamp(ts))).unwrap_or_default()}
                                    </p>
                                </div>
                                <div class="tc-header-actions tc-wrap">
                                    <input
                                        type="text"
                                        class="tc-input"
                                        style="width: 72px;"
                                        placeholder="lang"
                                        data-target="delivery-pdf-lang"
                                        prop:value=move || pdf_lang.get()
                                        on:input=move |ev| pdf_lang.set(event_target_value(&ev))
                                    />
                                    <button
                                        type="button"
                                        class="tc-btn tc-btn-sm"
                                        data-target="delivery-pdf"
                                        on:click=move |_| download_pdf.run(())
                                    >
                                        "Download PDF"
                                    </button>
                                    <Show when=move || is_planned && can_ship.get() || packages != 0>
                                        <A href=app_href(&format!("/delivery/{note_id}/pack")) attr:class="tc-btn tc-btn-sm" attr:data-target="delivery-pack">
                                            {if packages == 0 { "Pack".to_owned() } else { format!("Packages ({packages})") }}
                                        </A>
                                    </Show>
                                    <Show when=move || is_planned && can_write.get()>
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-primary tc-btn-sm"
                                            data-target="delivery-save"
                                            disabled=move || busy.get()
                                            on:click=move |_| save_delivery.run(())
                                        >
                                            "Save"
                                        </button>
                                    </Show>
                                    <Show when=move || is_planned && can_ship.get()>
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-primary tc-btn-sm"
                                            data-target="delivery-ship"
                                            disabled=move || busy.get() || open_picks != 0 || picks.with(Vec::is_empty)
                                            on:click=move |_| ship_confirm.set(true)
                                        >
                                            "Ship"
                                        </button>
                                    </Show>
                                    <Show when=move || is_planned && can_write.get()>
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-danger tc-btn-sm"
                                            data-target="delivery-cancel"
                                            disabled=move || busy.get()
                                            on:click=move |_| {
                                                cancel_reason.set(String::new());
                                                cancel_open.set(true);
                                            }
                                        >
                                            "Cancel"
                                        </button>
                                    </Show>
                                </div>
                            </div>

                            {closure_warning.map(|cw| {
                                let next_day = cw.next_open_day.to_string();
                                let next_day_btn = next_day.clone();
                                let cur_pol = policy.get();
                                view! {
                                    <div class="tc-alert-error tc-stack-xs" role="status" data-target="delivery-closure-warning">
                                        <div>
                                            {format!(
                                                "Customer closure ({} to {}, {}). Next open day: {}",
                                                cw.closure.starts_on,
                                                cw.closure.ends_on,
                                                cw.closure.kind,
                                                next_day
                                            )}
                                        </div>
                                        {(cur_pol == "block").then(|| view! {
                                            <div><strong>"Company policy blocks saving on closure dates."</strong></div>
                                        })}
                                        {(cur_pol == "override" && !can_override.get()).then(|| view! {
                                            <div>"Requires delivery.override_closure permission to override."</div>
                                        })}
                                        <div>
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-sm"
                                                data-target="delivery-use-next-open-day"
                                                on:click=move |_| planned_date.set(next_day_btn.clone())
                                            >
                                                {format!("Use {next_day}")}
                                            </button>
                                        </div>
                                    </div>
                                }
                            })}

                            <div class="tc-card">
                                <h2 class="tc-m-0 tc-mb-sm tc-fs-15">"Dispatch & Ship-To"</h2>
                                <div class="tc-form-grid">
                                    <div class="tc-field">
                                        <label class="tc-label" for="dn-planned">"Planned date (YYYY-MM-DD)"</label>
                                        <input
                                            id="dn-planned"
                                            data-target="delivery-planned-date"
                                            class="tc-input"
                                            type="text"
                                            disabled=move || !editable
                                            prop:value=move || planned_date.get()
                                            on:input=move |ev| planned_date.set(event_target_value(&ev))
                                        />
                                    </div>
                                    <div class="tc-field">
                                        <label class="tc-label" for="dn-carrier">"Carrier"</label>
                                        <input
                                            id="dn-carrier"
                                            data-target="delivery-carrier"
                                            class="tc-input"
                                            type="text"
                                            disabled=move || !editable
                                            prop:value=move || carrier.get()
                                            on:input=move |ev| carrier.set(event_target_value(&ev))
                                        />
                                    </div>
                                    <div class="tc-field">
                                        <label class="tc-label" for="dn-tracking">"Tracking number"</label>
                                        <input
                                            id="dn-tracking"
                                            data-target="delivery-tracking"
                                            class="tc-input"
                                            type="text"
                                            disabled=move || !editable
                                            prop:value=move || tracking_number.get()
                                            on:input=move |ev| tracking_number.set(event_target_value(&ev))
                                        />
                                    </div>
                                    <div class="tc-field">
                                        <label class="tc-label" for="dn-override-reason">"Closure override reason"</label>
                                        <input
                                            id="dn-override-reason"
                                            data-target="delivery-override-reason"
                                            class="tc-input"
                                            type="text"
                                            disabled=move || !editable
                                            prop:value=move || override_reason.get()
                                            on:input=move |ev| override_reason.set(event_target_value(&ev))
                                        />
                                    </div>
                                    <div class="tc-field tc-form-span-2">
                                        <label class="tc-label" for="dn-ship-name">"Recipient name *"</label>
                                        <input
                                            id="dn-ship-name"
                                            data-target="delivery-ship-name"
                                            class="tc-input"
                                            type="text"
                                            disabled=move || !editable
                                            prop:value=move || ship_name.get()
                                            on:input=move |ev| ship_name.set(event_target_value(&ev))
                                        />
                                    </div>
                                    <div class="tc-field tc-form-span-2">
                                        <label class="tc-label" for="dn-ship-street">"Street"</label>
                                        <input
                                            id="dn-ship-street"
                                            data-target="delivery-ship-street"
                                            class="tc-input"
                                            type="text"
                                            disabled=move || !editable
                                            prop:value=move || ship_street.get()
                                            on:input=move |ev| ship_street.set(event_target_value(&ev))
                                        />
                                    </div>
                                    <div class="tc-field">
                                        <label class="tc-label" for="dn-ship-postal">"Postal code"</label>
                                        <input
                                            id="dn-ship-postal"
                                            data-target="delivery-ship-postal"
                                            class="tc-input"
                                            type="text"
                                            disabled=move || !editable
                                            prop:value=move || ship_postal.get()
                                            on:input=move |ev| ship_postal.set(event_target_value(&ev))
                                        />
                                    </div>
                                    <div class="tc-field">
                                        <label class="tc-label" for="dn-ship-city">"City"</label>
                                        <input
                                            id="dn-ship-city"
                                            data-target="delivery-ship-city"
                                            class="tc-input"
                                            type="text"
                                            disabled=move || !editable
                                            prop:value=move || ship_city.get()
                                            on:input=move |ev| ship_city.set(event_target_value(&ev))
                                        />
                                    </div>
                                    <div class="tc-field">
                                        <label class="tc-label" for="dn-ship-country">"Country code *"</label>
                                        <input
                                            id="dn-ship-country"
                                            data-target="delivery-ship-country"
                                            class="tc-input"
                                            type="text"
                                            disabled=move || !editable
                                            prop:value=move || ship_country.get()
                                            on:input=move |ev| ship_country.set(event_target_value(&ev))
                                        />
                                    </div>
                                    <div class="tc-field">
                                        <label class="tc-label" for="dn-notes">"Notes"</label>
                                        <input
                                            id="dn-notes"
                                            data-target="delivery-notes"
                                            class="tc-input"
                                            type="text"
                                            disabled=move || !editable
                                            prop:value=move || notes.get()
                                            on:input=move |ev| notes.set(event_target_value(&ev))
                                        />
                                    </div>
                                </div>
                            </div>

                            <div class="tc-card">
                                <h2 class="tc-m-0 tc-mb-sm tc-fs-15">"Picking lines"</h2>
                                {(open_picks != 0).then(|| view! {
                                    <p class="tc-muted" data-target="being-picked">
                                        {format!("Still to be picked from a pick list: {open_picks}. The lines cannot change until then.")}
                                    </p>
                                })}
                                <div class="tc-table-wrap">
                                    <table class="tc-table">
                                        <thead>
                                            <tr>
                                                <th>"#"</th>
                                                <th>"Product"</th>
                                                <th>"Location"</th>
                                                <th>"Lot / Serial"</th>
                                                <th class="tc-num">"Quantity"</th>
                                                <Show when=move || lines_open><th>"Actions"</th></Show>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {move || {
                                                let list = picks.get();
                                                if list.is_empty() {
                                                    return view! {
                                                        <tr><td colspan="6" class="tc-muted">"No lines on this delivery note."</td></tr>
                                                    }.into_any();
                                                }
                                                list.into_iter().map(|p| {
                                                    let lid = p.line.id;
                                                    let is_serial = p.line.tracking == "serial";
                                                    let qty_sig = p.quantity;
                                                    let s_num = p.serial_number;
                                                    let lot_num = p.line.lot_number.clone();
                                                    let draft_sv = StoredValue::new(p.clone());
                                                    view! {
                                                        <tr data-target=format!("delivery-line-{lid}")>
                                                            <td class="tc-mono">{p.line.position}</td>
                                                            <td>
                                                                <span class="tc-mono">{p.line.product_code}</span>
                                                                " · "
                                                                {p.line.product_name}
                                                            </td>
                                                            <td>{p.line.location}</td>
                                                            <td>
                                                                <div style="display: flex; align-items: center; gap: 6px; flex-wrap: wrap;">
                                                                    {lot_num.map(|l| view! { <span class="tc-badge tc-mono">{format!("Lot {l}")}</span> })}
                                                                    {move || s_num.get().map(|s| view! { <span class="tc-badge tc-mono">{format!("SN {s}")}</span> })}
                                                                    {(is_serial && lines_open).then(|| view! {
                                                                        <button
                                                                            type="button"
                                                                            class="tc-btn tc-btn-sm"
                                                                            data-target=format!("delivery-serial-pick-{lid}")
                                                                            on:click=move |_| {
                                                                                serial_query.set(String::new());
                                                                                serial_choices.set(Vec::new());
                                                                                serial_line.set(Some(draft_sv.get_value()));
                                                                            }
                                                                        >
                                                                            "Assign serial"
                                                                        </button>
                                                                    })}
                                                                </div>
                                                            </td>
                                                            <td class="tc-num">
                                                                {if lines_open && !is_serial {
                                                                    view! {
                                                                        <input
                                                                            type="text"
                                                                            inputmode="decimal"
                                                                            class="tc-input tc-num"
                                                                            style="width: 84px; padding: 4px 6px;"
                                                                            data-target=format!("delivery-line-qty-{lid}")
                                                                            prop:value=move || qty_sig.get()
                                                                            on:input=move |ev| qty_sig.set(event_target_value(&ev))
                                                                        />
                                                                    }.into_any()
                                                                } else {
                                                                    view! {
                                                                        <span>{move || format!("{} {}", qty_sig.get(), p.line.unit)}</span>
                                                                    }.into_any()
                                                                }}
                                                            </td>
                                                            <Show when=move || lines_open>
                                                                <td>
                                                                    <button
                                                                        type="button"
                                                                        class="tc-btn tc-btn-sm tc-btn-ghost"
                                                                        data-target=format!("delivery-line-remove-{lid}")
                                                                        on:click=move |_| picks.update(|v| v.retain(|x| x.line.id != lid))
                                                                    >
                                                                        "Remove"
                                                                    </button>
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
                        </>
                    }.into_any()
                }
            }}

            <ConfirmDialog
                open=ship_confirm
                title="Ship delivery note"
                message="Confirm shipping this delivery note and deduct picked quantities from stock?"
                confirm_label="Ship now"
                busy=busy
                target="delivery-ship-confirm"
                on_confirm=ship_now
                on_cancel=Callback::new(move |()| ship_confirm.set(false))
            />

            <Modal
                open=cancel_open
                title="Cancel delivery note"
                target="delivery-cancel-modal"
                on_close=Callback::new(move |()| cancel_open.set(false))
                footer=cancel_footer
            >
                <div class="tc-field">
                    <label class="tc-label" for="dn-cancel-reason">"Cancellation reason *"</label>
                    <input
                        id="dn-cancel-reason"
                        data-target="delivery-cancel-reason"
                        class="tc-input"
                        type="text"
                        prop:value=move || cancel_reason.get()
                        on:input=move |ev| cancel_reason.set(event_target_value(&ev))
                    />
                </div>
            </Modal>

            <Modal
                open=Signal::derive(move || serial_line.get().is_some())
                title="Choose serial unit"
                target="delivery-serial-modal"
                on_close=Callback::new(move |()| serial_line.set(None))
            >
                <div class="tc-stack-sm">
                    <input
                        type="search"
                        class="tc-input"
                        placeholder="Search serial numbers..."
                        data-target="delivery-serial-search"
                        prop:value=move || serial_query.get()
                        on:input=move |ev| serial_query.set(event_target_value(&ev))
                    />
                    {move || {
                        let list = serial_choices.get();
                        if serial_loading.get() {
                            return view! { <p class="tc-m-0 tc-muted">"Searching serial units..."</p> }.into_any();
                        }
                        if list.is_empty() {
                            return view! { <p class="tc-m-0 tc-muted">"No matching serial units found."</p> }.into_any();
                        }
                        view! {
                            <div style="display: flex; flex-direction: column; gap: 4px; max-height: 260px; overflow-y: auto;">
                                {list.into_iter().map(|ch| {
                                    let cid = ch.id;
                                    let snum = ch.serial_number.clone();
                                    view! {
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-sm tc-btn-ghost tc-mono"
                                            style="justify-content: flex-start;"
                                            data-target=format!("delivery-serial-choice-{cid}")
                                            on:click=move |_| {
                                                if let Some(d) = serial_line.get_untracked() {
                                                    d.serial_unit_id.set(Some(cid));
                                                    d.serial_number.set(Some(snum.clone()));
                                                }
                                                serial_line.set(None);
                                            }
                                        >
                                            {ch.serial_number}
                                        </button>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_any()
                    }}
                </div>
            </Modal>
        </div>
    }
}
