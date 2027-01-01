//! One recall (`/stock/recalls/:id`, ADR 0162): the customers to reach, what each received, and
//! what was agreed with them.

use std::future::Future;

use leptos::prelude::*;
use leptos_router::components::A;
use serde_json::json;
use tradocraft_api_client::inventory::{
    Recall, RecallCustomer, RecallCustomerInput, RecallCustomerUpdate, RecallDetail,
    RecallStatusInput, ReceivedGoods,
};
use tradocraft_api_client::{ApiError, Client};
use uuid::Uuid;

use super::recalls::{keep_filter, may_write, status_badge};
use super::trace::gaps;
use crate::components::chatter::format_timestamp;
use crate::components::inputs::format_decimal_clean;
use crate::components::shell::app_href;
use crate::pages::phase2::{self as ui, Field, FieldType, Lookup, Mutation, Status};

#[component]
pub fn RecallPage() -> impl IntoView {
    let id = ui::record_id();
    let revision = RwSignal::new(0);
    let mutation = Mutation::new(revision);
    let detail = ui::load(revision, move |client| {
        let id = id.get();
        async move {
            match id {
                Some(id) => client.get_recall(id).await.map(Some),
                None => Ok(None),
            }
        }
    });
    view! {
        <div class="tc-stack-md" data-target="recall-page">
            {move || ui::link("← Recalls", &keep_filter("/stock/recalls"))}
            <Status mutation />
            {ui::loaded(detail, move |detail| match detail {
                Some(detail) => page(&detail, mutation),
                None => view! { <p class="tc-alert-error" role="alert">"There is no such recall."</p> }.into_any(),
            })}
        </div>
    }
}

/// What to look at before the recall can be over.
fn warnings(detail: &RecallDetail) -> Vec<String> {
    let recall = &detail.recall;
    let open = recall.status == "open";
    let mut warnings = Vec::new();
    if open && recall.lot_id.is_some() && recall.item_status == "available" {
        warnings.push("This lot can still be shipped and used. Block it to stop that.".to_owned());
    }
    if open && detail.new_customers > 0 {
        warnings.push(match detail.new_customers {
            1 => "One customer who received some is not on the list yet.".to_owned(),
            n => format!("{n} customers who received some are not on the list yet."),
        });
    }
    warnings.extend(gaps(
        detail.truncated,
        detail.open_ends,
        detail.issues_without_customer,
    ));
    warnings
}

/// Why the recall cannot be closed yet.
fn unfinished(detail: &RecallDetail) -> Option<&'static str> {
    if detail.recall.handled_count < detail.recall.customer_count {
        Some("Close it when every customer was dealt with.")
    } else if detail.new_customers > 0 {
        Some("Look for customers again before you close it.")
    } else {
        None
    }
}

fn page(detail: &RecallDetail, mutation: Mutation) -> AnyView {
    let recall = &detail.recall;
    let facts = [
        (
            "Product",
            format!("{} · {}", recall.product_code, recall.product_name),
        ),
        (
            if recall.serial_unit_id.is_some() {
                "Serial number"
            } else {
                "Lot"
            },
            recall.item_number.clone(),
        ),
        ("Reason", recall.reason.clone()),
        (
            "Started (UTC)",
            format!(
                "{} · {}",
                format_timestamp(recall.created_at),
                recall.created_by_name
            ),
        ),
        (
            "Closed (UTC)",
            recall.closed_at.map_or_else(String::new, |at| {
                let by = recall.closed_by_name.as_deref().unwrap_or_default();
                format!("{} · {by}", format_timestamp(at))
            }),
        ),
    ];
    let can_edit = recall.status == "open" && may_write();
    let id = recall.id;
    view! {
        <h1 class="tc-page-title">
            {format!("Recall {} ", recall.number)}
            <span data-target="recall-status">{status_badge(&recall.status)}</span>
        </h1>
        <dl class="tc-detail-grid" data-target="recall-facts">
            {facts.into_iter().filter(|(_, value)| !value.is_empty()).map(|(label, value)| view! {
                <div><dt class="tc-label">{label}</dt><dd class="tc-m-0">{value}</dd></div>
            }).collect_view()}
        </dl>
        {warnings(detail).into_iter().map(|text| view! {
            <p class="tc-alert-error tc-m-0" data-target="recall-warning">{text}</p>
        }).collect_view()}
        {actions(detail, mutation)}
        <section data-target="recall-customers">
            <h2>"Customers"</h2>
            {(recall.customer_count > 0).then(|| view! {
                <p data-target="recall-progress">
                    {format!("{} of {} dealt with", recall.handled_count, recall.customer_count)}
                </p>
            })}
            {ui::table(
                &["Customer", "Received", "Dealt with", "Last mail", "Note", ""],
                detail.customers.iter().map(|c| row(id, c, can_edit, mutation)).collect(),
                "No customers on the list.",
            )}
        </section>
    }
    .into_any()
}

