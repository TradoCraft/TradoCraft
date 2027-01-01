//! The mail to the customers of a recall (`/stock/recalls/:id/mail`, ADR 0162): a text per
//! language, a PDF if there is one, a preview, and only then the sending.

use std::collections::BTreeMap;

use leptos::prelude::*;
use serde_json::{json, Value};
use tradocraft_api_client::inventory::RecallDetail;
use tradocraft_api_client::kb_admin::{KbDocument, KbDocumentDetail};
use tradocraft_api_client::{MailMergeDraft, MailMergePreview, MailMergeRecipient};
use uuid::Uuid;

use super::recall::delivery;
use super::recalls::keep_filter;
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::files::download_api_pdf;
use crate::i18n::{content_languages, language_name};
use crate::pages::phase2::{self as ui, DialogPanel, Mutation, Status};
use crate::state::AppContext;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Message {
    subject: String,
    body: String,
}

/// The texts of a draft, with an empty one for every language that has none.
fn messages(draft: Option<&MailMergeDraft>, languages: &[String]) -> BTreeMap<String, Message> {
    let text = |message: &Value, key: &str| message[key].as_str().unwrap_or_default().to_owned();
    let saved = draft.into_iter().flat_map(|d| &d.messages);
    languages
        .iter()
        .map(|language| (language.clone(), Message::default()))
        .chain(saved.map(|(language, message)| {
            let message = Message {
                subject: text(message, "subject"),
                body: text(message, "body"),
            };
            (language.clone(), message)
        }))
        .collect()
}

/// The texts as they are saved: languages without any text are left out.
fn to_save(messages: &BTreeMap<String, Message>) -> BTreeMap<String, Value> {
    messages
        .iter()
        .filter(|(_, m)| !m.subject.trim().is_empty() || !m.body.trim().is_empty())
        .map(|(language, m)| {
            (
                language.clone(),
                json!({ "subject": m.subject, "body": m.body }),
            )
        })
        .collect()
}

fn issue(code: &str) -> &str {
    match code {
        "select_contact" => "Select a contact",
        "missing_address" => "Missing email address",
        "missing_translation" => "Missing subject or message in this language",
        "missing_pdf" => "Missing PDF in this language",
        other => other,
    }
}

/// The revisions of a document that may go to customers, the newest first.
fn revisions(document: &KbDocumentDetail) -> Vec<i32> {
    let mut found: Vec<i32> = document
        .pdfs
        .iter()
        .filter(|pdf| pdf.published && pdf.customer_shareable)
        .map(|pdf| pdf.revision)
        .collect();
    found.sort_unstable_by(|a, b| b.cmp(a));
    found.dedup();
    found
}

#[component]
pub fn RecallMailPage() -> impl IntoView {
    let id = ui::record_id();
    let data = ui::load(RwSignal::new(0), move |client| {
        let id = id.get();
        async move {
            let Some(id) = id else {
                return Ok(None);
            };
            let recall = client.get_recall(id).await?;
            let documents = client.list_customer_kb_documents().await?;
            let preview = client.get_recall_mail(id).await?;
            Ok(Some((recall, documents, preview)))
        }
    });
    let back = move || {
        id.get()
            .map(|id| ui::link("← Recall", &keep_filter(&format!("/stock/recalls/{id}"))))
    };
    view! {
        <div class="tc-stack-md" data-target="recall-mail-page">
            <div>
                {back}
                <h1 class="tc-page-title">"Write to the customers"</h1>
                <p class="tc-page-subtitle">"This goes to every customer of the recall who was not dealt with yet, also to those who unsubscribed from mailings. Only write about the recall."</p>
            </div>
            {ui::loaded(data, |data| match data {
                Some((recall, documents, preview)) => view! {
                    <MailForm recall documents preview />
                }.into_any(),
                None => view! { <p class="tc-alert-error" role="alert">"There is no such recall."</p> }.into_any(),
            })}
        </div>
    }
}

