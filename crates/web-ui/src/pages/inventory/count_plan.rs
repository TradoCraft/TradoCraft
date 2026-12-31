//! The planned counts of a warehouse (`/stock/counts/plan`, ADR 0157): how often each class of
//! products is counted, how far that is, and which product is in which class.

use chrono::Datelike;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;
use leptos_router::NavigateOptions;
use rust_decimal::Decimal;
use tradocraft_api_client::inventory::{
    CountClass, CountClassInput, CountPlan, CountPlanClass, CountPlanInput, ListCountClassesParams,
};
use uuid::Uuid;

use super::guided::{in_warehouse, warehouse_in_address, warehouse_select};
use crate::components::async_ops::{spawn_api, RequestGuard};
use crate::components::inputs::{format_decimal_clean, parse_decimal_input};
use crate::components::shell::app_href;
use crate::pages::opt_trimmed;
use crate::pages::phase2::{self as ui, DialogPanel, Mutation, Status};
use crate::state::AppContext;

const PATH: &str = "/stock/counts/plan";
const CLASSES: [&str; 3] = ["A", "B", "C"];
/// The filter for products that were used without a known cost.
const NO_COST: &str = "?";
/// How many products are shown at first and added by each "Load more".
const PAGE: i64 = 50;
/// The most the API gives at once.
const MOST: i64 = 200;

#[component]
pub fn CountPlanPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let navigate = use_navigate();
    let revision = RwSignal::new(0);
    let mutation = Mutation::new(revision);
    let chosen = RwSignal::new(warehouse_in_address());
    let editing = RwSignal::new(None::<CountPlan>);
    let warehouses = ui::load(RwSignal::new(0), |client| async move {
        let mut all = client.list_warehouses().await?;
        all.retain(|w| w.active);
        Ok(all)
    });
    let here = Memo::new(move |_| {
        let all = warehouses.get()?.ok()?;
        all.iter()
            .find(|w| Some(w.id) == chosen.get())
            .or(all.first())
            .map(|w| w.id)
    });
    let loaded = ui::load(revision, move |client| {
        let id = here.get();
        async move {
            match id {
                Some(id) => client.get_count_plan(id).await.map(Some),
                None => Ok(None),
            }
        }
    });
    // While it is read again, what was there stays.
    let plan = Memo::new(move |before: Option<&Option<Result<CountPlan, String>>>| {
        let here = here.get();
        match loaded.get() {
            Some(result) => result.transpose(),
            None => before
                .cloned()
                .flatten()
                .filter(|r| matches!(r, Ok(plan) if Some(plan.warehouse_id) == here)),
        }
    });
    let configured = Memo::new(move |_| {
        plan.with(|p| match p {
            Some(Ok(p)) if p.configured => Some(p.warehouse_id),
            _ => None,
        })
    });
    let currency = Memo::new(move |_| {
        ctx.session
            .with(|s| s.as_ref().map(|s| s.me.company.currency.clone()))
            .unwrap_or_default()
    });

    let choose = {
        let navigate = navigate.clone();
        move |id: Option<Uuid>| {
            mutation.message.set(None);
            chosen.set(id);
            // So that coming back from a count shows this warehouse again.
            navigate(
                &in_warehouse(PATH, id),
                NavigateOptions {
                    replace: true,
                    scroll: false,
                    ..Default::default()
                },
            );
        }
    };
    let count_now = Callback::new(move |warehouse: Uuid| {
        let navigate = navigate.clone();
        mutation.run(
            move |c| async move {
                Ok(c.plan_count_now(warehouse)
                    .await
                    .map_err(|err| err.user_message()))
            },
            move |made| {
                match made {
                    Ok(made) => navigate(
                        &format!("/stock/counts/{}", made.count.id),
                        NavigateOptions::default(),
                    ),
                    Err(text) => {
                        // Someone else may have made it.
                        revision.update(|n| *n += 1);
                        return Err(text);
                    }
                }
                Ok(())
            },
        );
    });

    view! {
        <div class="tc-stack-md" data-target="count-plan-page">
            <div class="tc-page-header">
                <div>
                    {ui::link("← Cycle counts", "/stock/counts")}
                    <h1 class="tc-page-title">"Planned counts"</h1>
                    <p class="tc-page-subtitle">"Products are divided into three classes by the value of what was used of them. Each class is counted once in its number of days, and every working day a count is made with a part of what is due. Products with serial numbers are not planned; count them separately."</p>
                </div>
                <div class="tc-header-actions tc-wrap">
                    {move || warehouses.get().and_then(Result::ok).map(|all| warehouse_select(
                        all,
                        "plan-warehouse".into(),
                        here.into(),
                        mutation.pending.into(),
                        choose.clone(),
                    ))}
                </div>
            </div>
            <Status mutation />
            {ui::loaded(warehouses, move |all| {
                if all.is_empty() {
                    return view! { <p>"No warehouses yet."</p> }.into_any();
                }
                (move || match plan.get() {
                    None => view! { <p role="status">"Loading…"</p> }.into_any(),
                    Some(Err(error)) => view! { <p class="tc-alert-error" role="alert">{error}</p> }.into_any(),
                    Some(Ok(plan)) => overview(&plan, &currency.get(), editing, mutation, count_now),
                }).into_any()
            })}
            {move || configured.get().map(|warehouse| view! { <Products warehouse currency mutation /> })}
            {move || editing.get().map(|plan| view! { <PlanDialog plan currency editing mutation /> })}
        </div>
    }
}

