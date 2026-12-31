//! Where received goods go in a warehouse (`/stock/put-away/rules`, ADR 0154): rules for a product,
//! a product family or everything.

use std::collections::BTreeSet;

use leptos::prelude::*;
use leptos_router::hooks::use_query_map;
use tradocraft_api_client::inventory::{PutAwayRule, PutAwayRuleInput, Warehouse};
use tradocraft_api_client::products::{ListProductsParams, Product};
use uuid::Uuid;

use crate::components::inputs::{api_picker_search, SearchPicker};
use crate::pages::desk::options;
use crate::pages::parse_i32;
use crate::pages::phase2::{self as ui, DialogPanel, Mutation, Status};
use crate::state::AppContext;

const GOODS: &[(&str, &str)] = &[
    ("product", "One product"),
    ("family", "Product family"),
    ("all", "Everything"),
];

#[component]
pub fn PutAwayRulesPage() -> impl IntoView {
    let query = use_query_map();
    let revision = RwSignal::new(0);
    let mutation = Mutation::new(revision);
    let chosen = RwSignal::new(
        query.with_untracked(|q| q.get("warehouse").and_then(|id| id.parse::<Uuid>().ok())),
    );
    let editing = RwSignal::new(None::<Option<PutAwayRule>>);
    let warehouses = ui::load(RwSignal::new(0), |client| async move {
        let mut all = client.list_warehouses().await?;
        all.retain(|w| w.active);
        Ok(all)
    });
    let warehouse = Memo::new(move |_| {
        let all = warehouses.get()?.ok()?;
        all.iter()
            .find(|w| Some(w.id) == chosen.get())
            .or(all.first())
            .cloned()
    });
    let rules = ui::load(revision, move |client| {
        let id = warehouse.with(|w| w.as_ref().map(|w| w.id));
        async move {
            match id {
                Some(id) => client.list_put_away_rules(id).await,
                None => Ok(Vec::new()),
            }
        }
    });
    let can_admin = Memo::new(move |_| ui::can("inventory.admin"));
    view! {
        <div class="tc-stack-md" data-target="put-away-rules-page">
            <div class="tc-page-header">
                <div>
                    {ui::link("← Put away", "/stock/put-away")}
                    <h1 class="tc-page-title">"Put-away rules"</h1>
                    <p class="tc-page-subtitle">"The rule for a product goes first, then the one for its family, then the one for everything. What no rule names goes where the product already is."</p>
                </div>
                <div class="tc-header-actions tc-wrap">
                    {move || warehouses.get().and_then(Result::ok).filter(|all| all.len() > 1).map(|all| view! {
                        <select class="tc-input tc-maxw-240" aria-label="Warehouse" data-target="rules-warehouse"
                            on:change=move |ev| { mutation.message.set(None); chosen.set(event_target_value(&ev).parse().ok()); }>
                            {all.into_iter().map(|w| view! {
                                <option value=w.id.to_string() selected=move || warehouse.with(|x| x.as_ref().map(|x| x.id)) == Some(w.id)>
                                    {format!("{} · {}", w.code, w.name)}
                                </option>
                            }).collect_view()}
                        </select>
                    })}
                    <Show when=move || can_admin.get() && warehouse.with(Option::is_some)>
                        <button type="button" class="tc-btn tc-btn-primary" data-target="rule-new"
                            on:click=move |_| editing.set(Some(None))>"New rule"</button>
                    </Show>
                </div>
            </div>
            <Status mutation />
            {ui::loaded(warehouses, move |all| {
                if all.is_empty() {
                    return view! { <p>"No warehouses yet."</p> }.into_any();
                }
                ui::loaded(rules, move |rules| {
                    let rows = rules.into_iter().map(|rule| row(rule, can_admin, editing, mutation)).collect();
                    ui::table(&["For", "To", "Order", ""], rows, "There are no rules yet.")
                }).into_any()
            })}
            {move || editing.get().and_then(|rule| Some(view! {
                <RuleDialog warehouse=warehouse.get_untracked()? rule editing mutation />
            }))}
        </div>
    }
}

