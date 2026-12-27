//! Files for Intervat, the Belgian VAT portal (ADR 0153): the periodic VAT return, and what the
//! files of the two listings share with it. TradoCraft writes the file; the user uploads it.

use std::io;

use axum::extract::{Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use chrono::{Datelike, NaiveDate};
use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event};
use quick_xml::Writer;
use rust_decimal::Decimal;
use serde::Deserialize;
use sqlx::{FromRow, PgConnection};
use tradocraft_core::translations::{document_labels, Catalogue};
use tradocraft_core::vat::{self, Parsed, Verdict};
use tradocraft_core::{exchange_rates, AppError, AppResult, AppState, CurrentUser, Permission};
use utoipa::IntoParams;
use uuid::Uuid;

use crate::belgian_vat::{is_month_or_quarter, make, require_belgian, BelgianVatGrid};
use crate::statements::{report_language, snapshot};

type ErrorBody = tradocraft_core::error::ErrorBody;

const COMMON: &str = "http://www.minfin.fgov.be/InputCommon";
const VAT: &str = "http://www.minfin.fgov.be/VATConsignment";
/// Characters in a telephone number.
const MAX_PHONE: usize = 20;

#[derive(Debug, Deserialize, IntoParams)]
pub struct IntervatVatParams {
    /// Default: the fiscal year that holds today.
    pub fiscal_year_id: Option<Uuid>,
    /// First period number (default 1).
    pub from_period: Option<i32>,
    /// Last period number (default: the last of the year).
    pub to_period: Option<i32>,
    /// Asks to pay out the VAT that comes back.
    pub refund: Option<bool>,
    /// Says that there is nobody to put on the yearly client listing.
    pub no_client_listing: Option<bool>,
    /// The reference Intervat gave the return that this one replaces.
    pub replaces: Option<String>,
    /// The language of what is wrong; default: that of the company.
    pub language: Option<String>,
}

/// The company that files, as Intervat wants it.
#[derive(Debug, FromRow)]
pub struct Declarant {
    pub vat_number: String,
    name: String,
    street: String,
    postal_code: String,
    city: String,
    country_code: String,
    email: Option<String>,
    phone: Option<String>,
}

impl Declarant {
    /// A Belgian company of which nothing more is known.
    pub fn named(vat_number: &str, name: &str) -> Self {
        Self {
            vat_number: vat_number.into(),
            name: name.into(),
            street: String::new(),
            postal_code: String::new(),
            city: String::new(),
            country_code: "BE".into(),
            email: None,
            phone: None,
        }
    }
}

/// The texts of what is wrong, in the language of the reader.
pub struct Texts(pub Catalogue);

impl Texts {
    pub async fn load(
        conn: &mut PgConnection,
        company_id: Uuid,
        language: Option<&str>,
    ) -> AppResult<Self> {
        let language = report_language(&mut *conn, company_id, language).await?;
        Ok(Self(document_labels(conn, company_id, &language).await?))
    }

    /// Why no file can be made.
    pub fn refuse(&self, key: &str, detail: &str) -> AppError {
        AppError::Validation(self.0.get(key).replace("{}", detail))
    }
}

/// A Belgian VAT number as the ten digits Intervat takes; `None` when it cannot be right.
pub fn belgian_digits(raw: &str) -> Option<String> {
    let Parsed::Eu(mut v) = vat::parse(raw, Some("BE")) else {
        return None;
    };
    if v.prefix != "BE" || !matches!(vat::validate(&v), Verdict::Valid | Verdict::FormatOk) {
        return None;
    }
    if v.number.len() == 9 {
        v.number.insert(0, '0');
    }
    Some(v.number)
}

/// The company, when it can file: in Belgium, with books in euro and a VAT number that is right.
pub async fn declarant(
    conn: &mut PgConnection,
    company_id: Uuid,
    texts: &Texts,
) -> AppResult<Declarant> {
    require_belgian(&mut *conn, company_id).await?;
    if exchange_rates::company_currency(&mut *conn, company_id).await? != "EUR" {
        return Err(texts.refuse("intervat.currency", ""));
    }
    let mut d: Declarant = sqlx::query_as(
        "SELECT COALESCE(vat_number, '') AS vat_number, COALESCE(NULLIF(legal_name, ''), name) AS name,
                street, postal_code, city, country_code::text AS country_code, email, phone
           FROM core.companies WHERE id = $1",
    )
    .bind(company_id)
    .fetch_one(conn)
    .await?;
    d.vat_number =
        belgian_digits(&d.vat_number).ok_or_else(|| texts.refuse("intervat.own_number", ""))?;
    Ok(d)
}