/// What can be done, and how far each class is.
fn overview(
    plan: &CountPlan,
    currency: &str,
    editing: RwSignal<Option<CountPlan>>,
    mutation: Mutation,
    count_now: Callback<Uuid>,
) -> AnyView {
    let warehouse = plan.warehouse_id;
    let settings = ui::can("inventory.admin").then(|| {
        let plan = plan.clone();
        view! {
            <button type="button" class="tc-btn tc-btn-primary" data-target="plan-settings"
                on:click=move |_| { mutation.message.set(None); editing.set(Some(plan.clone())); }>"Settings"</button>
        }
    });
    let nothing_due = plan.classes.iter().all(|c| c.due == 0);
    let count = match plan.open_count_id {
        Some(id) => Some(
            view! {
                <A href=app_href(&format!("/stock/counts/{id}")) attr:class="tc-btn" attr:data-target="plan-open">
                    {format!("Open count {}", plan.open_count_number.as_deref().unwrap_or_default())}
                </A>
            }
            .into_any(),
        ),
        None if plan.configured && ui::can("inventory.write") => Some(
            view! {
                <button type="button" class="tc-btn" data-target="plan-now"
                    disabled=move || nothing_due || mutation.pending.get()
                    on:click=move |_| count_now.run(warehouse)>"Make a count now"</button>
            }
            .into_any(),
        ),
        None => None,
    };
    let progress = if plan.configured {
        progress(plan, currency)
    } else {
        view! { <p data-target="plan-none">"No counts are planned for this warehouse yet."</p> }
            .into_any()
    };
    view! {
        <div class="tc-stack-md">
            <div class="tc-phase-actions">{settings}{count}</div>
            {progress}
        </div>
    }
    .into_any()
}

fn progress(plan: &CountPlan, currency: &str) -> AnyView {
    let with_values = plan.classes.iter().any(|c| c.value.is_some());
    let mut headers = vec!["Class", "Products"];
    if with_values {
        headers.push("Used");
    }
    headers.extend(["Places due", "Per working day", "Counted every"]);
    let rows = plan
        .classes
        .iter()
        .map(|c| {
            let mut row = vec![
                view! { <strong data-target=format!("plan-class-{}", c.class)>{c.class.clone()}</strong> }
                    .into_any(),
                ui::text(c.products),
            ];
            if with_values {
                row.push(ui::text(c.value.map(|v| money(v, currency)).unwrap_or_default()));
            }
            row.extend(
                [
                    format!("{} of {}", c.due, c.places),
                    c.per_day.to_string(),
                    format!("{} days", days(plan, c)),
                ]
                .map(ui::text),
            );
            row
        })
        .collect();
    view! {
        {(!plan.active).then(|| view! { <p data-target="plan-paused">"No counts are made automatically."</p> })}
        {ui::table(&headers, rows, "")}
        {(plan.older_share > Decimal::ZERO).then(|| view! {
            <p class="tc-muted">{format!(
                "{}% of the value is from before average cost and uses the standard cost of that time.",
                format_decimal_clean(plan.older_share),
            )}</p>
        })}
        {(plan.unknown_products > 0).then(|| view! {
            <p class="tc-alert-error" data-target="plan-unknown">{match plan.unknown_products {
                1 => "1 product was used without a known cost. Check its class.".to_owned(),
                n => format!("{n} products were used without a known cost. Check their class."),
            }}</p>
        })}
        {plan.classified_on.map(|day| view! {
            <h2 class="tc-m-0">{format!("Classes of {:02}/{:02}/{:04}", day.day(), day.month(), day.year())}</h2>
        })}
    }
    .into_any()
}