#[component]
fn MailForm(
    recall: RecallDetail,
    documents: Vec<KbDocument>,
    preview: MailMergePreview,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let recall = recall.recall;
    let id = recall.id;
    let open = recall.status == "open";
    let draft = preview.draft.clone();
    let languages = content_languages(&ctx);
    let first = languages.first().cloned().unwrap_or_else(|| "en".into());
    let texts = RwSignal::new(messages(draft.as_ref(), &languages));
    let language = RwSignal::new(first);
    // A document that may no longer go to customers cannot be chosen, so the draft loses it.
    let drafted = draft.as_ref().and_then(|d| d.document_id);
    let chosen = drafted.filter(|id| documents.iter().any(|d| d.id == *id));
    let document = RwSignal::new(chosen);
    let revision = RwSignal::new(
        draft
            .as_ref()
            .and_then(|d| d.revision.filter(|_| chosen.is_some())),
    );
    let recipients = RwSignal::new(draft.and_then(|d| d.recipients).unwrap_or_default());
    let preview = RwSignal::new(preview);
    // The preview is not of what is filled in now.
    let stale = RwSignal::new(chosen != drafted);
    let confirming = RwSignal::new(None::<Uuid>);
    let sent = RwSignal::new(0);
    let mutation = Mutation::new(sent);
    let fb = Feedback::new();

    let published = ui::load(RwSignal::new(0), move |client| {
        let document = document.get();
        async move {
            match document {
                Some(id) => client.get_kb_document(id).await.map(|d| revisions(&d)),
                None => Ok(Vec::new()),
            }
        }
    });
    // The newest, unless the one of the draft is still there.
    Effect::new(move |_| {
        if let Some(Ok(found)) = published.get() {
            let chosen = revision.get_untracked();
            if !chosen.is_some_and(|r| found.contains(&r)) && chosen != found.first().copied() {
                revision.set(found.first().copied());
                stale.set(true);
            }
        }
    });
    let history = ui::load(sent, move |client| async move {
        client.list_recall_mail_history(id).await
    });
    let ready = move || document.get().is_none() == revision.get().is_none();
    // Sending the same mail again does nothing, so it is not offered.
    let already = move || {
        let approval = preview.with(|p| p.approval_id);
        history.with(|h| match h {
            Some(Ok(rows)) => rows.iter().any(|row| Some(row.mailing_id) == approval),
            _ => false,
        })
    };
    let eligible = move || {
        preview.with(|p| {
            p.audience
                .iter()
                .filter(|row| row.issues.is_empty())
                .count()
        })
    };
    let save = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let body = MailMergeDraft {
            document_id: document.get_untracked(),
            revision: revision.get_untracked(),
            messages: texts.with_untracked(to_save),
            recipients: Some(recipients.get_untracked()),
        };
        mutation.run(
            move |c| async move { c.put_recall_mail(id, &body).await },
            move |saved| {
                preview.set(saved);
                stale.set(false);
                Ok(())
            },
        );
    };
    let send = move |approval: Uuid| {
        confirming.set(None);
        mutation.run(
            move |c| async move { c.confirm_recall_mail(id, approval).await },
            move |()| {
                mutation.saved("The mail is on its way.");
                Ok(())
            },
        );
    };
    let text = move |f: fn(&Message) -> &String| {
        texts
            .with(|texts| language.with(|l| texts.get(l).map(|m| f(m).clone()).unwrap_or_default()))
    };
    let write = move |f: &dyn Fn(&mut Message)| {
        let language = language.get_untracked();
        texts.update(|texts| f(texts.entry(language).or_default()));
        stale.set(true);
    };
    let options = texts.with_untracked(|t| {
        // In the order of the company, then what else the draft has.
        let mut codes = languages;
        codes.extend(
            t.keys()
                .filter(|code| !codes.contains(code))
                .cloned()
                .collect::<Vec<_>>(),
        );
        codes
    });
    let busy = mutation.pending;
    let can_send = ui::can("mail_merge.send");
    view! {
        <p class="tc-m-0" data-target="recall-mail-about">
            {format!("{} · {} {}", recall.number, recall.product_code, recall.item_number)}
        </p>
        <Status mutation />
        <FeedbackView fb prefix="recall-mail" />
        {(!open).then(|| view! {
            <p class="tc-alert-error tc-m-0">"The recall is closed. Open it again before you write."</p>
        })}
        <form class="tc-card tc-stack-sm" on:submit=save>
            <label class="tc-phase-field">
                <span>"PDF (optional)"</span>
                <select class="tc-select" data-target="recall-mail-document" disabled=move || busy.get()
                    on:change=move |ev| {
                        revision.set(None);
                        document.set(event_target_value(&ev).parse().ok());
                        stale.set(true);
                    }>
                    <option value="" selected=move || document.get().is_none()>"No PDF"</option>
                    {documents.into_iter().map(|d| view! {
                        <option value=d.id.to_string() selected=move || document.get() == Some(d.id)>{d.title}</option>
                    }).collect_view()}
                </select>
            </label>
            {move || document.get().map(|_| ui::loaded(published, move |found| if found.is_empty() {
                view! { <p class="tc-alert-error tc-m-0">"This document has no PDF that may go to customers."</p> }.into_any()
            } else {
                view! {
                    <label class="tc-phase-field">
                        <span>"Revision"</span>
                        <select class="tc-select" data-target="recall-mail-revision" disabled=move || busy.get()
                            on:change=move |ev| { revision.set(event_target_value(&ev).parse().ok()); stale.set(true); }>
                            {found.into_iter().map(|r| view! {
                                <option value=r.to_string() selected=move || revision.get() == Some(r)>{r}</option>
                            }).collect_view()}
                        </select>
                    </label>
                }.into_any()
            }))}
            <label class="tc-phase-field">
                <span>"Language"</span>
                <select class="tc-select" data-target="recall-mail-language"
                    on:change=move |ev| language.set(event_target_value(&ev))>
                    {options.into_iter().map(|code| {
                        let name = language_name(&code);
                        let value = code.clone();
                        view! { <option value=value selected=move || language.with(|l| *l == code)>{name}</option> }
                    }).collect_view()}
                </select>
            </label>
            <label class="tc-phase-field">
                <span>"Subject"</span>
                <input type="text" class="tc-input" data-target="recall-mail-subject" disabled=move || busy.get()
                    prop:value=move || text(|m| &m.subject)
                    on:input=move |ev| { let value = event_target_value(&ev); write(&|m| m.subject.clone_from(&value)); } />
            </label>
            <label class="tc-phase-field">
                <span>"Message"</span>
                <textarea class="tc-input" rows="8" data-target="recall-mail-body" disabled=move || busy.get()
                    prop:value=move || text(|m| &m.body)
                    on:input=move |ev| { let value = event_target_value(&ev); write(&|m| m.body.clone_from(&value)); }></textarea>
            </label>
            <p class="tc-muted tc-m-0">
                "{{goods}} lists what each customer received. You can also use {{customer.name}} and {{contact.name}}."
            </p>
            <div class="tc-phase-actions">
                <button type="submit" class="tc-btn" data-target="recall-mail-save"
                    disabled=move || !open || busy.get() || !ready()>"Save and preview"</button>
                <Show when=move || can_send && preview.with(|p| p.approval_id.is_some())>
                    <button type="button" class="tc-btn tc-btn-primary" data-target="recall-mail-send"
                        disabled=move || !open || busy.get() || stale.get() || eligible() == 0 || already()
                        on:click=move |_| confirming.set(preview.with_untracked(|p| p.approval_id))>"Send"</button>
                </Show>
            </div>
            {(!can_send).then(|| view! {
                <p class="tc-muted tc-m-0">"You can prepare the mail. Sending it takes the right to send mailings."</p>
            })}
            {move || (stale.get() && preview.with(|p| !p.audience.is_empty())).then(|| view! {
                <p class="tc-m-0" data-target="recall-mail-stale">"Save to refresh the preview."</p>
            })}
            {move || (!stale.get() && already()).then(|| view! {
                <p class="tc-m-0">"This mail was sent. Change the text to write again."</p>
            })}
        </form>
        <section class="tc-stack-sm" data-target="recall-mail-audience">
            {move || preview.with(|p| (p.draft.is_some() && p.audience.is_empty()).then(|| view! {
                <p>"Nobody is left to write to: every customer was dealt with."</p>
            }))}
            {move || preview.with(|p| (!p.audience.is_empty()).then(|| view! {
                <h2>"Who gets it"</h2>
                {p.audience.iter().map(|row| recipient(
                    row, p.draft.as_ref().and_then(|d| d.document_id.zip(d.revision)), ctx, fb,
                    move |contact| {
                        recipients.update(|r| { r.insert(contact.0.to_string(), json!(contact.1)); });
                        stale.set(true);
                    },
                )).collect_view()}
            }))}
        </section>
        <section data-target="recall-mail-history">
            <h2>"What was sent"</h2>
            {ui::loaded(history, |rows| ui::table(
                &["Customer", "Email", "Subject", "PDF", "When (UTC)", "Status"],
                rows.into_iter().map(|row| vec![
                    ui::text(row.customer_name),
                    ui::text(row.email),
                    ui::text(row.subject),
                    ui::text(row.pdf),
                    ui::text(format_timestamp(row.confirmed_at)),
                    ui::text(match row.delivery_error {
                        Some(error) => format!("{}: {error}", delivery(&row.delivery)),
                        None => delivery(&row.delivery).to_owned(),
                    }),
                ]).collect(),
                "Nothing yet.",
            ))}
        </section>
        {move || confirming.get().map(|approval| view! {
            <DialogPanel title="Send the mail" on_close=Callback::new(move |()| confirming.set(None))>
                <h2>"Send the mail"</h2>
                <p>{match eligible() {
                    1 => "One customer gets a mail.".to_owned(),
                    n => format!("{n} customers each get a mail."),
                }}</p>
                {match preview.with_untracked(|p| p.audience.len()) - eligible() {
                    0 => None,
                    n => Some(view! { <p class="tc-alert-error">{format!("{n} of the list cannot be mailed yet. See why in the preview.")}</p> }),
                }}
                <div class="tc-phase-actions">
                    <button type="button" class="tc-btn tc-btn-primary" data-target="recall-mail-confirm"
                        on:click=move |_| send(approval)>"Send"</button>
                    <button type="button" class="tc-btn" on:click=move |_| confirming.set(None)>"Cancel"</button>
                </div>
            </DialogPanel>
        })}
    }
}

