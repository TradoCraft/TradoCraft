//! Movements that are on two statements of one account (ADR 0139), without a database. Banks
//! deliver the same days as daily and as monthly statements, and in two formats, so the later
//! import has movements that are here already. Each of those is paired with one earlier movement; when
//! it cannot be said which ones they are, a person decides.

use std::collections::HashMap;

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
    /// The account of the other party.
    pub account: String,
    /// Who paid or was paid and why, as the statement says it; empty when it does not.
    pub text: String,
}

/// A movement on another statement of the account, and how the two statements relate.
#[derive(Debug, Clone, FromRow)]
pub(crate) struct Other {
    pub id: Uuid,
    pub booking_date: NaiveDate,
    pub amount: Decimal,
    pub bank_reference: String,
    pub account: String,
    pub text: String,
    /// They have days in common.
    pub overlap: bool,
    /// They are in different formats, which need not give the same reference.
    pub other_format: bool,
    /// One starts on the day and with the balance the other ends with.
    pub consecutive: bool,
    /// They have the same days and balances.
    pub twin: bool,
}

impl Other {
    fn same_reference(&self, own: &Own) -> bool {
        !own.bank_reference.is_empty() && own.bank_reference == self.bank_reference
    }

    fn differs(&self, own: &Own) -> bool {
        !own.bank_reference.is_empty()
            && !self.bank_reference.is_empty()
            && own.bank_reference != self.bank_reference
    }

    /// Whether the statements allow it to be the same movement, when day and amount are the same.
    fn fits(&self, own: &Own) -> bool {
        self.overlap
            || self.same_reference(own)
            || (self.twin && self.other_format)
            || (!self.consecutive && (self.other_format || !self.differs(own)))
    }

    /// The same movement, unless it was paid by or to somebody else.
    fn is(&self, own: &Own) -> bool {
        let other_party =
            !own.account.is_empty() && !self.account.is_empty() && own.account != self.account;
        self.fits(own) && (!other_party || self.same_reference(own))
    }

    /// The same, when who paid and why are the same too.
    fn is_by_text(&self, own: &Own) -> bool {
        self.is(own) && !own.text.is_empty() && own.text == self.text
    }

    /// It can be the same, as far as anything says.
    fn may_be(&self, own: &Own) -> bool {
        self.fits(own) || (self.twin && !self.differs(own))
    }
}

/// Movements with the one they repeat, by id.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Pairs {
    pub same: Vec<(Uuid, Uuid)>,
    /// There are more of them than earlier ones, or nothing tells: one of these can be a new
    /// payment. The other movement is one it can be.
    pub maybe: Vec<(Uuid, Uuid)>,
}

/// Pairs movements with earlier ones of the same day and amount, each of which is used once: first
/// by the reference of the bank, then by who paid and why. Of what is left everything is a
/// repetition when there are as many earlier ones, and otherwise nobody knows which are.
pub(crate) fn pairs(own: &[Own], others: &[Other]) -> Pairs {
    type Key = (NaiveDate, Decimal);
    let mut groups: HashMap<Key, (Vec<&Own>, Vec<&Other>)> = HashMap::new();
    let mut keys = Vec::new();
    for l in own {
        let key = (l.booking_date, l.amount);
        groups.entry(key).or_insert_with(|| {
            keys.push(key);
            Default::default()
        });
        groups.entry(key).or_default().0.push(l);
    }
    for o in others {
        if let Some(group) = groups.get_mut(&(o.booking_date, o.amount)) {
            group.1.push(o);
        }
    }
    let mut out = Pairs::default();
    for (mut own, mut others) in keys.iter().filter_map(|k| groups.remove(k)) {
        for fits in [Other::same_reference, Other::is_by_text] {
            out.same.extend(take(&mut own, &mut others, fits));
        }
        let before = (own.clone(), others.clone());
        let rest = take(&mut own, &mut others, Other::is);
        if !own.iter().any(|l| before.1.iter().any(|o| o.is(l))) {
            out.same.extend(rest);
        } else {
            (own, others) = before;
        }
        for l in own {
            if let Some(o) = others.iter().find(|o| o.may_be(l)) {
                out.maybe.push((l.id, o.id));
            }
        }
    }
    out
}

