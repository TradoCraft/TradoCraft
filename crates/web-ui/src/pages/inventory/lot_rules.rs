//! The products and suppliers whose new lots start in quarantine (`/stock/lot-rules`, ADR 0160).

use leptos::prelude::*;
use tradocraft_api_client::inventory::{QuarantineRule, QuarantineRuleInput};
use tradocraft_api_client::products::ListProductsParams;
use tradocraft_api_client::suppliers::ListSuppliersParams;
use uuid::Uuid;

use crate::components::inputs::{api_picker_search, SearchPicker};
use crate::pages::phase2::{self as ui, Mutation, Status};
use crate::state::AppContext;

/// What a rule can be for: its id and how it is shown.
type Choice = (Uuid, String);

#[component]
pub fn LotRulesPage() -> impl IntoView {
    let revision = RwSignal::new(0);
    let mutation = Mutation::new(revision);
    let rules = ui::load(revision, |client| async move {
        client.list_quarantine_rules().await
    });
    let can_admin = Memo::new(move |_| ui::can("inventory.admin"));
    view! {
        <div class="tc-stack-md" data-target="lot-rules-page">
            <div>
                {ui::link("← Lots", "/stock/lots")}
                <h1 class="tc-page-title">"Quarantine on arrival"</h1>
                <p class="tc-page-subtitle">"New lots of these products and from these suppliers start in quarantine. Lots you already have keep their status."</p>
            </div>
            <Status mutation />
            <Show when=move || can_admin.get()>
                <NewRule mutation />
            </Show>
            {ui::loaded(rules, move |rules| ui::table(
                &["For", "Kind", ""],
                rules.into_iter().map(|rule| row(&rule, can_admin, mutation)).collect(),
                "No lot starts in quarantine.",
            ))}
        </div>
    }
}

/// A choice in one of the boxes adds the rule.
#[component]
fn NewRule(mutation: Mutation) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let product = RwSignal::new(None::<Choice>);
    let supplier = RwSignal::new(None::<Choice>);
    let products = api_picker_search(ctx, |client, q| async move {
        let params = ListProductsParams::new().q(q).active(true).limit(100);
        let mut found = client.list_products(&params).await?.items;
        found.retain(|p| p.tracking == "lot");
        found.truncate(20);
        Ok(found
            .into_iter()
            .map(|p| (p.id, format!("{} · {}", p.code, p.name)))
            .collect())
    });
    let suppliers = api_picker_search(ctx, |client, q| async move {
        let params = ListSuppliersParams::new().active_only(true).q(q);
        let found = client.list_suppliers(&params).await?;
        Ok(found
            .into_iter()
            .take(20)
            .map(|s| (s.id, format!("{} · {}", s.code, s.name)))
            .collect())
    });
    let add = move |body: QuarantineRuleInput| {
        mutation.run(
            move |c| async move {
                Ok(
                    ui::or_reload(mutation, c.create_quarantine_rule(&body).await)
                        .map_err(|err| err.user_message()),
                )
            },
            move |result| {
                result?;
                mutation.saved("Rule added.");
                Ok(())
            },
        );
    };
    let add_product = move |choice: Option<Choice>| {
        product.set(None);
        if let Some((id, _)) = choice {
            add(QuarantineRuleInput {
                product_id: Some(id),
                supplier_id: None,
            });
        }
    };
    let add_supplier = move |choice: Option<Choice>| {
        supplier.set(None);
        if let Some((id, _)) = choice {
            add(QuarantineRuleInput {
                product_id: None,
                supplier_id: Some(id),
            });
        }
    };
    view! {
        <div class="tc-form-grid">
            <SearchPicker search=products selected=product label="Add a product" target="lot-rule-product"
                placeholder="Search products with lots…" clear_on_select=true
                disabled=mutation.pending on_select=Callback::new(add_product)
                display=Callback::new(|p: Choice| p.1) />
            <Show when=move || ui::can("purchasing.read")>
                <SearchPicker search=suppliers selected=supplier label="Add a supplier" target="lot-rule-supplier"
                    placeholder="Search suppliers…" clear_on_select=true
                    disabled=mutation.pending on_select=Callback::new(add_supplier)
                    display=Callback::new(|s: Choice| s.1) />
            </Show>
        </div>
    }
}

/// What a rule is for, and whether that is a product or a supplier.
fn goods_of(rule: &QuarantineRule) -> (String, &'static str) {
    let text = |t: &Option<String>| t.clone().unwrap_or_default();
    if rule.product_id.is_some() {
        let name = format!(
            "{} · {}",
            text(&rule.product_code),
            text(&rule.product_name)
        );
        (name, "Product")
    } else {
        (text(&rule.supplier_name), "Supplier")
    }
}

fn row(rule: &QuarantineRule, can_admin: Memo<bool>, mutation: Mutation) -> Vec<AnyView> {
    let (goods, kind) = goods_of(rule);
    let id = rule.id;
    let label = format!("Delete the rule for {goods}");
    let delete = view! {
        <Show when=move || can_admin.get()>
            <button type="button" class="tc-btn tc-btn-sm" aria-label=label.clone()
                disabled=move || mutation.pending.get()
                on:click=move |_| mutation.run(
                    move |c| async move {
                        Ok(c.delete_quarantine_rule(id).await.map_err(|err| err.user_message()))
                    },
                    move |result| {
                        // Someone else may have deleted it: show what is there now.
                        mutation.revision.update(|n| *n += 1);
                        result?;
                        mutation.message.set(Some(Ok("Rule deleted.".into())));
                        Ok(())
                    },
                )>"Delete"</button>
        </Show>
    };
    vec![ui::text(goods), ui::text(kind), delete.into_any()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_rule_is_for_a_product_or_a_supplier() {
        let rule = |value| goods_of(&serde_json::from_value(value).unwrap());
        let id = Uuid::from_u128(1);
        assert_eq!(
            rule(
                json!({ "id": id, "product_id": id, "product_code": "P1", "product_name": "Glue" })
            ),
            ("P1 · Glue".into(), "Product")
        );
        assert_eq!(
            rule(json!({ "id": id, "supplier_id": id, "supplier_name": "Nordic" })),
            ("Nordic".into(), "Supplier")
        );
    }
}