/// The reference of an earlier filing: digits, ten digits and six digits, with hyphens.
pub fn reference<'a>(raw: Option<&'a str>, texts: &Texts) -> AppResult<Option<&'a str>> {
    let Some(r) = raw.map(str::trim).filter(|r| !r.is_empty()) else {
        return Ok(None);
    };
    let digits = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    let parts: Vec<&str> = r.split('-').collect();
    let right = parts.len() == 3
        && parts.iter().all(|p| digits(p))
        && parts[1].len() == 10
        && parts[2].len() == 6;
    if right {
        Ok(Some(r))
    } else {
        Err(texts.refuse("intervat.reference", r))
    }
}

/// The month or the quarter of a filing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilingPeriod {
    Month(i32, u32),
    Quarter(i32, u32),
}

impl FilingPeriod {
    /// `None` when the days are not one calendar month or quarter.
    pub fn of(from: NaiveDate, to: NaiveDate) -> Option<Self> {
        is_month_or_quarter(from, to).then(|| {
            if from.month() == to.month() {
                Self::Month(from.year(), from.month())
            } else {
                Self::Quarter(from.year(), from.month0() / 3 + 1)
            }
        })
    }

    /// `2027-03` or `2027-Q1`.
    pub fn code(self) -> String {
        match self {
            Self::Month(y, m) => format!("{y}-{m:02}"),
            Self::Quarter(y, q) => format!("{y}-Q{q}"),
        }
    }
}

pub type Written = io::Result<()>;

/// Writes the elements of a file. Those of the filing itself have the prefix `ns2`; the ones all
/// filings share have none.
pub struct Xml(Writer<Vec<u8>>);

impl Xml {
    /// A whole file. `attributes` are those of the root element.
    pub fn file(
        root: &str,
        namespace: &str,
        attributes: &[(&str, String)],
        content: impl FnOnce(&mut Self) -> Written,
    ) -> anyhow::Result<Vec<u8>> {
        let mut x = Self(Writer::new_with_indent(Vec::new(), b' ', 2));
        x.0.write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))?;
        let mut all = vec![
            ("xmlns", COMMON.to_string()),
            ("xmlns:ns2", namespace.to_string()),
        ];
        all.extend(attributes.iter().cloned());
        x.group_with(root, &all, content)?;
        Ok(x.0.into_inner())
    }

    pub fn group(&mut self, name: &str, content: impl FnOnce(&mut Self) -> Written) -> Written {
        self.group_with(name, &[], content)
    }

    pub fn group_with(
        &mut self,
        name: &str,
        attributes: &[(&str, String)],
        content: impl FnOnce(&mut Self) -> Written,
    ) -> Written {
        self.0
            .write_event(Event::Start(Self::start(name, attributes)))?;
        content(self)?;
        self.0.write_event(Event::End(BytesEnd::new(name)))
    }

    fn start<'a>(name: &'a str, attributes: &[(&str, String)]) -> BytesStart<'a> {
        let mut start = BytesStart::new(name);
        start.extend_attributes(attributes.iter().map(|(k, v)| (*k, v.as_str())));
        start
    }

    /// An element with text; nothing when there is none.
    pub fn text(&mut self, name: &str, value: &str) -> Written {
        self.text_with(name, &[], value)
    }

    pub fn text_with(&mut self, name: &str, attributes: &[(&str, String)], value: &str) -> Written {
        // Line breaks and characters XML does not know have no place in a name or address.
        let value: String = value
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .filter(|c| !matches!(c, '\u{fffe}' | '\u{ffff}'))
            .collect();
        let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
        if value.is_empty() {
            return Ok(());
        }
        self.0
            .write_event(Event::Start(Self::start(name, attributes)))?;
        self.0.write_event(Event::Text(BytesText::new(&value)))?;
        self.0.write_event(Event::End(BytesEnd::new(name)))
    }

    pub fn declarant(&mut self, d: &Declarant) -> Written {
        let email = d.email.as_deref().map(str::trim).filter(|e| {
            e.split_once('@').is_some_and(|(name, host)| {
                !name.is_empty()
                    && !host.contains('@')
                    && host
                        .split_once('.')
                        .is_some_and(|(a, b)| !a.is_empty() && !b.is_empty())
            })
        });
        // The (0) in +32 (0)9 is not dialled from abroad.
        let phone = d.phone.as_deref().unwrap_or_default().replace("(0)", "");
        let phone: String = phone.chars().filter(char::is_ascii_digit).collect();
        self.group("ns2:Declarant", |x| {
            x.text("VATNumber", &d.vat_number)?;
            x.text("Name", &d.name)?;
            x.text("Street", &d.street)?;
            x.text("PostCode", &d.postal_code)?;
            x.text("City", &d.city)?;
            x.text("CountryCode", &d.country_code)?;
            x.text("EmailAddress", email.unwrap_or_default())?;
            // Without a number that fits there is none: it can be left out.
            if phone.len() <= MAX_PHONE {
                x.text("Phone", &phone)?;
            }
            Ok(())
        })
    }

    pub fn period(&mut self, name: &str, period: FilingPeriod) -> Written {
        self.group(name, |x| {
            let year = match period {
                FilingPeriod::Month(y, m) => {
                    x.text("ns2:Month", &m.to_string())?;
                    y
                }
                FilingPeriod::Quarter(y, q) => {
                    x.text("ns2:Quarter", &q.to_string())?;
                    y
                }
            };
            x.text("ns2:Year", &year.to_string())
        })
    }
}

