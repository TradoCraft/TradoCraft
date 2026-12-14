//! The dated price sets of a supplier product (ADR 0111, sections 2 and 5): the list prices with
//! their quantity breaks, the set in effect, and adding, correcting or deleting planned sets.

use std::collections::HashSet;
use std::str::FromStr;

use chrono::NaiveDate;
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use rust_decimal::Decimal;
use tradocraft_api_client::suppliers::{PriceBreak, PriceSet, PriceSetInput};
use uuid::Uuid;

use crate::components::async_ops::spawn_api;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::pages::set_alive;
use crate::state::AppContext;

/// A price set as typed: the start date and `(from quantity, unit price)` rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SetDraft {
    pub valid_from: String,
    pub rows: Vec<(String, String)>,
}

fn number(label: &str, raw: &str) -> Result<Decimal, String> {
    Decimal::from_str(&raw.trim().replace(',', "."))
        .map_err(|_| format!("{label} \"{}\" is not a number.", raw.trim()))
}

impl SetDraft {
    /// An empty set with one row from `moq`.
    pub fn new(moq: Decimal) -> Self {
        Self {
            valid_from: String::new(),
            rows: vec![(moq.normalize().to_string(), String::new())],
        }
    }

    pub fn from_set(set: &PriceSet) -> Self {
        Self {
            valid_from: set.valid_from.to_string(),
            rows: set
                .breaks
                .iter()
                .map(|b| {
                    (
                        b.min_quantity.normalize().to_string(),
                        b.unit_price.normalize().to_string(),
                    )
                })
                .collect(),
        }
    }

    /// Rows left entirely empty are ignored.
    pub fn to_input(&self) -> Result<PriceSetInput, String> {
        let valid_from = NaiveDate::parse_from_str(self.valid_from.trim(), "%Y-%m-%d")
            .map_err(|_| "Choose the date the prices start.".to_string())?;
        let mut seen = HashSet::new();
        let mut breaks = Vec::new();
        for (quantity, price) in &self.rows {
            if quantity.trim().is_empty() && price.trim().is_empty() {
                continue;
            }
            let min_quantity = number("Quantity", quantity)?;
            if min_quantity <= Decimal::ZERO {
                return Err("A quantity must be greater than zero.".into());
            }
            let unit_price = number("Price", price)?;
            if unit_price < Decimal::ZERO {
                return Err("A price cannot be negative.".into());
            }
            if !seen.insert(min_quantity.normalize()) {
                return Err(format!(
                    "Quantity {} is listed twice.",
                    min_quantity.normalize()
                ));
            }
            breaks.push(PriceBreak {
                min_quantity,
                unit_price,
            });
        }
        if breaks.is_empty() {
            return Err("Enter at least one price.".into());
        }
        Ok(PriceSetInput { valid_from, breaks })
    }
}

/// `In effect`, `Planned` or `Earlier`.
pub(crate) fn set_state(set: &PriceSet) -> &'static str {
    if set.in_effect {
        "In effect"
    } else if set.planned {
        "Planned"
    } else {
        "Earlier"
    }
}