/// Takes the pairs that fit out of both lists.
fn take(
    own: &mut Vec<&Own>,
    others: &mut Vec<&Other>,
    fits: fn(&Other, &Own) -> bool,
) -> Vec<(Uuid, Uuid)> {
    let mut found = Vec::new();
    own.retain(|l| match others.iter().position(|o| fits(o, l)) {
        Some(i) => {
            found.push((l.id, others.remove(i).id));
            false
        }
        None => true,
    });
    found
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
            account: String::new(),
            text: String::new(),
        }
    }

    fn other(n: u128, reference: &str) -> Other {
        Other {
            id: Uuid::from_u128(n),
            booking_date: day(2),
            amount: dec!(5.00),
            bank_reference: reference.into(),
            account: String::new(),
            text: String::new(),
            overlap: false,
            other_format: false,
            consecutive: false,
            twin: false,
        }
    }

    fn numbers(pairs: &[(Uuid, Uuid)]) -> Vec<(u128, u128)> {
        pairs
            .iter()
            .map(|(a, b)| (a.as_u128(), b.as_u128()))
            .collect()
    }

    fn found(own: &[Own], others: &[Other]) -> Vec<(u128, u128)> {
        let pairs = pairs(own, others);
        assert_eq!(pairs.maybe, []);
        numbers(&pairs.same)
    }

    fn overlapping(n: u128, reference: &str) -> Other {
        Other {
            overlap: true,
            ..other(n, reference)
        }
    }

    #[test]
    fn each_earlier_movement_is_repeated_once() {
        let others = [overlapping(10, "A"), overlapping(11, "B")];
        // The same reference first.
        assert_eq!(
            found(&[own(1, "X"), own(2, "A")], &others),
            [(2, 10), (1, 11)]
        );
    }

    #[test]
    fn a_person_says_which_of_too_many_is_new() {
        let others = [overlapping(10, "A"), overlapping(11, "B")];
        let three = [own(1, "X"), own(2, "A"), own(3, "Y")];
        let p = pairs(&three, &others);
        assert_eq!(numbers(&p.same), [(2, 10)]);
        assert_eq!(numbers(&p.maybe), [(1, 11), (3, 11)]);
        // Who paid can tell.
        let mut others = others;
        others[1].text = "Alpha".into();
        let mut three = three;
        three[2].text = "Alpha".into();
        assert_eq!(found(&three, &others), [(2, 10), (3, 11)]);
    }

    #[test]
    fn a_payment_of_somebody_else_is_asked_about() {
        let mut o = overlapping(10, "A");
        o.account = "BE1".into();
        let mut l = own(1, "X");
        l.account = "BE2".into();
        let p = pairs(&[l.clone()], &[o.clone()]);
        assert_eq!((p.same.len(), numbers(&p.maybe)), (0, vec![(1, 10)]));
        l.bank_reference = "A".into();
        assert_eq!(found(&[l], &[o]), [(1, 10)]);
    }

    #[test]
    fn statements_that_are_alike() {
        // As a day on which as much is paid as received.
        let alike = |other_format, reference| Other {
            twin: true,
            consecutive: true,
            other_format,
            ..other(10, reference)
        };
        assert_eq!(found(&[own(1, "Y")], &[alike(true, "X")]), [(1, 10)]);
        assert!(found(&[own(1, "Y")], &[alike(false, "X")]).is_empty());
        let p = pairs(&[own(1, "")], &[alike(false, "")]);
        assert_eq!((p.same.len(), numbers(&p.maybe)), (0, vec![(1, 10)]));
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