/// A button that changes the recall and shows it as it is afterwards.
fn change<F, Fut>(
    label: &'static str,
    done: &'static str,
    disabled: bool,
    mutation: Mutation,
    request: F,
) -> AnyView
where
    F: FnOnce(Client) -> Fut + Clone + Send + 'static,
    Fut: Future<Output = Result<RecallDetail, ApiError>> + 'static,
{
    view! {
        <button type="button" class="tc-btn" disabled=move || disabled || mutation.pending.get()
            on:click=move |_| {
                let request = request.clone();
                mutation.run(
                    move |c| async move {
                        // Somebody else may have changed it: show what it is now.
                        Ok(ui::or_reload(mutation, request(c).await).map_err(|err| err.user_message()))
                    },
                    move |result| {
                        result?;
                        mutation.saved(done);
                        Ok(())
                    },
                );
            }>{label}</button>
    }
    .into_any()
}

fn actions(detail: &RecallDetail, mutation: Mutation) -> AnyView {
    let Recall {
        id,
        lot_id,
        serial_unit_id,
        ..
    } = detail.recall;
    let open = detail.recall.status == "open";
    let waiting = detail.recall.customer_count > detail.recall.handled_count;
    let can_mail = open && waiting && ui::can("customers.write") && ui::can("kb.read");
    let can_write = may_write();
    let unfinished = open.then(|| unfinished(detail)).flatten();
    let trace = match (lot_id, serial_unit_id) {
        (Some(lot), _) => format!("/stock/lots/{lot}/trace"),
        (_, Some(unit)) => format!("/stock/serials/{unit}/trace"),
        _ => "/stock/lots".to_owned(),
    };
    view! {
        <div class="tc-header-actions tc-wrap">
            {can_mail.then(|| view! {
                <A href=app_href(&keep_filter(&format!("/stock/recalls/{id}/mail")))
                    attr:class="tc-btn tc-btn-primary" attr:data-target="recall-mail">"Write to the customers"</A>
            })}
            <A href=app_href(&trace) attr:class="tc-btn">"Trace"</A>
            {lot_id.map(|lot| view! {
                <A href=app_href(&format!("/stock/lots/{lot}")) attr:class="tc-btn" attr:data-target="recall-lot">
                    {format!("Lot {}", detail.recall.item_number)}
                </A>
            })}
            {(open && can_write).then(|| view! {
                {change(
                    "Look for customers again", "The list has every customer the trace finds now.", false, mutation,
                    move |c| async move { c.refresh_recall(id).await },
                )}
                {add_customer(id, mutation)}
            })}
            {can_write.then(|| {
                let (label, done, status) = if open {
                    ("Close the recall", "The recall is closed.", "closed")
                } else {
                    ("Open again", "The recall is open again.", "open")
                };
                change(label, done, unfinished.is_some(), mutation, move |c| async move {
                    c.set_recall_status(id, &RecallStatusInput { status: status.into() }).await
                })
            })}
        </div>
        {unfinished.filter(|_| can_write).map(|text| view! { <p class="tc-muted tc-m-0">{text}</p> })}
    }
    .into_any()
}

fn add_customer(recall: Uuid, mutation: Mutation) -> AnyView {
    let fields = vec![
        Field::lookup("customer_id", "Customer", Lookup::Customer, vec![]).required(),
        Field::new("note", "Note", FieldType::Multiline),
    ];
    ui::editor(
        "Add customer",
        fields,
        json!({}),
        mutation,
        move |value, open| {
            let Ok(body) = serde_json::from_value::<RecallCustomerInput>(value) else {
                mutation.message.set(Some(Err("Choose a customer.".into())));
                return;
            };
            mutation.run(
                move |c| async move { c.add_recall_customer(recall, &body).await },
                move |_| {
                    let _ = open.try_set(false);
                    mutation.saved("Customer added.");
                    Ok(())
                },
            );
        },
    )
}

/// One line per lot or unit that the customer received.
fn received(goods: &ReceivedGoods) -> String {
    let mut parts = vec![
        format!("{} {}", goods.product_code, goods.number),
        format!("{} {}", format_decimal_clean(goods.quantity), goods.unit),
    ];
    parts.extend(goods.document_number.clone());
    parts.extend(goods.shipped_at.map(|at| at.date_naive().to_string()));
    parts.join(" · ")
}