/// In how many days a class is counted once.
fn days(plan: &CountPlan, class: &CountPlanClass) -> i32 {
    match class.class.as_str() {
        "A" => plan.a_days,
        "B" => plan.b_days,
        _ => plan.c_days,
    }
}

pub(super) fn money(value: Decimal, currency: &str) -> String {
    format!("{:.2} {currency}", value.round_dp(2))
}

/// The products of a warehouse with their class.
#[component]
fn Products(warehouse: Uuid, currency: Memo<String>, mutation: Mutation) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let typed = RwSignal::new(String::new());
    let filter = RwSignal::new(String::new());
    let items = RwSignal::new(None::<Vec<CountClass>>);
    let total = RwSignal::new(0);
    // Counts the answers. Each draws its rows anew: a choice that is reused for another answer
    // would go on showing what was chosen in it, also after a refusal or for another product.
    let answers = RwSignal::new(0_u32);
    let error = RwSignal::new(None::<String>);
    let loading = RwSignal::new(false);
    let guard = RequestGuard::new();
    let can_admin = Memo::new(move |_| ui::can("inventory.admin"));

    let fetch = move |q: String, filter: String, limit: i64, offset: i64| {
        let current = guard.bump();
        loading.set(true);
        let params = params(&q, &filter, limit, offset);
        spawn_api(
            ctx,
            move |c| async move { c.list_count_classes(warehouse, &params).await },
            move |result| {
                if !guard.is_current(current) || loading.try_set(false).is_some() {
                    return;
                }
                match result {
                    Ok(page) => {
                        error.set(None);
                        total.set(page.total);
                        items.update(|items| match items {
                            Some(items) if offset > 0 => items.extend(page.items),
                            _ => *items = Some(page.items),
                        });
                        answers.update(|n| *n += 1);
                    }
                    Err(err) => {
                        error.set(Some(err.user_message()));
                        // The products of the search before must not stand under the new one.
                        if offset == 0 {
                            items.set(None);
                        }
                    }
                }
            },
        );
    };
    Effect::new(move |_| {
        // Also when the plan or a class was changed. As much as was shown stays shown.
        mutation.revision.track();
        let shown = items.with_untracked(|i| i.as_ref().map_or(0, |i| i.len() as i64));
        fetch(typed.get(), filter.get(), shown.clamp(PAGE, MOST), 0);
    });
    let more = move |_| {
        let shown = items.with_untracked(|i| i.as_ref().map_or(0, |i| i.len() as i64));
        fetch(typed.get_untracked(), filter.get_untracked(), PAGE, shown);
    };
    let set = move |product: Uuid, class: Option<String>| {
        mutation.run(
            move |c| async move {
                Ok(
                    c.set_count_class(warehouse, product, &CountClassInput { class })
                        .await
                        .map_err(|err| err.user_message()),
                )
            },
            move |result| {
                // After a refusal too: the list then shows the class the product still has.
                mutation.revision.update(|n| *n += 1);
                result
            },
        );
    };

    let row = move |x: CountClass| {
        let class = if can_admin.get() {
            let id = x.product_id;
            let fixed = x.fixed_class.clone();
            let automatic = fixed.is_none();
            view! {
                <select class="tc-input" aria-label=format!("Class of {}", x.product_code)
                    disabled=move || mutation.pending.get()
                    on:change=move |ev| set(id, opt_trimmed(&event_target_value(&ev)))>
                    <option value="" selected=automatic>{format!("Automatic ({})", x.computed_class)}</option>
                    {CLASSES.map(|c| view! {
                        <option value=c selected={fixed.as_deref() == Some(c)}>{format!("Class {c}")}</option>
                    }).collect_view()}
                </select>
            }
            .into_any()
        } else {
            ui::text(format!("Class {}", x.class))
        };
        vec![
            ui::text(format!("{} · {}", x.product_code, x.product_name)),
            ui::text(used(&x, &currency.get())),
            class,
        ]
    };

    view! {
        <div class="tc-toolbar">
            <input type="search" class="tc-input tc-maxw-240" placeholder="Search products..."
                aria-label="Search products" data-target="plan-search"
                prop:value=move || typed.get() on:input=move |ev| typed.set(event_target_value(&ev)) />
            <select class="tc-select" style="max-width: 220px;" aria-label="Class" data-target="plan-filter"
                on:change=move |ev| filter.set(event_target_value(&ev))>
                <option value="">"All classes"</option>
                {CLASSES.map(|c| view! { <option value=c>{format!("Class {c}")}</option> }).collect_view()}
                <option value=NO_COST>"Without a known cost"</option>
            </select>
        </div>
        {move || error.get().map(|text| view! { <p class="tc-alert-error" role="alert">{text}</p> })}
        <div data-target="plan-products">
            <Show when=move || items.with(Option::is_none) && error.with(Option::is_none)>
                <p role="status">"Loading…"</p>
            </Show>
            <For each=move || items.with(Option::is_some).then(|| answers.get()) key=|answer| *answer
                children=move |_| move || ui::table(
                    &["Product", "Used", "Class"],
                    items.get_untracked().unwrap_or_default().into_iter().map(row).collect(),
                    "No products match.",
                ) />
        </div>
        <Show when=move || items.with(|i| i.as_ref().is_some_and(|i| (i.len() as i64) < total.get()))>
            <button type="button" class="tc-btn" data-target="plan-more"
                disabled=move || loading.get() on:click=more>"Load more"</button>
        </Show>
    }
}

