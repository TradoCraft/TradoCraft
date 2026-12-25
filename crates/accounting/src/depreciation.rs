//! What an asset is depreciated by, month by month (ADR 0143). Pure arithmetic: the plan follows
//! from the terms of the asset and what was posted already, so a change of the terms spreads what
//! is left over the months that are left and never touches a posted month.

use chrono::{Datelike, Months, NaiveDate};
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, ToSchema)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum DepreciationMethod {
    /// The same amount each month.
    StraightLine,
    /// A rate of the book value at the start of the fiscal year, until the straight line over
    /// what is left is more.
    DecliningBalance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, ToSchema)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum Proration {
    /// The first month counts in full.
    Month,
    /// The first month counts by its days, and so does the last.
    Day,
}

#[derive(Debug, Clone)]
pub(crate) struct Terms {
    pub value: Decimal,
    pub salvage_value: Decimal,
    pub start_date: NaiveDate,
    pub method: DepreciationMethod,
    pub life_months: u32,
    /// Percent per year; without it, twice the straight-line rate.
    pub declining_rate: Option<Decimal>,
    pub proration: Proration,
    /// What was depreciated outside TradoCraft, up to and including the month of `prior_until`.
    pub prior_depreciation: Decimal,
    pub prior_until: Option<NaiveDate>,
    /// The first month of the fiscal year, 1 to 12.
    pub year_start_month: u32,
}

/// One month of depreciation, still to post.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct PlannedDepreciation {
    /// The last day of the month.
    #[schema(value_type = String, format = Date)]
    pub month_end: NaiveDate,
    #[schema(value_type = String)]
    pub amount: Decimal,
    /// What the asset is worth in the books after it.
    #[schema(value_type = String)]
    pub book_value: Decimal,
}

/// Months counted from year 0, so that they can be added and compared.
fn month_no(d: NaiveDate) -> i32 {
    d.year() * 12 + d.month0() as i32
}

fn first_day(month: i32) -> NaiveDate {
    NaiveDate::from_ymd_opt(month.div_euclid(12), month.rem_euclid(12) as u32 + 1, 1)
        .unwrap_or(NaiveDate::MAX)
}

/// The last day of the month that holds `d`.
pub(crate) fn month_end(d: NaiveDate) -> NaiveDate {
    first_day(month_no(d) + 1).pred_opt().unwrap_or(d)
}

impl Terms {
    /// The first month that has no depreciation yet, given the last one posted.
    pub fn next_month(&self, last_posted: Option<NaiveDate>) -> NaiveDate {
        let done = last_posted.into_iter().chain(self.prior_until).max();
        let month = done.map_or(month_no(self.start_date), |d| {
            (month_no(d) + 1).max(month_no(self.start_date))
        });
        first_day(month)
    }

    /// The share of a month that the asset is in use, 0 to 1.
    fn share(&self, month: i32) -> Decimal {
        let first = month_no(self.start_date);
        match self.proration {
            Proration::Month => {
                let within = (first..first + self.life_months as i32).contains(&month);
                Decimal::from(u8::from(within))
            }
            Proration::Day => {
                let end = self
                    .start_date
                    .checked_add_months(Months::new(self.life_months))
                    .unwrap_or(NaiveDate::MAX);
                let (from, to) = (first_day(month), first_day(month + 1));
                let used = (to.min(end) - from.max(self.start_date)).num_days().max(0);
                Decimal::from(used) / Decimal::from((to - from).num_days())
            }
        }
    }

    /// The first month of the fiscal year that holds `month`.
    fn year_start(&self, month: i32) -> i32 {
        month - (month - (self.year_start_month as i32 - 1)).rem_euclid(12)
    }

    fn rate(&self) -> Decimal {
        self.declining_rate
            .unwrap_or_else(|| Decimal::from(2400) / Decimal::from(self.life_months.max(1)))
            .min(Decimal::ONE_HUNDRED)
    }

    /// The months still to come after `posted` (the month and the amount of each).
    pub fn plan(&self, posted: &[(NaiveDate, Decimal)]) -> Vec<PlannedDepreciation> {
        let mut done: Vec<(i32, Decimal)> = posted.iter().map(|p| (month_no(p.0), p.1)).collect();
        let mut book =
            self.value - self.prior_depreciation - posted.iter().map(|p| p.1).sum::<Decimal>();
        let next = month_no(self.next_month(posted.iter().map(|p| p.0).max()));
        // One month more than the life: that is how far a life that starts within a month reaches.
        let end = month_no(self.start_date) + self.life_months as i32;
        let mut months: Vec<(i32, Decimal)> = (next..=end)
            .map(|m| (m, self.share(m)))
            .filter(|m| !m.1.is_zero())
            .collect();
        if months.is_empty() {
            // The life was made shorter than what is posted: what is left goes in one month.
            months.push((next, Decimal::ONE));
        }
        let mut shares: Decimal = months.iter().map(|m| m.1).sum();
        let last = months.len() - 1;
        let mut out = Vec::new();
        for (i, (month, share)) in months.into_iter().enumerate() {
            let left = book - self.salvage_value;
            if left <= Decimal::ZERO {
                break;
            }
            let amount = if i == last {
                left
            } else {
                let mut amount = left * share / shares;
                if self.method == DepreciationMethod::DecliningBalance {
                    let start = self.year_start(month);
                    let base = self.value
                        - self.prior_depreciation
                        - done
                            .iter()
                            .filter(|d| d.0 < start)
                            .map(|d| d.1)
                            .sum::<Decimal>();
                    amount = amount.max(base * self.rate() * share / Decimal::from(1200));
                }
                amount
                    .round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
                    .min(left)
            };
            shares -= share;
            if amount.is_zero() {
                // Less than half a cent: it is in the months that follow.
                continue;
            }
            book -= amount;
            done.push((month, amount));
            out.push(PlannedDepreciation {
                month_end: month_end(first_day(month)),
                amount,
                book_value: book,
            });
        }
        out
    }

