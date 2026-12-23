//! What a bank movement probably is (ADR 0139), without a database: the open items it pays, or a
//! payment that was registered by hand before. A proposal is certain only when our own payment
//! reference and the exact amount agree; everything else a person looks at.

use std::collections::{BTreeMap, HashMap, HashSet};

use chrono::NaiveDate;
use rust_decimal::{Decimal, RoundingStrategy};
use tradocraft_bankfiles::reference;
use uuid::Uuid;

/// A customer or supplier: `customer` or `supplier`, and the id.
pub(crate) type Partner = (String, Uuid);

/// How many days a payment that was registered by hand can be from the movement.
const DAYS_APART: i64 = 7;
/// The most parts one movement is split in: a journal entry has at most 1000 lines, and one is of
/// the bank.
pub(crate) const MAX_PARTS: usize = 999;
/// How far the rate of a bank can be from ours, in percent, for a payment of everything.
const RATE_MARGIN: Decimal = Decimal::from_parts(5, 0, 0, false, 0);
/// Shorter invoice numbers are found in too many texts.
const SHORTEST_NUMBER: usize = 4;

/// An open item of a customer or supplier. The caller gives them the oldest due first.
#[derive(Debug, Clone)]
pub(crate) struct Item {
    pub line_id: Uuid,
    pub account_id: Uuid,
    pub partner: Partner,
    /// Signed, positive when money is to be received, in the company currency.
    pub residual: Decimal,
    /// The same in the currency of the item, when it is a foreign one.
    pub foreign: Option<(String, Decimal)>,
    /// The normalized payment reference of our own invoice.
    pub reference: Option<String>,
    /// Numbers a payer may mention.
    pub numbers: Vec<String>,
}

impl Item {
    /// What is open in the currency of the bank account.
    fn open(&self, currency: &Currency) -> Option<Decimal> {
        match (&self.foreign, currency) {
            (None, Currency::Company) => Some(self.residual),
            (Some((own, amount)), Currency::Foreign(bank)) if own == bank => Some(*amount),
            _ => None,
        }
    }
}

/// The currency of the bank account.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Currency {
    Company,
    Foreign(String),
}

/// A line on the ledger account of the bank that is on no statement yet.
#[derive(Debug, Clone)]
pub(crate) struct Registered {
    pub ledger_line_id: Uuid,
    pub date: NaiveDate,
    pub amount: Decimal,
    pub partners: Vec<Partner>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Text {
    pub account: String,
    pub reference: String,
    pub communication: String,
}

#[derive(Debug, Clone)]
pub(crate) struct Movement {
    pub date: NaiveDate,
    pub amount: Decimal,
    pub text: Text,
    /// The movements of a batch.
    pub details: Vec<(Decimal, Text)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reason {
    /// Our payment reference.
    Reference,
    /// Our payment reference on every movement of a batch.
    Batch,
    /// A payment registered by hand.
    Registered,
    /// An invoice number in the text.
    InvoiceNumber,
    /// An account the partner used before.
    KnownAccount,
}

impl Reason {
    pub fn as_str(self) -> &'static str {
        match self {
            Reason::Reference => "reference",
            Reason::Batch => "batch",
            Reason::Registered => "registered",
            Reason::InvoiceNumber => "invoice_number",
            Reason::KnownAccount => "known_account",
        }
    }
}

/// What a partner paid or was paid, signed as the movement.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Part {
    pub partner: Partner,
    pub amount: Decimal,
    /// What it settles of items in another currency than that of the account.
    pub foreign: Option<(String, Decimal)>,
    pub line_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Proposal {
    pub certain: bool,
    pub reason: Reason,
    /// Empty for a registered payment.
    pub parts: Vec<Part>,
    pub ledger_line_id: Option<Uuid>,
}

pub(crate) struct Matcher<'a> {
    pub currency: Currency,
    pub items: &'a [Item],
    pub registered: &'a [Registered],
    /// The partners that used an account in movements booked before.
    pub accounts: &'a HashMap<String, Vec<Partner>>,
    /// What one unit of a currency is worth in the company currency, on the day of a movement.
    pub rates: &'a HashMap<(String, NaiveDate), Decimal>,
}