fn goods_of(rule: &PutAwayRule) -> String {
    if let Some(code) = &rule.product_code {
        format!(
            "{code} · {}",
            rule.product_name.as_deref().unwrap_or_default()
        )
    } else if let Some(family) = &rule.family_name {
        format!("Product family: {family}")
    } else {
        "Everything".into()
    }
}

fn row(
    rule: PutAwayRule,
    can_admin: Memo<bool>,
    editing: RwSignal<Option<Option<PutAwayRule>>>,
    mutation: Mutation,
) -> Vec<AnyView> {
    let goods = goods_of(&rule);
    let to = rule.location.clone().unwrap_or_else(|| {
        format!(
            "Any place in zone {}",
            rule.zone.as_deref().unwrap_or_default()
        )
    });
    let (id, position) = (rule.id, rule.position);
    let (edit, delete) = (
        format!("Edit the rule for {goods}"),
        format!("Delete the rule for {goods}"),
    );
    let rule = StoredValue::new(rule);
    let buttons = view! {
        <Show when=move || can_admin.get()>
            <div class="tc-flex-gap-xs">
                <button type="button" class="tc-btn tc-btn-sm" aria-label=edit.clone()
                    on:click=move |_| editing.set(Some(Some(rule.get_value())))>"Edit"</button>
                <button type="button" class="tc-btn tc-btn-sm" aria-label=delete.clone()
                    disabled=move || mutation.pending.get()
                    on:click=move |_| mutation.run(
                        move |c| async move { ui::or_reload(mutation, c.delete_put_away_rule(id).await) },
                        move |()| { mutation.saved("Rule deleted."); Ok(()) },
                    )>"Delete"</button>
            </div>
        </Show>
    };
    vec![
        ui::text(goods),
        ui::text(to),
        ui::text(position),
        buttons.into_any(),
    ]
}

/// The places a rule can name, as `(value, label)`: any place of a zone (`z:`), or one place (`l:`).
fn places(warehouse: &Warehouse, rule: Option<&PutAwayRule>) -> Vec<(String, String)> {
    let kept = |purpose: &str| matches!(purpose, "storage" | "picking");
    let zones: BTreeSet<&str> = warehouse
        .locations
        .iter()
        .filter(|l| l.active && kept(&l.purpose))
        .map(|l| l.zone.as_str())
        .chain(rule.and_then(|r| r.zone.as_deref()))
        .filter(|z| !z.is_empty())
        .collect();
    let named = rule.and_then(|r| r.location_id);
    let zones = zones
        .into_iter()
        .map(|z| (format!("z:{z}"), format!("Any place in zone {z}")));
    let locations = warehouse
        .locations
        .iter()
        .filter(|l| Some(l.id) == named || l.active && kept(&l.purpose))
        .map(|l| (format!("l:{}", l.id), l.code.clone()));
    zones.chain(locations).collect()
}

/// The location and the zone of a chosen place; only one of them is there.
fn place_of(value: &str) -> Option<(Option<Uuid>, Option<String>)> {
    match value.split_once(':')? {
        ("l", id) => Some((Some(id.parse().ok()?), None)),
        ("z", zone) => Some((None, Some(zone.to_owned()))),
        _ => None,
    }
}

/// The body of a rule; `None` while it does not say what it is for and where that goes.
fn input(
    warehouse_id: Uuid,
    goods: &str,
    product_id: Option<Uuid>,
    family_id: Option<Uuid>,
    place: &str,
    position: i32,
) -> Option<PutAwayRuleInput> {
    let (location_id, zone) = place_of(place)?;
    let (product_id, family_id) = match goods {
        "product" => (Some(product_id?), None),
        "family" => (None, Some(family_id?)),
        _ => (None, None),
    };
    Some(PutAwayRuleInput {
        warehouse_id,
        product_id,
        family_id,
        location_id,
        zone,
        position,
    })
}

