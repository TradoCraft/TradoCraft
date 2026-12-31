//! How much of each product the picking locations of a warehouse should hold
//! (`/stock/replenishment/levels`, ADR 0156).

use leptos::prelude::*;
use rust_decimal::Decimal;
use tradocraft_api_client::inventory::{
    Location, ReplenishmentLevel, ReplenishmentLevelInput, Warehouse,
};
use uuid::Uuid;

use super::guided::{in_warehouse, warehouse_in_address, warehouse_select};
use super::stock_products;
use crate::components::inputs::{
    api_picker_search, format_decimal_clean, parse_decimal_input, SearchPicker,
};
use crate::pages::phase2::{self as ui, DialogPanel, Mutation, Status};
use crate::state::AppContext;

#[component]
pub fn ReplenishmentLevelsPage() -> impl IntoView {
    let revision = RwSignal::new(0);
    let mutation = Mutation::new(revision);
    let chosen = RwSignal::new(warehouse_in_address());
    let editing = RwSignal::new(None::<Option<ReplenishmentLevel>>);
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
    let here = Memo::new(move |_| warehouse.with(|w| w.as_ref().map(|w| w.id)));
    let levels = ui::load(revision, move |client| {
        let id = here.get();
        async move {
            match id {
                Some(id) => client.list_replenishment_levels(id).await,
                None => Ok(Vec::new()),
            }
        }
    });
    let can_admin = Memo::new(move |_| ui::can("inventory.admin"));
    let can_pick = Memo::new(move |_| {
        warehouse.with(|w| w.as_ref().is_some_and(|w| !places(w, None).is_empty()))
    });
    view! {
        <div class="tc-stack-md" data-target="replenishment-levels-page">
            <div class="tc-page-header">
                <div>
                    {move || ui::link("← Fill picking locations", &in_warehouse("/stock/replenishment", here.get()))}
                    <h1 class="tc-page-title">"Minimum and maximum"</h1>
                    <p class="tc-page-subtitle">"When a picking location holds less than the minimum of a product, moves from storage are proposed to fill it up to the maximum."</p>
                </div>
                <div class="tc-header-actions tc-wrap">
                    {move || warehouses.get().and_then(Result::ok).map(|all| warehouse_select(
                        all,
                        "levels-warehouse".into(),
                        here.into(),
                        Signal::derive(|| false),
                        move |id| { mutation.message.set(None); chosen.set(id); },
                    ))}
                    <Show when=move || can_admin.get() && can_pick.get()>
                        <button type="button" class="tc-btn tc-btn-primary" data-target="level-new"
                            on:click=move |_| editing.set(Some(None))>"Add product"</button>
                    </Show>
                </div>
            </div>
            <Status mutation />
            {ui::loaded(warehouses, move |all| {
                if all.is_empty() {
                    return view! { <p>"No warehouses yet."</p> }.into_any();
                }
                ui::loaded(levels, move |levels| {
                    let rows = levels.into_iter().map(|level| row(level, can_admin, editing, mutation)).collect();
                    let none = if can_pick.get() {
                        "No minimum or maximum is set yet."
                    } else {
                        "This warehouse has no picking location. Set the type of a location to Picking under Warehouses."
                    };
                    ui::table(&["Product", "Picking location", "Minimum", "Maximum", ""], rows, none)
                }).into_any()
            })}
            {move || editing.get().and_then(|level| Some(view! {
                <LevelDialog warehouse=warehouse.get_untracked()? level editing mutation />
            }))}
        </div>
    }
}