/// Two decimals and a point.
pub fn money(amount: Decimal) -> String {
    format!("{:.2}", amount.round_dp(2))
}

/// The file as a download.
pub fn response(name: &str, bytes: Vec<u8>) -> Response {
    let headers = [
        (header::CONTENT_TYPE, "application/xml".to_string()),
        (
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{name}.xml\""),
        ),
        (header::CACHE_CONTROL, "private, no-store".to_string()),
    ];
    (headers, bytes).into_response()
}

struct VatFile<'a> {
    declarant: &'a Declarant,
    period: FilingPeriod,
    grids: &'a [BelgianVatGrid],
    refund: bool,
    no_client_listing: bool,
    replaces: Option<&'a str>,
}

fn vat_return(f: &VatFile) -> anyhow::Result<Vec<u8>> {
    let yes = |b: bool| if b { "YES" } else { "NO" }.to_string();
    // In the order of the form.
    let mut grids: Vec<(&str, Decimal)> = f
        .grids
        .iter()
        .map(|g| (g.grid.as_str(), g.amount))
        .collect();
    grids.sort_unstable();
    // The file needs one amount at least: without any, nothing is owed.
    if grids.is_empty() {
        grids.push(("71", Decimal::ZERO));
    }
    Xml::file(
        "ns2:VATConsignment",
        VAT,
        &[("VATDeclarationsNbr", "1".into())],
        |x| {
            let number = [("SequenceNumber", "1".to_string())];
            x.group_with("ns2:VATDeclaration", &number, |x| {
                x.text("ns2:ReplacedVATDeclaration", f.replaces.unwrap_or_default())?;
                x.declarant(f.declarant)?;
                x.period("ns2:Period", f.period)?;
                x.group("ns2:Data", |x| {
                    for (grid, amount) in grids {
                        let grid = [("GridNumber", grid.to_string())];
                        x.text_with("ns2:Amount", &grid, &money(amount))?;
                    }
                    Ok(())
                })?;
                x.text("ns2:ClientListingNihil", &yes(f.no_client_listing))?;
                let ask = [("Restitution", yes(f.refund)), ("Payment", yes(false))];
                x.0.write_event(Event::Empty(Xml::start("ns2:Ask", &ask)))
            })
        },
    )
}

/// The Belgian VAT return as the XML file that Intervat takes.
#[utoipa::path(get, path = "/accounting/reports/belgian-vat-return/intervat", tag = "accounting", params(IntervatVatParams),
    responses((status = 200, content_type = "application/xml", body = inline(tradocraft_core::import::BinaryFile)),
              (status = 403, body = ErrorBody), (status = 404, body = ErrorBody),
              (status = 422, body = ErrorBody, description = "Something the file cannot hold, such as a negative grid")))]
