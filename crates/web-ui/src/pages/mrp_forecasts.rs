//! Demand forecasts (ADR 0109): what is expected to be sold of a product per month or week.

use chrono::{Datelike, Days, Months, NaiveDate};
use leptos::prelude::*;
use rust_decimal::Decimal;
use serde_json::{json, Value};
use tradocraft_api_client::mrp::*;
use uuid::Uuid;

use super::mrp::mrp_nav;
use super::parse_decimal;
use super::phase2::{self as ui, Field, FieldType, Lookup, Mutation, Status};
use super::planning::today_date;

const PAGE: usize = 100;
/// The most periods the server takes at once.
const MAX_PERIODS: i64 = 60;

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// `count` months or weeks in a row, both days included; the first one holds `first`.
fn periods(weeks: bool, first: NaiveDate, count: u32) -> Option<Vec<(NaiveDate, NaiveDate)>> {
    let start = if weeks {
        first - Days::new(first.weekday().num_days_from_monday().into())
    } else {
        first.with_day(1)?
    };
    (0..count)
        .map(|n| {
            let (from, next) = if weeks {
                let from = start.checked_add_days(Days::new(u64::from(n) * 7))?;
                (from, from.checked_add_days(Days::new(7))?)
            } else {
                let from = start.checked_add_months(Months::new(n))?;
                (from, from.checked_add_months(Months::new(1))?)
            };
            Some((from, next.pred_opt()?))
        })
        .collect()
}

/// `January 2027` for a whole month, else the first and the last day.
fn period_label(start: NaiveDate, end: NaiveDate) -> String {
    if periods(false, start, 1) == Some(vec![(start, end)]) {
        format!("{} {}", MONTHS[start.month0() as usize], start.year())
    } else {
        format!("{start} – {end}")
    }
}

/// A stored quantity without its trailing zeros.
fn plain(quantity: &str) -> String {
    quantity
        .parse::<Decimal>()
        .map_or_else(|_| quantity.to_owned(), |q| q.normalize().to_string())
}

fn quantity(value: &Value) -> Result<String, String> {
    let quantity = parse_decimal(
        "The quantity",
        value["quantity"].as_str().unwrap_or_default(),
        Decimal::ZERO,
    )?;
    if quantity <= Decimal::ZERO {
        return Err("The quantity must be more than 0.".into());
    }
    Ok(quantity.to_string())
}

/// What the form for new forecasts asks the server.
fn new_forecasts(value: &Value) -> Result<MrpForecastInput, String> {
    let product_id = value["product_id"]
        .as_str()
        .and_then(|id| id.parse().ok())
        .ok_or("Choose a product.")?;
    let quantity = quantity(value)?;
    let first = value["first"]
        .as_str()
        .and_then(|d| d.parse().ok())
        .ok_or("Enter a day in the first period.")?;
    let count = value["count"]
        .as_i64()
        .filter(|n| (1..=MAX_PERIODS).contains(n))
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| format!("Enter 1 to {MAX_PERIODS} periods."))?;
    let periods = periods(value["unit"] == "week", first, count)
        .ok_or("That is too far ahead.")?
        .into_iter()
        .map(|(period_start, period_end)| MrpForecastPeriod {
            period_start,
            period_end,
            quantity: quantity.clone(),
        })
        .collect();
    Ok(MrpForecastInput {
        product_id,
        periods,
        notes: value["notes"].as_str().map(str::to_owned),
    })
}

fn changed_forecast(value: &Value) -> Result<MrpForecastUpdate, String> {
    let day = |key: &str| {
        value[key]
            .as_str()
            .and_then(|d| d.parse().ok())
            .ok_or("Enter the first and the last day.")
    };
    Ok(MrpForecastUpdate {
        period_start: day("period_start")?,
        period_end: day("period_end")?,
        quantity: quantity(value)?,
        notes: value["notes"].as_str().map(str::to_owned),
    })
}

fn new_editor(mutation: Mutation) -> AnyView {
    ui::editor(
        "New forecast",
        vec![
            Field::lookup("product_id", "Product", Lookup::Product, vec![]).required(),
            Field::select("unit", "Per", [("month", "Month"), ("week", "Week")]).required(),
            Field::new("first", "A day in the first period", FieldType::Date).required(),
            Field::new("count", "Number of periods", FieldType::Integer).required(),
            Field::text("quantity", "Expected quantity per period").required(),
            Field::text("notes", "Notes"),
        ],
        json!({"unit":"month","first":today_date(),"count":1}),
        mutation,
        move |value, open| {
            let body = match new_forecasts(&value) {
                Ok(body) => body,
                Err(error) => return mutation.message.set(Some(Err(error))),
            };
            mutation.run(
                move |client| async move { client.create_mrp_forecasts(&body).await },
                move |_| {
                    let _ = open.try_set(false);
                    mutation.saved("Forecast saved. The next planning run counts with it.");
                    Ok(())
                },
            );
        },
    )
}

fn change_editor(mutation: Mutation, forecast: &MrpForecast) -> AnyView {
    let id = forecast.id;
    let mut initial = json!(forecast);
    initial["quantity"] = json!(plain(&forecast.quantity));
    ui::editor(
        "Change",
        vec![
            Field::new("period_start", "First day", FieldType::Date).required(),
            Field::new("period_end", "Last day", FieldType::Date).required(),
            Field::text("quantity", "Expected quantity").required(),
            Field::text("notes", "Notes"),
        ],
        initial,
        mutation,
        move |value, open| {
            let body = match changed_forecast(&value) {
                Ok(body) => body,
                Err(error) => return mutation.message.set(Some(Err(error))),
            };
            mutation.run(
                move |client| async move { client.update_mrp_forecast(id, &body).await },
                move |_| {
                    let _ = open.try_set(false);
                    mutation.saved("Forecast saved. The next planning run counts with it.");
                    Ok(())
                },
            );
        },
    )
}

