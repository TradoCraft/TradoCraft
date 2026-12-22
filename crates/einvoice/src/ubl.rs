//! Writes a document as UBL 2.1. The order of the elements is fixed by the UBL schema.

use std::io;

use chrono::NaiveDate;
use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event};
use quick_xml::Writer;
use rust_decimal::Decimal;

use crate::check::{check, present, vat_groups, Problem};
use crate::model::{
    Address, CreditTransfer, Delivery, Document, Exemption, Identifier, Kind, Line, Party,
    VatCategory,
};

/// The specification the document follows (BT-24).
pub const CUSTOMIZATION_ID: &str =
    "urn:cen.eu:en16931:2017#compliant#urn:fdc:peppol.eu:2017:poacc:billing:3.0";
/// The process it belongs to (BT-23): billing, without an answer from the customer.
pub const PROFILE_ID: &str = "urn:fdc:peppol.eu:2017:poacc:billing:01:1.0";

const CAC: &str = "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2";
const CBC: &str = "urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2";

/// The names that differ between the two documents.
struct Names {
    root: &'static str,
    namespace: &'static str,
    type_element: &'static str,
    /// UNCL 1001: 380 is a commercial invoice, 381 a credit note.
    type_code: &'static str,
    line: &'static str,
    quantity: &'static str,
}

const INVOICE: Names = Names {
    root: "Invoice",
    namespace: "urn:oasis:names:specification:ubl:schema:xsd:Invoice-2",
    type_element: "cbc:InvoiceTypeCode",
    type_code: "380",
    line: "cac:InvoiceLine",
    quantity: "cbc:InvoicedQuantity",
};

const CREDIT_NOTE: Names = Names {
    root: "CreditNote",
    namespace: "urn:oasis:names:specification:ubl:schema:xsd:CreditNote-2",
    type_element: "cbc:CreditNoteTypeCode",
    type_code: "381",
    line: "cac:CreditNoteLine",
    quantity: "cbc:CreditedQuantity",
};

/// Writes the document as a Peppol BIS Billing 3.0 invoice or credit note. The same document always
/// gives the same bytes.
///
/// # Errors
///
/// Everything [`check`] finds, when it finds something.
pub fn to_ubl(document: &Document) -> Result<String, Vec<Problem>> {
    let problems = check(document);
    if !problems.is_empty() {
        return Err(problems);
    }
    let mut xml = Xml(Writer::new_with_indent(Vec::new(), b' ', 2));
    xml.document(document)
        .expect("writing to memory does not fail");
    Ok(String::from_utf8(xml.0.into_inner()).expect("only strings were written"))
}

/// Trims the text and takes out what XML cannot hold (control characters that came along with a
/// paste).
pub(crate) fn clean(text: &str) -> String {
    let allowed: String = text
        .chars()
        .filter(|c| {
            !matches!(c, '\u{0}'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}')
        })
        .collect();
    allowed
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .trim()
        .to_string()
}

/// A number without the spaces, dots and dashes people write in it, in capitals.
pub(crate) fn compact(number: &str) -> String {
    number
        .chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '.' | '-' | '/' | ',' | '_'))
        .flat_map(char::to_uppercase)
        .collect()
}

/// The VAT number as the rules want it. Greek numbers start with `EL` everywhere else, but the
/// country list of BR-CO-09 in BIS 3.1.0 has only `GR` (its release notes announce `EL` for later).
fn vat_id(vat_number: &str) -> String {
    let vat = compact(vat_number);
    match vat.strip_prefix("EL") {
        Some(number) => format!("GR{number}"),
        None => vat,
    }
}

fn money(amount: Decimal) -> String {
    format!("{amount:.2}")
}

fn number(value: Decimal) -> String {
    value.normalize().to_string()
}

struct Xml(Writer<Vec<u8>>);

type Written = io::Result<()>;

impl Xml {
    fn group(&mut self, name: &str, content: impl FnOnce(&mut Self) -> Written) -> Written {
        self.0.write_event(Event::Start(BytesStart::new(name)))?;
        content(self)?;
        self.0.write_event(Event::End(BytesEnd::new(name)))
    }

    /// An element with text. Nothing is written for an empty one, which `PEPPOL-EN16931-R008`
    /// forbids.
    fn text(&mut self, name: &str, value: &str) -> Written {
        self.text_with(name, None, value)
    }

    fn text_with(&mut self, name: &str, attribute: Option<(&str, &str)>, value: &str) -> Written {
        let value = clean(value);
        if value.is_empty() {
            return Ok(());
        }
        let mut start = BytesStart::new(name);
        start.extend_attributes(attribute);
        self.0.write_event(Event::Start(start))?;
        self.0.write_event(Event::Text(BytesText::new(&value)))?;
        self.0.write_event(Event::End(BytesEnd::new(name)))
    }