impl Matcher<'_> {
    /// A proposal for each movement, or none. An item and a registered payment are proposed once,
    /// and the certain ones are given out first.
    pub fn propose(&self, movements: &[Movement]) -> Vec<Option<Proposal>> {
        let mut taken = HashSet::new();
        let mut out: Vec<Option<Proposal>> = Vec::with_capacity(movements.len());
        for m in movements {
            let found = self.certain(m, &taken);
            take(&found, &mut taken);
            out.push(found);
        }
        for (m, proposal) in movements.iter().zip(&mut out) {
            if proposal.is_none() {
                *proposal = self.likely(m, &taken);
                take(proposal, &mut taken);
            }
        }
        out
    }

    fn certain(&self, m: &Movement, taken: &HashSet<Uuid>) -> Option<Proposal> {
        let (reason, items) = match self.exactly(m.amount, &m.text, taken) {
            Some(items) => (Reason::Reference, items),
            None => {
                let mut taken = taken.clone();
                let mut all = Vec::new();
                for (amount, text) in &m.details {
                    let items = self.exactly(*amount, text, &taken)?;
                    taken.extend(items.iter().map(|i| i.line_id));
                    all.extend(items);
                }
                if all.is_empty() || self.total(&all) != Some(m.amount) {
                    return None;
                }
                (Reason::Batch, all)
            }
        };
        let parts = self.parts(&items);
        // What cannot be booked as it is would keep all other certain movements from being booked.
        if parts.len() > MAX_PARTS || parts.iter().any(|p| p.amount.is_zero()) {
            return None;
        }
        // The payment may be in the books already, without a match to the invoice.
        let registered = self
            .registered(m, taken)
            .any(|r| parts.iter().any(|p| r.partners.contains(&p.partner)));
        (!registered).then_some(Proposal {
            certain: true,
            reason,
            parts,
            ledger_line_id: None,
        })
    }

    /// The items with the references in a text, when what they leave open is the amount.
    fn exactly(&self, amount: Decimal, text: &Text, taken: &HashSet<Uuid>) -> Option<Vec<&Item>> {
        let items = self.referenced(text, taken);
        (!items.is_empty() && self.total(&items) == Some(amount)).then_some(items)
    }

    fn referenced(&self, text: &Text, taken: &HashSet<Uuid>) -> Vec<&Item> {
        let mut references = reference::find(&text.communication);
        references.push(text.reference.clone());
        references.retain(|r| !r.is_empty());
        self.items
            .iter()
            .filter(|i| !taken.contains(&i.line_id))
            .filter(|i| i.reference.as_ref().is_some_and(|r| references.contains(r)))
            .collect()
    }

    fn total(&self, items: &[&Item]) -> Option<Decimal> {
        items.iter().map(|i| i.open(&self.currency)).sum()
    }

    /// Items grouped by partner and account, each part what they leave open.
    fn parts(&self, items: &[&Item]) -> Vec<Part> {
        let mut groups: BTreeMap<(&Partner, Uuid), Part> = BTreeMap::new();
        for item in items {
            let part = groups
                .entry((&item.partner, item.account_id))
                .or_insert_with(|| Part {
                    partner: item.partner.clone(),
                    amount: Decimal::ZERO,
                    foreign: None,
                    line_ids: Vec::new(),
                });
            part.amount += item.open(&self.currency).unwrap_or_default();
            part.line_ids.push(item.line_id);
        }
        groups.into_values().collect()
    }

    fn registered<'a>(
        &'a self,
        m: &'a Movement,
        taken: &'a HashSet<Uuid>,
    ) -> impl Iterator<Item = &'a Registered> {
        self.registered.iter().filter(|r| {
            r.amount == m.amount
                && !taken.contains(&r.ledger_line_id)
                && (r.date - m.date).num_days().abs() <= DAYS_APART
        })
    }

    fn likely(&self, m: &Movement, taken: &HashSet<Uuid>) -> Option<Proposal> {
        if let Some(r) = self
            .registered(m, taken)
            .min_by_key(|r| (r.date - m.date).num_days().abs())
        {
            return Some(Proposal {
                certain: false,
                reason: Reason::Registered,
                parts: Vec::new(),
                ledger_line_id: Some(r.ledger_line_id),
            });
        }
        let one = |reason, items: Vec<&Item>| {
            self.of_one_partner(m, &items).map(|part| Proposal {
                certain: false,
                reason,
                parts: vec![part],
                ledger_line_id: None,
            })
        };
        one(Reason::Reference, self.referenced(&m.text, taken))
            .or_else(|| {
                let items = self
                    .items
                    .iter()
                    .filter(|i| !taken.contains(&i.line_id))
                    .filter(|i| i.numbers.iter().any(|n| mentions(&m.text.communication, n)))
                    .collect();
                one(Reason::InvoiceNumber, items)
            })
            .or_else(|| one(Reason::KnownAccount, self.of_account(m, taken)?))
    }

    /// The whole movement for the items, when they are of one partner and account and leave
    /// something open in its direction. The amounts can differ: a person decides what that is.
    fn of_one_partner(&self, m: &Movement, items: &[&Item]) -> Option<Part> {
        let amount = m.amount;
        let first = items.first()?;
        let same = items
            .iter()
            .all(|i| (&i.partner, i.account_id) == (&first.partner, first.account_id));
        let residual: Decimal = items.iter().map(|i| i.residual).sum();
        if !same || residual.is_zero() || (residual > Decimal::ZERO) != (amount > Decimal::ZERO) {
            return None;
        }
        // Items in another currency are settled in it, at the rate the bank used.
        let foreign = match (&first.foreign, &self.currency) {
            (Some((currency, _)), Currency::Company) => {
                let own = items.iter().map(|i| match &i.foreign {
                    Some((c, value)) if c == currency => Some(*value),
                    _ => None,
                });
                let total: Decimal = own.sum::<Option<_>>()?;
                if total.is_zero() || (total > Decimal::ZERO) != (amount > Decimal::ZERO) {
                    return None;
                }
                let value = self.settled((currency.clone(), m.date), amount, total, residual)?;
                Some((currency.clone(), value))
            }
            _ => {
                self.total(items)?;
                None
            }
        };
        Some(Part {
            partner: first.partner.clone(),
            amount,
            foreign,
            line_ids: items.iter().map(|i| i.line_id).collect(),
        })
    }

    /// What `amount` settles of `total` in another currency, which is `residual` in the books:
    /// everything when that is about its worth, else what the amount is worth. Without a rate of
    /// the day the one in the books tells the two apart.
    fn settled(
        &self,
        currency: (String, NaiveDate),
        amount: Decimal,
        total: Decimal,
        residual: Decimal,
    ) -> Option<Decimal> {
        let rate = match self.rates.get(&currency) {
            Some(rate) => *rate,
            None => residual / total,
        };
        let worth = total * rate;
        if (amount - worth).abs() * Decimal::ONE_HUNDRED <= worth.abs() * RATE_MARGIN {
            return Some(total);
        }
        let value = (amount.checked_div(rate)?)
            .round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero);
        (!value.is_zero()).then_some(value)
    }

    /// The item of the partner who used the account before that has the amount, or everything the
    /// partner has open when that is the amount.
    fn of_account(&self, m: &Movement, taken: &HashSet<Uuid>) -> Option<Vec<&Item>> {
        let [partner] = &self.accounts.get(&m.text.account)?[..] else {
            return None;
        };
        let items: Vec<&Item> = self
            .items
            .iter()
            .filter(|i| i.partner == *partner && !taken.contains(&i.line_id))
            .collect();
        if let Some(item) = items
            .iter()
            .find(|i| i.open(&self.currency) == Some(m.amount))
        {
            return Some(vec![*item]);
        }
        (self.total(&items) == Some(m.amount)).then_some(items)
    }
}

