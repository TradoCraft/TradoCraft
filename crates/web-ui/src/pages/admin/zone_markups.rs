//! Administration, section "Price zones": the percentages a zone adds to supplier prices, the
//! zone prices they give, and storing them (ADR 0110, section 6).

use std::str::FromStr;

use chrono::NaiveDate;
use leptos::prelude::*;
use rust_decimal::Decimal;
use tradocraft_api_client::price_zones::{
    ApplyProposalInput, FamilyMarkup, ProposalStatus, SupplierMarkup, ZoneMarkups,
    ZoneMarkupsInput, ZonePriceProposal,
};
use tradocraft_api_client::products::ProductFamily;
use tradocraft_api_client::suppliers::{ListSuppliersParams, Supplier};
use uuid::Uuid;

use super::{spawn_api, Feedback, FeedbackView};
use crate::pages::set_alive;
use crate::state::AppContext;

/// The form: the markup for every supplier, `(supplier id, percent)` rows and
/// `(family id, supplier id or empty for every supplier, percent)` rows, as typed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct MarkupDraft {
    pub default_percent: String,
    pub rows: Vec<(String, String)>,
    pub families: Vec<(String, String, String)>,
}

fn percent(s: &str) -> Result<Decimal, String> {
    Decimal::from_str(&s.trim().replace(',', "."))
        .map_err(|_| format!("\"{}\" is not a percentage", s.trim()))
}

impl MarkupDraft {
    pub fn from_markups(m: &ZoneMarkups) -> Self {
        Self {
            default_percent: m
                .default_percent
                .map(|p| p.normalize().to_string())
                .unwrap_or_default(),
            rows: m
                .suppliers
                .iter()
                .map(|s| {
                    (
                        s.supplier_id.to_string(),
                        s.markup_percent.normalize().to_string(),
                    )
                })
                .collect(),
            families: m
                .families
                .iter()
                .map(|f| {
                    (
                        f.family_id.to_string(),
                        f.supplier_id.map(|s| s.to_string()).unwrap_or_default(),
                        f.markup_percent.normalize().to_string(),
                    )
                })
                .collect(),
        }
    }

    /// Rows without a supplier and without a percentage are left out.
    pub fn to_input(&self) -> Result<ZoneMarkupsInput, String> {
        let default_percent = match self.default_percent.trim() {
            "" => None,
            s => Some(percent(s)?),
        };
        let mut suppliers = Vec::new();
        for (supplier, value) in &self.rows {
            if supplier.is_empty() && value.trim().is_empty() {
                continue;
            }
            let supplier_id =
                Uuid::parse_str(supplier).map_err(|_| "Choose a supplier".to_string())?;
            suppliers.push(SupplierMarkup {
                supplier_id,
                markup_percent: percent(value)?,
            });
        }
        let mut families = Vec::new();
        for (family, supplier, value) in &self.families {
            if family.is_empty() && supplier.is_empty() && value.trim().is_empty() {
                continue;
            }
            let family_id =
                Uuid::parse_str(family).map_err(|_| "Choose a product family".to_string())?;
            let supplier_id = match supplier.as_str() {
                "" => None,
                s => Some(Uuid::parse_str(s).map_err(|_| "Choose a supplier".to_string())?),
            };
            families.push(FamilyMarkup {
                family_id,
                supplier_id,
                markup_percent: percent(value)?,
            });
        }
        Ok(ZoneMarkupsInput {
            default_percent,
            suppliers,
            families,
        })
    }
}

pub(crate) fn status_label(status: ProposalStatus) -> &'static str {
    match status {
        ProposalStatus::New => "New",
        ProposalStatus::Change => "Change",
        ProposalStatus::Unchanged => "Unchanged",
        ProposalStatus::Fixed => "A price already started on this date",
        ProposalStatus::PriceOnRequest => "Price on request",
        ProposalStatus::NoPrice => "No supplier price",
        ProposalStatus::Currency => "Other currency",
    }
}

fn money(d: Option<Decimal>) -> String {
    d.map(|d| d.normalize().to_string())
        .unwrap_or_else(|| "\u{2014}".into())
}

