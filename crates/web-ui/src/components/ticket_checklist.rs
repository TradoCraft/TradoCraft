//! Internal Helpdesk checklist, shared by the ticket drawer and standalone ticket page.

use crate::i18n::{trf, trs};
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use tradocraft_api_client::helpdesk_admin::{
    AddChecklistItemInput, ChecklistItem, ChecklistTemplate, UpdateChecklistItemInput,
};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api};
use crate::state::AppContext;

#[component]
pub fn ChecklistProgress(done: i64, total: i64) -> impl IntoView {
    (total > 0).then(|| {
        view! {
            <span class=if done == total { "tc-badge tc-badge-success" } else { "tc-badge" }
                data-target="ticket-checklist-progress">
                {move || trf("ticket_checklist.checklist", "Checklist: {done}/{total}", &[("done", &done.to_string()), ("total", &total.to_string())])}
            </span>
        }
    })
}

enum Change {
    Add(String),
    Update(Uuid, UpdateChecklistItemInput),
    Delete(Uuid),
    Apply(Uuid),
}

/// Form state owned by the ticket tab so switching views does not discard it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChecklistDraft {
    new_item: ArcRwSignal<String>,
    adding: ArcRwSignal<bool>,
    editing: ArcRwSignal<Option<Uuid>>,
    description: ArcRwSignal<String>,
    template: ArcRwSignal<String>,
}

#[derive(Clone, Copy)]
struct ChecklistUi {
    ctx: AppContext,
    ticket_id: Uuid,
    rows: RwSignal<Option<Vec<ChecklistItem>>>,
    busy: RwSignal<bool>,
    adding: RwSignal<bool>,
    error: RwSignal<Option<String>>,
    draft: RwSignal<String>,
    draft_state: StoredValue<ChecklistDraft>,
    editing: RwSignal<Option<Uuid>>,
    edit_description: RwSignal<String>,
    template: RwSignal<String>,
    ticket_list_reload: Option<RwSignal<u64>>,
}

impl ChecklistUi {
    fn is_busy(self) -> bool {
        self.busy.get() || self.adding.get()
    }

    fn refresh(self) {
        if self.busy.get_untracked() || self.adding.get_untracked() {
            return;
        }
        self.busy.set(true);
        self.error.set(None);
        spawn_api(
            self.ctx,
            move |client| async move { client.list_ticket_checklist(self.ticket_id).await },
            move |result| self.finish(result),
        );
    }

    fn finish(self, result: Result<Vec<ChecklistItem>, tradocraft_api_client::ApiError>) {
        if !set_alive(self.busy, false) {
            return;
        }
        self.store_rows(result);
    }

    fn store_rows(self, result: Result<Vec<ChecklistItem>, tradocraft_api_client::ApiError>) {
        match result {
            Ok(rows) => self.rows.set(Some(rows)),
            Err(err) => {
                self.rows.set(None);
                self.error.set(Some(err.user_message()));
            }
        }
    }

    fn change(self, change: Change) {
        if self.busy.get_untracked() || self.adding.get_untracked() {
            return;
        }
        self.busy.set(true);
        self.error.set(None);
        let ticket_id = self.ticket_id;
        let added = matches!(&change, Change::Add(_));
        let applied = matches!(&change, Change::Apply(_));
        let draft = self.draft_state.get_value();
        let submitted_item = added.then(|| {
            draft.adding.set(true);
            draft.new_item.get_untracked()
        });
        let submitted_template = applied.then(|| draft.template.get_untracked());
        let submitted_edit = (
            draft.editing.get_untracked(),
            draft.description.get_untracked(),
        );
        spawn_api(
            self.ctx,
            move |client| async move {
                match change {
                    Change::Add(description) => client
                        .add_ticket_checklist_item(
                            ticket_id,
                            &AddChecklistItemInput { description },
                        )
                        .await
                        .map(|_| ()),
                    Change::Update(id, patch) => client
                        .update_ticket_checklist_item(ticket_id, id, &patch)
                        .await
                        .map(|_| ()),
                    Change::Delete(id) => client.delete_ticket_checklist_item(ticket_id, id).await,
                    Change::Apply(id) => client
                        .apply_ticket_checklist_template(ticket_id, id)
                        .await
                        .map(|_| ()),
                }?;
                // Keep a successful write distinct from a failed refresh so an add is not retried.
                Ok(client.list_ticket_checklist(ticket_id).await)
            },
            move |result| {
                if added {
                    if result.is_ok()
                        && submitted_item.as_ref().is_some_and(|item| {
                            draft.new_item.with_untracked(|current| current == item)
                        })
                    {
                        draft.new_item.set(String::new());
                    }
                    draft.adding.set(false);
                }
                match result {
                    Ok(rows) => {
                        if let Some(reload) = self.ticket_list_reload {
                            reload.try_update(|value| *value = value.wrapping_add(1));
                        }
                        if submitted_template.as_ref().is_some_and(|template| {
                            draft.template.with_untracked(|current| current == template)
                        }) {
                            draft.template.set(String::new());
                        }
                        if (
                            draft.editing.get_untracked(),
                            draft.description.get_untracked(),
                        ) == submitted_edit
                        {
                            draft.editing.set(None);
                        }
                        if !set_alive(self.busy, false) {
                            return;
                        }
                        self.store_rows(rows);
                    }
                    Err(err) => {
                        if set_alive(self.busy, false) {
                            self.error.set(Some(err.user_message()));
                        }
                    }
                }
            },
        );
    }
}

