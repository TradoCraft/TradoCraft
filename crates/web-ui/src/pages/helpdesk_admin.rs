//! Helpdesk administration pages: `/helpdesk/settings` (general, mailboxes, SLA policies,
//! SLA notices, checklist templates), `/helpdesk/calendar`, `/helpdesk/automation`, and
//! `/helpdesk/reports`.

use chrono::NaiveDate;
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos_router::components::A;
use tradocraft_api_client::helpdesk::{ListPreparedAnswersParams, PreparedAnswer, Team};
use tradocraft_api_client::helpdesk_admin::{
    AutomationDryRun, AutomationRule, AutomationRuleInput, BusinessCalendar, CalendarInput,
    ChecklistTemplate, ChecklistTemplateInput, ChecklistTemplateItemInput, DryRunInput,
    HelpdeskReport, HelpdeskReportParams, HelpdeskSettings, HelpdeskWorkingHours, HolidayInput,
    Mailbox, MailboxInput, RuleAction, RuleConditions, RuleOrder, SlaNoticeRule, SlaNoticeSettings,
    SlaPoliciesInput, SlaPolicy,
};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::files::download_api_file;
use crate::components::shell::app_href;
use crate::pages::opt_trimmed;
use crate::state::AppContext;

#[component]
fn HelpdeskSubNav(active: &'static str) -> impl IntoView {
    let link = |path: &'static str, label: &'static str, key: &'static str| {
        let cls = if active == key {
            "tc-btn tc-btn-sm tc-btn-primary"
        } else {
            "tc-btn tc-btn-sm"
        };
        view! { <A href=app_href(path) attr:class=cls>{label}</A> }
    };
    view! {
        <div class="tc-toolbar tc-wrap" data-target="helpdesk-subnav">
            {link("/helpdesk", "← Tickets", "tickets")}
            {link("/helpdesk/settings", "Settings & SLA", "settings")}
            {link("/helpdesk/calendar", "Calendar", "calendar")}
            {link("/helpdesk/automation", "Automation", "automation")}
            {link("/helpdesk/reports", "Reports", "reports")}
            {link("/helpdesk/answers", "Prepared Answers", "answers")}
        </div>
    }
}

