//! The names of report objects and fields, and the headings made from them, in the languages of the
//! app. The catalog holds the English ones; an unknown language gets those too.

use crate::catalog::{Field, Object};
use crate::definition::{ReportBucket, ReportSummary};

/// The English label of the catalog, with its Dutch, French, German and Spanish translation.
const TRANSLATIONS: &[(&str, [&str; 4])] = &[
    ("Customers", ["Klanten", "Clients", "Kunden", "Clientes"]),
    (
        "Quotations",
        ["Offertes", "Offres", "Angebote", "Presupuestos"],
    ),
    ("Orders", ["Orders", "Commandes", "Aufträge", "Pedidos"]),
    (
        "Products",
        ["Producten", "Produits", "Produkte", "Productos"],
    ),
    (
        "Current stock",
        [
            "Huidige voorraad",
            "Stock actuel",
            "Aktueller Bestand",
            "Existencias actuales",
        ],
    ),
    (
        "Helpdesk tickets",
        [
            "Helpdesktickets",
            "Tickets du helpdesk",
            "Helpdesk-Tickets",
            "Tickets de soporte",
        ],
    ),
    (
        "Ledger entries",
        [
            "Boekingsregels",
            "Écritures comptables",
            "Buchungszeilen",
            "Apuntes contables",
        ],
    ),
    (
        "Number of records",
        [
            "Aantal records",
            "Nombre d'enregistrements",
            "Anzahl Datensätze",
            "Número de registros",
        ],
    ),
    ("Code", ["Code", "Code", "Code", "Código"]),
    ("Name", ["Naam", "Nom", "Name", "Nombre"]),
    (
        "VAT number",
        ["Btw-nummer", "Numéro de TVA", "USt-IdNr.", "Número de IVA"],
    ),
    (
        "E-mail",
        ["E-mail", "E-mail", "E-Mail", "Correo electrónico"],
    ),
    ("Phone", ["Telefoon", "Téléphone", "Telefon", "Teléfono"]),
    ("Street", ["Straat", "Rue", "Straße", "Calle"]),
    (
        "Postal code",
        ["Postcode", "Code postal", "Postleitzahl", "Código postal"],
    ),
    ("City", ["Plaats", "Localité", "Ort", "Localidad"]),
    ("Country", ["Land", "Pays", "Land", "País"]),
    ("Language", ["Taal", "Langue", "Sprache", "Idioma"]),
    ("Active", ["Actief", "Actif", "Aktiv", "Activo"]),
    (
        "Blocked",
        ["Geblokkeerd", "Bloqué", "Gesperrt", "Bloqueado"],
    ),
    (
        "Blocked reason",
        [
            "Reden van blokkering",
            "Motif du blocage",
            "Sperrgrund",
            "Motivo del bloqueo",
        ],
    ),
    ("Website", ["Website", "Site web", "Website", "Sitio web"]),
    ("Mobile", ["Gsm", "GSM", "Mobiltelefon", "Móvil"]),
    ("Fax", ["Fax", "Fax", "Fax", "Fax"]),
    (
        "Peppol address",
        [
            "Peppol-adres",
            "Adresse Peppol",
            "Peppol-Adresse",
            "Dirección Peppol",
        ],
    ),
    (
        "Invoice reference",
        [
            "Factuurreferentie",
            "Référence de facturation",
            "Rechnungsreferenz",
            "Referencia de factura",
        ],
    ),
    (
        "Delivery street",
        [
            "Leverstraat",
            "Rue de livraison",
            "Lieferstraße",
            "Calle de entrega",
        ],
    ),
    (
        "Delivery postal code",
        [
            "Leverpostcode",
            "Code postal de livraison",
            "Lieferpostleitzahl",
            "Código postal de entrega",
        ],
    ),
    (
        "Delivery city",
        [
            "Leverplaats",
            "Localité de livraison",
            "Lieferort",
            "Localidad de entrega",
        ],
    ),
    (
        "Delivery country",
        [
            "Leverland",
            "Pays de livraison",
            "Lieferland",
            "País de entrega",
        ],
    ),
    ("Created", ["Aangemaakt", "Créé le", "Erstellt", "Creado"]),
    (
        "General discount %",
        [
            "Algemene korting %",
            "Remise générale %",
            "Allgemeiner Rabatt %",
            "Descuento general %",
        ],
    ),
    (
        "Payment terms (days)",
        [
            "Betaaltermijn (dagen)",
            "Délai de paiement (jours)",
            "Zahlungsziel (Tage)",
            "Plazo de pago (días)",
        ],
    ),
    ("Number", ["Nummer", "Numéro", "Nummer", "Número"]),
    ("Revision", ["Revisie", "Révision", "Revision", "Revisión"]),
    ("Status", ["Status", "Statut", "Status", "Estado"]),
    ("Customer", ["Klant", "Client", "Kunde", "Cliente"]),
    (
        "Customer country",
        [
            "Land van de klant",
            "Pays du client",
            "Land des Kunden",
            "País del cliente",
        ],
    ),
    ("Currency", ["Munt", "Devise", "Währung", "Moneda"]),
    (
        "Quote date",
        [
            "Offertedatum",
            "Date de l'offre",
            "Angebotsdatum",
            "Fecha del presupuesto",
        ],
    ),
    (
        "Valid until",
        [
            "Geldig tot",
            "Valable jusqu'au",
            "Gültig bis",
            "Válido hasta",
        ],
    ),
    (
        "Subtotal",
        ["Subtotaal", "Sous-total", "Zwischensumme", "Subtotal"],
    ),
    ("VAT", ["Btw", "TVA", "MwSt.", "IVA"]),
    ("Total", ["Totaal", "Total", "Gesamtbetrag", "Total"]),
    ("Sent", ["Verzonden", "Envoyé le", "Gesendet", "Enviado"]),
    (
        "Customer reference",
        [
            "Referentie van de klant",
            "Référence du client",
            "Kundenreferenz",
            "Referencia del cliente",
        ],
    ),
    (
        "Order date",
        [
            "Orderdatum",
            "Date de commande",
            "Auftragsdatum",
            "Fecha del pedido",
        ],
    ),
    (
        "Description",
        ["Omschrijving", "Description", "Beschreibung", "Descripción"],
    ),
    ("Unit", ["Eenheid", "Unité", "Einheit", "Unidad"]),
    (
        "Product type",
        [
            "Producttype",
            "Type de produit",
            "Produktart",
            "Tipo de producto",
        ],
    ),
    (
        "Standard cost",
        [
            "Standaardkostprijs",
            "Coût standard",
            "Standardkosten",
            "Coste estándar",
        ],
    ),
    (
        "Product code",
        [
            "Productcode",
            "Code produit",
            "Produktcode",
            "Código de producto",
        ],
    ),
    ("Product", ["Product", "Produit", "Produkt", "Producto"]),
    (
        "Warehouse or van",
        [
            "Magazijn of bestelwagen",
            "Entrepôt ou camionnette",
            "Lager oder Transporter",
            "Almacén o furgoneta",
        ],
    ),
    (
        "Warehouse type",
        [
            "Soort magazijn",
            "Type d'entrepôt",
            "Lagerart",
            "Tipo de almacén",
        ],
    ),
    (
        "Location",
        ["Locatie", "Emplacement", "Lagerplatz", "Ubicación"],
    ),
    (
        "On hand",
        ["In voorraad", "En stock", "Vorhanden", "En existencias"],
    ),
    (
        "Reserved",
        ["Gereserveerd", "Réservé", "Reserviert", "Reservado"],
    ),
    (
        "Available",
        ["Beschikbaar", "Disponible", "Verfügbar", "Disponible"],
    ),
    ("Subject", ["Onderwerp", "Objet", "Betreff", "Asunto"]),
    (
        "Priority",
        ["Prioriteit", "Priorité", "Priorität", "Prioridad"],
    ),
    (
        "Category",
        ["Categorie", "Catégorie", "Kategorie", "Categoría"],
    ),
    ("Channel", ["Kanaal", "Canal", "Kanal", "Canal"]),
    ("Internal", ["Intern", "Interne", "Intern", "Interno"]),
    (
        "In backlog",
        ["Nog open", "Encore ouvert", "Noch offen", "Pendiente"],
    ),
    ("Closed", ["Gesloten", "Fermé le", "Geschlossen", "Cerrado"]),
    (
        "Age in days",
        [
            "Leeftijd in dagen",
            "Âge en jours",
            "Alter in Tagen",
            "Antigüedad en días",
        ],
    ),
    (
        "SLA status",
        ["SLA-status", "Statut SLA", "SLA-Status", "Estado del SLA"],
    ),
    ("Date", ["Datum", "Date", "Datum", "Fecha"]),
    (
        "Entry number",
        [
            "Boekingsnummer",
            "Numéro d'écriture",
            "Buchungsnummer",
            "Número de asiento",
        ],
    ),
    ("Journal", ["Dagboek", "Journal", "Journal", "Diario"]),
    (
        "Journal type",
        [
            "Soort dagboek",
            "Type de journal",
            "Journalart",
            "Tipo de diario",
        ],
    ),
    (
        "Fiscal year",
        ["Boekjaar", "Exercice", "Geschäftsjahr", "Ejercicio"],
    ),
    ("Period", ["Periode", "Période", "Periode", "Período"]),
    ("Account", ["Rekening", "Compte", "Konto", "Cuenta"]),
    (
        "Account name",
        [
            "Naam van de rekening",
            "Nom du compte",
            "Kontoname",
            "Nombre de la cuenta",
        ],
    ),
    (
        "Account type",
        [
            "Soort rekening",
            "Type de compte",
            "Kontoart",
            "Tipo de cuenta",
        ],
    ),
    (
        "Reference",
        ["Referentie", "Référence", "Referenz", "Referencia"],
    ),
    (
        "Partner type",
        [
            "Soort relatie",
            "Type de tiers",
            "Partnerart",
            "Tipo de tercero",
        ],
    ),
    (
        "VAT code",
        ["Btw-code", "Code TVA", "Steuercode", "Código de IVA"],
    ),
    (
        "Analytic values",
        [
            "Analytische waarden",
            "Valeurs analytiques",
            "Analytische Werte",
            "Valores analíticos",
        ],
    ),
    (
        "Due date",
        [
            "Vervaldatum",
            "Date d'échéance",
            "Fälligkeitsdatum",
            "Fecha de vencimiento",
        ],
    ),
    ("Debit", ["Debet", "Débit", "Soll", "Debe"]),
    ("Credit", ["Credit", "Crédit", "Haben", "Haber"]),
    (
        "Debit minus credit",
        [
            "Debet min credit",
            "Débit moins crédit",
            "Soll minus Haben",
            "Debe menos haber",
        ],
    ),
    (
        "Amount in currency",
        [
            "Bedrag in munt",
            "Montant en devise",
            "Betrag in Währung",
            "Importe en moneda",
        ],
    ),
];