fn checklist_row(
    ui: ChecklistUi,
    item: ChecklistItem,
    can_write: Signal<bool>,
    up: Option<i32>,
    down: Option<i32>,
) -> impl IntoView {
    let id = item.id;
    let done = item.done;
    let description = item.description;
    let edit_value = StoredValue::new(description.clone());
    let checkbox = NodeRef::<leptos::html::Input>::new();
    let confirming = RwSignal::new(false);
    let on_edit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let description = ui.edit_description.get_untracked().trim().to_string();
        if !description.is_empty() {
            ui.change(Change::Update(
                id,
                UpdateChecklistItemInput {
                    description: Some(description),
                    ..Default::default()
                },
            ));
        }
    };
    view! {
        <li class="tc-mb-xs" data-target=format!("ticket-checklist-item-{id}")>
            <div class="tc-toolbar">
                <label>
                    <input type="checkbox" node_ref=checkbox prop:checked=done
                        disabled=move || !can_write.get() || ui.is_busy()
                        on:change=move |_| {
                            if let Some(el) = checkbox.get_untracked() {
                                el.set_checked(done);
                            }
                            ui.change(Change::Update(id, UpdateChecklistItemInput {
                                done: Some(!done), ..Default::default()
                            }));
                        }
                    />
                    " " {description}
                </label>
                <Show when=move || can_write.get()>
                    <button type="button" class="tc-btn tc-btn-sm" disabled=move || ui.is_busy()
                        on:click=move |_| {
                            ui.edit_description.set(edit_value.get_value());
                            ui.editing.set(Some(id));
                        }>{trs("ui.edit", "Edit")}</button>
                    {[(up, trs("ui.move_up", "Move up")), (down, trs("ui.move_down", "Move down"))].into_iter().map(|(position, label)| view! {
                        <button type="button" class="tc-btn tc-btn-sm"
                            disabled=move || position.is_none() || ui.is_busy()
                            on:click=move |_| ui.change(Change::Update(id, UpdateChecklistItemInput {
                                position, ..Default::default()
                            }))>{label}</button>
                    }).collect_view()}
                    <button type="button" class="tc-btn tc-btn-sm" disabled=move || ui.is_busy()
                        on:click=move |_| confirming.set(true)>{trs("ui.delete", "Delete")}</button>
                </Show>
            </div>
            <Show when=move || can_write.get() && ui.editing.get() == Some(id)>
                <form class="tc-toolbar" on:submit=on_edit>
                    <input class="tc-input" required aria-label=trs("ticket_checklist.checklist_item", "Checklist item")
                        disabled=move || ui.is_busy() prop:value=move || ui.edit_description.get()
                        on:input=move |ev| ui.edit_description.set(event_target_value(&ev)) />
                    <button type="submit" class="tc-btn tc-btn-sm" disabled=move || ui.is_busy()>{trs("ui.save", "Save")}</button>
                    <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| ui.editing.set(None)>{trs("ui.cancel", "Cancel")}</button>
                </form>
            </Show>
            <Show when=move || can_write.get() && confirming.get()>
                <div class="tc-toolbar">
                    <span>{trs("ticket_checklist.delete_this_checklist_item", "Delete this checklist item?")}</span>
                    <button type="button" class="tc-btn tc-btn-sm" disabled=move || ui.is_busy()
                        on:click=move |_| {
                            confirming.set(false);
                            ui.change(Change::Delete(id));
                        }>{trs("ticket_checklist.delete_item", "Delete item")}</button>
                    <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| confirming.set(false)>{trs("ui.cancel", "Cancel")}</button>
                </div>
            </Show>
        </li>
    }
}

