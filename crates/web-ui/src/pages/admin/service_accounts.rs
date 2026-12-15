//! Administration, section "Service accounts" (ADR 0115): sign-ins for external tools, each with
//! roles and access keys. Mirrors `service_accounts_page.dart`.

use chrono::{DateTime, Utc};
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use tradocraft_api_client::{
    AccessKeyInfo, AccessKeyInput, RoleInfo, ServiceAccount, ServiceAccountInput,
};
use uuid::Uuid;

use super::{bump, is_current, role_name, spawn_api, Feedback, FeedbackView};
use crate::pages::set_alive;
use crate::state::AppContext;

/// What the account editor holds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct AccountDraft {
    pub name: String,
    pub roles: Vec<String>,
    pub active: bool,
}

impl AccountDraft {
    fn new() -> Self {
        Self {
            active: true,
            ..Self::default()
        }
    }

    fn of(a: &ServiceAccount) -> Self {
        Self {
            name: a.name.clone(),
            roles: a.roles.clone(),
            active: a.active,
        }
    }

    /// The request, with the roles in the order of the catalogue.
    pub fn to_input(&self, catalogue: &[RoleInfo]) -> Result<ServiceAccountInput, String> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err("Give the account a name.".into());
        }
        let roles: Vec<String> = catalogue
            .iter()
            .filter(|r| self.roles.contains(&r.role))
            .map(|r| r.role.clone())
            .collect();
        if roles.is_empty() {
            return Err("Choose at least one role.".into());
        }
        Ok(ServiceAccountInput {
            name: name.to_string(),
            roles,
            active: Some(self.active),
        })
    }
}

/// The lifetime of a new key in days: a whole number from 1 to 366.
pub(crate) fn key_days(raw: &str) -> Option<i32> {
    raw.trim().parse().ok().filter(|d| (1..=366).contains(d))
}

/// Whether a key still signs in.
pub(crate) fn key_valid(k: &AccessKeyInfo, now: DateTime<Utc>) -> bool {
    k.revoked_at.is_none() && k.expires_at > now
}

fn day(d: DateTime<Utc>) -> String {
    use chrono::Datelike;
    let d = d.date_naive();
    format!("{:02}/{:02}/{:04}", d.day(), d.month(), d.year())
}

/// `expires 01/06/2027 · never used`, `revoked 02/03/2027`, `expired 01/01/2027`.
pub(crate) fn key_state(k: &AccessKeyInfo, now: DateTime<Utc>) -> String {
    if let Some(at) = k.revoked_at {
        return format!("revoked {}", day(at));
    }
    if k.expires_at <= now {
        return format!("expired {}", day(k.expires_at));
    }
    let used = match k.last_used_at {
        Some(at) => format!("last used {}", day(at)),
        None => "never used".into(),
    };
    format!("expires {} \u{b7} {used}", day(k.expires_at))
}

/// `CI  …ab12`, or only the hint for a key without a label.
pub(crate) fn key_title(k: &AccessKeyInfo) -> String {
    if k.label.is_empty() {
        k.hint.clone()
    } else {
        format!("{}  {}", k.label, k.hint)
    }
}