#[component]
pub fn SupplierPriceSets(
    supplier_id: Uuid,
    product_id: Uuid,
    product_code: String,
    currency: String,
    moq: Decimal,
    /// Called after a set was stored or deleted, so the list price shown elsewhere is reloaded.
    on_changed: Callback<()>,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let sets = RwSignal::new(Option::<Vec<PriceSet>>::None);
    let draft = RwSignal::new(Option::<SetDraft>::None);
    let busy = RwSignal::new(false);
    let confirm_delete = RwSignal::new(Option::<NaiveDate>::None);
    let currency = StoredValue::new(currency);

    spawn_api(
        ctx,
        move |c| async move { c.list_supplier_prices(supplier_id, product_id).await },
        move |res| match res {
            Ok(list) => {
                set_alive(sets, Some(list));
            }
            Err(err) => {
                fb.fail(err.user_message());
            }
        },
    );

    let on_save = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(input) = draft.with_untracked(|d| d.as_ref().map(SetDraft::to_input)) else {
            return;
        };
        let input = match input {
            Ok(i) => i,
            Err(msg) => {
                fb.fail(msg);
                return;
            }
        };
        busy.set(true);
        spawn_api(
            ctx,
            move |c| async move { c.put_supplier_prices(supplier_id, product_id, &input).await },
            move |res| {
                if !set_alive(busy, false) {
                    return;
                }
                match res {
                    Ok(list) => {
                        sets.set(Some(list));
                        draft.set(None);
                        fb.ok("Prices saved");
                        on_changed.run(());
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let on_delete = move |valid_from: NaiveDate| {
        confirm_delete.set(None);
        busy.set(true);
        spawn_api(
            ctx,
            move |c| async move {
                c.delete_supplier_prices(supplier_id, product_id, valid_from)
                    .await?;
                c.list_supplier_prices(supplier_id, product_id).await
            },
            move |res| {
                if !set_alive(busy, false) {
                    return;
                }
                match res {
                    Ok(list) => {
                        sets.set(Some(list));
                        fb.ok("Planned prices deleted");
                        on_changed.run(());
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let title = format!("Prices of {product_code}");
    let label = title.clone();
    view! {
        <section class="tc-card tc-stack-md" data-target="supplier-price-sets" aria-label=label>
            <div style="display: flex; justify-content: space-between; align-items: center; gap: var(--space-sm);">
                <strong>{title}</strong>
                <button type="button" class="tc-btn tc-btn-sm tc-btn-primary" data-target="supplier-price-set-new"
                    disabled=move || busy.get()
                    on:click=move |_| draft.set(Some(SetDraft::new(moq)))>
                    "+ New prices from a date"
                </button>
            </div>
            <p class="tc-muted tc-fs-13">
                "The prices that start on one date replace the earlier ones entirely. Prices in effect \
                 are history and cannot be changed; add new prices from today or later instead."
            </p>
            <FeedbackView fb prefix="supplier-price-sets" />

            {move || match sets.get() {
                None => view! { <p class="tc-muted">"Loading prices..."</p> }.into_any(),
                Some(list) if list.is_empty() => view! {
                    <p class="tc-muted" data-target="supplier-price-sets-empty">"No list prices yet."</p>
                }.into_any(),
                Some(list) => list.into_iter().map(|set| {
                    let from = set.valid_from;
                    let planned = set.planned;
                    let state = set_state(&set);
                    let edit = SetDraft::from_set(&set);
                    view! {
                        <div class="tc-stack-sm" data-target=format!("supplier-price-set-{from}")>
                            <div class="tc-row">
                                <span style="flex: 1;">
                                    <strong>{format!("From {from}")}</strong>
                                    {format!("  \u{b7}  {state}")}
                                </span>
                                {planned.then(|| view! {
                                    <button type="button" class="tc-btn tc-btn-sm" disabled=move || busy.get()
                                        aria-label=format!("Edit the prices from {from}")
                                        on:click=move |_| draft.set(Some(edit.clone()))>"Edit"</button>
                                    <button type="button" class="tc-btn tc-btn-sm tc-btn-danger" disabled=move || busy.get()
                                        aria-label=format!("Delete the prices from {from}")
                                        on:click=move |_| confirm_delete.set(Some(from))>"Delete"</button>
                                })}
                            </div>
                            <Show when=move || confirm_delete.get() == Some(from)>
                                <div class="tc-toolbar" role="alert">
                                    <span>{format!("Delete the planned prices from {from}?")}</span>
                                    <button type="button" class="tc-btn tc-btn-primary tc-btn-sm" data-target="supplier-price-set-delete-confirm"
                                        on:click=move |_| on_delete(from)>"Delete"</button>
                                    <button type="button" class="tc-btn tc-btn-sm" on:click=move |_| confirm_delete.set(None)>"Cancel"</button>
                                </div>
                            </Show>
                            <table class="tc-table">
                                <thead>
                                    <tr>
                                        <th class="tc-num">"From quantity"</th>
                                        <th class="tc-num">"Unit price"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {set.breaks.into_iter().map(|b| view! {
                                        <tr>
                                            <td class="tc-num tc-mono">{b.min_quantity.normalize().to_string()}</td>
                                            <td class="tc-num tc-mono">{format!("{} {}", b.unit_price, currency.get_value())}</td>
                                        </tr>
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    }
                }).collect_view().into_any(),
            }}

            {move || draft.with(Option::is_some).then(|| view! {
                <form class="tc-stack-md" data-target="supplier-price-set-form" on:submit=on_save>
                    <fieldset style="border: none; padding: 0; margin: 0; min-width: 0;" disabled=move || busy.get()>
                        <div class="tc-field">
                            <label class="tc-label" for="supplier-price-set-from">"Prices start on"</label>
                            <input id="supplier-price-set-from" data-target="supplier-price-set-from" class="tc-input" type="date"
                                prop:value=move || draft.with(|d| d.as_ref().map(|d| d.valid_from.clone()).unwrap_or_default())
                                on:input=move |ev| draft.update(|d| if let Some(d) = d { d.valid_from = event_target_value(&ev) }) />
                        </div>
                        <For
                            each=move || 0..draft.with(|d| d.as_ref().map_or(0, |d| d.rows.len()))
                            key=|i| *i
                            children=move |i| view! {
                                <div class="tc-row tc-mt-sm" data-target="supplier-price-set-row">
                                    <input class="tc-input" type="text" inputmode="decimal" aria-label="From quantity" placeholder="From quantity"
                                        prop:value=move || draft.with(|d| d.as_ref().and_then(|d| d.rows.get(i)).map(|r| r.0.clone()).unwrap_or_default())
                                        on:input=move |ev| draft.update(|d| if let Some(r) = d.as_mut().and_then(|d| d.rows.get_mut(i)) { r.0 = event_target_value(&ev) }) />
                                    <input class="tc-input" type="text" inputmode="decimal" aria-label="Unit price" placeholder="Unit price"
                                        prop:value=move || draft.with(|d| d.as_ref().and_then(|d| d.rows.get(i)).map(|r| r.1.clone()).unwrap_or_default())
                                        on:input=move |ev| draft.update(|d| if let Some(r) = d.as_mut().and_then(|d| d.rows.get_mut(i)) { r.1 = event_target_value(&ev) }) />
                                    <button type="button" class="tc-btn tc-btn-sm" aria-label="Remove this quantity break"
                                        on:click=move |_| draft.update(|d| if let Some(d) = d && i < d.rows.len() { d.rows.remove(i); })>"Remove"</button>
                                </div>
                            }
                        />
                    </fieldset>
                    <div class="tc-form-actions">
                        <button type="button" class="tc-btn tc-btn-sm" data-target="supplier-price-set-add-row" disabled=move || busy.get()
                            on:click=move |_| draft.update(|d| if let Some(d) = d { d.rows.push(Default::default()) })>"Add a quantity break"</button>
                        <button type="button" class="tc-btn tc-btn-sm" disabled=move || busy.get()
                            on:click=move |_| draft.set(None)>"Cancel"</button>
                        <button type="submit" class="tc-btn tc-btn-sm tc-btn-primary" data-target="supplier-price-set-save" disabled=move || busy.get()>
                            {move || if busy.get() { "Saving..." } else { "Save prices" }}
                        </button>
                    </div>
                </form>
            })}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(from: &str, rows: &[(&str, &str)]) -> SetDraft {
        SetDraft {
            valid_from: from.into(),
            rows: rows
                .iter()
                .map(|(q, p)| (q.to_string(), p.to_string()))
                .collect(),
        }
    }

    #[test]
    fn a_typed_set_becomes_the_request() {
        let input = draft("2027-03-01", &[("1", "12,50"), ("", " "), ("100", "10")])
            .to_input()
            .unwrap();
        assert_eq!(input.valid_from.to_string(), "2027-03-01");
        assert_eq!(input.breaks.len(), 2);
        assert_eq!(input.breaks[0].unit_price.to_string(), "12.50");
    }

    #[test]
    fn a_set_needs_a_date_a_price_and_distinct_positive_quantities() {
        assert!(draft("", &[("1", "1")]).to_input().is_err());
        assert!(draft("2027-03-01", &[("", "")]).to_input().is_err());
        assert!(draft("2027-03-01", &[("0", "1")]).to_input().is_err());
        assert!(draft("2027-03-01", &[("1", "-1")]).to_input().is_err());
        assert!(draft("2027-03-01", &[("1", "x")]).to_input().is_err());
        assert_eq!(
            draft("2027-03-01", &[("10", "1"), ("10.0", "2")])
                .to_input()
                .unwrap_err(),
            "Quantity 10 is listed twice."
        );
    }

    #[test]
    fn a_stored_set_is_edited_as_it_was_typed() {
        let set = PriceSet {
            valid_from: NaiveDate::from_ymd_opt(2027, 3, 1).unwrap(),
            in_effect: false,
            planned: true,
            breaks: vec![PriceBreak {
                min_quantity: "10.0000".parse().unwrap(),
                unit_price: "1.5000".parse().unwrap(),
            }],
        };
        assert_eq!(set_state(&set), "Planned");
        assert_eq!(
            SetDraft::from_set(&set),
            draft("2027-03-01", &[("10", "1.5")])
        );
        assert_eq!(
            SetDraft::new("5.0000".parse().unwrap()).rows,
            vec![("5".to_string(), String::new())]
        );
    }
}