#[component]
pub fn TicketChecklist(
    ticket_id: Uuid,
    #[prop(optional)] draft: ChecklistDraft,
    #[prop(optional)] ticket_list_reload: Option<RwSignal<u64>>,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let can_write = Signal::derive(move || {
        ctx.session.with(|session| {
            session
                .as_ref()
                .is_some_and(|s| s.me.has_permission("helpdesk.write"))
        })
    });
    let ui = ChecklistUi {
        ctx,
        ticket_id,
        rows: RwSignal::new(None),
        busy: RwSignal::new(false),
        adding: draft.adding.clone().into(),
        error: RwSignal::new(None),
        draft: draft.new_item.clone().into(),
        editing: draft.editing.clone().into(),
        edit_description: draft.description.clone().into(),
        template: draft.template.clone().into(),
        draft_state: StoredValue::new(draft),
        ticket_list_reload,
    };
    let templates = RwSignal::new(Vec::<ChecklistTemplate>::new());
    let template_error = RwSignal::new(None::<String>);
    let waiting_for_add = ui.adding.get_untracked();
    Effect::new(move |_| {
        if ctx.session.with(Option::is_some) && (!waiting_for_add || !ui.adding.get()) {
            ui.refresh();
        }
    });
    Effect::new(move |_| {
        if can_write.get() {
            spawn_api(
                ctx,
                |client| async move { client.list_checklist_templates().await },
                move |result| match result {
                    Ok(list) => {
                        set_alive(templates, list.into_iter().filter(|t| t.active).collect());
                    }
                    Err(err) => {
                        set_alive(template_error, Some(err.user_message()));
                    }
                },
            );
        }
    });
    let on_add = move |ev: SubmitEvent| {
        ev.prevent_default();
        let description = ui.draft.get_untracked().trim().to_string();
        if !description.is_empty() {
            ui.change(Change::Add(description));
        }
    };
    let on_apply = move |ev: SubmitEvent| {
        ev.prevent_default();
        if let Ok(id) = ui.template.get_untracked().parse() {
            ui.change(Change::Apply(id));
        }
    };
    let disabled = move || ui.is_busy() || ui.rows.with(Option::is_none);
    view! {
        <section class="tc-card" data-target="ticket-checklist">
            <div class="tc-toolbar">
                <h3>{trs("ticket_checklist.title", "Checklist")}</h3>
                {move || ui.rows.with(|rows| rows.as_ref().map(|rows| {
                    let done = rows.iter().filter(|item| item.done).count() as i64;
                    view! { <ChecklistProgress done=done total=rows.len() as i64 /> }
                }))}
                <button type="button" class="tc-btn tc-btn-sm" disabled=move || ui.is_busy()
                    on:click=move |_| ui.refresh()>{trs("ticket_checklist.refresh_checklist", "Refresh checklist")}</button>
            </div>
            {move || ui.error.get().map(|error| view! { <p class="tc-alert-error" role="alert">{error}</p> })}
            {move || (ui.is_busy() && ui.rows.with(Option::is_none)).then(|| view! {
                <p role="status">{trs("ticket_checklist.loading_checklist", "Loading checklist…")}</p>
            })}
            {move || ui.rows.get().map(|rows| {
                if rows.is_empty() {
                    return view! { <p>{trs("ticket_checklist.no_checklist_items", "No checklist items.")}</p> }.into_any();
                }
                let len = rows.len();
                view! {
                    <ul style="list-style: none; padding: 0;">
                        {rows.into_iter().enumerate().map(|(index, item)| checklist_row(
                            ui, item, can_write,
                            (index > 0).then_some(index as i32),
                            (index + 1 < len).then_some(index as i32 + 2),
                        )).collect_view()}
                    </ul>
                }.into_any()
            })}
            <Show when=move || can_write.get()>
                <form class="tc-toolbar" on:submit=on_add>
                    <input class="tc-input" data-target="checklist-new-item" required aria-label=trs("ticket_checklist.new_checklist_item", "New checklist item") placeholder=trs("ticket_checklist.new_checklist_item", "New checklist item")
                        prop:value=move || ui.draft.get() disabled=disabled
                        on:input=move |ev| ui.draft.set(event_target_value(&ev)) />
                    <button type="submit" class="tc-btn tc-btn-sm" data-target="checklist-add-btn" disabled=disabled>{trs("ticket_checklist.add_item", "Add item")}</button>
                </form>
                {move || template_error.get().map(|error| view! {
                    <p class="tc-alert-error" role="alert">{trf("ticket_checklist.could_not_load_checklist_templates", "Could not load checklist templates. {error}", &[("error", &error.to_string())])}</p>
                })}
                <Show when=move || !templates.with(Vec::is_empty)>
                    <form class="tc-toolbar" on:submit=on_apply>
                        <select class="tc-select" aria-label=trs("ticket_checklist.checklist_template", "Checklist template") required disabled=disabled
                            prop:value=move || ui.template.get()
                            on:change=move |ev| ui.template.set(event_target_value(&ev))>
                            <option value="">{trs("ticket_checklist.choose_a_template", "Choose a template")}</option>
                            {move || templates.get().into_iter().map(|template| view! {
                                <option value=template.id.to_string()>{template.name}</option>
                            }).collect_view()}
                        </select>
                        <button type="submit" class="tc-btn tc-btn-sm" data-target="checklist-apply-tpl" disabled=disabled>{trs("ticket_checklist.apply_template", "Apply template")}</button>
                    </form>
                </Show>
            </Show>
        </section>
    }
}
