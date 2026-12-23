//! Movements that are on two statements of one account (ADR 0139), without a database. Banks
//! deliver the same days as daily and as monthly statements, and in two formats, so the later
//! import has movements that are here already. Each of those is paired with one earlier movement.

use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::FromRow;
use uuid::Uuid;

/// A movement of the statement that is looked at.
#[derive(Debug, Clone, FromRow)]
pub(crate) struct Own {
    pub id: Uuid,
    pub booking_date: NaiveDate,
    pub amount: Decimal,
    pub bank_reference: String,
}

/// A movement on another statement of the account, and how the two statements relate.
#[derive(Debug, Clone, FromRow)]
pub(crate) struct Other {
    pub id: Uuid,
    pub booking_date: NaiveDate,
    pub amount: Decimal,
    pub bank_reference: String,
    /// They have days in common.
    pub overlap: bool,
    /// They are in different formats, which need not give the same reference.
    pub other_format: bool,
    /// One starts on the day and with the balance the other ends with.
    pub consecutive: bool,
}

impl Other {
    fn same_reference(&self, own: &Own) -> bool {
        !own.bank_reference.is_empty() && own.bank_reference == self.bank_reference
    }

    /// Whether it can be the same movement, given that day and amount are the same.
    fn is(&self, own: &Own) -> bool {
        if self.overlap || self.same_reference(own) {
            return true;
        }
        let differs = !own.bank_reference.is_empty() && !self.bank_reference.is_empty();
        !self.consecutive && (self.other_format || !differs)
    }
}

/// Pairs of a movement and the one it repeats. Every other movement is used once, so a third
/// payment of the same amount on a day stays; the same reference goes first.
pub(crate) fn pairs(own: &[Own], others: &[Other]) -> Vec<(Uuid, Uuid)> {
    let mut by_key: HashMap<(NaiveDate, Decimal), Vec<&Other>> = HashMap::new();
    for o in others {
        by_key
            .entry((o.booking_date, o.amount))
            .or_default()
            .push(o);
    }
    let mut used = HashSet::new();
    let mut done = HashSet::new();
    let mut out = Vec::new();
    for fits in [Other::same_reference, Other::is] {
        for l in own {
            if done.contains(&l.id) {
                continue;
            }
            let found = by_key
                .get(&(l.booking_date, l.amount))
                .into_iter()
                .flatten()
                .find(|o| !used.contains(&o.id) && fits(o, l));
            if let Some(o) = found {
                used.insert(o.id);
                done.insert(l.id);
                out.push((l.id, o.id));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn day(n: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2027, 4, n).unwrap()
    }

    fn own(n: u128, reference: &str) -> Own {
        Own {
            id: Uuid::from_u128(n),
            booking_date: day(2),
            amount: dec!(5),
            bank_reference: reference.into(),
        }
    }

    fn other(n: u128, reference: &str) -> Other {
        Other {
            id: Uuid::from_u128(n),
            booking_date: day(2),
            amount: dec!(5.00),
            bank_reference: reference.into(),
            overlap: false,
            other_format: false,
            consecutive: false,
        }
    }

    fn found(own: &[Own], others: &[Other]) -> Vec<(u128, u128)> {
        pairs(own, others)
            .iter()
            .map(|(a, b)| (a.as_u128(), b.as_u128()))
            .collect()
    }

    #[test]
    fn each_earlier_movement_is_repeated_once() {
        let mut others = [other(10, "A"), other(11, "B")];
        for o in &mut others {
            o.overlap = true;
        }
        // The same reference first; the third payment of the day is a new one.
        let own = [own(1, "X"), own(2, "A"), own(3, "Y")];
        assert_eq!(found(&own, &others), [(2, 10), (1, 11)]);
    }

    #[test]
    fn day_and_amount_must_agree() {
        let mut o = other(10, "A");
        o.overlap = true;
        o.booking_date = day(3);
        assert!(found(&[own(1, "A")], &[o.clone()]).is_empty());
        o.booking_date = day(2);
        o.amount = dec!(-5);
        assert!(found(&[own(1, "A")], &[o]).is_empty());
    }

    #[test]
    fn two_statements_after_each_other_repeat_nothing() {
        // Two payments of one amount, one on each of two statements of the same day.
        let mut o = other(10, "");
        o.consecutive = true;
        assert!(found(&[own(1, "")], &[o.clone()]).is_empty());
        o.other_format = true;
        assert!(found(&[own(1, "Y")], &[o]).is_empty());
        // Another reference of the same bank is another payment.
        assert!(found(&[own(1, "Y")], &[other(10, "X")]).is_empty());
        // The same reference is the same payment, and another format can have another one.
        assert_eq!(found(&[own(1, "X")], &[other(10, "X")]), [(1, 10)]);
        let mut o = other(10, "X");
        o.other_format = true;
        assert_eq!(found(&[own(1, "Y")], &[o]), [(1, 10)]);
    }
}