    /// The months still to come when the asset leaves on a day. By the month, the month it leaves
    /// in does not count, unless it stayed to the end; by the day, it counts by its days.
    pub fn plan_until(
        &self,
        posted: &[(NaiveDate, Decimal)],
        until: NaiveDate,
    ) -> Vec<PlannedDepreciation> {
        let mut plan = self.plan(posted);
        plan.retain(|p| first_day(month_no(p.month_end)) <= until);
        let Some(last) = plan.last_mut().filter(|p| p.month_end > until) else {
            return plan;
        };
        let month = month_no(last.month_end);
        let from = first_day(month).max(self.start_date);
        let mut to = self
            .start_date
            .checked_add_months(Months::new(self.life_months))
            .unwrap_or(NaiveDate::MAX)
            .min(first_day(month + 1));
        if to <= from {
            // What was left after a life that is over: spread over the whole month.
            to = first_day(month + 1);
        }
        let used = ((until - from).num_days() + 1).clamp(0, (to - from).num_days());
        let amount = match self.proration {
            Proration::Month => Decimal::ZERO,
            Proration::Day => (last.amount * Decimal::from(used)
                / Decimal::from((to - from).num_days()))
            .round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero),
        };
        last.book_value += last.amount - amount;
        last.amount = amount;
        if amount.is_zero() {
            plan.pop();
        }
        plan
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn terms(value: Decimal, life_months: u32) -> Terms {
        Terms {
            value,
            salvage_value: Decimal::ZERO,
            start_date: d(2026, 1, 1),
            method: DepreciationMethod::StraightLine,
            life_months,
            declining_rate: None,
            proration: Proration::Month,
            prior_depreciation: Decimal::ZERO,
            prior_until: None,
            year_start_month: 1,
        }
    }

    fn sum(plan: &[PlannedDepreciation]) -> Decimal {
        plan.iter().map(|p| p.amount).sum()
    }

    fn of_year(plan: &[PlannedDepreciation], year: i32) -> Decimal {
        plan.iter()
            .filter(|p| p.month_end.year() == year)
            .map(|p| p.amount)
            .sum()
    }

    #[test]
    fn a_straight_line_adds_up_to_the_cent() {
        let t = Terms {
            salvage_value: dec!(100),
            ..terms(dec!(1100), 36)
        };
        let plan = t.plan(&[]);
        assert_eq!(plan.len(), 36);
        assert_eq!(plan[0].month_end, d(2026, 1, 31));
        assert_eq!(plan[1].month_end, d(2026, 2, 28));
        assert_eq!(sum(&plan), dec!(1000));
        assert!(plan
            .iter()
            .all(|p| p.amount == dec!(27.77) || p.amount == dec!(27.78)));
        assert_eq!(plan[35].book_value, dec!(100));
    }

    #[test]
    fn a_month_in_part_counts_by_its_days() {
        let t = Terms {
            start_date: d(2026, 4, 16),
            proration: Proration::Day,
            ..terms(dec!(1200), 12)
        };
        let plan = t.plan(&[]);
        assert_eq!(plan.len(), 13);
        assert_eq!(plan[0].amount, dec!(50));
        assert_eq!(plan[1].amount, dec!(100));
        assert_eq!(plan[12].month_end, d(2027, 4, 30));
        assert_eq!(plan[12].amount, dec!(50));
        // By the month, the first month is a whole one.
        let t = Terms {
            proration: Proration::Month,
            ..t
        };
        let plan = t.plan(&[]);
        assert_eq!((plan.len(), plan[0].amount), (12, dec!(100)));
    }