pub(super) fn delivery(status: &str) -> &str {
    match status {
        "queued" => "Queued",
        "sent" => "Sent",
        "failed" => "Failed",
        other => other,
    }
}

fn row(
    recall: Uuid,
    customer: &RecallCustomer,
    can_edit: bool,
    mutation: Mutation,
) -> Vec<AnyView> {
    let id = customer.customer_id;
    let goods = view! {
        {customer.goods.iter().map(|g| view! { <div>{received(g)}</div> }).collect_view()}
        {(!customer.from_trace).then(|| view! { <div class="tc-muted">"Added by hand"</div> })}
    };
    let handled = match customer.handled_at {
        Some(at) => {
            let by = customer.handled_by_name.as_deref().unwrap_or_default();
            ui::text(format!("{by}, {} UTC", format_timestamp(at)))
        }
        None => view! { <span class="tc-badge tc-badge-warning">"Not yet"</span> }.into_any(),
    };
    let mail = customer.mail.as_deref().map(|status| {
        let when = customer.mailed_at.map(format_timestamp).unwrap_or_default();
        let error = customer.mail_error.clone();
        view! {
            <span class="tc-badge" class:tc-badge-error={status == "failed"}>{delivery(status).to_owned()}</span>
            {format!(" {when} UTC")}
            {error.map(|error| view! { <div>{error}</div> })}
        }
    });
    let edit = can_edit.then(|| {
        ui::save(
            mutation,
            format!("Edit {}", customer.customer_name),
            vec![
                Field::new("note", "Note", FieldType::Multiline),
                Field::new(
                    "handled",
                    "Dealt with: gets no more mail about this recall",
                    FieldType::Toggle,
                ),
            ],
            json!({ "note": customer.note, "handled": customer.handled_at.is_some() }),
            move |c, body: RecallCustomerUpdate| async move {
                c.update_recall_customer(recall, id, &body).await
            },
        )
    });
    vec![
        ui::link(&customer.customer_name, &format!("/customers/{id}")),
        goods.into_any(),
        handled,
        mail.into_any(),
        ui::text(&customer.note),
        edit.into_any(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detail(status: &str, customers: i64, handled: i64, new: i64) -> RecallDetail {
        serde_json::from_value(json!({
            "recall": {
                "id": Uuid::nil(), "number": "RCL-2027-00001", "lot_id": Uuid::nil(),
                "product_id": Uuid::nil(), "product_code": "P", "product_name": "Pump",
                "item_number": "L-1", "item_status": "available", "reason": "Leaks",
                "status": status, "created_by_name": "An", "created_at": "2027-01-01T10:00:00Z",
                "customer_count": customers, "handled_count": handled,
            },
            "customers": [], "new_customers": new, "open_ends": false,
            "issues_without_customer": 0, "truncated": false,
        }))
        .unwrap()
    }

    #[test]
    fn it_is_over_when_everybody_was_dealt_with() {
        assert!(unfinished(&detail("open", 2, 1, 0)).is_some());
        assert!(unfinished(&detail("open", 2, 2, 1)).is_some());
        assert!(unfinished(&detail("open", 2, 2, 0)).is_none());
        assert!(unfinished(&detail("open", 0, 0, 0)).is_none());
    }

    #[test]
    fn an_open_recall_says_what_is_left() {
        assert_eq!(warnings(&detail("open", 1, 0, 2)).len(), 2);
        assert!(warnings(&detail("open", 1, 0, 1))[1].starts_with("One customer"));
        assert!(warnings(&detail("closed", 1, 1, 1)).is_empty());
        let mut blocked = detail("open", 1, 0, 0);
        blocked.recall.item_status = "blocked".into();
        assert!(warnings(&blocked).is_empty());
        blocked.open_ends = true;
        assert_eq!(warnings(&blocked).len(), 1);
    }

    #[test]
    fn a_line_has_only_what_is_known() {
        let mut goods: ReceivedGoods = serde_json::from_value(json!({
            "product_code": "P", "product_name": "Pump", "kind": "lot", "number": "L-1",
            "quantity": "5.000", "unit": "pcs",
        }))
        .unwrap();
        assert_eq!(received(&goods), "P L-1 · 5 pcs");
        goods.document_number = Some("DN-4".into());
        goods.shipped_at = "2026-12-21T10:00:00Z".parse().ok();
        assert_eq!(received(&goods), "P L-1 · 5 pcs · DN-4 · 2026-12-21");
    }
}