#[component]
fn SlaNoticesEditor(
    notices: RwSignal<Vec<SlaNoticeRule>>,
    answers: RwSignal<Vec<PreparedAnswer>>,
    teams: RwSignal<Vec<Team>>,
    loaded: RwSignal<bool>,
    busy: RwSignal<u32>,
    fb: Feedback,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    view! {
        <section class="tc-card" data-target="helpdesk-sla-notices">
            <h2>"SLA Notices"</h2>
            <p class="tc-muted">{move || format!("{} SLA notice rule(s) configured.", notices.with(Vec::len))}</p>
            {move || notices.get().into_iter().enumerate().map(|(index, rule)| {
                view! {
                    <fieldset disabled=move || { !loaded.get() || busy.get() > 0 }>
                        <label>
                            "Team"
                            <select on:change=move |event| {
                                let team_id = Uuid::parse_str(&event_target_value(&event)).ok();
                                notices.update(|rules| {
                                    let rule = &mut rules[index];
                                    rule.team_id = team_id;
                                    rule.ack_answer_id = None;
                                    rule.breach_answer_id = None;
                                });
                            }>
                                <option value="" selected=rule.team_id.is_none()>"All teams"</option>
                                {teams.get().into_iter().map(|team| {
                                    let selected = rule.team_id == Some(team.id);
                                    view! {
                                        <option value=team.id.to_string() selected=selected>{team.name}</option>
                                    }
                                }).collect_view()}
                            </select>
                        </label>
                        <label>
                            "Priority"
                            <select on:change=move |event| {
                                notices.update(|rules| rules[index].priority = opt_trimmed(&event_target_value(&event)));
                            }>
                                <option value="" selected=rule.priority.is_none()>"All priorities"</option>
                                {["low", "normal", "high", "urgent"].into_iter().map(|priority| {
                                    let selected = rule.priority.as_deref() == Some(priority);
                                    view! {
                                        <option value=priority selected=selected>{priority}</option>
                                    }
                                }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <input type="checkbox" prop:checked=rule.ack_enabled on:change=move |event| {
                                notices.update(|rules| rules[index].ack_enabled = event_target_checked(&event));
                            }/>
                            "Send acknowledgement"
                        </label>
                        <label>
                            <input type="checkbox" prop:checked=rule.breach_enabled on:change=move |event| {
                                notices.update(|rules| rules[index].breach_enabled = event_target_checked(&event));
                            }/>
                            "Send breach notice"
                        </label>
                        {[(true, "Acknowledgement template", rule.ack_answer_id),
                            (false, "Breach template", rule.breach_answer_id)]
                            .into_iter().map(|(ack, label, selected)| {
                                let choices = answers.with(|answers| answers.iter()
                                    .filter(|answer| answer.team_id.is_none() || answer.team_id == rule.team_id)
                                    .map(|answer| (answer.id, answer.name.clone())).collect::<Vec<_>>());
                                view! {
                                    <label>
                                        {label}
                                        <select on:change=move |event| {
                                            let id = Uuid::parse_str(&event_target_value(&event)).ok();
                                            notices.update(|rules| {
                                                if ack {
                                                    rules[index].ack_answer_id = id;
                                                } else {
                                                    rules[index].breach_answer_id = id;
                                                }
                                            });
                                        }>
                                            <option value="" selected=selected.is_none()>"Built-in message"</option>
                                            {selected.filter(|id| !choices.iter().any(|(choice, _)| choice == id))
                                                .map(|id| view! { <option value=id.to_string() selected=true>{id.to_string()}</option> })}
                                            {choices.into_iter().map(|(id, name)| {
                                                let selected = selected == Some(id);
                                                view! { <option value=id.to_string() selected=selected>{name}</option> }
                                            }).collect_view()}
                                        </select>
                                    </label>
                                }
                            }).collect_view()}
                        <button type="button" class="tc-btn" on:click=move |_| {
                            notices.update(|rules| { rules.remove(index); });
                        }>"Remove rule"</button>
                    </fieldset>
                }
            }).collect_view()}

            <div class="tc-form-actions">
                <button type="button" class="tc-btn" disabled=move || { !loaded.get() || busy.get() > 0 }
                    on:click=move |_| notices.update(|rules| rules.push(SlaNoticeRule {
                        team_id: None,
                        priority: None,
                        ack_enabled: true,
                        breach_enabled: false,
                        ack_answer_id: None,
                        breach_answer_id: None,
                    }))>"Add rule"</button>
                <button type="button" class="tc-btn" data-target="sla-notices-save"
                    disabled=move || { !loaded.get() || busy.get() > 0 }
                    on:click=move |_| {
                        let req = SlaNoticeSettings { rules: notices.get_untracked() };
                        busy.update(|b| *b += 1);
                        spawn_api(
                            ctx,
                            move |c| async move { c.update_sla_notices(&req).await },
                            move |res| {
                                busy.try_update(|b| *b = b.saturating_sub(1));
                                match res {
                                    Ok(v) => { set_alive(notices, v.rules); fb.ok("SLA notices saved."); }
                                    Err(e) => { fb.fail(e.user_message()); }
                                }
                            },
                        );
                    }>"Save SLA notices"</button>
            </div>
        </section>
    }
}

/// `/helpdesk/settings`
#[component]
pub fn HelpdeskSettingsPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let busy = RwSignal::new(0_u32);
    let nonce = RwSignal::new(0_u64);
    let guard = RequestGuard::new();

    let csat_enabled = RwSignal::new(false);
    let default_team_id = RwSignal::new(String::new());
    let teams = RwSignal::new(Vec::<Team>::new());
    let mailboxes = RwSignal::new(Vec::<Mailbox>::new());
    let policies = RwSignal::new(Vec::<SlaPolicy>::new());
    let notices = RwSignal::new(Vec::<SlaNoticeRule>::new());
    let notices_initialized = RwSignal::new(false);
    let notice_answers = RwSignal::new(Vec::<PreparedAnswer>::new());
    let templates = RwSignal::new(Vec::<ChecklistTemplate>::new());
    let loaded = RwSignal::new(false);

    // New mailbox form
    let mb_name = RwSignal::new(String::new());
    let mb_addr = RwSignal::new(String::new());
    let mb_kind = RwSignal::new("imap_smtp".to_string());
    let mb_secret = RwSignal::new(String::new());
    let mb_imap_host = RwSignal::new(String::new());
    let mb_smtp_host = RwSignal::new(String::new());
    let mb_username = RwSignal::new(String::new());
    let mb_tenant_id = RwSignal::new(String::new());
    let mb_client_id = RwSignal::new(String::new());

    // New checklist template form
    let tpl_name = RwSignal::new(String::new());
    let tpl_items = RwSignal::new(String::new());

    Effect::new(move |_| {
        nonce.get();
        loaded.set(false);
        let token = guard.bump();
        spawn_api(
            ctx,
            move |c| async move {
                let st = c.get_helpdesk_settings().await?;
                let tm = c.list_helpdesk_teams().await.unwrap_or_default();
                let mb = c.list_mailboxes().await?;
                let sp = c.list_sla_policies().await?;
                let sn = c.get_sla_notices().await?;
                let ct = c.list_checklist_templates().await?;
                let answers = c
                    .list_prepared_answers(
                        &ListPreparedAnswersParams::new().active(true).kind("notice"),
                    )
                    .await;
                Ok::<_, tradocraft_api_client::ApiError>((st, tm, mb, sp, sn, ct, answers))
            },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                match res {
                    Ok((st, tm, mb, sp, sn, ct, answers)) => {
                        set_alive(csat_enabled, st.csat_enabled);
                        set_alive(
                            default_team_id,
                            st.default_team_id
                                .map(|id| id.to_string())
                                .unwrap_or_default(),
                        );
                        set_alive(teams, tm);
                        set_alive(mailboxes, mb);
                        set_alive(policies, sp);
                        if notices_initialized.try_get_untracked() == Some(false) {
                            set_alive(notices, sn.rules);
                            set_alive(notices_initialized, true);
                        }
                        match answers {
                            Ok(answers) => {
                                set_alive(notice_answers, answers);
                            }
                            Err(error) => {
                                fb.fail(error.user_message());
                            }
                        };
                        set_alive(templates, ct);
                        set_alive(loaded, true);
                    }
                    Err(e) => {
                        set_alive(loaded, false);
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    });

    let on_save_settings = move |ev: SubmitEvent| {
        ev.prevent_default();
        let req = HelpdeskSettings {
            csat_enabled: csat_enabled.get_untracked(),
            default_team_id: Uuid::parse_str(default_team_id.get_untracked().trim()).ok(),
        };
        busy.update(|b| *b += 1);
        spawn_api(
            ctx,
            move |c| async move { c.update_helpdesk_settings(&req).await },
            move |res| {
                busy.try_update(|b| *b = b.saturating_sub(1));
                match res {
                    Ok(_) => {
                        fb.ok("Helpdesk settings saved.");
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    let on_add_mailbox = move |ev: SubmitEvent| {
        ev.prevent_default();
        let name = mb_name.get_untracked().trim().to_string();
        let address = mb_addr.get_untracked().trim().to_string();
        let secret_ref = mb_secret.get_untracked().trim().to_string();
        if name.is_empty() || address.is_empty() || secret_ref.is_empty() {
            fb.fail("Mailbox name, address, and secret ref are required.");
            return;
        }
        let kind = mb_kind.get_untracked();
        let username = opt_trimmed(&mb_username.get_untracked());
        let tenant_id = opt_trimmed(&mb_tenant_id.get_untracked());
        let client_id = opt_trimmed(&mb_client_id.get_untracked());
        if kind == "imap_smtp" && username.is_none() {
            fb.fail("IMAP/SMTP username is required.");
            return;
        }
        if kind == "graph" && (tenant_id.is_none() || client_id.is_none()) {
            fb.fail("Microsoft Graph tenant ID and client ID are required.");
            return;
        }
        let req = MailboxInput {
            name,
            address,
            kind,
            secret_ref,
            active: true,
            inbound_enabled: true,
            imap_tls: true,
            imap_host: opt_trimmed(&mb_imap_host.get_untracked()),
            smtp_host: opt_trimmed(&mb_smtp_host.get_untracked()),
            username,
            tenant_id,
            client_id,
            ..MailboxInput::default()
        };
        busy.update(|b| *b += 1);
        spawn_api(
            ctx,
            move |c| async move { c.create_mailbox(&req).await },
            move |res| {
                busy.try_update(|b| *b = b.saturating_sub(1));
                match res {
                    Ok(_) => {
                        fb.ok("Mailbox created.");
                        for s in [
                            mb_name,
                            mb_addr,
                            mb_secret,
                            mb_imap_host,
                            mb_smtp_host,
                            mb_username,
                            mb_tenant_id,
                            mb_client_id,
                        ] {
                            set_alive(s, String::new());
                        }
                        nonce.try_update(|n| *n = n.wrapping_add(1));
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    let on_add_template = move |ev: SubmitEvent| {
        ev.prevent_default();
        let name = tpl_name.get_untracked().trim().to_string();
        if name.is_empty() {
            fb.fail("Template name is required.");
            return;
        }
        let items = tpl_items
            .get_untracked()
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|d| ChecklistTemplateItemInput {
                description: d.to_string(),
            })
            .collect::<Vec<_>>();
        let req = ChecklistTemplateInput {
            name,
            active: true,
            category: None,
            team_id: None,
            items,
        };
        busy.update(|b| *b += 1);
        spawn_api(
            ctx,
            move |c| async move { c.create_checklist_template(&req).await },
            move |res| {
                busy.try_update(|b| *b = b.saturating_sub(1));
                match res {
                    Ok(_) => {
                        fb.ok("Checklist template created.");
                        set_alive(tpl_name, String::new());
                        set_alive(tpl_items, String::new());
                        nonce.try_update(|n| *n = n.wrapping_add(1));
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    view! {
        <div data-target="helpdesk-settings-page" class="tc-stack-md">
            <div class="tc-page-header">
                <div>
                    <h1 class="tc-page-title">"Helpdesk settings & SLA"</h1>
                    <p class="tc-page-subtitle">"CSAT, default team, mailboxes, SLA policies, SLA notices, and checklist templates."</p>
                </div>
            </div>
            <HelpdeskSubNav active="settings" />
            <FeedbackView fb prefix="helpdesk-settings" />

            <section class="tc-card" data-target="helpdesk-general-settings">
                <h2>"General"</h2>
                <form class="tc-form" on:submit=on_save_settings>
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <input type="checkbox" data-target="hd-csat-enabled"
                                prop:checked=move || csat_enabled.get()
                                on:change=move |ev| csat_enabled.set(event_target_checked(&ev)) />
                            <span>"Enable CSAT surveys on ticket resolution"</span>
                        </label>
                        <label class="tc-field"><span>"Default team"</span>
                            <select class="tc-select" data-target="hd-default-team"
                                on:change=move |ev| default_team_id.set(event_target_value(&ev))>
                                <option value="">"(None)"</option>
                                {move || teams.get().into_iter().map(|t| {
                                    let id = t.id.to_string();
                                    let id_cmp = id.clone();
                                    view! { <option value=id selected=move || default_team_id.get() == id_cmp>{t.name}</option> }
                                }).collect_view()}
                            </select></label>
                    </div>
                    <div class="tc-form-actions">
                        <button type="submit" class="tc-btn tc-btn-primary" data-target="hd-settings-save"
                            disabled=move || { !loaded.get() || busy.get() > 0 }>"Save settings"</button>
                    </div>
                </form>
            </section>

            <section class="tc-card" data-target="helpdesk-mailboxes">
                <h2>"Mailboxes"</h2>
                <table class="tc-table">
                    <thead><tr><th>"Name"</th><th>"Address"</th><th>"Kind"</th><th>"Active"</th><th>"Last status"</th><th>"Actions"</th></tr></thead>
                    <tbody>
                        {move || mailboxes.get().into_iter().map(|m| {
                            let id = m.id;
                            view! {
                                <tr>
                                    <td>{m.name}</td>
                                    <td class="tc-mono">{m.address}</td>
                                    <td>{m.kind}</td>
                                    <td>{if m.active { "Yes" } else { "No" }}</td>
                                    <td>{m.last_error.unwrap_or_else(|| "OK".into())}</td>
                                    <td>
                                        <button type="button" class="tc-btn tc-btn-sm tc-btn-danger"
                                            data-target=format!("mailbox-delete-{id}")
                                            disabled={move || busy.get() > 0}
                                            on:click=move |_| {
                                                busy.update(|b| *b += 1);
                                                spawn_api(
                                                    ctx,
                                                    move |c| async move { c.delete_mailbox(id).await },
                                                    move |res| {
                                                        busy.try_update(|b| *b = b.saturating_sub(1));
                                                        match res {
                                                            Ok(()) => { fb.ok("Mailbox deleted."); nonce.try_update(|n| *n = n.wrapping_add(1)); }
                                                            Err(e) => { fb.fail(e.user_message()); }
                                                        }
                                                    },
                                                );
                                            }>"Delete"</button>
                                    </td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
                <form class="tc-form" data-target="mailbox-create-form" on:submit=on_add_mailbox>
                    <div class="tc-form-row">
                        <label class="tc-field"><span>"Name *"</span>
                            <input class="tc-input" data-target="mb-name" prop:value=move || mb_name.get()
                                on:input=move |ev| mb_name.set(event_target_value(&ev)) /></label>
                        <label class="tc-field"><span>"Address *"</span>
                            <input class="tc-input" type="email" data-target="mb-addr" prop:value=move || mb_addr.get()
                                on:input=move |ev| mb_addr.set(event_target_value(&ev)) /></label>
                        <label class="tc-field"><span>"Kind"</span>
                            <select class="tc-select" data-target="mb-kind"
                                prop:value=move || mb_kind.get()
                                on:change=move |ev| mb_kind.set(event_target_value(&ev))>
                                <option value="imap_smtp">"IMAP / SMTP"</option>
                                <option value="graph">"Microsoft Graph"</option>
                            </select></label>
                        <label class="tc-field"><span>"Secret ref *"</span>
                            <input class="tc-input tc-mono" data-target="mb-secret" prop:value=move || mb_secret.get()
                                on:input=move |ev| mb_secret.set(event_target_value(&ev)) /></label>
                    </div>
                    <Show when=move || mb_kind.get() == "imap_smtp">
                        <div class="tc-form-row">
                            <label class="tc-field"><span>"Username *"</span>
                                <input class="tc-input" data-target="mb-username" prop:value=move || mb_username.get()
                                    on:input=move |ev| mb_username.set(event_target_value(&ev)) /></label>
                            <label class="tc-field"><span>"IMAP host"</span>
                                <input class="tc-input" prop:value=move || mb_imap_host.get()
                                    on:input=move |ev| mb_imap_host.set(event_target_value(&ev)) /></label>
                            <label class="tc-field"><span>"SMTP host"</span>
                                <input class="tc-input" prop:value=move || mb_smtp_host.get()
                                    on:input=move |ev| mb_smtp_host.set(event_target_value(&ev)) /></label>
                        </div>
                    </Show>
                    <Show when=move || mb_kind.get() == "graph">
                        <div class="tc-form-row">
                            <label class="tc-field"><span>"Tenant ID *"</span>
                                <input class="tc-input tc-mono" data-target="mb-tenant-id" prop:value=move || mb_tenant_id.get()
                                    on:input=move |ev| mb_tenant_id.set(event_target_value(&ev)) /></label>
                            <label class="tc-field"><span>"Client ID *"</span>
                                <input class="tc-input tc-mono" data-target="mb-client-id" prop:value=move || mb_client_id.get()
                                    on:input=move |ev| mb_client_id.set(event_target_value(&ev)) /></label>
                        </div>
                    </Show>
                    <div class="tc-form-actions">
                        <button type="submit" class="tc-btn tc-btn-primary" data-target="mb-add"
                            disabled={move || busy.get() > 0}>"Add mailbox"</button>
                    </div>
                </form>
            </section>

            <section class="tc-card" data-target="helpdesk-sla-policies">
                <h2>"SLA Policies"</h2>
                <table class="tc-table">
                    <thead><tr><th>"Priority"</th><th>"First response (min)"</th><th>"Resolution (min)"</th></tr></thead>
                    <tbody>
                        {move || policies.get().into_iter().enumerate().map(|(idx, p)| view! {
                            <tr>
                                <td>{p.priority}</td>
                                <td>
                                    <input class="tc-input tc-num" type="number" prop:value=p.first_response_minutes
                                        on:input=move |ev| {
                                            if let Ok(v) = event_target_value(&ev).parse::<i32>() {
                                                policies.update(|list| if let Some(item) = list.get_mut(idx) { item.first_response_minutes = v; });
                                            }
                                        } />
                                </td>
                                <td>
                                    <input class="tc-input tc-num" type="number" prop:value=p.resolution_minutes
                                        on:input=move |ev| {
                                            if let Ok(v) = event_target_value(&ev).parse::<i32>() {
                                                policies.update(|list| if let Some(item) = list.get_mut(idx) { item.resolution_minutes = v; });
                                            }
                                        } />
                                </td>
                            </tr>
                        }).collect_view()}
                    </tbody>
                </table>
                <div class="tc-form-actions">
                    <button type="button" class="tc-btn tc-btn-primary" data-target="sla-policies-save"
                        disabled=move || { !loaded.get() || busy.get() > 0 }
                        on:click=move |_| {
                            let req = SlaPoliciesInput { policies: policies.get_untracked() };
                            busy.update(|b| *b += 1);
                            spawn_api(
                                ctx,
                                move |c| async move { c.update_sla_policies(&req).await },
                                move |res| {
                                    busy.try_update(|b| *b = b.saturating_sub(1));
                                    match res {
                                        Ok(v) => { set_alive(policies, v); fb.ok("SLA policies saved."); }
                                        Err(e) => { fb.fail(e.user_message()); }
                                    }
                                },
                            );
                        }>"Save SLA policies"</button>
                </div>
            </section>

            <SlaNoticesEditor notices=notices answers=notice_answers teams=teams
                loaded=loaded busy=busy fb=fb/>

            <section class="tc-card" data-target="helpdesk-checklist-templates">
                <h2>"Checklist templates"</h2>
                <table class="tc-table">
                    <thead><tr><th>"Name"</th><th>"Items"</th><th>"Actions"</th></tr></thead>
                    <tbody>
                        {move || templates.get().into_iter().map(|t| {
                            let id = t.id;
                            view! {
                                <tr>
                                    <td>{t.name}</td>
                                    <td>{t.items.len()}</td>
                                    <td>
                                        <button type="button" class="tc-btn tc-btn-sm tc-btn-danger"
                                            on:click=move |_| {
                                                busy.update(|b| *b += 1);
                                                spawn_api(
                                                    ctx,
                                                    move |c| async move { c.delete_checklist_template(id).await },
                                                    move |res| {
                                                        busy.try_update(|b| *b = b.saturating_sub(1));
                                                        match res {
                                                            Ok(()) => { fb.ok("Template deleted."); nonce.try_update(|n| *n = n.wrapping_add(1)); }
                                                            Err(e) => { fb.fail(e.user_message()); }
                                                        }
                                                    },
                                                );
                                            }>"Delete"</button>
                                    </td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
                <form class="tc-form" on:submit=on_add_template>
                    <div class="tc-form-row">
                        <label class="tc-field"><span>"Template name *"</span>
                            <input class="tc-input" data-target="tpl-name" prop:value=move || tpl_name.get()
                                on:input=move |ev| tpl_name.set(event_target_value(&ev)) /></label>
                        <label class="tc-field"><span>"Items (one per line)"</span>
                            <textarea class="tc-input" data-target="tpl-items" prop:value=move || tpl_items.get()
                                on:input=move |ev| tpl_items.set(event_target_value(&ev)) /></label>
                    </div>
                    <div class="tc-form-actions">
                        <button type="submit" class="tc-btn tc-btn-primary" data-target="tpl-add"
                            disabled={move || busy.get() > 0}>"Create template"</button>
                    </div>
                </form>
            </section>
        </div>
    }
}

/// `/helpdesk/calendar`
#[component]
pub fn HelpdeskCalendarPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let busy = RwSignal::new(0_u32);
    let nonce = RwSignal::new(0_u64);
    let guard = RequestGuard::new();

    let team_id_str = RwSignal::new(String::new());
    let loaded_scope = RwSignal::new(Option::<Option<Uuid>>::None);
    let teams = RwSignal::new(Vec::<Team>::new());
    let cal = RwSignal::new(Option::<BusinessCalendar>::None);
    let enabled = RwSignal::new(true);
    let time_zone = RwSignal::new("Europe/Brussels".to_string());
    let hours = RwSignal::new(Vec::<HelpdeskWorkingHours>::new());

    let hol_day = RwSignal::new(String::new());
    let hol_name = RwSignal::new(String::new());

    Effect::new(move |_| {
        nonce.get();
        let tid = Uuid::parse_str(team_id_str.get().trim()).ok();
        loaded_scope.set(None);
        let token = guard.bump();
        spawn_api(
            ctx,
            move |c| async move {
                let tm = c.list_helpdesk_teams().await.unwrap_or_default();
                let cal = c.get_helpdesk_calendar(tid).await?;
                Ok::<_, tradocraft_api_client::ApiError>((tm, cal))
            },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                match res {
                    Ok((tm, c)) => {
                        set_alive(teams, tm);
                        set_alive(enabled, c.enabled);
                        set_alive(time_zone, c.time_zone.clone());
                        set_alive(hours, c.hours.clone());
                        set_alive(cal, Some(c));
                        set_alive(loaded_scope, Some(tid));
                    }
                    Err(e) => {
                        set_alive(loaded_scope, None);
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    });

    let on_save_cal = move |ev: SubmitEvent| {
        ev.prevent_default();
        let tid = Uuid::parse_str(team_id_str.get_untracked().trim()).ok();
        if loaded_scope.get_untracked() != Some(tid) {
            fb.fail("Wait for the selected calendar scope to finish loading.");
            return;
        }
        let req = CalendarInput {
            enabled: enabled.get_untracked(),
            time_zone: time_zone.get_untracked().trim().to_string(),
            hours: hours.get_untracked(),
        };
        busy.update(|b| *b += 1);
        spawn_api(
            ctx,
            move |c| async move { c.update_helpdesk_calendar(tid, &req).await },
            move |res| {
                busy.try_update(|b| *b = b.saturating_sub(1));
                match res {
                    Ok(c) => {
                        let cur = team_id_str
                            .try_get_untracked()
                            .map(|s| Uuid::parse_str(s.trim()).ok());
                        if cur == Some(tid) {
                            set_alive(cal, Some(c));
                        }
                        fb.ok("Calendar saved.");
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    let on_add_holiday = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Ok(day) = NaiveDate::parse_from_str(hol_day.get_untracked().trim(), "%Y-%m-%d") else {
            fb.fail("Valid holiday date (YYYY-MM-DD) is required.");
            return;
        };
        let name = hol_name.get_untracked().trim().to_string();
        if name.is_empty() {
            fb.fail("Holiday name is required.");
            return;
        }
        let tid = Uuid::parse_str(team_id_str.get_untracked().trim()).ok();
        busy.update(|b| *b += 1);
        spawn_api(
            ctx,
            move |c| async move {
                c.add_helpdesk_holiday(tid, &HolidayInput { day, name })
                    .await
            },
            move |res| {
                busy.try_update(|b| *b = b.saturating_sub(1));
                match res {
                    Ok(_) => {
                        fb.ok("Holiday added.");
                        set_alive(hol_day, String::new());
                        set_alive(hol_name, String::new());
                        nonce.try_update(|n| *n = n.wrapping_add(1));
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    view! {
        <div data-target="helpdesk-calendar-page" class="tc-stack-md">
            <div class="tc-page-header">
                <div>
                    <h1 class="tc-page-title">"Helpdesk business calendar"</h1>
                    <p class="tc-page-subtitle">"Working hours and holidays for SLA calculations."</p>
                </div>
            </div>
            <HelpdeskSubNav active="calendar" />
            <FeedbackView fb prefix="helpdesk-calendar" />

            <div class="tc-card">
                <label class="tc-field"><span>"Scope (Global or Team)"</span>
                    <select class="tc-select" data-target="cal-team-select"
                        on:change=move |ev| team_id_str.set(event_target_value(&ev))>
                        <option value="">"Global default"</option>
                        {move || teams.get().into_iter().map(|t| {
                            let id = t.id.to_string();
                            let id_cmp = id.clone();
                            view! { <option value=id selected=move || team_id_str.get() == id_cmp>{t.name}</option> }
                        }).collect_view()}
                    </select></label>

                <form class="tc-form" on:submit=on_save_cal>
                    <div class="tc-form-row">
                        <label class="tc-field">
                            <input type="checkbox" prop:checked=move || enabled.get()
                                on:change=move |ev| enabled.set(event_target_checked(&ev)) />
                            <span>"Business hours enabled"</span>
                        </label>
                        <label class="tc-field"><span>"Time zone"</span>
                            <input class="tc-input" data-target="cal-tz" prop:value=move || time_zone.get()
                                on:input=move |ev| time_zone.set(event_target_value(&ev)) /></label>
                    </div>
                    <table class="tc-table">
                        <thead><tr><th>"Active"</th><th>"Weekday (1=Mon..7=Sun)"</th><th>"Start"</th><th>"End"</th></tr></thead>
                        <tbody>
                            {move || {
                                let list = hours.get();
                                (1_i32..=7).map(|wd| {
                                    let existing = list.iter().find(|h| h.weekday == wd).cloned();
                                    let is_on = existing.is_some();
                                    let start = existing.as_ref().map(|h| h.start_time.clone()).unwrap_or_else(|| "09:00".into());
                                    let end = existing.as_ref().map(|h| h.end_time.clone()).unwrap_or_else(|| "17:00".into());
                                    view! {
                                        <tr>
                                            <td>
                                                <input type="checkbox" prop:checked=is_on
                                                    on:change=move |ev| {
                                                        let checked = event_target_checked(&ev);
                                                        hours.update(|hlist| {
                                                            if checked {
                                                                if !hlist.iter().any(|x| x.weekday == wd) {
                                                                    hlist.push(HelpdeskWorkingHours {
                                                                        weekday: wd,
                                                                        start_time: "09:00".into(),
                                                                        end_time: "17:00".into(),
                                                                    });
                                                                    hlist.sort_by_key(|x| x.weekday);
                                                                }
                                                            } else {
                                                                hlist.retain(|x| x.weekday != wd);
                                                            }
                                                        });
                                                    } />
                                            </td>
                                            <td>{wd}</td>
                                            <td><input class="tc-input" prop:value=start disabled=!is_on
                                                on:input=move |ev| {
                                                    let v = event_target_value(&ev);
                                                    hours.update(|hlist| if let Some(x) = hlist.iter_mut().find(|x| x.weekday == wd) { x.start_time = v; });
                                                } /></td>
                                            <td><input class="tc-input" prop:value=end disabled=!is_on
                                                on:input=move |ev| {
                                                    let v = event_target_value(&ev);
                                                    hours.update(|hlist| if let Some(x) = hlist.iter_mut().find(|x| x.weekday == wd) { x.end_time = v; });
                                                } /></td>
                                        </tr>
                                    }
                                }).collect_view()
                            }}
                        </tbody>
                    </table>
                    <div class="tc-form-actions">
                        <button type="submit" class="tc-btn tc-btn-primary" data-target="cal-save"
                            disabled=move || { loaded_scope.get() != Some(Uuid::parse_str(team_id_str.get().trim()).ok()) || busy.get() > 0 }>"Save calendar"</button>
                    </div>
                </form>
            </div>

            <div class="tc-card">
                <h2>"Holidays"</h2>
                <table class="tc-table">
                    <thead><tr><th>"Date"</th><th>"Name"</th><th>"Actions"</th></tr></thead>
                    <tbody>
                        {move || {
                            let c_opt = cal.get();
                            let inherited_hols = c_opt.as_ref().is_some_and(|c| c.holidays_inherited);
                            c_opt.map(|c| c.holidays).unwrap_or_default().into_iter().map(move |h| {
                                let hid = h.id;
                                view! {
                                    <tr>
                                        <td>{h.day.to_string()}</td>
                                        <td>{h.name}</td>
                                        <td>
                                            {if inherited_hols {
                                                view! { <span class="tc-badge">"Global (inherited)"</span> }.into_any()
                                            } else {
                                                view! {
                                                    <button type="button" class="tc-btn tc-btn-sm tc-btn-danger"
                                                        disabled={move || loaded_scope.get() != Some(Uuid::parse_str(team_id_str.get().trim()).ok()) || busy.get() > 0}
                                                        on:click=move |_| {
                                                            busy.update(|b| *b += 1);
                                                            spawn_api(
                                                                ctx,
                                                                move |c| async move { c.delete_helpdesk_holiday(hid).await },
                                                                move |res| {
                                                                    busy.try_update(|b| *b = b.saturating_sub(1));
                                                                    match res {
                                                                        Ok(()) => { fb.ok("Holiday removed."); nonce.try_update(|n| *n = n.wrapping_add(1)); }
                                                                        Err(e) => { fb.fail(e.user_message()); }
                                                                    }
                                                                },
                                                            );
                                                        }>"Delete"</button>
                                                }.into_any()
                                            }}
                                        </td>
                                    </tr>
                                }
                            }).collect_view()
                        }}
                    </tbody>
                </table>
                <form class="tc-form" on:submit=on_add_holiday>
                    <div class="tc-form-row">
                        <label class="tc-field"><span>"Date *"</span>
                            <input class="tc-input" type="date" data-target="hol-day" prop:value=move || hol_day.get()
                                on:input=move |ev| hol_day.set(event_target_value(&ev)) /></label>
                        <label class="tc-field"><span>"Name *"</span>
                            <input class="tc-input" data-target="hol-name" prop:value=move || hol_name.get()
                                on:input=move |ev| hol_name.set(event_target_value(&ev)) /></label>
                    </div>
                    <div class="tc-form-actions">
                        <button type="submit" class="tc-btn tc-btn-primary" data-target="hol-add"
                            disabled={move || busy.get() > 0}>"Add holiday"</button>
                    </div>
                </form>
            </div>
        </div>
    }
}

/// The action of a new rule; the kinds are the `ACTION_KINDS` of the API.
fn rule_action(kind: &str, raw: &str) -> Result<RuleAction, &'static str> {
    let mut action = RuleAction {
        kind: kind.to_string(),
        ..RuleAction::default()
    };
    let id = Uuid::parse_str(raw.trim());
    match kind {
        "set_team" => {
            action.team_id = Some(id.map_err(|_| "set_team requires a valid team UUID.")?);
        }
        "set_owner" => {
            action.user_id = Some(id.map_err(|_| "set_owner requires a valid user UUID.")?);
        }
        "apply_checklist" => {
            action.template_id =
                Some(id.map_err(|_| "apply_checklist requires a valid template UUID.")?);
        }
        "set_internal" => {
            action.flag = Some(
                raw.trim()
                    .parse()
                    .map_err(|_| "set_internal requires true or false.")?,
            );
        }
        _ => {
            action.value = opt_trimmed(raw);
        }
    }
    Ok(action)
}

/// `/helpdesk/automation`
#[component]
pub fn HelpdeskAutomationPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let busy = RwSignal::new(0_u32);
    let nonce = RwSignal::new(0_u64);
    let guard = RequestGuard::new();

    let rules = RwSignal::new(Vec::<AutomationRule>::new());
    let name = RwSignal::new(String::new());
    let trigger = RwSignal::new("created".to_string());
    let action_kind = RwSignal::new("add_tag".to_string());
    let action_val = RwSignal::new(String::new());

    let dry_ticket_id = RwSignal::new(String::new());
    let dry_trigger = RwSignal::new("created".to_string());
    let dry_result = RwSignal::new(Option::<AutomationDryRun>::None);

    Effect::new(move |_| {
        nonce.get();
        let token = guard.bump();
        spawn_api(
            ctx,
            move |c| async move { c.list_automation_rules().await },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                match res {
                    Ok(v) => {
                        set_alive(rules, v);
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    });

    let on_create = move |ev: SubmitEvent| {
        ev.prevent_default();
        let n = name.get_untracked().trim().to_string();
        if n.is_empty() {
            fb.fail("Rule name is required.");
            return;
        }
        let kind = action_kind.get_untracked().trim().to_string();
        let val_raw = action_val.get_untracked();
        let action = match rule_action(&kind, &val_raw) {
            Ok(action) => action,
            Err(message) => {
                fb.fail(message);
                return;
            }
        };
        let req = AutomationRuleInput {
            name: n,
            trigger: trigger.get_untracked(),
            active: true,
            stop_on_match: false,
            conditions: RuleConditions::default(),
            actions: vec![action],
        };
        busy.update(|b| *b += 1);
        spawn_api(
            ctx,
            move |c| async move { c.create_automation_rule(&req).await },
            move |res| {
                busy.try_update(|b| *b = b.saturating_sub(1));
                match res {
                    Ok(_) => {
                        fb.ok("Automation rule created.");
                        set_alive(name, String::new());
                        set_alive(action_val, String::new());
                        nonce.try_update(|x| *x = x.wrapping_add(1));
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    let on_dry_run = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Ok(ticket_id) = Uuid::parse_str(dry_ticket_id.get_untracked().trim()) else {
            fb.fail("Valid ticket UUID is required for dry run.");
            return;
        };
        let req = DryRunInput {
            ticket_id,
            trigger: dry_trigger.get_untracked(),
        };
        busy.update(|b| *b += 1);
        spawn_api(
            ctx,
            move |c| async move { c.dry_run_automation(&req).await },
            move |res| {
                busy.try_update(|b| *b = b.saturating_sub(1));
                match res {
                    Ok(r) => {
                        set_alive(dry_result, Some(r));
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    view! {
        <div data-target="helpdesk-automation-page" class="tc-stack-md">
            <div class="tc-page-header">
                <div>
                    <h1 class="tc-page-title">"Helpdesk automation rules"</h1>
                    <p class="tc-page-subtitle">"Ordered trigger rules and dry-run testing."</p>
                </div>
            </div>
            <HelpdeskSubNav active="automation" />
            <FeedbackView fb prefix="helpdesk-automation" />

            <div class="tc-card">
                <table class="tc-table" data-target="automation-rules-table">
                    <thead><tr><th>"Pos"</th><th>"Name"</th><th>"Trigger"</th><th>"Active"</th><th>"Actions"</th></tr></thead>
                    <tbody>
                        {move || rules.get().into_iter().enumerate().map(|(idx, r)| {
                            let id = r.id;
                            let len = rules.with_untracked(Vec::len);
                            view! {
                                <tr>
                                    <td>{r.position}</td>
                                    <td>{r.name}</td>
                                    <td>{r.trigger}</td>
                                    <td>{if r.active { "Yes" } else { "No" }}</td>
                                    <td class="tc-flex-gap-xs">
                                        {(idx > 0).then(|| view! {
                                            <button type="button" class="tc-btn tc-btn-sm"
                                                disabled={move || busy.get() > 0}
                                                on:click=move |_| {
                                                    let mut ids: Vec<Uuid> = rules.with_untracked(|l| l.iter().map(|x| x.id).collect());
                                                    ids.swap(idx, idx - 1);
                                                    busy.update(|b| *b += 1);
                                                    spawn_api(ctx, move |c| async move { c.reorder_automation_rules(&RuleOrder { ids }).await }, move |res| {
                                                        busy.try_update(|b| *b = b.saturating_sub(1));
                                                        match res {
                                                            Ok(v) => { set_alive(rules, v); }
                                                            Err(e) => { fb.fail(e.user_message()); nonce.try_update(|x| *x = x.wrapping_add(1)); }
                                                        }
                                                    });
                                                }>"↑"</button>
                                        })}
                                        {(idx + 1 < len).then(|| view! {
                                            <button type="button" class="tc-btn tc-btn-sm"
                                                disabled={move || busy.get() > 0}
                                                on:click=move |_| {
                                                    let mut ids: Vec<Uuid> = rules.with_untracked(|l| l.iter().map(|x| x.id).collect());
                                                    ids.swap(idx, idx + 1);
                                                    busy.update(|b| *b += 1);
                                                    spawn_api(ctx, move |c| async move { c.reorder_automation_rules(&RuleOrder { ids }).await }, move |res| {
                                                        busy.try_update(|b| *b = b.saturating_sub(1));
                                                        match res {
                                                            Ok(v) => { set_alive(rules, v); }
                                                            Err(e) => { fb.fail(e.user_message()); nonce.try_update(|x| *x = x.wrapping_add(1)); }
                                                        }
                                                    });
                                                }>"↓"</button>
                                        })}
                                        <button type="button" class="tc-btn tc-btn-sm tc-btn-danger"
                                            on:click=move |_| {
                                                busy.update(|b| *b += 1);
                                                spawn_api(ctx, move |c| async move { c.delete_automation_rule(id).await }, move |res| {
                                                    busy.try_update(|b| *b = b.saturating_sub(1));
                                                    match res {
                                                        Ok(()) => { fb.ok("Rule deleted."); nonce.try_update(|x| *x = x.wrapping_add(1)); }
                                                        Err(e) => { fb.fail(e.user_message()); }
                                                    }
                                                });
                                            }>"Delete"</button>
                                    </td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>

                <form class="tc-form" data-target="automation-create-form" on:submit=on_create>
                    <div class="tc-form-row">
                        <label class="tc-field"><span>"Rule name *"</span>
                            <input class="tc-input" data-target="auto-name" prop:value=move || name.get()
                                on:input=move |ev| name.set(event_target_value(&ev)) /></label>
                        <label class="tc-field"><span>"Trigger"</span>
                            <select class="tc-select" data-target="auto-trigger"
                                on:change=move |ev| trigger.set(event_target_value(&ev))>
                                <option value="created">"Ticket created"</option>
                                <option value="updated">"Ticket updated"</option>
                                <option value="customer_replied">"Reply received"</option>
                                <option value="linked">"Ticket linked"</option>
                            </select></label>
                        <label class="tc-field"><span>"Action kind"</span>
                            <input class="tc-input" data-target="auto-action-kind" prop:value=move || action_kind.get()
                                on:input=move |ev| action_kind.set(event_target_value(&ev)) /></label>
                        <label class="tc-field"><span>"Action value"</span>
                            <input class="tc-input" data-target="auto-action-val" prop:value=move || action_val.get()
                                on:input=move |ev| action_val.set(event_target_value(&ev)) /></label>
                    </div>
                    <div class="tc-form-actions">
                        <button type="submit" class="tc-btn tc-btn-primary" data-target="auto-create-btn"
                            disabled={move || busy.get() > 0}>"Create rule"</button>
                    </div>
                </form>
            </div>

            <div class="tc-card">
                <h2>"Dry run"</h2>
                <form class="tc-form" on:submit=on_dry_run>
                    <div class="tc-form-row">
                        <label class="tc-field"><span>"Ticket UUID *"</span>
                            <input class="tc-input tc-mono" data-target="dry-ticket-id" prop:value=move || dry_ticket_id.get()
                                on:input=move |ev| dry_ticket_id.set(event_target_value(&ev)) /></label>
                        <label class="tc-field"><span>"Trigger"</span>
                            <select class="tc-select" on:change=move |ev| dry_trigger.set(event_target_value(&ev))>
                                <option value="created">"created"</option>
                                <option value="updated">"updated"</option>
                                <option value="customer_replied">"customer_replied"</option>
                                <option value="linked">"linked"</option>
                            </select></label>
                    </div>
                    <div class="tc-form-actions">
                        <button type="submit" class="tc-btn" data-target="dry-run-submit"
                            disabled={move || busy.get() > 0}>"Run dry-run"</button>
                    </div>
                </form>
                {move || dry_result.get().map(|r| view! {
                    <div data-target="dry-run-result">
                        <p>{format!("Ticket {} · trigger {}", r.ticket_number, r.trigger)}</p>
                        <ul>
                            {r.rules.into_iter().map(|o| view! {
                                <li>{format!("{} → {}", o.rule_name, o.result)}</li>
                            }).collect_view()}
                        </ul>
                    </div>
                })}
            </div>
        </div>
    }
}

/// `/helpdesk/reports`
#[component]
pub fn HelpdeskReportsPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let guard = RequestGuard::new();
    let report = RwSignal::new(Option::<HelpdeskReport>::None);
    let from = RwSignal::new(String::new());
    let to = RwSignal::new(String::new());
    let group = RwSignal::new("day".to_string());
    let nonce = RwSignal::new(0_u64);

    let build_params = move || HelpdeskReportParams {
        from: NaiveDate::parse_from_str(from.get_untracked().trim(), "%Y-%m-%d").ok(),
        to: NaiveDate::parse_from_str(to.get_untracked().trim(), "%Y-%m-%d").ok(),
        group: opt_trimmed(&group.get_untracked()),
        ..HelpdeskReportParams::default()
    };

    Effect::new(move |_| {
        nonce.get();
        let params = build_params();
        let token = guard.bump();
        spawn_api(
            ctx,
            move |c| async move { c.get_helpdesk_reports(&params).await },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                match res {
                    Ok(r) => {
                        set_alive(report, Some(r));
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    });

    view! {
        <div data-target="helpdesk-reports-page" class="tc-stack-md">
            <div class="tc-page-header">
                <div>
                    <h1 class="tc-page-title">"Helpdesk reports"</h1>
                    <p class="tc-page-subtitle">"Volume, SLA compliance, CSAT, and logged time."</p>
                </div>
            </div>
            <HelpdeskSubNav active="reports" />
            <FeedbackView fb prefix="helpdesk-reports" />

            <div class="tc-card">
                <div class="tc-toolbar">
                    <input class="tc-input" type="date" data-target="hd-rep-from" prop:value=move || from.get()
                        on:input=move |ev| from.set(event_target_value(&ev)) />
                    <input class="tc-input" type="date" data-target="hd-rep-to" prop:value=move || to.get()
                        on:input=move |ev| to.set(event_target_value(&ev)) />
                    <select class="tc-select" data-target="hd-rep-group"
                        on:change=move |ev| group.set(event_target_value(&ev))>
                        <option value="day">"Daily"</option>
                        <option value="week">"Weekly"</option>
                    </select>
                    <button type="button" class="tc-btn tc-btn-primary" data-target="hd-rep-apply"
                        on:click=move |_| { nonce.try_update(|n| *n = n.wrapping_add(1)); }>"Apply"</button>
                    <button type="button" class="tc-btn" data-target="hd-rep-export"
                        on:click=move |_| {
                            let params = build_params();
                            download_api_file(ctx, fb, "helpdesk-report.csv".to_string(), "text/csv", move |c| async move {
                                c.export_helpdesk_reports(&params, "volume").await
                            });
                        }>"Export CSV"</button>
                </div>

                {move || report.get().map(|r| view! {
                    <div class="tc-stack-sm" data-target="hd-rep-summary">
                        <p>{format!(
                            "Period {} → {} · SLA: {}/{} compliant ({:.1}%) · CSAT: {} ({} good / {} bad) · Billable time: {} min",
                            r.from, r.to, r.sla.compliant, r.sla.tickets,
                            r.sla.compliance_percent.unwrap_or(0.0),
                            r.csat.responses, r.csat.good, r.csat.bad,
                            r.time_billable_minutes
                        )}</p>
                        <table class="tc-table">
                            <thead><tr><th>"Period"</th><th>"Created"</th><th>"Closed"</th></tr></thead>
                            <tbody>
                                {r.volume.into_iter().map(|v| view! {
                                    <tr>
                                        <td>{v.period.to_string()}</td>
                                        <td class="tc-num">{v.created}</td>
                                        <td class="tc-num">{v.closed}</td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                        <table class="tc-table">
                            <thead><tr><th>"Status"</th><th>"Count"</th></tr></thead>
                            <tbody>
                                {r.backlog_by_status.into_iter().map(|row| view! {
                                    <tr><td>{row.label}</td><td class="tc-num">{row.count}</td></tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                    </div>
                })}
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rule_action_has_the_kind_and_field_the_api_expects() {
        let id = Uuid::from_u128(1);
        let checklist = rule_action("apply_checklist", &id.to_string()).unwrap();
        assert_eq!(checklist.kind, "apply_checklist");
        assert_eq!(checklist.template_id, Some(id));
        assert!(rule_action("apply_checklist", "roof").is_err());
        assert_eq!(
            rule_action("set_internal", "true").unwrap().flag,
            Some(true)
        );
    }
}