fn params(q: &str, filter: &str, limit: i64, offset: i64) -> ListCountClassesParams {
    ListCountClassesParams {
        class: opt_trimmed(filter).filter(|f| f != NO_COST),
        unknown_cost: (filter == NO_COST).then_some(true),
        q: opt_trimmed(q),
        limit: Some(limit),
        offset: Some(offset),
    }
}

/// What was used of a product: its value, for who may see that, and what has no known cost.
fn used(x: &CountClass, currency: &str) -> String {
    let value = x.value.map(|v| money(v, currency));
    let unknown = (x.unknown_quantity > Decimal::ZERO).then(|| {
        format!(
            "{} {} without a known cost",
            format_decimal_clean(x.unknown_quantity),
            x.unit
        )
    });
    [value, unknown]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ")
}

/// The settings as they are typed.
#[derive(Clone, Default)]
struct Typed {
    active: bool,
    months: String,
    shares: [String; 2],
    days: [String; 3],
    percent: String,
    value: String,
}

impl Typed {
    fn of(plan: &CountPlan) -> Self {
        let optional = |d: Option<Decimal>| d.map(format_decimal_clean).unwrap_or_default();
        Self {
            // Somebody who opens the settings for the first time wants counts to be made.
            active: plan.active || !plan.configured,
            months: plan.period_months.to_string(),
            shares: [plan.a_share, plan.b_share].map(format_decimal_clean),
            days: [plan.a_days, plan.b_days, plan.c_days].map(|d| d.to_string()),
            percent: optional(plan.tolerance_percent),
            value: optional(plan.tolerance_value),
        }
    }

    fn input(&self) -> Result<CountPlanInput, &'static str> {
        let whole = |text: &str, most: i32| {
            text.trim()
                .parse::<i32>()
                .ok()
                .filter(|n| (1..=most).contains(n))
        };
        let decimal = |text: &str| parse_decimal_input(text).filter(|d| d.normalize().scale() <= 2);
        let [a_days, b_days, c_days] = self.days.each_ref().map(|d| whole(d, 1095));
        let [a, b] = self.shares.each_ref().map(|s| decimal(s));
        let (
            Some(period_months),
            Some(a_share),
            Some(b_share),
            Some(a_days),
            Some(b_days),
            Some(c_days),
        ) = (whole(&self.months, 36), a, b, a_days, b_days, c_days)
        else {
            return Err(WRONG_PLAN);
        };
        if a_share <= Decimal::ZERO || a_share >= b_share || b_share > Decimal::ONE_HUNDRED {
            return Err(WRONG_PLAN);
        }
        // Empty: not looked at.
        let limit = |text: &str, most: Decimal| {
            if text.trim().is_empty() {
                return Ok(None);
            }
            decimal(text)
                .filter(|d| *d >= Decimal::ZERO && *d <= most)
                .map(Some)
                .ok_or(WRONG_TOLERANCE)
        };
        Ok(CountPlanInput {
            active: self.active,
            period_months,
            a_share,
            b_share,
            a_days,
            b_days,
            c_days,
            tolerance_percent: limit(&self.percent, Decimal::ONE_HUNDRED)?,
            tolerance_value: limit(&self.value, Decimal::from(1_000_000_000))?,
        })
    }
}