pub(crate) async fn belgian_vat_return_intervat(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(p): Query<IntervatVatParams>,
) -> AppResult<Response> {
    user.require(Permission::AccountingRead)?;
    let mut tx = snapshot(&state.db).await?;
    let texts = Texts::load(&mut tx, user.company_id, p.language.as_deref()).await?;
    let declarant = declarant(&mut tx, user.company_id, &texts).await?;
    let replaces = reference(p.replaces.as_deref(), &texts)?;
    let r = make(
        &mut tx,
        user.company_id,
        p.fiscal_year_id,
        p.from_period,
        p.to_period,
        p.language.as_deref(),
    )
    .await?;
    let Some(period) = FilingPeriod::of(r.from_date, r.to_date) else {
        return Err(texts.refuse("belgian_vat.problem.period", ""));
    };
    let negative: Vec<&str> = r
        .grids
        .iter()
        .filter(|g| g.amount < Decimal::ZERO)
        .map(|g| g.grid.as_str())
        .collect();
    if !negative.is_empty() {
        return Err(texts.refuse("belgian_vat.problem.negative", &negative.join(", ")));
    }
    let refund = p.refund.unwrap_or(false);
    if refund && r.balance >= Decimal::ZERO {
        return Err(texts.refuse("intervat.no_refund", ""));
    }
    let bytes = vat_return(&VatFile {
        declarant: &declarant,
        period,
        grids: &r.grids,
        refund,
        no_client_listing: p.no_client_listing.unwrap_or(false),
        replaces,
    })?;
    let name = format!("vat-return-{}-{}", declarant.vat_number, period.code());
    Ok(response(&name, bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn company() -> Declarant {
        Declarant {
            vat_number: "0403170701".into(),
            name: "Jansen & Co\n<bv>".into(),
            street: "Kerkstraat 1".into(),
            postal_code: "9000".into(),
            city: "Gent".into(),
            country_code: "BE".into(),
            email: Some("no address".into()),
            phone: Some("+32 (0)9 123 45 67".into()),
        }
    }

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn the_return_has_its_parts_in_the_order_of_the_schema() {
        let grid = |grid: &str, amount| BelgianVatGrid {
            grid: grid.into(),
            name: String::new(),
            amount,
        };
        let file = vat_return(&VatFile {
            declarant: &company(),
            period: FilingPeriod::Quarter(2027, 1),
            grids: &[
                grid("59", dec!(21)),
                grid("03", dec!(0.5)),
                grid("72", dec!(20.9)),
            ],
            refund: true,
            no_client_listing: false,
            replaces: Some("1-0403170701-123456"),
        })
        .unwrap();
        assert_eq!(
            String::from_utf8(file).unwrap(),
            r#"<?xml version="1.0" encoding="UTF-8"?>
<ns2:VATConsignment xmlns="http://www.minfin.fgov.be/InputCommon" xmlns:ns2="http://www.minfin.fgov.be/VATConsignment" VATDeclarationsNbr="1">
  <ns2:VATDeclaration SequenceNumber="1">
    <ns2:ReplacedVATDeclaration>1-0403170701-123456</ns2:ReplacedVATDeclaration>
    <ns2:Declarant>
      <VATNumber>0403170701</VATNumber>
      <Name>Jansen &amp; Co &lt;bv&gt;</Name>
      <Street>Kerkstraat 1</Street>
      <PostCode>9000</PostCode>
      <City>Gent</City>
      <CountryCode>BE</CountryCode>
      <Phone>3291234567</Phone>
    </ns2:Declarant>
    <ns2:Period>
      <ns2:Quarter>1</ns2:Quarter>
      <ns2:Year>2027</ns2:Year>
    </ns2:Period>
    <ns2:Data>
      <ns2:Amount GridNumber="03">0.50</ns2:Amount>
      <ns2:Amount GridNumber="59">21.00</ns2:Amount>
      <ns2:Amount GridNumber="72">20.90</ns2:Amount>
    </ns2:Data>
    <ns2:ClientListingNihil>NO</ns2:ClientListingNihil>
    <ns2:Ask Restitution="YES" Payment="NO"/>
  </ns2:VATDeclaration>
</ns2:VATConsignment>"#
        );
    }

    #[test]
    fn a_return_without_figures_owes_nothing() {
        let file = vat_return(&VatFile {
            declarant: &company(),
            period: FilingPeriod::Month(2027, 3),
            grids: &[],
            refund: false,
            no_client_listing: true,
            replaces: None,
        })
        .unwrap();
        let file = String::from_utf8(file).unwrap();
        assert!(file.contains(r#"<ns2:Amount GridNumber="71">0.00</ns2:Amount>"#));
        assert!(file.contains("<ns2:Month>3</ns2:Month>"));
        assert!(file.contains("<ns2:ClientListingNihil>YES<"));
        assert!(!file.contains("ReplacedVATDeclaration"));
    }

    #[test]
    fn a_filing_is_of_a_month_or_a_quarter() {
        let of = |a, b| FilingPeriod::of(a, b).map(FilingPeriod::code);
        assert_eq!(of(day(2027, 3, 1), day(2027, 3, 31)).unwrap(), "2027-03");
        assert_eq!(of(day(2027, 4, 1), day(2027, 6, 30)).unwrap(), "2027-Q2");
        assert_eq!(of(day(2027, 2, 1), day(2027, 4, 30)), None);
    }

    #[test]
    fn belgian_numbers_have_ten_digits() {
        assert_eq!(belgian_digits("BE 403.170.701").unwrap(), "0403170701");
        assert_eq!(belgian_digits("0403.170.701").unwrap(), "0403170701");
        assert_eq!(belgian_digits("BE0403170702"), None);
        assert_eq!(belgian_digits("NL123456789B01"), None);
        assert_eq!(belgian_digits(""), None);
    }
}