#[component]
pub fn MrpForecastsPage() -> impl IntoView {
    let revision = RwSignal::new(0);
    let mutation = Mutation::new(revision);
    let past = RwSignal::new(false);
    let cursors = RwSignal::new(vec![None::<Uuid>]);
    let forecasts = ui::load(revision, move |client| {
        let params = ListMrpForecastsParams {
            past: Some(past.get()),
            after: cursors.with(|c| c.last().copied().flatten()),
            limit: Some(PAGE as i64),
            ..Default::default()
        };
        async move { client.list_mrp_forecasts(&params).await }
    });
    // The last forecast of a full page: the next page comes after it.
    let next = move || {
        forecasts.with(|page| match page {
            Some(Ok(page)) if page.len() == PAGE => page.last().map(|f| f.id),
            _ => None,
        })
    };
    let writable = move || ui::can("production.write") || ui::can("purchasing.write");
    view! {
        <div>
            <h1>"Demand forecasts"</h1>
            {mrp_nav()}
            <p>"How many of a product you expect to sell in a period. The planning counts with what customers have not ordered yet."</p>
            <Status mutation=mutation />
            <div class="tc-phase-actions">
                {move || writable().then(|| new_editor(mutation))}
                <label>
                    <input type="checkbox" prop:checked=move || past.get() on:change=move |ev| {
                        cursors.set(vec![None]);
                        past.set(event_target_checked(&ev));
                    } />
                    " Also periods that are over"
                </label>
            </div>
            {ui::loaded(forecasts, move |forecasts| {
                ui::table(
                    &["Product", "Period", "Expected", "Sold", "Still expected", "Notes", "Actions"],
                    forecasts.into_iter().map(|f| {
                        let id = f.id;
                        let actions = writable().then(|| view! {
                            <div class="tc-phase-actions">
                                {change_editor(mutation, &f)}
                                {ui::action(mutation, "Delete", Some("Delete this forecast?"),
                                    move |client| async move { client.delete_mrp_forecast(id).await })}
                            </div>
                        });
                        vec![
                            ui::link(format!("{} · {}", f.product_code, f.product_name), &format!("/products/{}", f.product_id)),
                            ui::text(period_label(f.period_start, f.period_end)),
                            ui::text(plain(&f.quantity)),
                            ui::text(plain(&f.sold)),
                            ui::text(plain(&f.remaining)),
                            ui::text(f.notes),
                            actions.into_any(),
                        ]
                    }).collect(),
                    "No forecasts.",
                )
            })}
            // Outside the list: a page that can't be loaded still has a way back.
            <div class="tc-phase-actions" aria-label="Pagination">
                <button type="button" class="tc-btn" disabled=move || cursors.with(|c| c.len() <= 1)
                    on:click=move |_| cursors.update(|c| { c.pop(); })>"Previous"</button>
                <button type="button" class="tc-btn" disabled=move || next().is_none()
                    on:click=move |_| {
                        let next = untrack(next);
                        if next.is_some() {
                            cursors.update(|c| c.push(next));
                        }
                    }>"Next"</button>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    #[test]
    fn periods_follow_each_other_without_a_gap() {
        assert_eq!(
            periods(false, d("2027-12-31"), 3).unwrap(),
            [
                (d("2027-12-01"), d("2027-12-31")),
                (d("2028-01-01"), d("2028-01-31")),
                (d("2028-02-01"), d("2028-02-29")),
            ]
        );
        // 3 January 2027 is a Sunday: its week began in the old year.
        assert_eq!(
            periods(true, d("2027-01-03"), 2).unwrap(),
            [
                (d("2026-12-28"), d("2027-01-03")),
                (d("2027-01-04"), d("2027-01-10")),
            ]
        );
    }

    #[test]
    fn a_whole_month_is_named() {
        assert_eq!(
            period_label(d("2027-01-01"), d("2027-01-31")),
            "January 2027"
        );
        assert_eq!(
            period_label(d("2027-01-01"), d("2027-01-30")),
            "2027-01-01 – 2027-01-30"
        );
    }

    #[test]
    fn the_form_becomes_one_forecast_per_period() {
        let form = |count: i64, quantity: &str| {
            new_forecasts(&json!({
                "product_id": Uuid::nil(), "unit": "month", "first": "2027-01-15",
                "count": count, "quantity": quantity, "notes": "Season",
            }))
        };
        let body = form(2, "12.50").unwrap();
        assert_eq!(body.periods.len(), 2);
        assert_eq!(body.periods[1].period_start, d("2027-02-01"));
        assert_eq!(body.periods[1].quantity, "12.50");
        assert_eq!(body.notes.as_deref(), Some("Season"));
        assert!(form(0, "1").is_err());
        assert!(form(61, "1").is_err());
        assert!(form(1, "0").is_err());
        assert!(form(1, "many").is_err());
        assert_eq!(plain("12.5000"), "12.5");
        assert_eq!(plain("100.0000"), "100");
    }
}
