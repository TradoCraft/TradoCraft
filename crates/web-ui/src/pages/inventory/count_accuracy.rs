//! How well the stock in the system matches what was counted (`/stock/counts/accuracy`, ADR 0158).

use chrono::{Months, NaiveDate};
use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_query_map};
use leptos_router::NavigateOptions;
use tradocraft_api_client::inventory::{AccuracyFigures, CountAccuracy, CountAccuracyParams};
use uuid::Uuid;

use super::count_plan::money;
use super::guided::warehouse_in_address;
use crate::pages::calendar::zone::now_utc;
use crate::pages::phase2 as ui;
use crate::state::AppContext;

const PATH: &str = "/stock/counts/accuracy";
/// The periods to choose from, in months.
const PERIODS: [u32; 4] = [1, 3, 12, 24];
const USUAL: u32 = 12;

#[component]
pub fn CountAccuracyPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let navigate = use_navigate();
    let warehouse = RwSignal::new(warehouse_in_address());
    let months = RwSignal::new(use_query_map().with_untracked(|q| period(q.get("months"))));
    let warehouses = ui::load(RwSignal::new(0), |client| async move {
        client.list_warehouses().await
    });
    let report = ui::load(RwSignal::new(0), move |client| {
        let params = CountAccuracyParams {
            warehouse_id: warehouse.get(),
            // In UTC, as the server ends the period: the date of the browser can be another one.
            from: first_day(now_utc().date_naive(), months.get()),
            to: None,
        };
        async move { client.count_accuracy(&params).await }
    });
    let currency = Memo::new(move |_| {
        ctx.session
            .with(|s| s.as_ref().map(|s| s.me.company.currency.clone()))
            .unwrap_or_default()
    });
    // So that coming back from a product shows the same report.
    let remember = move || {
        navigate(
            &address(warehouse.get_untracked(), months.get_untracked()),
            NavigateOptions {
                replace: true,
                scroll: false,
                ..Default::default()
            },
        );
    };
    let remember_period = remember.clone();
    // An old link can name a warehouse that is not in the list: its empty report would stand under
    // "All warehouses".
    let remember_all = remember.clone();
    Effect::new(move |_| {
        if let (Some(Ok(all)), Some(id)) = (warehouses.get(), warehouse.get_untracked())
            && !all.iter().any(|w| w.id == id)
        {
            warehouse.set(None);
            remember_all();
        }
    });

    view! {
        <div class="tc-stack-md" data-target="count-accuracy-page">
            <div class="tc-page-header">
                <div>
                    {ui::link("← Cycle counts", "/stock/counts")}
                    <h1 class="tc-page-title">"Stock accuracy"</h1>
                    <p class="tc-page-subtitle">"How often the stock in the system was exactly what was counted, from the posted counts."</p>
                </div>
                <div class="tc-header-actions tc-wrap">
                    <select class="tc-input tc-maxw-240" aria-label="Warehouse" data-target="accuracy-warehouse"
                        on:change=move |ev| { warehouse.set(event_target_value(&ev).parse().ok()); remember(); }>
                        <option value="" selected=move || warehouse.get().is_none()>"All warehouses"</option>
                        {move || warehouses.get().and_then(Result::ok).unwrap_or_default().into_iter().map(|w| view! {
                            <option value=w.id.to_string() selected=move || warehouse.get() == Some(w.id)>
                                {format!("{} · {}", w.code, w.name)}
                            </option>
                        }).collect_view()}
                    </select>
                    <select class="tc-input tc-maxw-240" aria-label="Period" data-target="accuracy-months"
                        on:change=move |ev| { months.set(period(Some(event_target_value(&ev)))); remember_period(); }>
                        {PERIODS.map(|m| view! {
                            <option value=m.to_string() selected=move || months.get() == m>
                                {if m == 1 { "Last month".to_owned() } else { format!("Last {m} months") }}
                            </option>
                        }).collect_view()}
                    </select>
                </div>
            </div>
            {move || warehouses.get().and_then(Result::err).map(|error| view! {
                <p class="tc-alert-error" role="alert">{format!("The warehouses could not be loaded: {error}")}</p>
            })}
            {ui::loaded(report, move |report| shown(&report, &currency.get()))}
        </div>
    }
}

/// The period in the address or the choice, when it is one there is.
fn period(text: Option<String>) -> u32 {
    text.and_then(|t| t.parse().ok())
        .filter(|m| PERIODS.contains(m))
        .unwrap_or(USUAL)
}

fn address(warehouse: Option<Uuid>, months: u32) -> String {
    let warehouse = warehouse.map(|id| format!("&warehouse={id}"));
    format!("{PATH}?months={months}{}", warehouse.unwrap_or_default())
}

/// The same day of an earlier month, or the last day of that month.
fn first_day(today: NaiveDate, months: u32) -> Option<NaiveDate> {
    today.checked_sub_months(Months::new(months))
}