#[component]
pub fn ZoneMarkupsPanel(zone_id: Uuid, code: String) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let fb = Feedback::new();
    let suppliers = RwSignal::new(Vec::<Supplier>::new());
    let families = RwSignal::new(Vec::<ProductFamily>::new());
    let draft = RwSignal::new(Option::<MarkupDraft>::None);
    let busy = RwSignal::new(false);
    let valid_from = RwSignal::new(String::new());
    let include_indicative = RwSignal::new(false);
    let proposal = RwSignal::new(Option::<ZonePriceProposal>::None);

    spawn_api(
        ctx,
        move |c| async move {
            let markups = c.get_zone_markups(zone_id).await?;
            let suppliers = c.list_suppliers(&ListSuppliersParams::default()).await?;
            let families = c.list_families().await?;
            Ok((markups, suppliers, families))
        },
        move |res| match res {
            Ok((m, s, f)) => {
                set_alive(suppliers, s);
                set_alive(families, f);
                set_alive(draft, Some(MarkupDraft::from_markups(&m)));
            }
            Err(err) => {
                fb.fail(err.user_message());
            }
        },
    );

    let start = move || -> Result<Option<NaiveDate>, String> {
        match valid_from.get_untracked().trim() {
            "" => Ok(None),
            s => NaiveDate::parse_from_str(s, "%Y-%m-%d")
                .map(Some)
                .map_err(|_| "The start date is not a date".to_string()),
        }
    };

    let on_save = move |_| {
        let Some(input) = draft.with_untracked(|d| d.as_ref().map(MarkupDraft::to_input)) else {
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
            move |c| async move { c.put_zone_markups(zone_id, &input).await },
            move |res| {
                if !set_alive(busy, false) {
                    return;
                }
                match res {
                    Ok(m) => {
                        draft.set(Some(MarkupDraft::from_markups(&m)));
                        proposal.set(None);
                        fb.ok("Markups saved. No price changes until a proposal is applied.");
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let load_proposal = move || {
        let date = match start() {
            Ok(d) => d,
            Err(msg) => {
                fb.fail(msg);
                return;
            }
        };
        busy.set(true);
        spawn_api(
            ctx,
            move |c| async move { c.get_zone_price_proposal(zone_id, date).await },
            move |res| {
                if !set_alive(busy, false) {
                    return;
                }
                match res {
                    Ok(p) => proposal.set(Some(p)),
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let on_apply = move |_| {
        let Some(date) = proposal.with_untracked(|p| p.as_ref().map(|p| p.valid_from)) else {
            return;
        };
        let input = ApplyProposalInput {
            valid_from: Some(date),
            product_ids: None,
            include_indicative: include_indicative.get_untracked(),
        };
        busy.set(true);
        spawn_api(
            ctx,
            move |c| async move { c.apply_zone_price_proposal(zone_id, &input).await },
            move |res| {
                if !set_alive(busy, false) {
                    return;
                }
                match res {
                    Ok(a) => {
                        fb.ok(format!(
                            "{} zone prices stored from {}; {} left as they are.",
                            a.written, a.valid_from, a.skipped
                        ));
                        load_proposal();
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    };

    let writable = move || {
        proposal.with(|p| {
            p.as_ref().map_or(0, |p| {
                p.lines
                    .iter()
                    .filter(|l| {
                        l.status.writes() && (include_indicative.get() || !l.price_is_indicative)
                    })
                    .count()
            })
        })
    };
    let prefix = StoredValue::new(format!("admin-zone-markups-{code}"));

    view! {
        <div class="tc-mt-md" data-target=prefix.get_value()>
            <h4 class="tc-mt-0">"Prices from supplier catalogues"</h4>
            <p class="tc-label">
                "The percentage added to the net price of each product's preferred supplier. \
                 The most specific markup counts: a product family at a supplier, a product \
                 family, a supplier, then the markup for every supplier. \
                 Prices change only when a proposal is applied."
            </p>
            <FeedbackView fb prefix="admin-zone-markups" />
            {move || draft.with(Option::is_some).then(|| view! {
                <fieldset style="border: none; padding: 0; margin: 0; min-width: 0;" disabled=move || busy.get()>
                    <div class="tc-field">
                        <label class="tc-label" for=format!("{}-default", prefix.get_value())>"Markup for every supplier (%)"</label>
                        <input id=format!("{}-default", prefix.get_value()) data-target="admin-zone-markup-default" class="tc-input" type="text" inputmode="decimal"
                            prop:value=move || draft.with(|d| d.as_ref().map(|d| d.default_percent.clone()).unwrap_or_default())
                            on:input=move |ev| draft.update(|d| if let Some(d) = d { d.default_percent = event_target_value(&ev) }) />
                        <span class="tc-label">"Empty: only the suppliers below are used"</span>
                    </div>
                    <For
                        each=move || 0..draft.with(|d| d.as_ref().map_or(0, |d| d.rows.len()))
                        key=|i| *i
                        children=move |i| view! {
                            <div class="tc-row tc-mt-sm" data-target="admin-zone-markup-row">
                                <select class="tc-select" aria-label="Supplier"
                                    on:change=move |ev| draft.update(|d| if let Some(r) = d.as_mut().and_then(|d| d.rows.get_mut(i)) { r.0 = event_target_value(&ev) })>
                                    <option value="" selected=move || draft.with(|d| d.as_ref().and_then(|d| d.rows.get(i)).is_none_or(|r| r.0.is_empty()))>"Supplier..."</option>
                                    {move || suppliers.get().into_iter().map(|s| {
                                        let id = s.id.to_string();
                                        let chosen = id.clone();
                                        view! {
                                            <option value=id selected=move || draft.with(|d| d.as_ref().and_then(|d| d.rows.get(i)).is_some_and(|r| r.0 == chosen))>{s.name}</option>
                                        }
                                    }).collect_view()}
                                </select>
                                <input class="tc-input" type="text" inputmode="decimal" aria-label="Markup (%)" placeholder="%"
                                    prop:value=move || draft.with(|d| d.as_ref().and_then(|d| d.rows.get(i)).map(|r| r.1.clone()).unwrap_or_default())
                                    on:input=move |ev| draft.update(|d| if let Some(r) = d.as_mut().and_then(|d| d.rows.get_mut(i)) { r.1 = event_target_value(&ev) }) />
                                <button type="button" class="tc-btn tc-btn-sm" aria-label="Remove this supplier's markup"
                                    on:click=move |_| draft.update(|d| if let Some(d) = d && i < d.rows.len() { d.rows.remove(i); })>"Remove"</button>
                            </div>
                        }
                    />
                    <For
                        each=move || 0..draft.with(|d| d.as_ref().map_or(0, |d| d.families.len()))
                        key=|i| *i
                        children=move |i| view! {
                            <div class="tc-row tc-mt-sm" data-target="admin-zone-markup-family-row">
                                <select class="tc-select" aria-label="Product family"
                                    on:change=move |ev| draft.update(|d| if let Some(r) = d.as_mut().and_then(|d| d.families.get_mut(i)) { r.0 = event_target_value(&ev) })>
                                    <option value="" selected=move || draft.with(|d| d.as_ref().and_then(|d| d.families.get(i)).is_none_or(|r| r.0.is_empty()))>"Product family..."</option>
                                    {move || families.get().into_iter().map(|f| {
                                        let id = f.id.to_string();
                                        let chosen = id.clone();
                                        view! {
                                            <option value=id selected=move || draft.with(|d| d.as_ref().and_then(|d| d.families.get(i)).is_some_and(|r| r.0 == chosen))>{format!("{}  {}", f.code, f.name)}</option>
                                        }
                                    }).collect_view()}
                                </select>
                                <select class="tc-select" aria-label="Supplier of the family's products"
                                    on:change=move |ev| draft.update(|d| if let Some(r) = d.as_mut().and_then(|d| d.families.get_mut(i)) { r.1 = event_target_value(&ev) })>
                                    <option value="" selected=move || draft.with(|d| d.as_ref().and_then(|d| d.families.get(i)).is_none_or(|r| r.1.is_empty()))>"Every supplier"</option>
                                    {move || suppliers.get().into_iter().map(|s| {
                                        let id = s.id.to_string();
                                        let chosen = id.clone();
                                        view! {
                                            <option value=id selected=move || draft.with(|d| d.as_ref().and_then(|d| d.families.get(i)).is_some_and(|r| r.1 == chosen))>{s.name}</option>
                                        }
                                    }).collect_view()}
                                </select>
                                <input class="tc-input" type="text" inputmode="decimal" aria-label="Markup (%)" placeholder="%"
                                    prop:value=move || draft.with(|d| d.as_ref().and_then(|d| d.families.get(i)).map(|r| r.2.clone()).unwrap_or_default())
                                    on:input=move |ev| draft.update(|d| if let Some(r) = d.as_mut().and_then(|d| d.families.get_mut(i)) { r.2 = event_target_value(&ev) }) />
                                <button type="button" class="tc-btn tc-btn-sm" aria-label="Remove this product family's markup"
                                    on:click=move |_| draft.update(|d| if let Some(d) = d && i < d.families.len() { d.families.remove(i); })>"Remove"</button>
                            </div>
                        }
                    />
                    <div class="tc-toolbar tc-mt-md">
                        <button type="button" class="tc-btn tc-btn-sm" data-target="admin-zone-markup-add"
                            on:click=move |_| draft.update(|d| if let Some(d) = d { d.rows.push(Default::default()) })>"Add a supplier"</button>
                        <button type="button" class="tc-btn tc-btn-sm" data-target="admin-zone-markup-add-family"
                            on:click=move |_| draft.update(|d| if let Some(d) = d { d.families.push(Default::default()) })>"Add a product family"</button>
                        <button type="button" class="tc-btn tc-btn-primary tc-btn-sm" data-target="admin-zone-markup-save" on:click=on_save>"Save markups"</button>
                    </div>
                    <div class="tc-toolbar tc-mt-md">
                        <label class="tc-label" for=format!("{}-from", prefix.get_value())>"Prices start on"</label>
                        <input id=format!("{}-from", prefix.get_value()) data-target="admin-zone-markup-from" class="tc-input" type="date"
                            prop:value=move || valid_from.get()
                            on:input=move |ev| valid_from.set(event_target_value(&ev)) />
                        <button type="button" class="tc-btn tc-btn-sm" data-target="admin-zone-markup-propose"
                            on:click=move |_| load_proposal()>"Show proposal"</button>
                    </div>
                </fieldset>
            })}
            {move || proposal.get().map(|p| view! {
                <div class="tc-mt-md" data-target="admin-zone-markup-proposal">
                    <p class="tc-label">{format!("From {}, rounded to {}", p.valid_from, p.rounding.normalize())}</p>
                    {if p.lines.is_empty() {
                        view! { <p>"No product with a preferred supplier has a markup in this zone."</p> }.into_any()
                    } else {
                        view! {
                            <div class="tc-table-wrap">
                                <table class="tc-table">
                                    <thead>
                                        <tr>
                                            <th>"Product"</th>
                                            <th>"Supplier"</th>
                                            <th>"Net price"</th>
                                            <th>"Markup"</th>
                                            <th>"Current"</th>
                                            <th>"Proposed"</th>
                                            <th>"Status"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {p.lines.into_iter().map(|l| view! {
                                            <tr>
                                                <td>{format!("{}  {}", l.product_code, l.product_name)}</td>
                                                <td>{l.supplier_name}</td>
                                                <td>{money(l.net_price)}{l.price_is_indicative.then_some(" (indicative)")}</td>
                                                <td>{format!("{} %", l.markup_percent.normalize())}</td>
                                                <td>{money(l.current_price)}</td>
                                                <td>{money(l.proposed_price)}</td>
                                                <td>{status_label(l.status)}</td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        }.into_any()
                    }}
                    <div class="tc-toolbar tc-mt-md">
                        <label>
                            <input type="checkbox" data-target="admin-zone-markup-indicative"
                                prop:checked=move || include_indicative.get()
                                on:change=move |ev| include_indicative.set(event_target_checked(&ev)) />
                            " Also use indicative supplier prices"
                        </label>
                        <button type="button" class="tc-btn tc-btn-primary tc-btn-sm" data-target="admin-zone-markup-apply"
                            disabled=move || busy.get() || writable() == 0
                            on:click=on_apply>
                            {move || format!("Store {} zone prices", writable())}
                        </button>
                    </div>
                </div>
            })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_form_becomes_the_request_and_back() {
        let supplier = Uuid::from_u128(7);
        let family = Uuid::from_u128(8);
        let draft = MarkupDraft {
            default_percent: " 40 ".into(),
            rows: vec![
                (supplier.to_string(), "12,5".into()),
                (String::new(), " ".into()),
            ],
            families: vec![
                (family.to_string(), String::new(), "60".into()),
                (family.to_string(), supplier.to_string(), "80".into()),
                (String::new(), String::new(), String::new()),
            ],
        };
        let input = draft.to_input().unwrap();
        assert_eq!(input.default_percent.unwrap().to_string(), "40");
        assert_eq!(input.suppliers.len(), 1);
        assert_eq!(input.suppliers[0].markup_percent.to_string(), "12.5");
        assert_eq!(input.families.len(), 2);
        assert_eq!(input.families[0].supplier_id, None);
        assert_eq!(input.families[1].supplier_id, Some(supplier));

        let back = MarkupDraft::from_markups(&ZoneMarkups {
            default_percent: None,
            suppliers: input.suppliers,
            families: input.families,
        });
        assert_eq!(
            back.families[1],
            (family.to_string(), supplier.to_string(), "80".to_string())
        );
        assert_eq!(back.default_percent, "");
        assert_eq!(back.rows, vec![(supplier.to_string(), "12.5".to_string())]);
    }

    #[test]
    fn a_row_needs_a_supplier_and_a_percentage() {
        let no_supplier = MarkupDraft {
            default_percent: String::new(),
            rows: vec![(String::new(), "5".into())],
            ..Default::default()
        };
        assert_eq!(no_supplier.to_input().unwrap_err(), "Choose a supplier");
        let no_percent = MarkupDraft {
            default_percent: String::new(),
            rows: vec![(Uuid::from_u128(1).to_string(), "x".into())],
            ..Default::default()
        };
        let no_family = MarkupDraft {
            families: vec![(String::new(), String::new(), "5".into())],
            ..Default::default()
        };
        assert_eq!(no_family.to_input().unwrap_err(), "Choose a product family");
        assert!(no_percent.to_input().is_err());
        assert!(MarkupDraft::default()
            .to_input()
            .unwrap()
            .suppliers
            .is_empty());
    }
}