#[component]
fn RuleDialog(
    warehouse: Warehouse,
    rule: Option<PutAwayRule>,
    editing: RwSignal<Option<Option<PutAwayRule>>>,
    mutation: Mutation,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let refusal = RwSignal::new(None::<String>);
    let r = rule.as_ref();
    let goods = RwSignal::new(
        match r {
            Some(r) if r.product_id.is_some() => "product",
            Some(r) if r.family_id.is_some() => "family",
            _ => "all",
        }
        .to_owned(),
    );
    // Only the id and the name of the product are needed here.
    let product = RwSignal::new(r.and_then(|r| Some((r.product_id?, goods_of(r)))));
    let family = RwSignal::new(r.and_then(|r| r.family_id));
    let place = RwSignal::new(
        r.map(|r| match (&r.location_id, &r.zone) {
            (Some(id), _) => format!("l:{id}"),
            (None, Some(zone)) => format!("z:{zone}"),
            _ => String::new(),
        })
        .unwrap_or_default(),
    );
    let position = RwSignal::new(r.map_or(0, |r| r.position).to_string());
    let places = places(&warehouse, r);
    let families = ui::load(RwSignal::new(0), |client| async move {
        client.list_families().await
    });
    let search = api_picker_search(ctx, |client, q| async move {
        let params = ListProductsParams {
            q: Some(q),
            active: Some(true),
            limit: Some(20),
            ..Default::default()
        };
        let page = client.list_products(&params).await?;
        Ok(page
            .items
            .into_iter()
            .filter(|p: &Product| p.product_type != "service")
            .map(|p| (p.id, format!("{} · {}", p.code, p.name)))
            .collect())
    });
    let id = r.map(|r| r.id);
    let warehouse_id = warehouse.id;
    let title = if id.is_some() {
        "Put-away rule"
    } else {
        "New rule"
    };
    let save = move |_| {
        let order = match parse_i32("Order", &position.get_untracked(), 0) {
            Ok(n) if n >= 0 => n,
            _ => return refusal.set(Some("Enter a whole number of 0 or more.".into())),
        };
        let Some(body) = input(
            warehouse_id,
            &goods.get_untracked(),
            product.with_untracked(|p| p.as_ref().map(|p| p.0)),
            family.get_untracked(),
            &place.get_untracked(),
            order,
        ) else {
            return refusal.set(Some(
                "Choose what the rule is for and where it goes.".into(),
            ));
        };
        refusal.set(None);
        mutation.run(
            move |c| async move {
                // The dialog stays open with the reason when it is refused.
                Ok(match id {
                    Some(id) => c.update_put_away_rule(id, &body).await,
                    None => c.create_put_away_rule(&body).await,
                }
                .map_err(|err| err.user_message()))
            },
            move |saved| {
                match saved {
                    Ok(_) => {
                        editing.set(None);
                        mutation.saved("Rule saved.");
                    }
                    Err(text) => {
                        refusal.try_set(Some(text));
                    }
                }
                Ok(())
            },
        );
    };
    let close = move || {
        if !mutation.pending.get_untracked() {
            editing.set(None);
        }
    };
    view! {
        <DialogPanel title on_close=Callback::new(move |()| close())>
            <h2>{title}</h2>
            {move || refusal.get().map(|text| view! { <p class="tc-alert-error" role="alert">{text}</p> })}
            <label class="tc-phase-field"><span>"For"</span>
                <select class="tc-input" data-target="rule-goods" on:change=move |ev| goods.set(event_target_value(&ev))>
                    {options(GOODS, goods)}
                </select>
            </label>
            <Show when=move || goods.with(|g| g == "product")>
                <SearchPicker search selected=product label="Product" target="rule-product"
                    display=Callback::new(|p: (Uuid, String)| p.1) />
            </Show>
            <Show when=move || goods.with(|g| g == "family")>
                {ui::loaded(families, move |all| view! {
                    <label class="tc-phase-field"><span>"Product family"</span>
                        <select class="tc-input" data-target="rule-family" on:change=move |ev| family.set(event_target_value(&ev).parse().ok())>
                            <option value="" selected=move || family.get().is_none()>"Choose…"</option>
                            {all.into_iter().filter(|f| f.active || Some(f.id) == family.get_untracked()).map(|f| view! {
                                <option value=f.id.to_string() selected=move || family.get() == Some(f.id)>{f.name}</option>
                            }).collect_view()}
                        </select>
                    </label>
                }.into_any())}
            </Show>
            <label class="tc-phase-field"><span>"To"</span>
                <select class="tc-input" data-target="rule-place" on:change=move |ev| place.set(event_target_value(&ev))>
                    <option value="" selected=move || place.with(String::is_empty)>"Choose…"</option>
                    {places.into_iter().map(|(value, label)| {
                        let own = value.clone();
                        view! { <option value=value selected=move || place.with(|p| *p == own)>{label}</option> }
                    }).collect_view()}
                </select>
            </label>
            <label class="tc-phase-field"><span>"Order"</span>
                <input class="tc-input" type="number" min="0" step="1" data-target="rule-position"
                    prop:value=move || position.get() on:input=move |ev| position.set(event_target_value(&ev)) />
                <small class="tc-muted">"Rules for the same goods are tried from low to high."</small>
            </label>
            <div class="tc-phase-actions">
                <button type="button" class="tc-btn tc-btn-primary" data-target="rule-save"
                    disabled=move || mutation.pending.get() on:click=save>"Save"</button>
                <button type="button" class="tc-btn" on:click=move |_| close()>"Cancel"</button>
            </div>
        </DialogPanel>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    #[test]
    fn a_rule_names_goods_and_one_place() {
        let location = format!("l:{}", id(2));
        assert_eq!(input(id(9), "all", None, None, "", 0), None);
        assert_eq!(input(id(9), "product", None, None, &location, 0), None);
        assert_eq!(
            input(id(9), "family", Some(id(1)), None, &location, 0),
            None
        );
        // What was chosen before another kind of goods was chosen is left out.
        let all = input(id(9), "all", Some(id(1)), Some(id(3)), "z:A:1", 4).unwrap();
        assert_eq!((all.product_id, all.family_id), (None, None));
        assert_eq!((all.location_id, all.zone.as_deref()), (None, Some("A:1")));
        let one = input(id(9), "product", Some(id(1)), Some(id(3)), &location, 0).unwrap();
        assert_eq!((one.product_id, one.family_id), (Some(id(1)), None));
        assert_eq!((one.location_id, one.zone), (Some(id(2)), None));
    }

    #[test]
    fn a_rule_sends_goods_only_where_they_are_kept() {
        let place = |n: u128, purpose: &str, zone: &str, active: bool| {
            json!({
                "id": id(n), "warehouse_id": id(9), "code": format!("L{n}"), "name": "",
                "purpose": purpose, "zone": zone, "active": active
            })
        };
        let warehouse: Warehouse = serde_json::from_value(json!({
            "id": id(9), "code": "MAIN", "name": "Main", "kind": "warehouse", "active": true,
            "locations": [
                place(1, "receiving", "DOCK", true), place(2, "storage", "A", true),
                place(3, "picking", "", true), place(4, "storage", "OLD", false),
                place(5, "quarantine", "Q", true)
            ]
        }))
        .unwrap();
        let labels = |rule: Option<&PutAwayRule>| -> Vec<String> {
            places(&warehouse, rule).into_iter().map(|p| p.1).collect()
        };
        assert_eq!(labels(None), ["Any place in zone A", "L2", "L3"]);
        // What the rule says now stays possible.
        let rule: PutAwayRule = serde_json::from_value(json!({
            "id": id(7), "warehouse_id": id(9), "location_id": id(4), "position": 0
        }))
        .unwrap();
        assert_eq!(
            labels(Some(&rule)),
            ["Any place in zone A", "L2", "L3", "L4"]
        );
    }
}