fn row(
    level: ReplenishmentLevel,
    can_admin: Memo<bool>,
    editing: RwSignal<Option<Option<ReplenishmentLevel>>>,
    mutation: Mutation,
) -> Vec<AnyView> {
    let id = level.id;
    let which = format!("{} at {}", level.product_code, level.location);
    let (edit, delete) = (
        format!("Edit the levels of {which}"),
        format!("Delete the levels of {which}"),
    );
    let cells = [
        format!("{} · {}", level.product_code, level.product_name),
        level.location.clone(),
        format!(
            "{} {}",
            format_decimal_clean(level.min_quantity),
            level.unit
        ),
        format!(
            "{} {}",
            format_decimal_clean(level.max_quantity),
            level.unit
        ),
    ];
    let level = StoredValue::new(level);
    let buttons = view! {
        <Show when=move || can_admin.get()>
            <div class="tc-flex-gap-xs">
                <button type="button" class="tc-btn tc-btn-sm" aria-label=edit.clone()
                    on:click=move |_| editing.set(Some(Some(level.get_value())))>"Edit"</button>
                <button type="button" class="tc-btn tc-btn-sm" aria-label=delete.clone()
                    disabled=move || mutation.pending.get()
                    on:click=move |_| mutation.run(
                        move |c| async move { ui::or_reload(mutation, c.delete_replenishment_level(id).await) },
                        move |()| { mutation.saved("Minimum and maximum deleted."); Ok(()) },
                    )>"Delete"</button>
            </div>
        </Show>
    };
    let mut row: Vec<AnyView> = cells.into_iter().map(ui::text).collect();
    row.push(buttons.into_any());
    row
}

/// The locations that can have levels; the one of `level` too, whatever it is now.
fn places(warehouse: &Warehouse, level: Option<&ReplenishmentLevel>) -> Vec<Location> {
    let own = level.map(|l| l.location_id);
    warehouse
        .locations
        .iter()
        .filter(|l| Some(l.id) == own || l.active && l.purpose == "picking")
        .cloned()
        .collect()
}

/// What is needed here of a product.
#[derive(Clone)]
struct Picked {
    id: Uuid,
    name: String,
    unit: String,
}

fn input(
    product_id: Option<Uuid>,
    location_id: Option<Uuid>,
    min: &str,
    max: &str,
) -> Result<ReplenishmentLevelInput, &'static str> {
    let (Some(product_id), Some(location_id)) = (product_id, location_id) else {
        return Err("Choose a product and a picking location.");
    };
    match (parse_decimal_input(min), parse_decimal_input(max)) {
        (Some(min_quantity), Some(max_quantity))
            if min_quantity > Decimal::ZERO && max_quantity >= min_quantity =>
        {
            Ok(ReplenishmentLevelInput {
                location_id,
                product_id,
                min_quantity,
                max_quantity,
            })
        }
        _ => Err("Enter a minimum above 0 and a maximum that is not lower."),
    }
}