fn take(proposal: &Option<Proposal>, taken: &mut HashSet<Uuid>) {
    if let Some(p) = proposal {
        taken.extend(p.parts.iter().flat_map(|part| &part.line_ids));
        taken.extend(p.ledger_line_id);
    }
}

/// Whether a text has the number as a word of its own, whatever separators either uses:
/// `inv 2027/000012` mentions `INV-2027-000012`, and `INV-2027-0000123` does not.
fn mentions(text: &str, number: &str) -> bool {
    let number: Vec<char> = squeeze(number).map(|(_, c)| c).collect();
    if number.len() < SHORTEST_NUMBER || !number.iter().any(char::is_ascii_digit) {
        return false;
    }
    let words: Vec<char> = text.chars().collect();
    let text: Vec<(usize, char)> = squeeze(text).collect();
    let word = |i: Option<usize>| {
        i.and_then(|i| words.get(i))
            .is_some_and(|c| c.is_alphanumeric())
    };
    text.windows(number.len()).any(|w| {
        w.iter().map(|(_, c)| c).eq(&number)
            && !word(w[0].0.checked_sub(1))
            && !word(Some(w[w.len() - 1].0 + 1))
    })
}

/// The letters and digits in capitals, with their place in the text.
fn squeeze(text: &str) -> impl Iterator<Item = (usize, char)> + '_ {
    text.chars()
        .enumerate()
        .filter(|(_, c)| c.is_alphanumeric())
        .map(|(i, c)| (i, c.to_ascii_uppercase()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn customer(n: u128) -> Partner {
        ("customer".into(), id(n))
    }

    fn day(n: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2027, 4, n).unwrap()
    }

    const FIRST: &str = "090933755493";
    const SECOND: &str = "RF18539007547034";

    fn item(n: u128, partner: Partner, residual: Decimal, reference: Option<&str>) -> Item {
        Item {
            line_id: id(n),
            account_id: id(900),
            partner,
            residual,
            foreign: None,
            reference: reference.map(str::to_owned),
            numbers: vec![format!("INV-2027-{n:06}")],
        }
    }

    fn movement(amount: Decimal, reference: &str, communication: &str) -> Movement {
        Movement {
            date: day(10),
            amount,
            text: Text {
                account: "BE67201702625236".into(),
                reference: reference.into(),
                communication: communication.into(),
            },
            details: vec![],
        }
    }

    fn propose(
        items: &[Item],
        registered: &[Registered],
        accounts: &HashMap<String, Vec<Partner>>,
        movements: &[Movement],
    ) -> Vec<Option<Proposal>> {
        Matcher {
            currency: Currency::Company,
            items,
            registered,
            accounts,
            rates: &HashMap::new(),
        }
        .propose(movements)
    }

    fn one(items: &[Item], m: Movement) -> Option<Proposal> {
        propose(items, &[], &HashMap::new(), &[m]).remove(0)
    }

    #[test]
    fn our_reference_and_the_exact_amount_are_certain() {
        let items = [
            item(1, customer(1), dec!(121), Some(FIRST)),
            item(2, customer(2), dec!(50), Some(SECOND)),
        ];
        for m in [
            movement(dec!(121), FIRST, ""),
            movement(dec!(121), "", "paid +++090/9337/55493+++ thanks"),
        ] {
            let p = one(&items, m).unwrap();
            assert!(p.certain);
            assert_eq!(p.reason, Reason::Reference);
            assert_eq!(p.parts[0].line_ids, [id(1)]);
        }
        // Two invoices of two partners in one transfer.
        let p = one(&items, movement(dec!(171), FIRST, SECOND)).unwrap();
        assert!(p.certain);
        assert_eq!(p.parts.len(), 2);
        // Another amount is a part payment, or a difference to explain.
        let p = one(&items, movement(dec!(100), FIRST, "")).unwrap();
        assert!(!p.certain);
        assert_eq!(
            (p.parts[0].amount, p.reason),
            (dec!(100), Reason::Reference)
        );
        // Money paid does not settle what is to be received.
        assert_eq!(one(&items, movement(dec!(-121), FIRST, "")), None);
        assert_eq!(one(&items, movement(dec!(121), "", "thanks")), None);
    }

    #[test]
    fn an_item_is_proposed_once_and_the_certain_movement_gets_it() {
        let items = [item(1, customer(1), dec!(121), Some(FIRST))];
        let found = propose(
            &items,
            &[],
            &HashMap::new(),
            &[
                movement(dec!(121), "", "INV-2027-000001"),
                movement(dec!(121), FIRST, ""),
                movement(dec!(121), FIRST, ""),
            ],
        );
        assert_eq!(found[0], None);
        assert!(found[1].as_ref().unwrap().certain);
        assert_eq!(found[2], None);
    }

    #[test]
    fn a_batch_is_certain_when_each_of_its_movements_is() {
        let items = [
            item(1, customer(1), dec!(100), Some(FIRST)),
            item(2, customer(2), dec!(200), Some(SECOND)),
        ];
        let text = |reference: &str| Text {
            reference: reference.into(),
            ..Text::default()
        };
        let mut batch = movement(dec!(300), "", "");
        batch.details = vec![(dec!(100), text(FIRST)), (dec!(200), text(SECOND))];
        let p = one(&items, batch.clone()).unwrap();
        assert_eq!(
            (p.certain, p.reason, p.parts.len()),
            (true, Reason::Batch, 2)
        );
        // The same reference twice, and one that is not known.
        // A transaction of which the amount is not known is not matched.
        let mut unknown = batch.clone();
        unknown.details.push((dec!(0), text("")));
        assert!(!one(&items, unknown).is_some_and(|p| p.certain));
        batch.details[1] = (dec!(200), text(FIRST));
        assert_eq!(one(&items, batch.clone()), None);
        batch.details[1] = (dec!(200), text(""));
        assert_eq!(one(&items, batch), None);
    }

    #[test]
    fn a_batch_that_cannot_be_booked_as_it_is_is_not_certain() {
        let batch = |items: &[Item]| {
            let mut m = movement(items.iter().map(|i| i.residual).sum(), "", "");
            m.details = items
                .iter()
                .map(|i| {
                    let text = Text {
                        reference: i.reference.clone().unwrap(),
                        ..Text::default()
                    };
                    (i.residual, text)
                })
                .collect();
            m
        };
        let customers = |n: usize| -> Vec<Item> {
            (1..=n as u128)
                .map(|i| item(i, customer(i), dec!(1), Some(&format!("R{i}"))))
                .collect()
        };
        for (n, certain) in [(600, true), (MAX_PARTS, true), (MAX_PARTS + 1, false)] {
            let items = customers(n);
            let p = one(&items, batch(&items));
            assert_eq!(p.is_some_and(|p| p.certain), certain, "{n}");
        }
        // An invoice and a credit note of the same amount leave a part of nothing.
        let mut items = customers(2);
        items.push(item(3, customer(2), dec!(-1), Some("R3")));
        assert_eq!(one(&items, batch(&items)), None);
    }

    #[test]
    fn a_payment_registered_by_hand_is_not_booked_again() {
        let items = [item(1, customer(1), dec!(121), Some(FIRST))];
        let registered = |date, partner| {
            [Registered {
                ledger_line_id: id(70),
                date,
                amount: dec!(121),
                partners: vec![customer(partner)],
            }]
        };
        let with = |r: &[Registered]| {
            propose(
                &items,
                r,
                &HashMap::new(),
                &[movement(dec!(121), FIRST, "")],
            )
            .remove(0)
            .unwrap()
        };
        let p = with(&registered(day(8), 1));
        assert_eq!((p.certain, p.ledger_line_id), (false, Some(id(70))));
        // A payment of somebody else, or of long ago, does not get in the way.
        assert!(with(&registered(day(8), 2)).certain);
        assert!(with(&registered(day(2), 1)).certain);
    }

    #[test]
    fn numbers_and_known_accounts_are_only_likely() {
        let items = [
            item(1, customer(1), dec!(100), None),
            item(2, customer(1), dec!(40), None),
            item(3, customer(1), dec!(-10), None),
        ];
        let p = one(
            &items,
            movement(dec!(140), "", "inv 2027/000001 and INV2027000002"),
        )
        .unwrap();
        assert_eq!((p.certain, p.reason), (false, Reason::InvoiceNumber));
        assert_eq!(p.parts[0].line_ids, [id(1), id(2)]);

        let accounts = HashMap::from([("BE67201702625236".to_string(), vec![customer(1)])]);
        let known =
            |amount| propose(&items, &[], &accounts, &[movement(amount, "", "x")]).remove(0);
        let p = known(dec!(40)).unwrap();
        assert_eq!(
            (p.reason, &p.parts[0].line_ids[..]),
            (Reason::KnownAccount, &[id(2)][..])
        );
        // Everything, less the credit note.
        assert_eq!(known(dec!(130)).unwrap().parts[0].line_ids.len(), 3);
        assert_eq!(known(dec!(99)), None);
        // An account two partners used says nothing.
        let shared = HashMap::from([(
            "BE67201702625236".to_string(),
            vec![customer(1), customer(2)],
        )]);
        let m = movement(dec!(40), "", "x");
        assert_eq!(propose(&items, &[], &shared, &[m]).remove(0), None);
    }

    #[test]
    fn a_foreign_item_is_settled_in_its_own_currency() {
        let mut dollars = item(1, customer(1), dec!(90), Some(FIRST));
        dollars.foreign = Some(("USD".into(), dec!(100)));
        let p = one(&[dollars.clone()], movement(dec!(92.5), FIRST, "")).unwrap();
        assert!(!p.certain);
        assert_eq!(p.parts[0].foreign, Some(("USD".into(), dec!(100))));
        // A part payment settles what it is worth, at the rate of the day or that of the books.
        let part = |rates: &HashMap<(String, NaiveDate), Decimal>, amount| {
            Matcher {
                currency: Currency::Company,
                items: &[dollars.clone()],
                registered: &[],
                accounts: &HashMap::new(),
                rates,
            }
            .propose(&[movement(amount, FIRST, "")])
            .remove(0)
            .unwrap()
            .parts
            .remove(0)
        };
        let books = HashMap::new();
        let today = HashMap::from([(
            ("USD".to_string(), movement(dec!(1), "", "").date),
            dec!(0.80),
        )]);
        let usd = |value| Some(("USD".to_string(), value));
        assert_eq!(part(&books, dec!(45)).foreign, usd(dec!(50)));
        assert_eq!(part(&today, dec!(40)).foreign, usd(dec!(50)));
        assert_eq!(part(&today, dec!(78)).foreign, usd(dec!(100)));
        // On an account in dollars the amounts are compared in dollars.
        let accounts = HashMap::new();
        let matcher = Matcher {
            currency: Currency::Foreign("USD".into()),
            items: &[dollars],
            registered: &[],
            accounts: &accounts,
            rates: &HashMap::new(),
        };
        let p = matcher.propose(&[movement(dec!(100), FIRST, "")]).remove(0);
        assert!(p.unwrap().certain);
    }

    #[test]
    fn a_number_is_a_word_of_its_own() {
        for text in ["INV-2027-12", "fact. inv 2027 12.", "(inv2027/12)"] {
            assert!(mentions(text, "INV-2027-12"), "{text}");
        }
        for text in ["INV-2027-123", "XINV-2027-12", "", "é"] {
            assert!(!mentions(text, "INV-2027-12"), "{text}");
        }
        assert!(!mentions("invoice 12", "12"));
        assert!(!mentions("your bill", "BILL"));
    }

    #[test]
    fn an_empty_reference_refers_to_nothing() {
        let open = item(1, ("customer".into(), id(1)), dec!(100), Some(""));
        let found = propose(
            &[open],
            &[],
            &HashMap::new(),
            &[movement(dec!(100), "", "")],
        );
        assert!(found[0].is_none());
    }
}