/// A label of the catalog in a language.
pub fn label(lang: &str, english: &'static str) -> &'static str {
    let i = match lang {
        "nl" => 0,
        "fr" => 1,
        "de" => 2,
        "es" => 3,
        _ => return english,
    };
    TRANSLATIONS
        .iter()
        .find(|(e, _)| *e == english)
        .map_or(english, |(_, t)| t[i])
}

/// The name of a field, with its object in front when the report has more than one.
pub fn field_name(lang: &str, object: &Object, field: &Field, multi: bool) -> String {
    let name = label(lang, field.label);
    if multi {
        format!("{}: {name}", label(lang, object.label))
    } else {
        name.to_string()
    }
}

/// The heading of a date that is grouped by day, month or year.
pub fn bucket_heading(lang: &str, field: &str, bucket: ReportBucket) -> String {
    let word = match (bucket, lang) {
        (ReportBucket::Day, "nl") => "dag",
        (ReportBucket::Day, "fr") => "jour",
        (ReportBucket::Day, "de") => "Tag",
        (ReportBucket::Day, "es") => "día",
        (ReportBucket::Day, _) => "day",
        (ReportBucket::Month, "nl") => "maand",
        (ReportBucket::Month, "fr") => "mois",
        (ReportBucket::Month, "de") => "Monat",
        (ReportBucket::Month, "es") => "mes",
        (ReportBucket::Month, _) => "month",
        (ReportBucket::Year, "nl") => "jaar",
        (ReportBucket::Year, "fr") => "année",
        (ReportBucket::Year, "de") => "Jahr",
        (ReportBucket::Year, "es") => "año",
        (ReportBucket::Year, _) => "year",
    };
    format!("{field} ({word})")
}

/// The heading of a summary. Outside English the summary comes after the name, so that it needs
/// no article or case. The row counter is a count already.
pub fn summary_heading(lang: &str, field: &str, counter: bool, summary: ReportSummary) -> String {
    if counter {
        return field.to_string();
    }
    let word = match (summary, lang) {
        (ReportSummary::Count, "nl") => "aantal",
        (ReportSummary::Count, "fr") => "nombre",
        (ReportSummary::Count, "de") => "Anzahl",
        (ReportSummary::Count, "es") => "recuento",
        (ReportSummary::Sum, "nl") => "som",
        (ReportSummary::Sum, "fr") => "somme",
        (ReportSummary::Sum, "de") => "Summe",
        (ReportSummary::Sum, "es") => "suma",
        (ReportSummary::Avg, "nl") => "gemiddelde",
        (ReportSummary::Avg, "fr") => "moyenne",
        (ReportSummary::Avg, "de") => "Durchschnitt",
        (ReportSummary::Avg, "es") => "promedio",
        (ReportSummary::Min, "nl" | "fr") => "minimum",
        (ReportSummary::Min, "de") => "Minimum",
        (ReportSummary::Min, "es") => "mínimo",
        (ReportSummary::Max, "nl" | "fr") => "maximum",
        (ReportSummary::Max, "de") => "Maximum",
        (ReportSummary::Max, "es") => "máximo",
        (ReportSummary::Count, _) => return format!("Count of {field}"),
        (ReportSummary::Sum, _) => return format!("Sum of {field}"),
        (ReportSummary::Avg, _) => return format!("Average of {field}"),
        (ReportSummary::Min, _) => return format!("Minimum of {field}"),
        (ReportSummary::Max, _) => return format!("Maximum of {field}"),
    };
    format!("{field} ({word})")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::catalog::OBJECTS;

    #[test]
    fn every_label_of_the_catalog_is_translated() {
        let used: BTreeSet<&str> = OBJECTS
            .iter()
            .flat_map(|o| o.fields.iter().map(|f| f.label).chain([o.label]))
            .collect();
        let known: BTreeSet<&str> = TRANSLATIONS.iter().map(|(e, _)| *e).collect();
        assert_eq!(known.len(), TRANSLATIONS.len(), "a label is listed twice");
        assert_eq!(used, known);
    }

    #[test]
    fn fields_of_an_object_keep_different_names() {
        for lang in ["en", "nl", "fr", "de", "es"] {
            for o in &OBJECTS {
                let names: BTreeSet<&str> = o.fields.iter().map(|f| label(lang, f.label)).collect();
                assert_eq!(names.len(), o.fields.len(), "{lang} {}", o.name);
            }
        }
    }

    #[test]
    fn headings_follow_the_language() {
        let sum = |lang| summary_heading(lang, label(lang, "Total"), false, ReportSummary::Sum);
        assert_eq!(sum("en"), "Sum of Total");
        assert_eq!(sum("nl"), "Totaal (som)");
        assert_eq!(sum("de"), "Gesamtbetrag (Summe)");
        assert_eq!(sum("pl"), "Sum of Total");
        assert_eq!(
            summary_heading("nl", "Aantal records", true, ReportSummary::Count),
            "Aantal records"
        );
        assert_eq!(
            bucket_heading("fr", "Date", ReportBucket::Month),
            "Date (mois)"
        );
    }
}
