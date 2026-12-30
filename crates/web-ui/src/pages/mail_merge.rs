//! Customer mail-merge (`/customers/mail-merge`): audience preview, confirmation of the prepared
//! mailing, delivery history, and opt-out management.

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos_router::components::A;
use tradocraft_api_client::{MailMergePreview, MailingDelivery, MailingOptOut, MailingOptOutInput};

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::shell::app_href;
use crate::state::AppContext;

/// Normalizes an opt-out email: trimmed, lowercase, and must contain a single `@` with text on
/// both sides.
pub fn normalize_opt_out_email(raw: &str) -> Result<String, String> {
    let e = raw.trim().to_lowercase();
    match e.split_once('@') {
        Some((l, d))
            if !l.is_empty() && d.contains('.') && !d.contains('@') && !e.contains(' ') =>
        {
            Ok(e)
        }
        _ => Err("Enter a valid email address.".to_string()),
    }
}

#[component]
pub fn MailMergePage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let preview = RwSignal::new(Option::<MailMergePreview>::None);
    let preview_err = RwSignal::new(Option::<String>::None);
    let preview_fresh = RwSignal::new(false);
    let history = RwSignal::new(Vec::<MailingDelivery>::new());
    let history_err = RwSignal::new(Option::<String>::None);
    let history_loaded = RwSignal::new(false);
    let opt_outs = RwSignal::new(Vec::<MailingOptOut>::new());
    let opt_err = RwSignal::new(Option::<String>::None);
    let opt_loaded = RwSignal::new(false);
    let nonce = RwSignal::new(0_u64);
    let (pg, hg, og) = (
        RequestGuard::new(),
        RequestGuard::new(),
        RequestGuard::new(),
    );
    let fb = Feedback::new();
    let busy = RwSignal::new(0_u32);
    let email_in = RwSignal::new(String::new());

    // Three independent loads, each with its own error + retry.
    Effect::new(move |_| {
        nonce.get();
        preview_fresh.set(false);
        let t = pg.bump();
        spawn_api(
            ctx,
            move |c| async move { c.get_mail_merge().await },
            move |res| {
                if !pg.is_current(t) {
                    return;
                }
                match res {
                    Ok(v) => {
                        set_alive(preview, Some(v));
                        set_alive(preview_err, None);
                        set_alive(preview_fresh, true);
                    }
                    Err(e) => {
                        set_alive(preview_err, Some(e.user_message()));
                        set_alive(preview_fresh, false);
                    }
                }
            },
        );
        let t = hg.bump();
        spawn_api(
            ctx,
            move |c| async move { c.list_mail_merge_history().await },
            move |res| {
                if !hg.is_current(t) {
                    return;
                }
                match res {
                    Ok(v) => {
                        set_alive(history, v);
                        set_alive(history_err, None);
                        set_alive(history_loaded, true);
                    }
                    Err(e) => {
                        set_alive(history_err, Some(e.user_message()));
                    }
                }
            },
        );
        let t = og.bump();
        spawn_api(
            ctx,
            move |c| async move { c.list_mail_opt_outs().await },
            move |res| {
                if !og.is_current(t) {
                    return;
                }
                match res {
                    Ok(v) => {
                        set_alive(opt_outs, v);
                        set_alive(opt_err, None);
                        set_alive(opt_loaded, true);
                    }
                    Err(e) => {
                        set_alive(opt_err, Some(e.user_message()));
                    }
                }
            },
        );
    });
    let reload = move || {
        nonce.try_update(|n| *n = n.wrapping_add(1));
    };

    let on_confirm = move |_| {
        let Some(id) = preview.with_untracked(|p| p.as_ref().and_then(|p| p.approval_id)) else {
            return;
        };
        busy.update(|b| *b += 1);
        spawn_api(
            ctx,
            move |c| async move { c.confirm_mail_merge(id).await },
            move |res| {
                busy.try_update(|b| *b = b.saturating_sub(1));
                match res {
                    Ok(()) => {
                        set_alive(preview_fresh, false);
                        preview.try_update(|p| {
                            if let Some(p) = p.as_mut() {
                                p.approval_id = None;
                            }
                        });
                        fb.ok("Mailing confirmed and queued for delivery.");
                        reload();
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    let on_add = move |ev: SubmitEvent| {
        ev.prevent_default();
        let email = match normalize_opt_out_email(&email_in.get_untracked()) {
            Ok(e) => e,
            Err(m) => {
                fb.fail(m);
                return;
            }
        };
        busy.update(|b| *b += 1);
        spawn_api(
            ctx,
            move |c| async move { c.add_mail_opt_out(&MailingOptOutInput { email }).await },
            move |res| {
                busy.try_update(|b| *b = b.saturating_sub(1));
                match res {
                    Ok(()) => {
                        fb.ok("Opt-out recorded.");
                        set_alive(email_in, String::new());
                        reload();
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    view! {
        <div data-target="mail-merge-page" class="tc-stack-md">
            <div class="tc-page-header">
                <div>
                    <div class="tc-mb-xs">
                        <A href=app_href("/customers") attr:class="tc-btn tc-btn-ghost tc-btn-sm">"← Customers"</A>
                    </div>
                    <h1 class="tc-page-title">"Customer mail merge"</h1>
                    <p class="tc-page-subtitle">"Review the audience, confirm the prepared mailing, and manage opt-outs."</p>
                </div>
            </div>
            <FeedbackView fb prefix="mail-merge" />

            <section class="tc-card" data-target="mail-merge-audience">
                <h2>"Audience"</h2>
                {move || preview_err.get().map(|m| view! {
                    <div class="tc-alert-error" role="alert" data-target="mail-merge-preview-error">
                        {m}
                        <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| reload()>"Retry"</button>
                    </div>
                })}
                {move || preview.get().map(|p| {
                    let pending = p.approval_id.is_some();
                    let draft = p.draft.clone();
                    view! {
                        <p class="tc-muted" data-target="mail-merge-summary">
                            {format!("{} recipient(s).", p.audience.len())}
                            {draft.and_then(|d| d.document_id.zip(d.revision)).map(|(id, rev)| format!(" Draft: document {id} · revision {rev}."))}
                        </p>
                        <table class="tc-table">
                            <thead><tr><th>"Customer"</th><th>"Language"</th><th>"Email"</th><th>"Subject"</th><th>"Issues"</th></tr></thead>
                            <tbody>
                                {p.audience.into_iter().map(|r| view! {
                                    <tr>
                                        <td>{r.customer_name.clone()}</td>
                                        <td>{r.language.clone()}</td>
                                        <td>{r.email.clone().unwrap_or_default()}</td>
                                        <td>{r.subject.clone().unwrap_or_default()}</td>
                                        <td>{r.issues.join("; ")}</td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                        <div class="tc-form-actions">
                            <button type="button" class="tc-btn tc-btn-primary" data-target="mail-merge-confirm"
                                disabled=move || !pending || !preview_fresh.get() || (busy.get() > 0)
                                on:click=on_confirm>
                                "Confirm and send"
                            </button>
                            {(!pending).then(|| view! { <span class="tc-muted">"Nothing is waiting for approval."</span> })}
                        </div>
                    }
                })}
            </section>

            <section class="tc-card" data-target="mail-merge-optouts">
                <h2>"Opt-outs"</h2>
                {move || opt_err.get().map(|m| view! {
                    <div class="tc-alert-error" role="alert" data-target="mail-merge-optout-error">
                        {m}
                        <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| reload()>"Retry"</button>
                    </div>
                })}
                <table class="tc-table">
                    <thead><tr><th>"Email"</th><th>"Source"</th><th>"Since"</th><th>"Recorded by"</th><th>"Actions"</th></tr></thead>
                    <tbody>
                        {move || opt_outs.get().into_iter().map(|o| {
                            let email = o.email.clone();
                            view! {
                                <tr>
                                    <td>{o.email.clone()}</td>
                                    <td>{o.source.clone()}</td>
                                    <td>{format_timestamp(o.opted_out_at)}</td>
                                    <td>{o.recorded_by_name.clone().unwrap_or_default()}</td>
                                    <td>
                                        <button type="button" class="tc-btn tc-btn-sm tc-btn-danger"
                                            data-target=format!("optout-remove-{}", o.email)
                                            disabled={move || busy.get() > 0}
                                            on:click=move |_| {
                                                let email = email.clone();
                                                busy.update(|b| *b += 1);
                                                spawn_api(
                                                    ctx,
                                                    move |c| async move { c.remove_mail_opt_out(&email).await },
                                                    move |res| {
                                                        busy.try_update(|b| *b = b.saturating_sub(1));
                                                        match res {
                                                            Ok(()) => { fb.ok("Opt-out removed."); reload(); }
                                                            Err(e) => { fb.fail(e.user_message()); }
                                                        }
                                                    },
                                                );
                                            }
                                        >"Remove"</button>
                                    </td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
                <Show when=move || opt_loaded.get() && opt_err.get().is_none() && opt_outs.with(|o| o.is_empty())>
                    <p class="tc-muted" data-target="mail-merge-optouts-empty">"No opt-outs recorded."</p>
                </Show>
                <form class="tc-form" data-target="mail-merge-optout-form" on:submit=on_add>
                    <label class="tc-field"><span>"Email address"</span>
                        <input class="tc-input" type="email" data-target="optout-email"
                            prop:value=move || email_in.get()
                            on:input=move |ev| email_in.set(event_target_value(&ev)) /></label>
                    <div class="tc-form-actions">
                        <button type="submit" class="tc-btn" data-target="optout-add" disabled={move || busy.get() > 0}>"Add opt-out"</button>
                    </div>
                </form>
            </section>

            <section class="tc-card" data-target="mail-merge-history">
                <h2>"Delivery history"</h2>
                {move || history_err.get().map(|m| view! {
                    <div class="tc-alert-error" role="alert" data-target="mail-merge-history-error">
                        {m}
                        <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| reload()>"Retry"</button>
                    </div>
                })}
                <table class="tc-table">
                    <thead><tr><th>"Sent"</th><th>"Document"</th><th>"Customer"</th><th>"Email"</th><th>"Status"</th></tr></thead>
                    <tbody>
                        {move || history.get().into_iter().map(|h| view! {
                            <tr>
                                <td>{format_timestamp(h.confirmed_at)}</td>
                                <td>{h.document_title.clone().zip(h.revision).map(|(title, rev)| format!("{title} (rev {rev})"))}</td>
                                <td>{h.customer_name.clone()}</td>
                                <td>{h.email.clone()}</td>
                                <td>{h.delivery.clone()}{h.delivery_error.clone().map(|e| format!(" — {e}"))}</td>
                            </tr>
                        }).collect_view()}
                    </tbody>
                </table>
                <Show when=move || history_loaded.get() && history_err.get().is_none() && history.with(|h| h.is_empty())>
                    <p class="tc-muted" data-target="mail-merge-history-empty">"No mailings delivered yet."</p>
                </Show>
            </section>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_opt_out_email() {
        assert_eq!(normalize_opt_out_email("  A@Ex.BE ").unwrap(), "a@ex.be");
        assert!(normalize_opt_out_email("nope").is_err());
        assert!(normalize_opt_out_email("a@b").is_err());
        assert!(normalize_opt_out_email("a b@x.be").is_err());
    }
}