/// One customer, with the mail as they get it.
fn recipient(
    row: &MailMergeRecipient,
    pdf: Option<(Uuid, i32)>,
    ctx: AppContext,
    fb: Feedback,
    choose: impl Fn((Uuid, Uuid)) + Copy + Send + 'static,
) -> AnyView {
    let customer = row.customer_id;
    let label = format!("Contact of {}", row.customer_name);
    let chosen = row.contact_id;
    let contacts: Vec<(Uuid, String)> = row
        .contacts
        .iter()
        .filter_map(|c| {
            let id = c["id"].as_str()?.parse().ok()?;
            Some((id, c["name"].as_str().unwrap_or_default().to_owned()))
        })
        .collect();
    let file = row
        .pdf
        .clone()
        .zip(pdf)
        .map(|(name, (document, revision))| {
            let language = row.language.clone();
            let label = name.clone();
            view! {
                <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| {
                    let language = language.clone();
                    download_api_pdf(ctx, fb, name.clone(), move |c| async move {
                        c.download_kb_document_revision_pdf(document, revision, &language).await
                    });
                }>{label}</button>
            }
        });
    view! {
        <article class="tc-card tc-stack-sm" data-target="recall-mail-recipient">
            <p class="tc-m-0">
                <strong>{row.customer_name.clone()}</strong>
                {format!(" · {}", language_name(&row.language))}
                {row.email.as_ref().map(|email| format!(" · {email}"))}
            </p>
            {(!row.issues.is_empty()).then(|| view! {
                <p class="tc-alert-error tc-m-0">{row.issues.iter().map(|i| issue(i)).collect::<Vec<_>>().join(" · ")}</p>
            })}
            {(!contacts.is_empty()).then(|| view! {
                <select class="tc-select tc-maxw-240" aria-label=label
                    on:change=move |ev| if let Ok(contact) = event_target_value(&ev).parse() { choose((customer, contact)) }>
                    <option value="" disabled=true selected=chosen.is_none()>"Select a contact"</option>
                    {contacts.into_iter().map(|(id, name)| view! {
                        <option value=id.to_string() selected={chosen == Some(id)}>{name}</option>
                    }).collect_view()}
                </select>
            })}
            {row.subject.as_ref().map(|subject| view! { <p class="tc-m-0"><strong>{subject.clone()}</strong></p> })}
            {row.body.as_ref().map(|body| view! { <p class="tc-m-0" style="white-space: pre-wrap">{body.clone()}</p> })}
            {file}
        </article>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_draft_keeps_its_texts_and_gets_the_other_languages() {
        let draft: MailMergeDraft = serde_json::from_value(json!({
            "messages": { "pl": { "subject": "S", "body": "B" } }, "recipients": {},
        }))
        .unwrap();
        let mut texts = messages(Some(&draft), &["nl".into(), "fr".into()]);
        assert_eq!(texts.keys().collect::<Vec<_>>(), ["fr", "nl", "pl"]);
        assert_eq!(texts["pl"].body, "B");
        assert_eq!(to_save(&texts), draft.messages);
        texts.get_mut("nl").unwrap().subject = "Terugroep".into();
        assert_eq!(to_save(&texts).len(), 2);
    }

    #[test]
    fn only_published_revisions_for_customers_can_go_along() {
        let pdf = |language: &str, revision: i32, published: bool, shareable: bool| {
            json!({ "language": language, "revision": revision, "published": published,
                    "customer_shareable": shareable })
        };
        let document: KbDocumentDetail = serde_json::from_value(json!({
            "document": { "id": Uuid::nil(), "title": "T", "kind": "k", "keywords": [], "product_codes": [] },
            "pdfs": [pdf("nl", 1, true, true), pdf("nl", 3, true, true), pdf("fr", 3, true, true),
                     pdf("nl", 2, true, false), pdf("nl", 4, false, true)],
        }))
        .unwrap();
        assert_eq!(revisions(&document), [3, 1]);
    }
}