#[cfg(target_arch = "wasm32")]
fn now() -> DateTime<Utc> {
    DateTime::from_timestamp_millis(js_sys::Date::now() as i64).unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
fn now() -> DateTime<Utc> {
    DateTime::default()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Editor {
    New,
    Edit(Uuid),
}

fn set_member(list: &mut Vec<String>, value: &str, on: bool) {
    list.retain(|v| v != value);
    if on {
        list.push(value.to_string());
    }
}

#[component]
pub fn ServiceAccountsSection() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();

    let accounts = RwSignal::new(Option::<Vec<ServiceAccount>>::None);
    let roles = RwSignal::new(Option::<Vec<RoleInfo>>::None);
    let reload = RwSignal::new(0_u64);
    let load_error = RwSignal::new(Option::<String>::None);

    let editor = RwSignal::new(Option::<Editor>::None);
    let draft = RwSignal::new(AccountDraft::new());
    let editor_error = RwSignal::new(Option::<String>::None);
    let saving = RwSignal::new(false);

    // The form for a new key of one account, and the key that was just created for one.
    let key_form = RwSignal::new(Option::<Uuid>::None);
    let key_label = RwSignal::new(String::new());
    let key_lifetime = RwSignal::new(String::from("90"));
    let key_error = RwSignal::new(Option::<String>::None);
    let creating = RwSignal::new(false);
    let created = RwSignal::new(Option::<(Uuid, String)>::None);
    let copied = RwSignal::new(false);
    let confirm_revoke = RwSignal::new(Option::<Uuid>::None);

    let list_seq = StoredValue::new(0_u64);
    Effect::new(move |_| {
        let _ = reload.get();
        load_error.set(None);
        let generation = bump(list_seq);
        spawn_api(
            ctx,
            |c| async move { c.list_service_accounts().await },
            move |res| {
                if !is_current(list_seq, generation) {
                    return;
                }
                match res {
                    Ok(list) => {
                        set_alive(accounts, Some(list));
                    }
                    Err(err) => {
                        set_alive(load_error, Some(err.user_message()));
                    }
                }
            },
        );
    });
    // Retry also asks again for the roles, as long as they are missing.
    Effect::new(move |_| {
        let _ = reload.get();
        if roles.get_untracked().is_some() {
            return;
        }
        spawn_api(
            ctx,
            |c| async move { c.list_roles().await },
            move |res| match res {
                Ok(list) => {
                    set_alive(roles, Some(list));
                }
                Err(err) => {
                    set_alive(load_error, Some(err.user_message()));
                }
            },
        );
    });

    // Not while a save is under way: its answer belongs to the editor that started it.
    let open = move |target: Editor, d: AccountDraft| {
        if saving.get_untracked() {
            return;
        }
        draft.set(d);
        editor_error.set(None);
        editor.set(Some(target));
    };

    let on_save = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(target) = editor.get_untracked() else {
            return;
        };
        let Some(catalogue) = roles.get_untracked() else {
            editor_error.set(Some("The roles have not loaded yet.".into()));
            return;
        };
        let input = match draft.with_untracked(|d| d.to_input(&catalogue)) {
            Ok(i) => i,
            Err(msg) => {
                editor_error.set(Some(msg));
                return;
            }
        };
        saving.set(true);
        spawn_api(
            ctx,
            move |c| async move {
                match target {
                    Editor::New => c.create_service_account(&input).await,
                    Editor::Edit(id) => c.update_service_account(id, &input).await,
                }
            },
            move |res| {
                if !set_alive(saving, false) {
                    return;
                }
                // The editor may have been closed meanwhile; only the one that saved changes.
                let still_open = editor.get_untracked() == Some(target);
                match res {
                    Ok(_) => {
                        if still_open {
                            editor.set(None);
                        }
                        fb.ok("Saved");
                        reload.update(|n| *n += 1);
                    }
                    Err(err) if still_open => editor_error.set(Some(err.user_message())),
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    // Not while a key is being made: its secret is shown once, for the account it was made for.
    let open_key_form = move |account: Uuid| {
        if creating.get_untracked() {
            return;
        }
        key_label.set(String::new());
        key_lifetime.set("90".into());
        key_error.set(None);
        created.set(None);
        key_form.set(Some(account));
    };

    let on_create_key = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(account) = key_form.get_untracked() else {
            return;
        };
        let Some(days) = key_days(&key_lifetime.get_untracked()) else {
            key_error.set(Some(
                "The number of days must be a whole number from 1 to 366.".into(),
            ));
            return;
        };
        let input = AccessKeyInput {
            label: Some(key_label.get_untracked().trim().to_string()),
            expires_in_days: Some(days),
        };
        creating.set(true);
        key_error.set(None);
        spawn_api(
            ctx,
            move |c| async move { c.create_access_key(account, &input).await },
            move |res| {
                if !set_alive(creating, false) {
                    return;
                }
                match res {
                    Ok(k) => {
                        if key_form.get_untracked() == Some(account) {
                            key_form.set(None);
                        }
                        copied.set(false);
                        created.set(Some((account, k.key)));
                        reload.update(|n| *n += 1);
                    }
                    Err(err) => key_error.set(Some(err.user_message())),
                }
            },
        );
    };

    let on_revoke = move |account: Uuid, key: Uuid| {
        confirm_revoke.set(None);
        spawn_api(
            ctx,
            move |c| async move { c.revoke_access_key(account, key).await },
            move |res| match res {
                Ok(()) => {
                    if fb.ok("The access key was revoked.") {
                        reload.update(|n| *n += 1);
                    }
                }
                Err(err) => {
                    fb.fail(err.user_message());
                }
            },
        );
    };

    let on_copy = move |_| {
        #[cfg(target_arch = "wasm32")]
        if let (Some(window), Some((_, key))) = (web_sys::window(), created.get_untracked()) {
            let promise = window.navigator().clipboard().write_text(&key);
            leptos::task::spawn_local(async move {
                if wasm_bindgen_futures::JsFuture::from(promise).await.is_ok() {
                    set_alive(copied, true);
                }
            });
        }
    };

    view! {
        <section data-target="admin-sa" aria-labelledby="admin-sa-title">
            <div class="tc-page-header tc-mb-sm">
                <h2 id="admin-sa-title" class="tc-page-title tc-fs-18">"Service accounts"</h2>
                <button type="button" data-target="admin-sa-add" class="tc-btn tc-btn-primary"
                    prop:disabled=move || saving.get()
                    on:click=move |_| open(Editor::New, AccountDraft::new())>
                    "New service account"
                </button>
            </div>
            <p class="tc-label tc-mb-md">
                "A service account is a sign-in for an external tool, not for a person. Give it roles and an access key; \
                 the tool sends the key with every request. Whatever its roles, a service account cannot manage users, \
                 access keys or sign-in."
            </p>
            <FeedbackView fb prefix="admin-sa" />

            <Show when=move || editor.with(Option::is_some)>
                <form class="tc-card tc-mb-md" data-target="admin-sa-editor" on:submit=on_save aria-labelledby="admin-sa-editor-title">
                    <h3 id="admin-sa-editor-title" class="tc-mt-0">
                        {move || if editor.get() == Some(Editor::New) { "New service account" } else { "Edit service account" }}
                    </h3>
                    <fieldset style="border: none; padding: 0; margin: 0; min-width: 0;" disabled=move || saving.get()>
                        <div class="tc-field">
                            <label class="tc-label" for="admin-sa-name">"Name"</label>
                            <input id="admin-sa-name" data-target="admin-sa-name" class="tc-input" type="text" maxlength="100"
                                prop:value=move || draft.with(|d| d.name.clone())
                                on:input=move |ev| draft.update(|d| d.name = event_target_value(&ev)) />
                        </div>
                        <fieldset style="border: none; padding: 0; margin: var(--space-md) 0 0;" data-target="admin-sa-roles">
                            <legend class="tc-label">"Roles (give only the roles the tool needs)"</legend>
                            {move || match roles.get() {
                                None => view! { <p class="tc-label">"Loading roles..."</p> }.into_any(),
                                Some(list) => view! {
                                    <div class="tc-checkbox-grid">
                                        {list.into_iter().map(|r| {
                                            let role = r.role.clone();
                                            let role_check = role.clone();
                                            let role_set = role.clone();
                                            view! {
                                                <label class="tc-checkbox-row" title=format!("{} permissions", r.permissions.len())>
                                                    <input type="checkbox" data-target=format!("admin-sa-role-{role}")
                                                        prop:checked=move || draft.with(|d| d.roles.contains(&role_check))
                                                        on:change=move |ev| {
                                                            let on = event_target_checked(&ev);
                                                            draft.update(|d| set_member(&mut d.roles, &role_set, on));
                                                        } />
                                                    {role_name(&role).to_string()}
                                                </label>
                                            }
                                        }).collect_view()}
                                    </div>
                                }.into_any(),
                            }}
                        </fieldset>
                        <Show when=move || matches!(editor.get(), Some(Editor::Edit(_)))>
                            <label class="tc-checkbox-row tc-mt-sm">
                                <input type="checkbox" data-target="admin-sa-active"
                                    prop:checked=move || draft.with(|d| d.active)
                                    on:change=move |ev| {
                                        let on = event_target_checked(&ev);
                                        draft.update(|d| d.active = on);
                                    } />
                                "Active (a deactivated account cannot sign in; its access keys are kept)"
                            </label>
                        </Show>
                    </fieldset>
                    {move || editor_error.get().map(|msg| view! {
                        <div class="tc-alert-error tc-mt-md" role="alert" data-target="admin-sa-editor-error">{msg}</div>
                    })}
                    <div class="tc-toolbar tc-mt-md">
                        <button type="submit" data-target="admin-sa-save" class="tc-btn tc-btn-primary" disabled=move || saving.get()>
                            {move || if saving.get() { "Saving..." } else { "Save" }}
                        </button>
                        <button type="button" class="tc-btn" disabled=move || saving.get() on:click=move |_| editor.set(None)>"Cancel"</button>
                    </div>
                </form>
            </Show>

            {move || load_error.get().map(|msg| view! {
                <div class="tc-alert-error tc-mb-md" role="alert" data-target="admin-sa-load-error">
                    {msg}
                    " "
                    <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| reload.update(|n| *n += 1)>"Retry"</button>
                </div>
            })}

            <Show
                when=move || accounts.with(Option::is_some)
                fallback=|| view! { <p class="tc-label">"Loading service accounts..."</p> }
            >
                <Show when=move || accounts.with(|a| a.as_ref().is_some_and(Vec::is_empty))>
                    <p class="tc-label" data-target="admin-sa-none">"No service accounts yet."</p>
                </Show>
                <ul data-target="admin-sa-list" class="tc-unstyled-list">
                    <For
                        each=move || accounts.get().unwrap_or_default()
                        // Keys and state are part of the key, so a changed account is drawn again.
                        key=|a| format!("{a:?}")
                        children=move |a| {
                            let id = a.id;
                            let draft_of = AccountDraft::of(&a);
                            let roles_text = a.roles.iter().map(|r| role_name(r)).collect::<Vec<_>>().join(", ");
                            let name = a.name.clone();
                            let no_keys = a.keys.is_empty();
                            let at = now();
                            view! {
                                <li class="tc-card tc-mb-sm" data-target=format!("admin-sa-{id}")>
                                    <div class="tc-row">
                                        <div style="flex: 1; min-width: 200px;">
                                            <strong data-target="admin-sa-name-shown">{name.clone()}</strong>
                                            " "
                                            <span class="tc-label">{if a.active { "active" } else { "inactive" }}</span>
                                            <div class="tc-label">{roles_text}</div>
                                        </div>
                                        <button type="button" class="tc-btn tc-btn-sm" data-target=format!("admin-sa-edit-{id}")
                                            aria-label=format!("Edit {name}")
                                            prop:disabled=move || saving.get()
                                            on:click=move |_| open(Editor::Edit(id), draft_of.clone())>
                                            "Edit"
                                        </button>
                                        <button type="button" class="tc-btn tc-btn-sm" data-target=format!("admin-sa-key-{id}")
                                            aria-label=format!("New access key for {name}")
                                            prop:disabled=move || creating.get()
                                            on:click=move |_| open_key_form(id)>
                                            "New access key"
                                        </button>
                                    </div>

                                    <Show when=move || key_form.get() == Some(id)>
                                        <form class="tc-mt-sm" data-target="admin-sa-key-form" on:submit=on_create_key>
                                            <div class="tc-form-grid">
                                                <div class="tc-field">
                                                    <label class="tc-label" for=format!("admin-sa-key-label-{id}")>"What is it for?"</label>
                                                    <input id=format!("admin-sa-key-label-{id}") data-target="admin-sa-key-label" class="tc-input" type="text" maxlength="100"
                                                        prop:value=move || key_label.get()
                                                        on:input=move |ev| key_label.set(event_target_value(&ev)) />
                                                </div>
                                                <div class="tc-field">
                                                    <label class="tc-label" for=format!("admin-sa-key-days-{id}")>"Valid for (days, 1 to 366)"</label>
                                                    <input id=format!("admin-sa-key-days-{id}") data-target="admin-sa-key-days" class="tc-input" type="text" inputmode="numeric"
                                                        prop:value=move || key_lifetime.get()
                                                        on:input=move |ev| key_lifetime.set(event_target_value(&ev)) />
                                                </div>
                                            </div>
                                            {move || key_error.get().map(|msg| view! {
                                                <div class="tc-alert-error tc-mt-sm" role="alert" data-target="admin-sa-key-error">{msg}</div>
                                            })}
                                            <div class="tc-toolbar tc-mt-sm">
                                                <button type="submit" data-target="admin-sa-key-create" class="tc-btn tc-btn-primary tc-btn-sm" disabled=move || creating.get()>
                                                    "Create access key"
                                                </button>
                                                <button type="button" class="tc-btn tc-btn-sm" disabled=move || creating.get() on:click=move |_| key_form.set(None)>"Cancel"</button>
                                            </div>
                                        </form>
                                    </Show>

                                    {move || created.get().filter(|(account, _)| *account == id).map(|(_, key)| view! {
                                        <div class="tc-card tc-mt-sm" role="status" data-target="admin-sa-key-created">
                                            <p class="tc-m-0 tc-mb-sm">
                                                "Copy the access key now and store it in the tool's secret store. It is shown only this once."
                                            </p>
                                            <code data-target="admin-sa-key-value" style="word-break: break-all;">{key}</code>
                                            <div class="tc-toolbar tc-mt-sm">
                                                <button type="button" class="tc-btn tc-btn-sm" data-target="admin-sa-key-copy" on:click=on_copy>
                                                    {move || if copied.get() { "Copied" } else { "Copy" }}
                                                </button>
                                                <button type="button" class="tc-btn tc-btn-sm" data-target="admin-sa-key-done" on:click=move |_| created.set(None)>
                                                    "Done"
                                                </button>
                                            </div>
                                        </div>
                                    })}

                                    <Show when=move || no_keys>
                                        <p class="tc-label tc-mt-sm">"No access keys: this account cannot sign in yet."</p>
                                    </Show>
                                    <ul class="tc-unstyled-list tc-mt-sm">
                                        {a.keys.iter().map(|k| {
                                            let key_id = k.id;
                                            let valid = key_valid(k, at);
                                            let title = key_title(k);
                                            view! {
                                                <li data-target=format!("admin-sa-keyrow-{key_id}") style=if valid { "" } else { "opacity: 0.6;" }>
                                                    <div class="tc-row">
                                                        <div style="flex: 1; min-width: 200px;">
                                                            <span>{title.clone()}</span>
                                                            <div class="tc-label">{key_state(k, at)}</div>
                                                        </div>
                                                        <Show when=move || valid>
                                                            <button type="button" class="tc-btn tc-btn-sm" data-target=format!("admin-sa-revoke-{key_id}")
                                                                on:click=move |_| confirm_revoke.set(Some(key_id))>
                                                                "Revoke"
                                                            </button>
                                                        </Show>
                                                    </div>
                                                    <Show when=move || confirm_revoke.get() == Some(key_id)>
                                                        <div class="tc-toolbar tc-mt-sm" role="alert">
                                                            <span>"Revoke this access key? The tool that uses it can no longer sign in."</span>
                                                            <button type="button" class="tc-btn tc-btn-primary tc-btn-sm" data-target=format!("admin-sa-revoke-confirm-{key_id}")
                                                                on:click=move |_| on_revoke(id, key_id)>
                                                                "Revoke"
                                                            </button>
                                                            <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| confirm_revoke.set(None)>"Cancel"</button>
                                                        </div>
                                                    </Show>
                                                </li>
                                            }
                                        }).collect_view()}
                                    </ul>
                                </li>
                            }
                        }
                    />
                </ul>
            </Show>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(s: &str) -> DateTime<Utc> {
        s.parse().unwrap()
    }

    fn key(label: &str) -> AccessKeyInfo {
        AccessKeyInfo {
            id: Uuid::nil(),
            label: label.into(),
            hint: "\u{2026}ab12".into(),
            created_at: at("2027-03-01T10:00:00Z"),
            expires_at: at("2027-06-01T10:00:00Z"),
            revoked_at: None,
            last_used_at: None,
        }
    }

    fn catalogue() -> Vec<RoleInfo> {
        ["admin", "viewer", "deployer"]
            .into_iter()
            .map(|r| RoleInfo {
                role: r.into(),
                permissions: Vec::new(),
            })
            .collect()
    }

    #[test]
    fn an_account_needs_a_name_and_a_role() {
        let mut d = AccountDraft::new();
        assert!(d.to_input(&catalogue()).unwrap_err().contains("name"));
        d.name = "  Pack deployer ".into();
        assert!(d.to_input(&catalogue()).unwrap_err().contains("role"));
        d.roles = vec!["deployer".into(), "viewer".into()];
        let input = d.to_input(&catalogue()).unwrap();
        assert_eq!(input.name, "Pack deployer");
        // In the order of the catalogue, whatever the order of the clicks.
        assert_eq!(input.roles, ["viewer", "deployer"]);
        assert_eq!(input.active, Some(true));
    }

    #[test]
    fn the_lifetime_of_a_key_is_one_to_366_days() {
        assert_eq!(key_days(" 30 "), Some(30));
        assert_eq!(key_days("366"), Some(366));
        for bad in ["0", "367", "", "x", "1.5", "-3"] {
            assert_eq!(key_days(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_key_says_whether_it_still_signs_in() {
        let now = at("2027-03-10T00:00:00Z");
        let fresh = key("CI");
        assert!(key_valid(&fresh, now));
        assert_eq!(
            key_state(&fresh, now),
            "expires 01/06/2027 \u{b7} never used"
        );
        assert_eq!(key_title(&fresh), "CI  \u{2026}ab12");
        assert_eq!(key_title(&key("")), "\u{2026}ab12");

        let used = AccessKeyInfo {
            last_used_at: Some(at("2027-03-09T08:00:00Z")),
            ..key("CI")
        };
        assert_eq!(
            key_state(&used, now),
            "expires 01/06/2027 \u{b7} last used 09/03/2027"
        );
        let revoked = AccessKeyInfo {
            revoked_at: Some(at("2027-03-02T00:00:00Z")),
            ..key("CI")
        };
        assert!(!key_valid(&revoked, now));
        assert_eq!(key_state(&revoked, now), "revoked 02/03/2027");
        let late = at("2027-07-01T00:00:00Z");
        assert!(!key_valid(&fresh, late));
        assert_eq!(key_state(&fresh, late), "expired 01/06/2027");
    }
}