fn shown(report: &CountAccuracy, currency: &str) -> AnyView {
    let total = &report.total;
    let Some(share) = share(total) else {
        return view! { <p data-target="accuracy-none">"Nothing was counted in this period."</p> }
            .into_any();
    };
    let values = total.surplus.is_some() || total.shortage.is_some();
    let section = |target: &'static str, title: &str, first: &str, rows: Vec<Vec<AnyView>>| {
        let mut headers = vec![first, "Right", "Lines right", "Counted twice"];
        if values {
            headers.extend(["Surplus", "Missing"]);
        }
        (!rows.is_empty()).then(|| {
            view! {
                <section data-target=target>
                    <h2>{title.to_owned()}</h2>
                    {ui::table(&headers, rows, "")}
                </section>
            }
        })
    };
    let row = |name: AnyView, f: &AccuracyFigures| {
        let mut row = vec![name];
        row.extend(cells(f, values, currency).into_iter().map(ui::text));
        row
    };
    let classes = report
        .classes
        .iter()
        .map(|c| row(ui::text(format!("Class {}", c.name)), &c.figures))
        .collect();
    let months = report
        .months
        .iter()
        .rev()
        .map(|m| row(ui::text(&m.name), &m.figures))
        .collect();
    let products = report
        .products
        .iter()
        .map(|p| {
            let name = format!("{} · {}", p.product_code, p.product_name);
            let path = format!("/stock/products/{}", p.product_id);
            row(ui::link(name, &path), &p.figures)
        })
        .collect();
    let most = if values {
        "Products with the largest differences"
    } else {
        "Products with the most wrong lines"
    };
    view! {
        <div>
            <p class="tc-page-title tc-m-0" data-target="accuracy-total">{format!("{share} right")}</p>
            <p class="tc-m-0" data-target="accuracy-details">{details(total, currency)}</p>
        </div>
        {section("accuracy-classes", "By class", "Class", classes)}
        {section("accuracy-by-month", "By month", "Month", months)}
        {section("accuracy-products", most, "Product", products)}
    }
    .into_any()
}

/// The lines that were right, rounded down to a tenth of a percent, so that 100 means every line.
fn share(f: &AccuracyFigures) -> Option<String> {
    let tenths = (f.correct * 1000).checked_div(f.counted)?;
    Some(match tenths % 10 {
        0 => format!("{}%", tenths / 10),
        tenth => format!("{}.{tenth}%", tenths / 10),
    })
}

fn cells(f: &AccuracyFigures, values: bool, currency: &str) -> Vec<String> {
    let mut cells = vec![
        share(f).unwrap_or_default(),
        format!("{} of {}", f.correct, f.counted),
        f.recounted.to_string(),
    ];
    if values {
        cells.extend(
            [f.surplus, f.shortage].map(|v| v.map(|v| money(v, currency)).unwrap_or_default()),
        );
    }
    cells
}

fn details(f: &AccuracyFigures, currency: &str) -> String {
    let mut parts = vec![format!("{} of {} lines", f.correct, f.counted)];
    if f.recounted > 0 {
        parts.push(format!("{} counted twice", f.recounted));
    }
    parts.extend(f.surplus.map(|v| format!("surplus {}", money(v, currency))));
    parts.extend(
        f.shortage
            .map(|v| format!("missing {}", money(v, currency))),
    );
    parts.join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn figures(correct: i64, counted: i64, value: Option<&str>) -> AccuracyFigures {
        let value = value.map(|v| v.parse().unwrap());
        AccuracyFigures {
            counted,
            correct,
            recounted: 1,
            surplus: value,
            shortage: value,
        }
    }

    #[test]
    fn only_every_line_right_is_a_hundred_percent() {
        let of = |correct, counted| share(&figures(correct, counted, None));
        assert_eq!(of(1999, 2000).as_deref(), Some("99.9%"));
        assert_eq!(of(2000, 2000).as_deref(), Some("100%"));
        assert_eq!(of(1, 2).as_deref(), Some("50%"));
        assert_eq!(of(2, 3).as_deref(), Some("66.6%"));
        assert_eq!(of(0, 3).as_deref(), Some("0%"));
        assert_eq!(of(0, 0), None);
    }

    #[test]
    fn values_show_only_to_who_may_see_them() {
        let with = figures(1, 2, Some("12.5"));
        assert_eq!(
            details(&with, "EUR"),
            "1 of 2 lines · 1 counted twice · surplus 12.50 EUR · missing 12.50 EUR"
        );
        assert_eq!(cells(&with, true, "EUR").len(), 5);
        let without = figures(1, 2, None);
        assert_eq!(details(&without, "EUR"), "1 of 2 lines · 1 counted twice");
        assert_eq!(cells(&without, false, "EUR"), ["50%", "1 of 2", "1"]);
    }

    #[test]
    fn a_period_starts_on_a_day_there_is() {
        let day = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        assert_eq!(first_day(day(2027, 3, 31), 1), Some(day(2027, 2, 28)));
        assert_eq!(first_day(day(2027, 1, 15), 12), Some(day(2026, 1, 15)));
    }

    #[test]
    fn the_address_holds_the_choice() {
        assert_eq!(period(Some("3".into())), 3);
        assert_eq!(period(Some("7".into())), USUAL);
        assert_eq!(period(None), USUAL);
        let id = Uuid::from_u128(1);
        assert_eq!(address(None, 24), format!("{PATH}?months=24"));
        assert_eq!(
            address(Some(id), 1),
            format!("{PATH}?months=1&warehouse={id}")
        );
    }
}
