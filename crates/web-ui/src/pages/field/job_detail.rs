//! Field service job detail screen (`/jobs/:id`): tasks checklist, work/travel logs,
//! parts, installed equipment, photos, customer signature / refusal, and PDF report.

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;
use rust_decimal::Decimal;
use tradocraft_api_client::field::{
    CompleteInput, CustomerEquipment, DeclinedInput, DoneInput, EquipmentInput, JobDetail,
    JobInput, JobPhotoUploadParams, JobReportParams, PartInput, ReasonInput, SignatureUploadParams,
    TaskInput, WorkLogInput,
};
use tradocraft_api_client::products::{ListProductsParams, Product};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::files::{begin_file_read, download_api_file, download_api_pdf};
use crate::components::inputs::{api_picker_search, DecimalInput, SearchPicker};
use crate::components::modal::Modal;
use crate::components::shell::app_href;
use crate::pages::field::{
    format_datetime_local, job_status_badge_class, job_status_label, parse_datetime_local,
    JOB_KINDS, JOB_PRIORITIES,
};
use crate::pages::{opt_trimmed, parse_decimal};
use crate::state::AppContext;

const MAX_FILE_BYTES: usize = 10 * 1024 * 1024;

#[component]
pub fn FieldJobDetailPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let params = use_params_map();

    let job_id = Memo::new(move |_| {
        params.with(|p| p.get("id").and_then(|raw| Uuid::parse_str(raw.trim()).ok()))
    });

    let detail = RwSignal::new(Option::<JobDetail>::None);
    let customer_units = RwSignal::new(Vec::<CustomerEquipment>::new());
    let loading = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let reload = RwSignal::new(0_u64);
    let fb = Feedback::new();
    let guard = RequestGuard::new();

    // Task add form
    let new_task_desc = RwSignal::new(String::new());

    // Work log form
    let log_kind = RwSignal::new("work".to_string());
    let log_start = RwSignal::new(String::new());
    let log_end = RwSignal::new(String::new());
    let log_notes = RwSignal::new(String::new());

    // Part add form
    let part_product = RwSignal::new(Option::<Product>::None);
    let part_desc = RwSignal::new(String::new());
    let part_qty = RwSignal::new("1".to_string());
    let part_unit = RwSignal::new("pcs".to_string());
    let part_billable = RwSignal::new(true);

    // Equipment add
    let eq_select = RwSignal::new(String::new());

    // Photo & Signature
    let photo_caption = RwSignal::new(String::new());
    let sig_signer = RwSignal::new(String::new());
    let decline_open = RwSignal::new(false);
    let decline_signer = RwSignal::new(String::new());
    let decline_reason = RwSignal::new(String::new());

    // Complete / Cancel / Edit modals
    let complete_open = RwSignal::new(false);
    let complete_notes = RwSignal::new(String::new());
    let cancel_open = RwSignal::new(false);
    let cancel_reason = RwSignal::new(String::new());
    let edit_open = RwSignal::new(false);
    let edit_title = RwSignal::new(String::new());
    let edit_kind = RwSignal::new("maintenance".to_string());
    let edit_priority = RwSignal::new("normal".to_string());
    let edit_instructions = RwSignal::new(String::new());
    let edit_start = RwSignal::new(String::new());
    let edit_end = RwSignal::new(String::new());

    let can_read = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("field.read"))
        })
    });
    let can_work = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("field.work"))
        })
    });
    let can_plan = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("field.plan"))
        })
    });

    let units_error = RwSignal::new(Option::<String>::None);
    let modal_fb = Feedback::new();

    let load_units = Callback::new(move |cid: Uuid| {
        units_error.set(None);
        spawn_api(
            ctx,
            move |client| async move { client.list_customer_equipment(cid).await },
            move |res| {
                let matches_job = detail.get_untracked().is_some_and(|d| {
                    Some(d.job.id) == job_id.get_untracked() && d.job.customer_id == cid
                });
                if !matches_job {
                    return;
                }
                match res {
                    Ok(units) => {
                        units_error.set(None);
                        customer_units.set(units);
                    }
                    Err(err) => {
                        units_error.set(Some(err.user_message()));
                    }
                }
            },
        );
    });

    Effect::new(move |_| {
        let _tick = reload.get();
        let id_opt = job_id.get();
        detail.set(None);
        customer_units.set(Vec::new());
        units_error.set(None);
        complete_open.set(false);
        cancel_open.set(false);
        decline_open.set(false);
        edit_open.set(false);
        modal_fb.clear();
        let Some(id) = id_opt else {
            return;
        };
        if !can_read.get() {
            return;
        }
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            move |client| async move { client.get_field_job(id).await },
            move |res| {
                if !guard.is_current(token) || job_id.get_untracked() != Some(id) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok(d) => {
                        let cid = d.job.customer_id;
                        detail.set(Some(d));
                        load_units.run(cid);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let start_job = Callback::new(move |()| {
        let Some(id) = job_id.get_untracked() else {
            return;
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.start_field_job(id).await },
            move |res| {
                set_alive(busy, false);
                if job_id.get_untracked() != Some(id) {
                    return;
                }
                match res {
                    Ok(updated) => {
                        detail.set(Some(updated));
                        fb.ok("Started field job.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let reopen_job = Callback::new(move |()| {
        let Some(id) = job_id.get_untracked() else {
            return;
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.reopen_field_job(id).await },
            move |res| {
                set_alive(busy, false);
                if job_id.get_untracked() != Some(id) {
                    return;
                }
                match res {
                    Ok(updated) => {
                        detail.set(Some(updated));
                        fb.ok("Reopened field job.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let submit_complete = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(id) = job_id.get_untracked() else {
            return;
        };
        let notes = complete_notes.get_untracked().trim().to_string();
        if notes.is_empty() {
            modal_fb.fail("Completion notes are required.");
            return;
        }
        let body = CompleteInput { notes };
        busy.set(true);
        modal_fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.complete_field_job(id, &body).await },
            move |res| {
                set_alive(busy, false);
                if job_id.get_untracked() != Some(id) {
                    return;
                }
                match res {
                    Ok(updated) => {
                        complete_open.set(false);
                        detail.set(Some(updated));
                        fb.ok("Completed field job.");
                    }
                    Err(err) => {
                        modal_fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let submit_cancel = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(id) = job_id.get_untracked() else {
            return;
        };
        let body = ReasonInput {
            reason: opt_trimmed(&cancel_reason.get_untracked()),
        };
        busy.set(true);
        modal_fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.cancel_field_job(id, &body).await },
            move |res| {
                set_alive(busy, false);
                if job_id.get_untracked() != Some(id) {
                    return;
                }
                match res {
                    Ok(updated) => {
                        cancel_open.set(false);
                        detail.set(Some(updated));
                        fb.ok("Cancelled field job.");
                    }
                    Err(err) => {
                        modal_fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let open_edit_modal = Callback::new(move |()| {
        let Some(d) = detail.get_untracked() else {
            return;
        };
        edit_title.set(d.job.title);
        edit_kind.set(d.job.kind);
        edit_priority.set(d.job.priority);
        edit_instructions.set(d.job.instructions);
        edit_start.set(format_datetime_local(d.job.scheduled_start));
        edit_end.set(format_datetime_local(d.job.scheduled_end));
        edit_open.set(true);
    });

    let submit_edit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(d) = detail.get_untracked() else {
            return;
        };
        let title = edit_title.get_untracked().trim().to_string();
        if title.is_empty() {
            fb.fail("Title is required.");
            return;
        }
        let start = match parse_datetime_local(&edit_start.get_untracked()) {
            Ok(v) => v,
            Err(msg) => {
                fb.fail(msg);
                return;
            }
        };
        let end = match parse_datetime_local(&edit_end.get_untracked()) {
            Ok(v) => v,
            Err(msg) => {
                fb.fail(msg);
                return;
            }
        };
        let body = JobInput {
            kind: Some(edit_kind.get_untracked()),
            priority: Some(edit_priority.get_untracked()),
            title,
            instructions: opt_trimmed(&edit_instructions.get_untracked()),
            customer_id: d.job.customer_id,
            contact_id: d.job.contact_id,
            ticket_id: d.job.ticket_id,
            repair_id: d.job.repair_id,
            site_name: Some(d.job.site_name),
            street: Some(d.job.street),
            postal_code: Some(d.job.postal_code),
            city: Some(d.job.city),
            country_code: (!d.job.country_code.is_empty()).then_some(d.job.country_code),
            latitude: d.job.latitude,
            longitude: d.job.longitude,
            scheduled_start: start,
            scheduled_end: end,
            technician_ids: Some(d.job.technicians.into_iter().map(|t| t.user_id).collect()),
            tasks: None,
        };
        let id = d.job.id;
        busy.set(true);
        modal_fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.update_field_job(id, &body).await },
            move |res| {
                set_alive(busy, false);
                if job_id.get_untracked() != Some(id) {
                    return;
                }
                match res {
                    Ok(updated) => {
                        edit_open.set(false);
                        detail.set(Some(updated));
                        fb.ok("Saved job changes.");
                    }
                    Err(err) => {
                        modal_fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let toggle_task = Callback::new(move |(task_id, done): (Uuid, bool)| {
        let Some(id) = job_id.get_untracked() else {
            return;
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .set_field_job_task_done(id, task_id, &DoneInput { done })
                    .await
            },
            move |res| {
                set_alive(busy, false);
                if job_id.get_untracked() != Some(id) {
                    return;
                }
                match res {
                    Ok(updated) => detail.set(Some(updated)),
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let submit_task = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(id) = job_id.get_untracked() else {
            return;
        };
        let desc = new_task_desc.get_untracked().trim().to_string();
        if desc.is_empty() {
            fb.fail("Task description is required.");
            return;
        }
        let body = TaskInput {
            description: desc,
            client_id: Some(Uuid::new_v4()),
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.add_field_job_task(id, &body).await },
            move |res| {
                set_alive(busy, false);
                if job_id.get_untracked() != Some(id) {
                    return;
                }
                match res {
                    Ok(updated) => {
                        new_task_desc.set(String::new());
                        detail.set(Some(updated));
                        fb.ok("Added checklist task.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let submit_work_log = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(id) = job_id.get_untracked() else {
            return;
        };
        let started_at = match parse_datetime_local(&log_start.get_untracked()) {
            Ok(Some(dt)) => dt,
            Ok(None) => {
                fb.fail("Start time is required.");
                return;
            }
            Err(msg) => {
                fb.fail(msg);
                return;
            }
        };
        let ended_at = match parse_datetime_local(&log_end.get_untracked()) {
            Ok(Some(dt)) => dt,
            Ok(None) => {
                fb.fail("End time is required.");
                return;
            }
            Err(msg) => {
                fb.fail(msg);
                return;
            }
        };
        let body = WorkLogInput {
            id: Some(Uuid::new_v4()),
            kind: Some(log_kind.get_untracked()),
            started_at,
            ended_at,
            notes: opt_trimmed(&log_notes.get_untracked()),
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.add_field_job_work_log(id, &body).await },
            move |res| {
                set_alive(busy, false);
                if job_id.get_untracked() != Some(id) {
                    return;
                }
                match res {
                    Ok(updated) => {
                        log_notes.set(String::new());
                        detail.set(Some(updated));
                        fb.ok("Logged time.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let submit_part = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(id) = job_id.get_untracked() else {
            return;
        };
        let prod = part_product.get_untracked();
        let desc = opt_trimmed(&part_desc.get_untracked());
        if prod.is_none() && desc.is_none() {
            fb.fail("Select a product or enter a part description.");
            return;
        }
        let qty = match parse_decimal("Quantity", &part_qty.get_untracked(), Decimal::ONE) {
            Ok(v) if v > Decimal::ZERO => v,
            Ok(_) => {
                fb.fail("Quantity must be greater than zero.");
                return;
            }
            Err(msg) => {
                fb.fail(msg);
                return;
            }
        };
        let body = PartInput {
            id: Some(Uuid::new_v4()),
            product_id: prod.map(|p| p.id),
            description: desc,
            quantity: qty,
            unit: opt_trimmed(&part_unit.get_untracked()),
            serial_unit_id: None,
            billable: Some(part_billable.get_untracked()),
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.add_field_job_part(id, &body).await },
            move |res| {
                set_alive(busy, false);
                if job_id.get_untracked() != Some(id) {
                    return;
                }
                match res {
                    Ok(updated) => {
                        part_product.set(None);
                        part_desc.set(String::new());
                        part_qty.set("1".to_string());
                        detail.set(Some(updated));
                        fb.ok("Added part.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let delete_part = Callback::new(move |part_id: Uuid| {
        let Some(id) = job_id.get_untracked() else {
            return;
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.delete_field_job_part(id, part_id).await },
            move |res| {
                set_alive(busy, false);
                if job_id.get_untracked() != Some(id) {
                    return;
                }
                match res {
                    Ok(updated) => {
                        detail.set(Some(updated));
                        fb.ok("Removed part.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let add_equipment = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(id) = job_id.get_untracked() else {
            return;
        };
        let Ok(unit_id) = Uuid::parse_str(eq_select.get_untracked().trim()) else {
            fb.fail("Select an equipment unit.");
            return;
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .add_field_job_equipment(
                        id,
                        &EquipmentInput {
                            serial_unit_id: unit_id,
                        },
                    )
                    .await
            },
            move |res| {
                set_alive(busy, false);
                if job_id.get_untracked() != Some(id) {
                    return;
                }
                match res {
                    Ok(updated) => {
                        eq_select.set(String::new());
                        detail.set(Some(updated));
                        fb.ok("Linked equipment to job.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let remove_equipment = Callback::new(move |unit_id: Uuid| {
        let Some(id) = job_id.get_untracked() else {
            return;
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.delete_field_job_equipment(id, unit_id).await },
            move |res| {
                set_alive(busy, false);
                if job_id.get_untracked() != Some(id) {
                    return;
                }
                match res {
                    Ok(updated) => {
                        detail.set(Some(updated));
                        fb.ok("Unlinked equipment.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let on_upload_photo = move |ev: leptos::ev::Event| {
        let Some(id) = job_id.get_untracked() else {
            return;
        };
        let caption = opt_trimmed(&photo_caption.get_untracked());
        begin_file_read(
            ev,
            MAX_FILE_BYTES,
            "Photo must be 10 MB or smaller.",
            move |res| {
                let picked = match res {
                    Ok(f) => f,
                    Err(msg) => {
                        if !msg.is_empty() {
                            fb.fail(msg);
                        }
                        return;
                    }
                };
                busy.set(true);
                let params = JobPhotoUploadParams {
                    caption,
                    filename: Some(picked.name),
                    client_id: Some(Uuid::new_v4()),
                };
                spawn_api(
                    ctx,
                    move |client| async move {
                        client
                            .upload_field_job_photo(id, &params, picked.bytes)
                            .await
                    },
                    move |res| {
                        set_alive(busy, false);
                        if job_id.get_untracked() != Some(id) {
                            return;
                        }
                        match res {
                            Ok(updated) => {
                                photo_caption.set(String::new());
                                detail.set(Some(updated));
                                fb.ok("Uploaded job photo.");
                            }
                            Err(err) => {
                                fb.fail(err.user_message());
                            }
                        }
                    },
                );
            },
        );
    };

    let on_upload_signature = move |ev: leptos::ev::Event| {
        let Some(id) = job_id.get_untracked() else {
            return;
        };
        let signer = sig_signer.get_untracked().trim().to_string();
        if signer.is_empty() {
            fb.fail("Enter signer name before uploading signature PNG.");
            return;
        }
        begin_file_read(
            ev,
            MAX_FILE_BYTES,
            "Signature PNG must be 10 MB or smaller.",
            move |res| {
                let picked = match res {
                    Ok(f) => f,
                    Err(msg) => {
                        if !msg.is_empty() {
                            fb.fail(msg);
                        }
                        return;
                    }
                };
                busy.set(true);
                let params = SignatureUploadParams {
                    signer_name: signer,
                    client_id: Some(Uuid::new_v4()),
                };
                spawn_api(
                    ctx,
                    move |client| async move {
                        client
                            .upload_field_job_signature(id, &params, picked.bytes)
                            .await
                    },
                    move |res| {
                        set_alive(busy, false);
                        if job_id.get_untracked() != Some(id) {
                            return;
                        }
                        match res {
                            Ok(updated) => {
                                detail.set(Some(updated));
                                fb.ok("Recorded customer signature.");
                            }
                            Err(err) => {
                                fb.fail(err.user_message());
                            }
                        }
                    },
                );
            },
        );
    };

    let submit_decline = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(id) = job_id.get_untracked() else {
            return;
        };
        let reason = decline_reason.get_untracked().trim().to_string();
        if reason.is_empty() {
            modal_fb.fail("Decline reason is required.");
            return;
        }
        let body = DeclinedInput {
            signer_name: opt_trimmed(&decline_signer.get_untracked()),
            reason,
        };
        busy.set(true);
        modal_fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.decline_field_job_signature(id, &body).await },
            move |res| {
                set_alive(busy, false);
                if job_id.get_untracked() != Some(id) {
                    return;
                }
                match res {
                    Ok(updated) => {
                        decline_open.set(false);
                        detail.set(Some(updated));
                        fb.ok("Recorded signature refusal.");
                    }
                    Err(err) => {
                        modal_fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let download_report = Callback::new(move |(id, number): (Uuid, String)| {
        download_api_pdf(
            ctx,
            fb,
            format!("{number}-report.pdf"),
            move |client| async move {
                client
                    .get_field_job_report(id, &JobReportParams::default())
                    .await
            },
        );
    });

    let send_report = Callback::new(move |id: Uuid| {
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.send_field_job_report(id).await },
            move |res| {
                set_alive(busy, false);
                if job_id.get_untracked() != Some(id) {
                    return;
                }
                match res {
                    Ok(updated) => {
                        detail.set(Some(updated));
                        fb.ok("Sent service report email.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let search_products = api_picker_search(ctx, |client, query| async move {
        let mut params = ListProductsParams::new().active(true).limit(20);
        if !query.trim().is_empty() {
            params = params.q(query);
        }
        client.list_products(&params).await.map(|p| p.items)
    });

    view! {
        <div data-target="field-job-detail-page" class="tc-stack-md">
            <div class="tc-flex-center">
                <A href=app_href("/jobs") attr:class="tc-btn tc-btn-ghost tc-btn-sm" attr:data-target="field-job-back">
                    "← Field jobs"
                </A>
            </div>

            <FeedbackView fb prefix="field-job-detail" dismissible=true />

            <Show
                when=move || !loading.get()
                fallback=|| view! { <p class="tc-muted">"Loading field job…"</p> }
            >
                {move || detail.get().filter(|d| Some(d.job.id) == job_id.get()).map(|d| {
                    let j = d.job.clone();
                    let jid = j.id;
                    let jnum = j.number.clone();
                    let cid = j.customer_id;
                    let is_planned = j.status == "planned";
                    let is_in_progress = j.status == "in_progress";
                    let is_completed = j.status == "completed";
                    let is_closed = matches!(j.status.as_str(), "completed" | "cancelled");
                    let st_cls = job_status_badge_class(&j.status);
                    let st_lbl = job_status_label(&j.status).to_string();
                    let jnum_pdf = jnum.clone();

                    view! {
                        <>
                            <div class="tc-card">
                                <div class="tc-card-header tc-wrap">
                                    <div>
                                        <div style="display: flex; align-items: center; gap: 8px; flex-wrap: wrap;">
                                            <h1 class="tc-page-title tc-mono tc-m-0">{j.number.clone()}</h1>
                                            <span class=st_cls data-target="field-job-status">{st_lbl}</span>
                                            <span class="tc-badge">{j.kind.clone()}</span>
                                            <span class="tc-badge">{j.priority.clone()}</span>
                                        </div>
                                        <p class="tc-page-subtitle tc-m-0 tc-mt-xs">{j.title.clone()}</p>
                                    </div>
                                    <div class="tc-header-actions tc-wrap">
                                        <Show when=move || is_planned && (can_work.get() || can_plan.get())>
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-primary tc-btn-sm"
                                                disabled=move || busy.get()
                                                data-target="field-job-start"
                                                on:click=move |_| start_job.run(())
                                            >
                                                "Start job"
                                            </button>
                                        </Show>
                                        <Show when=move || is_in_progress && (can_work.get() || can_plan.get())>
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-primary tc-btn-sm"
                                                disabled=move || busy.get()
                                                data-target="field-job-complete"
                                                on:click=move |_| {
                                                    complete_notes.set(String::new());
                                                    complete_open.set(true);
                                                }
                                            >
                                                "Complete job"
                                            </button>
                                        </Show>
                                        <Show when=move || !is_closed && can_plan.get()>
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-danger tc-btn-sm"
                                                disabled=move || busy.get()
                                                data-target="field-job-cancel"
                                                on:click=move |_| {
                                                    cancel_reason.set(String::new());
                                                    cancel_open.set(true);
                                                }
                                            >
                                                "Cancel"
                                            </button>
                                        </Show>
                                        <Show when=move || is_closed && can_plan.get()>
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-sm"
                                                disabled=move || busy.get()
                                                data-target="field-job-reopen"
                                                on:click=move |_| reopen_job.run(())
                                            >
                                                "Reopen"
                                            </button>
                                        </Show>
                                        <Show when=move || can_plan.get()>
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-sm"
                                                disabled=move || busy.get()
                                                data-target="field-job-edit"
                                                on:click=move |_| open_edit_modal.run(())
                                            >
                                                "Edit"
                                            </button>
                                        </Show>
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-sm"
                                            data-target="field-job-pdf"
                                            on:click=move |_| download_report.run((jid, jnum_pdf.clone()))
                                        >
                                            "Report PDF"
                                        </button>
                                        <Show when=move || is_completed && can_plan.get()>
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-sm"
                                                disabled=move || busy.get()
                                                data-target="field-job-send-report"
                                                on:click=move |_| send_report.run(jid)
                                            >
                                                "Send report"
                                            </button>
                                        </Show>
                                    </div>
                                </div>

                                <div class="tc-detail-grid tc-mt-md">
                                    <div>
                                        <strong>"Customer: "</strong>
                                        <A href=app_href(&format!("/jobs/equipment/{cid}")) attr:class="tc-link" attr:data-target="field-job-equipment-link">
                                            {format!("{} (equipment)", j.customer_name)}
                                        </A>
                                    </div>
                                    <div>
                                        <strong>"Site address: "</strong>
                                        {if j.address.is_empty() { "—".to_string() } else { j.address.clone() }}
                                    </div>
                                    <div>
                                        <strong>"Contract: "</strong>
                                        {match (j.contract_id, j.contract_number) {
                                            (Some(ct_id), Some(ct_num)) => view! {
                                                <A href=app_href(&format!("/jobs/contracts/{ct_id}")) attr:class="tc-link tc-mono">{ct_num}</A>
                                            }.into_any(),
                                            _ => view! { <span>"—"</span> }.into_any(),
                                        }}
                                    </div>
                                    <div><strong>"Scheduled: "</strong>{j.scheduled_start.map(format_timestamp).unwrap_or_else(|| "Unscheduled".to_string())}</div>
                                    <div><strong>"Work / Travel: "</strong>{format!("{} min work · {} min travel", d.work_minutes, d.travel_minutes)}</div>
                                    <div><strong>"Instructions: "</strong>{if j.instructions.is_empty() { "—".to_string() } else { j.instructions.clone() }}</div>
                                </div>
                            </div>

                            <div class="tc-card" data-target="field-job-tasks">
                                <h2 class="tc-page-title tc-fs-16 tc-m-0 tc-mb-sm">"Tasks Checklist"</h2>
                                <Show when=move || !is_closed && (can_work.get() || can_plan.get())>
                                    <form class="tc-toolbar tc-mb-sm" on:submit=submit_task>
                                        <input
                                            class="tc-input tc-flex-1"
                                            type="text"
                                            placeholder="Add checklist task…"
                                            data-target="field-task-input"
                                            prop:value=move || new_task_desc.get()
                                            on:input=move |ev| new_task_desc.set(event_target_value(&ev))
                                        />
                                        <button type="submit" class="tc-btn tc-btn-sm tc-btn-primary" disabled=move || busy.get() data-target="field-task-submit">"Add task"</button>
                                    </form>
                                </Show>
                                {if d.tasks.is_empty() {
                                    view! { <p class="tc-muted">"No tasks yet."</p> }.into_any()
                                } else {
                                    view! {
                                        <div style="display: flex; flex-direction: column; gap: 6px;">
                                            {d.tasks.into_iter().map(|t| {
                                                let tid = t.id;
                                                let done_now = t.done;
                                                view! {
                                                    <label class="tc-checkbox-row tc-m-0" data-target=format!("field-task-row-{tid}")>
                                                        <input
                                                            type="checkbox"
                                                            checked=done_now
                                                            disabled=move || busy.get() || is_closed
                                                            data-target=format!("field-task-check-{}", t.position)
                                                            on:change=move |ev| toggle_task.run((tid, event_target_checked(&ev)))
                                                        />
                                                        <span>{t.description}</span>
                                                    </label>
                                                }
                                            }).collect_view()}
                                        </div>
                                    }.into_any()
                                }}
                            </div>

                            <div class="tc-card" data-target="field-job-work-logs">
                                <h2 class="tc-page-title tc-fs-16 tc-m-0 tc-mb-sm">"Work & Travel Logs"</h2>
                                <Show when=move || !is_closed && (can_work.get() || can_plan.get())>
                                    <form class="tc-toolbar" style="flex-wrap: wrap; margin-bottom: var(--space-sm);" on:submit=submit_work_log>
                                        <select
                                            class="tc-select tc-w-auto"
                                            data-target="field-worklog-kind"
                                            prop:value=move || log_kind.get()
                                            on:change=move |ev| log_kind.set(event_target_value(&ev))
                                        >
                                            <option value="work">"Work"</option>
                                            <option value="travel">"Travel"</option>
                                        </select>
                                        <input
                                            class="tc-input tc-w-auto"
                                            type="datetime-local"
                                            title="UTC start time"
                                            data-target="field-worklog-start"
                                            prop:value=move || log_start.get()
                                            on:input=move |ev| log_start.set(event_target_value(&ev))
                                        />
                                        <input
                                            class="tc-input tc-w-auto"
                                            type="datetime-local"
                                            title="UTC end time"
                                            data-target="field-worklog-end"
                                            prop:value=move || log_end.get()
                                            on:input=move |ev| log_end.set(event_target_value(&ev))
                                        />
                                        <input
                                            class="tc-input"
                                            type="text"
                                            placeholder="Notes"
                                            style="flex: 1; min-width: 140px;"
                                            data-target="field-worklog-notes"
                                            prop:value=move || log_notes.get()
                                            on:input=move |ev| log_notes.set(event_target_value(&ev))
                                        />
                                        <button type="submit" class="tc-btn tc-btn-sm tc-btn-primary" disabled=move || busy.get() data-target="field-worklog-submit">"Log time"</button>
                                    </form>
                                </Show>
                                {if d.work_logs.is_empty() {
                                    view! { <p class="tc-muted">"No work logs yet."</p> }.into_any()
                                } else {
                                    view! {
                                        <div class="tc-stack-xs">
                                            {d.work_logs.into_iter().map(|wl| view! {
                                                <div>
                                                    <span class="tc-badge">{wl.kind}</span>
                                                    " "
                                                    <strong>{format!("{} min", wl.minutes)}</strong>
                                                    {format!(" · {} ({} – {})", wl.user_name, format_timestamp(wl.started_at), format_timestamp(wl.ended_at))}
                                                    {(!wl.notes.is_empty()).then(|| format!(" — {}", wl.notes))}
                                                </div>
                                            }).collect_view()}
                                        </div>
                                    }.into_any()
                                }}
                            </div>

                            <div class="tc-card" data-target="field-job-parts">
                                <h2 class="tc-page-title tc-fs-16 tc-m-0 tc-mb-sm">"Parts Used"</h2>
                                <Show when=move || !is_closed && (can_work.get() || can_plan.get())>
                                    <form class="tc-form tc-mb-sm" on:submit=submit_part>
                                        <div class="tc-form-row">
                                            <SearchPicker
                                                search=search_products
                                                selected=part_product
                                                display=Callback::new(|p: Product| format!("{} · {}", p.code, p.name))
                                                label="Catalogue product (optional)"
                                                placeholder="Search product…"
                                                target="field-part-product"
                                            />
                                            <label class="tc-field">
                                                <span>"Description (if custom)"</span>
                                                <input
                                                    class="tc-input"
                                                    type="text"
                                                    data-target="field-part-desc"
                                                    prop:value=move || part_desc.get()
                                                    on:input=move |ev| part_desc.set(event_target_value(&ev))
                                                />
                                            </label>
                                            <DecimalInput
                                                value=part_qty
                                                scale=3
                                                label="Quantity"
                                                target="field-part-qty"
                                            />
                                            <label class="tc-field">
                                                <span>"Unit"</span>
                                                <input
                                                    class="tc-input"
                                                    type="text"
                                                    prop:value=move || part_unit.get()
                                                    on:input=move |ev| part_unit.set(event_target_value(&ev))
                                                />
                                            </label>
                                        </div>
                                        <div class="tc-between">
                                            <label class="tc-checkbox-row tc-m-0">
                                                <input
                                                    type="checkbox"
                                                    prop:checked=move || part_billable.get()
                                                    on:change=move |ev| part_billable.set(event_target_checked(&ev))
                                                />
                                                <span>"Billable"</span>
                                            </label>
                                            <button type="submit" class="tc-btn tc-btn-sm tc-btn-primary" disabled=move || busy.get() data-target="field-part-submit">"Add part"</button>
                                        </div>
                                    </form>
                                </Show>
                                {if d.parts.is_empty() {
                                    view! { <p class="tc-muted">"No parts recorded."</p> }.into_any()
                                } else {
                                    view! {
                                        <div class="tc-table-wrap">
                                            <table class="tc-table">
                                                <thead><tr><th>"Description"</th><th class="tc-num">"Qty"</th><th>"Billable"</th><th></th></tr></thead>
                                                <tbody>
                                                    {d.parts.into_iter().map(|pt| {
                                                        let ptid = pt.id;
                                                        view! {
                                                            <tr>
                                                                <td>{pt.description}</td>
                                                                <td class="tc-num">{format!("{} {}", pt.quantity, pt.unit)}</td>
                                                                <td>{if pt.billable { "Yes" } else { "No" }}</td>
                                                                <td>
                                                                    <Show when=move || !is_closed && (can_work.get() || can_plan.get())>
                                                                        <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| delete_part.run(ptid)>"Remove"</button>
                                                                    </Show>
                                                                </td>
                                                            </tr>
                                                        }
                                                    }).collect_view()}
                                                </tbody>
                                            </table>
                                        </div>
                                    }.into_any()
                                }}
                            </div>

                            <div class="tc-card" data-target="field-job-equipment">
                                <h2 class="tc-page-title tc-fs-16 tc-m-0 tc-mb-sm">"Equipment Serviced"</h2>
                                {move || units_error.get().map(|err| view! {
                                    <div class="tc-toolbar tc-mb-sm" data-target="field-job-units-error">
                                        <span class="tc-muted">{format!("Could not load customer equipment: {err}")}</span>
                                        <button
                                            type="button"
                                            class="tc-btn tc-btn-sm"
                                            on:click=move |_| load_units.run(cid)
                                        >
                                            "Retry"
                                        </button>
                                    </div>
                                })}
                                <Show when=move || !is_closed && (can_work.get() || can_plan.get()) && !customer_units.with(|u| u.is_empty())>
                                    <form class="tc-toolbar tc-mb-sm" on:submit=add_equipment>
                                        <select
                                            class="tc-select tc-flex-1"
                                            prop:value=move || eq_select.get()
                                            on:change=move |ev| eq_select.set(event_target_value(&ev))
                                        >
                                            <option value="">"Link installed unit…"</option>
                                            {move || customer_units.get().into_iter().map(|u| {
                                                let id = u.serial_unit_id.to_string();
                                                view! { <option value=id>{format!("{} · {} ({})", u.serial_number, u.product_name, u.warranty_status)}</option> }
                                            }).collect_view()}
                                        </select>
                                        <button type="submit" class="tc-btn tc-btn-sm">"Link unit"</button>
                                    </form>
                                </Show>
                                {if d.equipment.is_empty() {
                                    view! { <p class="tc-muted">"No equipment units linked to this job."</p> }.into_any()
                                } else {
                                    view! {
                                        <div style="display: flex; flex-direction: column; gap: 6px;">
                                            {d.equipment.into_iter().map(|eq| {
                                                let suid = eq.serial_unit_id;
                                                view! {
                                                    <div class="tc-between">
                                                        <span>
                                                            <strong class="tc-mono">{eq.serial_number}</strong>
                                                            {format!(" · {} ({}) — {}", eq.product_name, eq.product_code, eq.warranty_status)}
                                                        </span>
                                                        <Show when=move || !is_closed && (can_work.get() || can_plan.get())>
                                                            <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| remove_equipment.run(suid)>"Remove"</button>
                                                        </Show>
                                                    </div>
                                                }
                                            }).collect_view()}
                                        </div>
                                    }.into_any()
                                }}
                            </div>

                            <div class="tc-card" data-target="field-job-photos">
                                <div class="tc-card-header tc-wrap">
                                    <h2 class="tc-page-title tc-m-0 tc-fs-16">"Photos"</h2>
                                    <Show when=move || !is_closed && (can_work.get() || can_plan.get())>
                                        <div class="tc-header-actions">
                                            <input
                                                class="tc-input"
                                                type="text"
                                                placeholder="Caption"
                                                style="max-width: 160px;"
                                                prop:value=move || photo_caption.get()
                                                on:input=move |ev| photo_caption.set(event_target_value(&ev))
                                            />
                                            <label class="tc-btn tc-btn-sm" style="position: relative; cursor: pointer;">
                                                "Upload photo"
                                                <input
                                                    type="file"
                                                    accept="image/*"
                                                    style="position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip: rect(0, 0, 0, 0); white-space: nowrap; border: 0;"
                                                    on:change=on_upload_photo
                                                />
                                            </label>
                                        </div>
                                    </Show>
                                </div>
                                {if d.photos.is_empty() {
                                    view! { <p class="tc-muted tc-mt-sm">"No photos attached."</p> }.into_any()
                                } else {
                                    view! {
                                        <div style="display: flex; flex-direction: column; gap: 4px; margin-top: var(--space-sm);">
                                            {d.photos.into_iter().map(|ph| {
                                                let pid = ph.id;
                                                let fname = ph.filename.clone();
                                                view! {
                                                    <div class="tc-between">
                                                        <span>{format!("{} ({})", ph.filename, ph.uploader_name)}</span>
                                                        <button
                                                            type="button"
                                                            class="tc-btn tc-btn-sm"
                                                            on:click=move |_| {
                                                                download_api_file(
                                                                    ctx,
                                                                    fb,
                                                                    fname.clone(),
                                                                    "image/jpeg",
                                                                    move |client| async move { client.get_field_job_photo(jid, pid).await },
                                                                );
                                                            }
                                                        >
                                                            "Download"
                                                        </button>
                                                    </div>
                                                }
                                            }).collect_view()}
                                        </div>
                                    }.into_any()
                                }}
                            </div>

                            <div class="tc-card" data-target="field-job-signature">
                                <div class="tc-card-header tc-wrap">
                                    <h2 class="tc-page-title tc-m-0 tc-fs-16">"Customer Signature"</h2>
                                    <Show when=move || !is_closed && (can_work.get() || can_plan.get())>
                                        <div class="tc-header-actions tc-wrap">
                                            <input
                                                class="tc-input"
                                                type="text"
                                                placeholder="Signer name"
                                                style="max-width: 180px;"
                                                data-target="field-sig-signer"
                                                prop:value=move || sig_signer.get()
                                                on:input=move |ev| sig_signer.set(event_target_value(&ev))
                                            />
                                            <label class="tc-btn tc-btn-sm" style="position: relative; cursor: pointer;">
                                                "Upload PNG signature"
                                                <input
                                                    type="file"
                                                    accept="image/png"
                                                    style="position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip: rect(0, 0, 0, 0); white-space: nowrap; border: 0;"
                                                    on:change=on_upload_signature
                                                />
                                            </label>
                                            <button
                                                type="button"
                                                class="tc-btn tc-btn-sm"
                                                data-target="field-sig-decline-btn"
                                                on:click=move |_| {
                                                    decline_signer.set(String::new());
                                                    decline_reason.set(String::new());
                                                    decline_open.set(true);
                                                }
                                            >
                                                "Decline signature"
                                            </button>
                                        </div>
                                    </Show>
                                </div>
                                {match d.signature {
                                    None => view! { <p class="tc-muted tc-mt-sm">"No signature captured yet."</p> }.into_any(),
                                    Some(sig) if sig.declined => view! {
                                        <div class="tc-notice tc-mt-sm" data-target="field-sig-declined-info">
                                            {format!("Signature declined ({}) — Reason: {}", sig.signer_name, sig.decline_reason)}
                                        </div>
                                    }.into_any(),
                                    Some(sig) => view! {
                                        <div style="display: flex; justify-content: space-between; align-items: center; margin-top: var(--space-sm);">
                                            <span>{format!("Signed by {} at {}", sig.signer_name, format_timestamp(sig.signed_at))}</span>
                                            {sig.has_image.then(|| view! {
                                                <button
                                                    type="button"
                                                    class="tc-btn tc-btn-sm"
                                                    on:click=move |_| {
                                                        download_api_file(
                                                            ctx,
                                                            fb,
                                                            format!("{jnum}-signature.png"),
                                                            "image/png",
                                                            move |client| async move { client.get_field_job_signature(jid).await },
                                                        );
                                                    }
                                                >
                                                    "Download PNG"
                                                </button>
                                            })}
                                        </div>
                                    }.into_any(),
                                }}
                            </div>
                        </>
                    }
                })}
            </Show>

            <Modal
                open=Signal::derive(move || complete_open.get())
                title=Signal::derive(|| "Complete field job".to_string())
                on_close=Callback::new(move |()| complete_open.set(false))
                target="field-job-complete-modal"
            >
                <FeedbackView fb=modal_fb prefix="field-complete" />
                <form class="tc-form" on:submit=submit_complete>
                    <label class="tc-field">
                        <span>"Completion notes *"</span>
                        <textarea
                            class="tc-input"
                            rows="3"
                            required=true
                            data-target="field-complete-notes"
                            prop:value=move || complete_notes.get()
                            on:input=move |ev| complete_notes.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| complete_open.set(false)>"Cancel"</button>
                        <button type="submit" class="tc-btn tc-btn-primary" disabled=move || busy.get() data-target="field-complete-submit">"Complete"</button>
                    </div>
                </form>
            </Modal>

            <Modal
                open=Signal::derive(move || cancel_open.get())
                title=Signal::derive(|| "Cancel field job".to_string())
                on_close=Callback::new(move |()| cancel_open.set(false))
                target="field-job-cancel-modal"
            >
                <FeedbackView fb=modal_fb prefix="field-cancel" />
                <form class="tc-form" on:submit=submit_cancel>
                    <label class="tc-field">
                        <span>"Cancellation reason"</span>
                        <input
                            class="tc-input"
                            type="text"
                            data-target="field-cancel-reason"
                            prop:value=move || cancel_reason.get()
                            on:input=move |ev| cancel_reason.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| cancel_open.set(false)>"Back"</button>
                        <button type="submit" class="tc-btn tc-btn-danger" disabled=move || busy.get() data-target="field-cancel-submit">"Cancel job"</button>
                    </div>
                </form>
            </Modal>

            <Modal
                open=Signal::derive(move || decline_open.get())
                title=Signal::derive(|| "Decline customer signature".to_string())
                on_close=Callback::new(move |()| decline_open.set(false))
                target="field-sig-decline-modal"
            >
                <FeedbackView fb=modal_fb prefix="field-sig-decline" />
                <form class="tc-form" on:submit=submit_decline>
                    <label class="tc-field">
                        <span>"Contact / signer name (optional)"</span>
                        <input
                            class="tc-input"
                            type="text"
                            data-target="field-sig-decline-signer"
                            prop:value=move || decline_signer.get()
                            on:input=move |ev| decline_signer.set(event_target_value(&ev))
                        />
                    </label>
                    <label class="tc-field">
                        <span>"Reason customer declined *"</span>
                        <input
                            class="tc-input"
                            type="text"
                            required=true
                            data-target="field-sig-decline-reason"
                            prop:value=move || decline_reason.get()
                            on:input=move |ev| decline_reason.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| decline_open.set(false)>"Cancel"</button>
                        <button type="submit" class="tc-btn tc-btn-primary" disabled=move || busy.get() data-target="field-sig-decline-submit">"Record refusal"</button>
                    </div>
                </form>
            </Modal>

            <Modal
                open=Signal::derive(move || edit_open.get())
                title=Signal::derive(|| "Edit field job".to_string())
                on_close=Callback::new(move |()| edit_open.set(false))
                target="field-job-edit-modal"
            >
                <FeedbackView fb=modal_fb prefix="field-edit" />
                <form class="tc-form" on:submit=submit_edit>
                    <label class="tc-field">
                        <span>"Title *"</span>
                        <input
                            class="tc-input"
                            type="text"
                            required=true
                            prop:value=move || edit_title.get()
                            on:input=move |ev| edit_title.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Kind"</span>
                            <select
                                class="tc-select"
                                prop:value=move || edit_kind.get()
                                on:change=move |ev| edit_kind.set(event_target_value(&ev))
                            >
                                {JOB_KINDS.iter().map(|(c, l)| view! { <option value=*c>{*l}</option> }).collect_view()}
                            </select>
                        </label>
                        <label class="tc-field">
                            <span>"Priority"</span>
                            <select
                                class="tc-select"
                                prop:value=move || edit_priority.get()
                                on:change=move |ev| edit_priority.set(event_target_value(&ev))
                            >
                                {JOB_PRIORITIES.iter().map(|(c, l)| view! { <option value=*c>{*l}</option> }).collect_view()}
                            </select>
                        </label>
                    </div>
                    <label class="tc-field">
                        <span>"Instructions"</span>
                        <textarea
                            class="tc-input"
                            rows="2"
                            prop:value=move || edit_instructions.get()
                            on:input=move |ev| edit_instructions.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <span>"Scheduled start (UTC)"</span>
                            <input
                                class="tc-input"
                                type="datetime-local"
                                prop:value=move || edit_start.get()
                                on:input=move |ev| edit_start.set(event_target_value(&ev))
                            />
                        </label>
                        <label class="tc-field">
                            <span>"Scheduled end (UTC)"</span>
                            <input
                                class="tc-input"
                                type="datetime-local"
                                prop:value=move || edit_end.get()
                                on:input=move |ev| edit_end.set(event_target_value(&ev))
                            />
                        </label>
                    </div>
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn" on:click=move |_| edit_open.set(false)>"Cancel"</button>
                        <button type="submit" class="tc-btn tc-btn-primary" disabled=move || busy.get()>"Save"</button>
                    </div>
                </form>
            </Modal>
        </div>
    }
}