    #[test]
    fn an_asset_that_leaves_is_depreciated_up_to_that_day() {
        let by_month = terms(dec!(1200), 12);
        let sums = |t: &Terms, until| sum(&t.plan_until(&[], until));
        assert_eq!(sums(&by_month, d(2026, 3, 30)), dec!(200));
        assert_eq!(sums(&by_month, d(2026, 3, 31)), dec!(300));
        assert_eq!(sums(&by_month, d(2026, 1, 10)), dec!(0));
        // Long after its life, all of it.
        assert_eq!(sums(&by_month, d(2030, 1, 10)), dec!(1200));
        let by_day = Terms {
            proration: Proration::Day,
            start_date: d(2026, 4, 16),
            ..by_month
        };
        // 5 of the 15 days of April that it was in use.
        assert_eq!(sums(&by_day, d(2026, 4, 20)).round_dp(0), dec!(17));
        let plan = by_day.plan_until(&[], d(2026, 5, 31));
        assert_eq!((plan.len(), sum(&plan)), (2, dec!(150)));
        assert_eq!(plan[1].book_value, dec!(1050));
        // The last month ends on the 15th: a day after that changes nothing.
        assert_eq!(sums(&by_day, d(2027, 4, 20)), dec!(1200));
    }

    #[test]
    fn a_declining_balance_changes_to_the_straight_line() {
        // 40 percent of 10000, then of 6000; after that 3600 over three years is less than
        // 40 percent of it, and in the fourth year the straight line is more.
        let t = Terms {
            method: DepreciationMethod::DecliningBalance,
            ..terms(dec!(10000), 60)
        };
        let plan = t.plan(&[]);
        assert_eq!(of_year(&plan, 2026).round(), dec!(4000));
        assert_eq!(of_year(&plan, 2027).round(), dec!(2400));
        assert_eq!(of_year(&plan, 2028).round(), dec!(1440));
        assert_eq!(of_year(&plan, 2029).round(), dec!(1080));
        assert_eq!(of_year(&plan, 2030).round(), dec!(1080));
        assert_eq!(sum(&plan), dec!(10000));
    }

    #[test]
    fn the_declining_rate_counts_per_fiscal_year() {
        let t = Terms {
            method: DepreciationMethod::DecliningBalance,
            declining_rate: Some(dec!(30)),
            start_date: d(2026, 1, 1),
            year_start_month: 7,
            ..terms(dec!(12000), 120)
        };
        let plan = t.plan(&[]);
        // 30 percent of 12000 a year, 300 a month until June; then of the 10200 left.
        assert_eq!(plan[5].amount, dec!(300));
        assert_eq!(plan[6].amount, dec!(255));
        assert_eq!(plan[17].amount, dec!(255));
        assert_eq!(plan[18].amount, dec!(178.5));
    }

    #[test]
    fn a_change_spreads_what_is_left() {
        let mut t = terms(dec!(1200), 12);
        let posted: Vec<_> = t
            .plan(&[])
            .into_iter()
            .take(6)
            .map(|p| (p.month_end, p.amount))
            .collect();
        t.life_months = 18;
        let plan = t.plan(&posted);
        assert_eq!((plan.len(), plan[0].amount), (12, dec!(50)));
        assert_eq!(plan[0].month_end, d(2026, 7, 31));
        // A life that has passed already: the rest at once, in the next month.
        t.life_months = 3;
        let plan = t.plan(&posted);
        assert_eq!((plan.len(), plan[0].amount), (1, dec!(600)));
        assert_eq!(plan[0].month_end, d(2026, 7, 31));
        // A salvage value of all that is left: nothing more.
        t.salvage_value = dec!(600);
        assert!(t.plan(&posted).is_empty());
    }

    #[test]
    fn an_asset_taken_over_goes_on_where_the_other_program_stopped() {
        let t = Terms {
            prior_depreciation: dec!(900),
            prior_until: Some(d(2026, 6, 30)),
            ..terms(dec!(1200), 12)
        };
        let plan = t.plan(&[]);
        assert_eq!((plan.len(), plan[0].amount), (6, dec!(50)));
        assert_eq!(plan[0].month_end, d(2026, 7, 31));
    }

    #[test]
    fn posting_month_by_month_follows_the_plan() {
        for proration in [Proration::Month, Proration::Day] {
            for method in [
                DepreciationMethod::StraightLine,
                DepreciationMethod::DecliningBalance,
            ] {
                for (value, life) in [
                    (dec!(0.05), 24),
                    (dec!(0.01), 1),
                    (dec!(999.99), 7),
                    (dec!(12345.67), 60),
                    (dec!(100), 1200),
                ] {
                    let t = Terms {
                        start_date: d(2024, 1, 31),
                        proration,
                        method,
                        year_start_month: 4,
                        ..terms(value, life)
                    };
                    let plan = t.plan(&[]);
                    assert_eq!(sum(&plan), value, "{value} over {life}");
                    assert!(plan.iter().all(|p| p.amount > Decimal::ZERO));
                    let mut posted = Vec::new();
                    while let Some(next) = t.plan(&posted).first().cloned() {
                        assert_eq!(next, plan[posted.len()], "{value} over {life}");
                        posted.push((next.month_end, next.amount));
                    }
                    assert_eq!(posted.len(), plan.len());
                }
            }
        }
    }
}