#[component]
fn LevelDialog(
    warehouse: Warehouse,
    level: Option<ReplenishmentLevel>,
    editing: RwSignal<Option<Option<ReplenishmentLevel>>>,
    mutation: Mutation,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let refusal = RwSignal::new(None::<String>);
    let l = level.as_ref();
    let product = RwSignal::new(l.map(|l| Picked {
        id: l.product_id,
        name: format!("{} · {}", l.product_code, l.product_name),
        unit: l.unit.clone(),
    }));
    let places = places(&warehouse, l);
    // With one picking location there is nothing to choose.
    let only = match places.as_slice() {
        [one] => Some(one.id),
        _ => None,
    };
    let place = RwSignal::new(l.map(|l| l.location_id).or(only));
    let typed = |q: Option<Decimal>| RwSignal::new(q.map(format_decimal_clean).unwrap_or_default());
    let min = typed(l.map(|l| l.min_quantity));
    let max = typed(l.map(|l| l.max_quantity));
    let search = api_picker_search(ctx, |client, q| async move {
        let found = stock_products(&client, q).await?;
        Ok(found
            .into_iter()
            .map(|p| Picked {
                id: p.id,
                name: format!("{} · {}", p.code, p.name),
                unit: p.unit,
            })
            .collect())
    });
    let id = l.map(|l| l.id);
    let title = if id.is_some() {
        "Minimum and maximum"
    } else {
        "Add product"
    };
    let save = move |_| {
        let body = match input(
            product.with_untracked(|p| p.as_ref().map(|p| p.id)),
            place.get_untracked(),
            &min.get_untracked(),
            &max.get_untracked(),
        ) {
            Ok(body) => body,
            Err(text) => return refusal.set(Some(text.into())),
        };
        refusal.set(None);
        mutation.run(
            move |c| async move {
                // The dialog stays open with the reason when it is refused.
                Ok(match id {
                    Some(id) => c.update_replenishment_level(id, &body).await,
                    None => c.create_replenishment_level(&body).await,
                }
                .map_err(|err| err.user_message()))
            },
            move |saved| {
                match saved {
                    Ok(_) => {
                        editing.set(None);
                        mutation.saved("Minimum and maximum saved.");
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
    let quantity = move |label: &'static str, target: &'static str, typed: RwSignal<String>| {
        view! {
            <label class="tc-phase-field">
                <span>{move || product.with(|p| match p {
                    Some(p) => format!("{label} ({})", p.unit),
                    None => label.into(),
                })}</span>
                <input class="tc-input" type="text" inputmode="decimal" data-target=target
                    prop:value=move || typed.get() on:input=move |ev| typed.set(event_target_value(&ev)) />
            </label>
        }
    };
    view! {
        <DialogPanel title on_close=Callback::new(move |()| close())>
            <h2>{title}</h2>
            {move || refusal.get().map(|text| view! { <p class="tc-alert-error" role="alert">{text}</p> })}
            <SearchPicker search selected=product label="Product" target="level-product"
                display=Callback::new(|p: Picked| p.name) />
            <label class="tc-phase-field"><span>"Picking location"</span>
                <select class="tc-input" data-target="level-location" on:change=move |ev| place.set(event_target_value(&ev).parse().ok())>
                    <option value="" selected=move || place.get().is_none()>"Choose…"</option>
                    {places.into_iter().map(|p| view! {
                        <option value=p.id.to_string() selected=move || place.get() == Some(p.id)>{p.code}</option>
                    }).collect_view()}
                </select>
            </label>
            {quantity("Minimum", "level-min", min)}
            {quantity("Maximum", "level-max", max)}
            <div class="tc-phase-actions">
                <button type="button" class="tc-btn tc-btn-primary" data-target="level-save"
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
    fn levels_name_goods_a_place_and_a_range() {
        let both = (Some(id(1)), Some(id(2)));
        assert!(input(None, both.1, "1", "2").is_err());
        assert!(input(both.0, None, "1", "2").is_err());
        for (min, max) in [("", "2"), ("1", ""), ("0", "2"), ("-1", "2"), ("3", "2")] {
            assert!(input(both.0, both.1, min, max).is_err(), "{min} {max}");
        }
        let same = input(both.0, both.1, "2", "2").unwrap();
        assert_eq!((same.product_id, same.location_id), (id(1), id(2)));
        assert_eq!(same.min_quantity, same.max_quantity);
    }

    #[test]
    fn only_picking_locations_have_levels() {
        let place = |n: u128, purpose: &str, active: bool| {
            json!({
                "id": id(n), "warehouse_id": id(9), "code": format!("L{n}"), "name": "",
                "purpose": purpose, "active": active
            })
        };
        let warehouse: Warehouse = serde_json::from_value(json!({
            "id": id(9), "code": "MAIN", "name": "Main", "kind": "warehouse", "active": true,
            "locations": [
                place(1, "storage", true), place(2, "picking", true), place(3, "picking", false)
            ]
        }))
        .unwrap();
        let level: ReplenishmentLevel = serde_json::from_value(json!({
            "id": id(8), "warehouse_id": id(9), "location_id": id(3), "location": "MAIN/L3",
            "product_id": id(5), "product_code": "P", "product_name": "Product", "unit": "pcs",
            "min_quantity": "1", "max_quantity": "2"
        }))
        .unwrap();
        let ids = |level| -> Vec<Uuid> {
            places(&warehouse, level)
                .into_iter()
                .map(|l| l.id)
                .collect()
        };
        assert_eq!(ids(None), [id(2)]);
        assert_eq!(ids(Some(&level)), [id(2), id(3)]);
    }
}