const WRONG_PLAN: &str = "Fill in whole months (1 to 36) and days (1 to 1095), and percentages above 0 and up to 100, with at most 2 decimals, where class A is lower than class B.";
const WRONG_TOLERANCE: &str = "Fill in a percentage up to 100 and a value of 0 or more, with at most 2 decimals, or leave them empty.";

#[component]
fn PlanDialog(
    plan: CountPlan,
    currency: Memo<String>,
    editing: RwSignal<Option<CountPlan>>,
    mutation: Mutation,
) -> impl IntoView {
    let warehouse = plan.warehouse_id;
    let typed = RwSignal::new(Typed::of(&plan));
    let refusal = RwSignal::new(None::<String>);
    let save = move |_| {
        let body = match typed.with_untracked(Typed::input) {
            Ok(body) => body,
            Err(text) => return refusal.set(Some(text.into())),
        };
        refusal.set(None);
        mutation.run(
            move |c| async move {
                // The dialog stays open with the reason when it is refused.
                Ok(c.set_count_plan(warehouse, &body)
                    .await
                    .map_err(|err| err.user_message()))
            },
            move |saved| {
                match saved {
                    Ok(_) => {
                        editing.set(None);
                        mutation.saved("Planned counts saved.");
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
    let field = move |label: String,
                      target: &'static str,
                      read: fn(&Typed) -> &String,
                      write: fn(&mut Typed) -> &mut String| {
        view! {
            <label class="tc-phase-field">
                <span>{label}</span>
                <input class="tc-input" type="text" inputmode="decimal" data-target=target
                    disabled=move || mutation.pending.get()
                    prop:value=move || typed.with(|t| read(t).clone())
                    on:input=move |ev| typed.update(|t| *write(t) = event_target_value(&ev)) />
            </label>
        }
    };
    view! {
        <DialogPanel title="Planned counts" on_close=Callback::new(move |()| close())>
            <h2>"Planned counts"</h2>
            <label class="tc-checkbox-row">
                <input type="checkbox" data-target="plan-active"
                    disabled=move || mutation.pending.get()
                    prop:checked=move || typed.with(|t| t.active)
                    on:change=move |ev| typed.update(|t| t.active = event_target_checked(&ev)) />
                "Make a count every working day"
            </label>
            {field("Look at the use of the last months".into(), "plan-months", |t| &t.months, |t| &mut t.months)}
            {field("Class A up to % of the value".into(), "plan-a-share", |t| &t.shares[0], |t| &mut t.shares[0])}
            {field("Class B up to % of the value".into(), "plan-b-share", |t| &t.shares[1], |t| &mut t.shares[1])}
            {field("Count class A every (days)".into(), "plan-days-A", |t| &t.days[0], |t| &mut t.days[0])}
            {field("Count class B every (days)".into(), "plan-days-B", |t| &t.days[1], |t| &mut t.days[1])}
            {field("Count class C every (days)".into(), "plan-days-C", |t| &t.days[2], |t| &mut t.days[2])}
            <p class="tc-m-0">"Count again when the difference is more than"</p>
            {field("% of the stock (empty: not checked)".into(), "plan-tolerance-percent", |t| &t.percent, |t| &mut t.percent)}
            {field(format!("Value in {} (empty: not checked)", currency.get_untracked()), "plan-tolerance-value", |t| &t.value, |t| &mut t.value)}
            {move || refusal.get().map(|text| view! { <p class="tc-alert-error" role="alert">{text}</p> })}
            <div class="tc-phase-actions">
                <button type="button" class="tc-btn tc-btn-primary" data-target="plan-save"
                    disabled=move || mutation.pending.get() on:click=save>"Save"</button>
                <button type="button" class="tc-btn" disabled=move || mutation.pending.get()
                    on:click=move |_| close()>"Cancel"</button>
            </div>
        </DialogPanel>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn dec(text: &str) -> Decimal {
        text.parse().unwrap()
    }

    fn plan(more: serde_json::Value) -> CountPlan {
        let mut plan = json!({
            "warehouse_id": Uuid::from_u128(1), "configured": false, "active": false,
            "period_months": 12, "a_share": "80.00", "b_share": "95.00",
            "a_days": 30, "b_days": 90, "c_days": 365, "classes": [],
            "older_share": "0", "unknown_products": 0
        });
        plan.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        serde_json::from_value(plan).unwrap()
    }

    #[test]
    fn the_first_settings_make_counts() {
        let body = Typed::of(&plan(json!({}))).input().unwrap();
        assert!(body.active);
        assert_eq!((body.a_share, body.b_share), (dec("80"), dec("95")));
        assert_eq!((body.a_days, body.b_days, body.c_days), (30, 90, 365));
        assert_eq!((body.tolerance_percent, body.tolerance_value), (None, None));
        // Somebody who switched it off keeps it off.
        let off = Typed::of(&plan(
            json!({"configured": true, "tolerance_percent": "5.00"}),
        ));
        assert!(!off.active);
        assert_eq!(off.input().unwrap().tolerance_percent, Some(dec("5")));
    }

    #[test]
    fn settings_that_cannot_be_are_refused() {
        let good = Typed::of(&plan(json!({})));
        let with = |change: fn(&mut Typed)| {
            let mut typed = good.clone();
            change(&mut typed);
            typed.input()
        };
        let plans: [fn(&mut Typed); 9] = [
            |t| t.months = "0".into(),
            |t| t.months = "37".into(),
            |t| t.months = "1.5".into(),
            |t| t.shares[0] = "0".into(),
            |t| t.shares[0] = "95".into(),
            |t| t.shares[0] = "80.125".into(),
            |t| t.shares[1] = "100.01".into(),
            |t| t.days[1] = String::new(),
            |t| t.days[2] = "1096".into(),
        ];
        for (n, change) in plans.into_iter().enumerate() {
            assert_eq!(with(change).unwrap_err(), WRONG_PLAN, "{n}");
        }
        let tolerances: [fn(&mut Typed); 4] = [
            |t| t.percent = "101".into(),
            |t| t.percent = "five".into(),
            |t| t.value = "-1".into(),
            |t| t.value = "1.005".into(),
        ];
        for (n, change) in tolerances.into_iter().enumerate() {
            assert_eq!(with(change).unwrap_err(), WRONG_TOLERANCE, "{n}");
        }
        let edge = with(|t| {
            t.shares = ["99,5".into(), "100".into()];
            t.percent = "0".into();
            t.value = " 250,5 ".into();
        })
        .unwrap();
        assert_eq!((edge.a_share, edge.b_share), (dec("99.5"), dec("100")));
        assert_eq!(edge.tolerance_percent, Some(dec("0")));
        assert_eq!(edge.tolerance_value, Some(dec("250.5")));
    }

    #[test]
    fn products_are_asked_by_class_or_by_missing_cost() {
        let all = params(" ", "", 50, 0);
        assert_eq!((all.q, all.class, all.unknown_cost), (None, None, None));
        let b = params(" bolt ", "B", 50, 50);
        assert_eq!(
            (b.q.as_deref(), b.class.as_deref()),
            (Some("bolt"), Some("B"))
        );
        assert_eq!((b.unknown_cost, b.offset), (None, Some(50)));
        let unknown = params("", NO_COST, 50, 0);
        assert_eq!((unknown.class, unknown.unknown_cost), (None, Some(true)));
    }

    #[test]
    fn what_was_used_shows_its_value_and_what_has_none() {
        let product = |value: Option<&str>, unknown: &str| -> CountClass {
            serde_json::from_value(json!({
                "product_id": Uuid::from_u128(2), "product_code": "P", "product_name": "Product",
                "unit": "pcs", "class": "C", "computed_class": "C", "value": value,
                "unknown_quantity": unknown
            }))
            .unwrap()
        };
        assert_eq!(used(&product(Some("12.5"), "0"), "EUR"), "12.50 EUR");
        assert_eq!(
            used(&product(Some("0"), "3.0000"), "EUR"),
            "0.00 EUR · 3 pcs without a known cost"
        );
        assert_eq!(used(&product(None, "0.0000"), "EUR"), "");
    }

    #[test]
    fn each_class_has_its_own_days() {
        let plan = plan(json!({}));
        let class = |class: &str| CountPlanClass {
            class: class.into(),
            products: 0,
            places: 0,
            due: 0,
            per_day: 0,
            value: None,
        };
        assert_eq!(CLASSES.map(|c| days(&plan, &class(c))), [30, 90, 365]);
    }
}