    fn date(&mut self, name: &str, date: NaiveDate) -> Written {
        self.text(name, &date.format("%Y-%m-%d").to_string())
    }

    fn amount(&mut self, name: &str, currency: &str, value: String) -> Written {
        self.text_with(name, Some(("currencyID", currency)), &value)
    }

    fn identifier(&mut self, name: &str, id: &Identifier) -> Written {
        self.text_with(name, Some(("schemeID", &id.scheme)), &id.value)
    }

    fn document(&mut self, d: &Document) -> Written {
        let names = match d.kind {
            Kind::Invoice => &INVOICE,
            Kind::CreditNote => &CREDIT_NOTE,
        };
        self.0
            .write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))?;
        let mut root = BytesStart::new(names.root);
        root.extend_attributes([
            ("xmlns", names.namespace),
            ("xmlns:cac", CAC),
            ("xmlns:cbc", CBC),
        ]);
        self.0.write_event(Event::Start(root))?;
        self.header(d, names)?;
        self.group("cac:AccountingSupplierParty", |x| x.party(&d.seller))?;
        self.group("cac:AccountingCustomerParty", |x| x.party(&d.buyer))?;
        if let Some(delivery) = &d.delivery {
            self.delivery(delivery)?;
        }
        if let Some(payment) = &d.payment {
            self.payment(payment)?;
        }
        self.taxes(d)?;
        self.group("cac:LegalMonetaryTotal", |x| {
            for (name, value) in [
                ("cbc:LineExtensionAmount", d.net_total),
                ("cbc:TaxExclusiveAmount", d.net_total),
                ("cbc:TaxInclusiveAmount", d.gross_total),
                ("cbc:PayableAmount", d.gross_total),
            ] {
                x.amount(name, &d.currency, money(value))?;
            }
            Ok(())
        })?;
        for (index, line) in d.lines.iter().enumerate() {
            self.line(index + 1, line, &d.currency, names)?;
        }
        self.0.write_event(Event::End(BytesEnd::new(names.root)))
    }

    fn header(&mut self, d: &Document, names: &Names) -> Written {
        self.text("cbc:CustomizationID", CUSTOMIZATION_ID)?;
        self.text("cbc:ProfileID", PROFILE_ID)?;
        self.text("cbc:ID", &d.number)?;
        self.date("cbc:IssueDate", d.issue_date)?;
        if let (Kind::Invoice, Some(due)) = (d.kind, d.due_date) {
            self.date("cbc:DueDate", due)?;
        }
        self.text(names.type_element, names.type_code)?;
        if let Some(note) = &d.note {
            self.text("cbc:Note", note)?;
        }
        self.text("cbc:DocumentCurrencyCode", &d.currency)?;
        if let Some(tax) = &d.tax_currency {
            self.text("cbc:TaxCurrencyCode", &tax.currency)?;
        }
        if let Some(reference) = &d.buyer_reference {
            self.text("cbc:BuyerReference", reference)?;
        }
        let (purchase, sales) = (present(&d.purchase_order), present(&d.sales_order));
        if purchase.is_some() || sales.is_some() {
            self.group("cac:OrderReference", |x| {
                // The purchase order is mandatory in this group; `NA` says there is none.
                x.text("cbc:ID", purchase.unwrap_or("NA"))?;
                x.text("cbc:SalesOrderID", sales.unwrap_or_default())
            })?;
        }
        if let Some(invoice) = &d.preceding_invoice {
            self.group("cac:BillingReference", |x| {
                x.group("cac:InvoiceDocumentReference", |x| {
                    x.text("cbc:ID", &invoice.number)?;
                    match invoice.issue_date {
                        Some(date) => x.date("cbc:IssueDate", date),
                        None => Ok(()),
                    }
                })
            })?;
        }
        Ok(())
    }

    fn party(&mut self, party: &Party) -> Written {
        self.group("cac:Party", |x| {
            if let Some(endpoint) = &party.endpoint {
                x.identifier("cbc:EndpointID", endpoint)?;
            }
            x.address("cac:PostalAddress", &party.address)?;
            if let Some(vat) = present(&party.vat_number) {
                x.group("cac:PartyTaxScheme", |x| {
                    x.text("cbc:CompanyID", &vat_id(vat))?;
                    x.vat_scheme()
                })?;
            }
            x.group("cac:PartyLegalEntity", |x| {
                x.text("cbc:RegistrationName", &party.name)?;
                match &party.legal_id {
                    Some(id) => x.identifier("cbc:CompanyID", id),
                    None => Ok(()),
                }
            })
        })
    }

    fn address(&mut self, name: &str, address: &Address) -> Written {
        self.group(name, |x| {
            x.text("cbc:StreetName", &address.street)?;
            x.text("cbc:CityName", &address.city)?;
            x.text("cbc:PostalZone", &address.postal_code)?;
            x.group("cac:Country", |x| {
                x.text("cbc:IdentificationCode", &address.country_code)
            })
        })
    }

    fn vat_scheme(&mut self) -> Written {
        self.group("cac:TaxScheme", |x| x.text("cbc:ID", "VAT"))
    }

    fn delivery(&mut self, delivery: &Delivery) -> Written {
        self.group("cac:Delivery", |x| {
            x.date("cbc:ActualDeliveryDate", delivery.date)?;
            x.group("cac:DeliveryLocation", |x| {
                x.address("cac:Address", &delivery.address)
            })?;
            match present(&delivery.name) {
                Some(name) => x.group("cac:DeliveryParty", |x| {
                    x.group("cac:PartyName", |x| x.text("cbc:Name", name))
                }),
                None => Ok(()),
            }
        })
    }

    fn payment(&mut self, payment: &CreditTransfer) -> Written {
        self.group("cac:PaymentMeans", |x| {
            // UNCL 4461: a credit transfer, inside or outside SEPA.
            x.text("cbc:PaymentMeansCode", "30")?;
            if let Some(reference) = &payment.reference {
                x.text("cbc:PaymentID", reference)?;
            }
            x.group("cac:PayeeFinancialAccount", |x| {
                x.text("cbc:ID", &compact(&payment.iban))
            })
        })
    }

    fn taxes(&mut self, d: &Document) -> Written {
        self.group("cac:TaxTotal", |x| {
            x.amount("cbc:TaxAmount", &d.currency, money(d.vat_total))?;
            for (category, (net, vat)) in vat_groups(d) {
                x.group("cac:TaxSubtotal", |x| {
                    x.amount("cbc:TaxableAmount", &d.currency, money(net))?;
                    x.amount("cbc:TaxAmount", &d.currency, money(vat))?;
                    x.group("cac:TaxCategory", |x| {
                        x.text("cbc:ID", category.code())?;
                        x.text("cbc:Percent", &number(category.rate()))?;
                        x.exemption(category, d.exemption.as_ref())?;
                        x.vat_scheme()
                    })
                })?;
            }
            Ok(())
        })?;
        // The total in the other currency stands alone, without groups (PEPPOL-EN16931-R054).
        if let Some(tax) = &d.tax_currency {
            self.group("cac:TaxTotal", |x| {
                x.amount("cbc:TaxAmount", &tax.currency, money(tax.vat_total))
            })?;
        }
        Ok(())
    }

    /// Why no VAT is charged. The standard has fixed codes for all but the exempt category.
    fn exemption(&mut self, category: VatCategory, exempt: Option<&Exemption>) -> Written {
        let (code, text) = match category {
            VatCategory::Standard(_) | VatCategory::ZeroRated => return Ok(()),
            VatCategory::ReverseCharge => ("VATEX-EU-AE", "Reverse charge"),
            VatCategory::IntraCommunity => ("VATEX-EU-IC", "Intra-Community supply"),
            VatCategory::Export => ("VATEX-EU-G", "Export outside the EU"),
            VatCategory::Exempt => exempt.map_or(("", ""), |e| {
                (
                    e.code.as_deref().unwrap_or_default(),
                    e.text.as_deref().unwrap_or_default(),
                )
            }),
        };
        self.text("cbc:TaxExemptionReasonCode", code)?;
        self.text("cbc:TaxExemptionReason", text)
    }

    fn line(&mut self, id: usize, line: &Line, currency: &str, names: &Names) -> Written {
        let unit = Some(("unitCode", line.unit_code.as_str()));
        self.group(names.line, |x| {
            x.text("cbc:ID", &id.to_string())?;
            x.text_with(names.quantity, unit, &number(line.quantity))?;
            x.amount("cbc:LineExtensionAmount", currency, money(line.net_total))?;
            x.group("cac:Item", |x| {
                let description = clean(&line.description);
                let name = description.lines().next().unwrap_or_default();
                if name != description {
                    x.text("cbc:Description", &description)?;
                }
                x.text("cbc:Name", name)?;
                if let Some(code) = present(&line.product_code) {
                    x.group("cac:SellersItemIdentification", |x| x.text("cbc:ID", code))?;
                }
                x.group("cac:ClassifiedTaxCategory", |x| {
                    x.text("cbc:ID", line.vat.code())?;
                    x.text("cbc:Percent", &number(line.vat.rate()))?;
                    x.vat_scheme()
                })
            })?;
            let price = line.price();
            x.group("cac:Price", |x| {
                x.amount("cbc:PriceAmount", currency, number(price.amount))?;
                match price.base_quantity {
                    Some(quantity) => x.text_with("cbc:BaseQuantity", unit, &number(quantity)),
                    None => Ok(()),
                }
            })
        })
    }
}
