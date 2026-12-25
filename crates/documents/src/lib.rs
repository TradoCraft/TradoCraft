//! PDF rendering with Typst.
//!
//! Templates live in `templates/*.typ` and read their data from `data.json`. A company may
//! have its own source for a template in the database, which then replaces the file (ADR 0116).
//! The API formats every amount itself (Belgian notation), so templates only
//! lay out text and never calculate.

use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use anyhow::{bail, Context};
use chrono::NaiveDate;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::Serialize;
use tradocraft_core::error::Repairable;
use tradocraft_core::translations::Catalogue;
use tradocraft_core::DocumentConfig;
use uuid::Uuid;

pub mod code128;
pub mod price_list;

/// The documents a template exists for: the names of the shipped `templates/<name>.typ`.
pub const TEMPLATE_NAMES: [&str; 13] = [
    "customer_invoice",
    "customer_statement",
    "delivery_note",
    "financial_report",
    "labels",
    "order_confirmation",
    "package_labels",
    "packing_slip",
    "price_list",
    "production_order",
    "quotation",
    "report",
    "service_report",
];

/// The largest source of a company's own template.
pub const MAX_TEMPLATE_BYTES: usize = 256 * 1024;

/// What is wrong with a company's own template, if anything: an unknown name, or a source that
/// is empty, too large or not plain text. Whether the source is good Typst shows when a
/// document is made with it.
pub fn check_template(name: &str, source: &str) -> Result<(), String> {
    if !TEMPLATE_NAMES.contains(&name) {
        return Err(format!(
            "'{name}' is not a document template; the templates are {}",
            TEMPLATE_NAMES.join(", ")
        ));
    }
    if source.trim().is_empty() {
        return Err("the source of a template cannot be empty".into());
    }
    if source.len() > MAX_TEMPLATE_BYTES {
        return Err(format!(
            "the source of a template can be at most {} KiB",
            MAX_TEMPLATE_BYTES / 1024
        ));
    }
    if source.contains('\0') {
        return Err("the source of a template must be plain text".into());
    }
    Ok(())
}

/// The templates one company's documents are made with: its own sources where it has any, the
/// shipped files for the rest.
#[derive(Debug, Clone)]
pub struct Templates {
    config: DocumentConfig,
    own: HashMap<String, String>,
}

impl Templates {
    /// The shipped files only.
    pub fn shipped(config: &DocumentConfig) -> Self {
        Self {
            config: config.clone(),
            own: HashMap::new(),
        }
    }

    /// The templates of a company: read once per document, so a change counts at once.
    pub async fn for_company<'e>(
        db: impl sqlx::PgExecutor<'e>,
        config: &DocumentConfig,
        company_id: Uuid,
    ) -> Result<Self, sqlx::Error> {
        let rows: Vec<(String, String)> = sqlx::query_as(
            "SELECT name, source FROM core.document_templates WHERE company_id = $1",
        )
        .bind(company_id)
        .fetch_all(db)
        .await?;
        Ok(Self {
            config: config.clone(),
            own: rows.into_iter().collect(),
        })
    }

    /// With this source for one template, whatever the company has stored.
    pub fn with_source(mut self, name: &str, source: String) -> Self {
        self.own.insert(name.to_string(), source);
        self
    }
}

/// The picture the sample data names wherever a document shows one (product picture, logo,
/// photo, signature).
pub const SAMPLE_IMAGE_NAME: &str = "sample.png";
const SAMPLE_IMAGE: &[u8] = include_bytes!("../samples/sample.png");

/// Sample data for a template: what its `data.json` looks like for a typical document, with
/// invented names and amounts. `samples/<name>.json` in this crate; a test renders every
/// shipped template with its sample, so the two stay in step.
pub fn sample_data(name: &str) -> Option<serde_json::Value> {
    let text = match name {
        "customer_invoice" => include_str!("../samples/customer_invoice.json"),
        "customer_statement" => include_str!("../samples/customer_statement.json"),
        "delivery_note" => include_str!("../samples/delivery_note.json"),
        "financial_report" => include_str!("../samples/financial_report.json"),
        "labels" => include_str!("../samples/labels.json"),
        "order_confirmation" => include_str!("../samples/order_confirmation.json"),
        "package_labels" => include_str!("../samples/package_labels.json"),
        "packing_slip" => include_str!("../samples/packing_slip.json"),
        "price_list" => include_str!("../samples/price_list.json"),
        "production_order" => include_str!("../samples/production_order.json"),
        "quotation" => include_str!("../samples/quotation.json"),
        "report" => include_str!("../samples/report.json"),
        "service_report" => include_str!("../samples/service_report.json"),
        _ => return None,
    };
    Some(serde_json::from_str(text).expect("a shipped sample is JSON"))
}

/// A PDF of the sample document made with `source` as the template `name`, with the labels
/// of `labels` (their language is written into the data). Nothing of a company is read: a
/// source can be tried before it is stored. A mistake in the source is a [`Repairable`]
/// failure with what Typst said.
pub async fn render_preview(
    config: &DocumentConfig,
    name: &str,
    source: &str,
    labels: &Catalogue,
    language: &str,
) -> anyhow::Result<Vec<u8>> {
    let Some(mut data) = sample_data(name) else {
        bail!("no sample data for template {name}");
    };
    data["language"] = language.into();
    let templates = Templates::shipped(config).with_source(name, source.to_string());
    let files = [(SAMPLE_IMAGE_NAME.to_string(), SAMPLE_IMAGE.to_vec())];
    render_pdf_with_files(&templates, name, &data, labels, &files).await
}

/// The source of a shipped template.
pub async fn shipped_source(config: &DocumentConfig, name: &str) -> anyhow::Result<String> {
    let path = config.template_dir.join(format!("{name}.typ"));
    tokio::fs::read_to_string(&path)
        .await
        .with_context(|| format!("reading template {}", path.display()))
}

/// Formats a money amount as `1.234,56` (Belgian/continental notation).
pub fn format_amount(d: Decimal) -> String {
    format_grouped(
        d.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero),
        2,
    )
}

/// Formats a unit price with 2 to 4 decimals (`12,50`, `0,3125`).
pub fn format_unit_price(d: Decimal) -> String {
    let scale = d.normalize().scale().clamp(2, 4);
    format_grouped(
        d.round_dp_with_strategy(scale, RoundingStrategy::MidpointAwayFromZero),
        scale,
    )
}

/// Formats a quantity or percentage without trailing zeros (`2`, `2,5`).
pub fn format_number(d: Decimal) -> String {
    let n = d.normalize();
    format_grouped(n, n.scale())
}

pub fn format_date(d: NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

fn format_grouped(d: Decimal, scale: u32) -> String {
    let negative = d.is_sign_negative() && !d.is_zero();
    let s = format!("{:.*}", scale as usize, d.abs());
    let (int_part, frac_part) = match s.split_once('.') {
        Some((i, f)) => (i.to_string(), Some(f.to_string())),
        None => (s, None),
    };
    let mut grouped = String::new();
    for (i, ch) in int_part.chars().enumerate() {
        if i > 0 && (int_part.len() - i) % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(ch);
    }
    let mut out = if negative {
        format!("-{grouped}")
    } else {
        grouped
    };
    if let Some(f) = frac_part {
        out.push(',');
        out.push_str(&f);
    }
    out
}

/// What Typst said about a template, for the people who wrote it: without the folder the
/// document was made in, and no longer than a screen can show.
fn typst_message(stderr: &str, work: &Path) -> String {
    let folder = format!("{}/", work.display());
    let said = stderr.replace(&folder, "");
    let said = said.trim();
    match said.char_indices().nth(1200) {
        Some((at, _)) => format!("{}...", &said[..at]),
        None => said.to_string(),
    }
}

/// Renders the template `<template>` (the company's own source, or `templates/<template>.typ`)
/// with `data` to PDF bytes. The template reads its fixed
/// words from `labels.json`: the `<template>.*` section of `labels` (ADR 0101), which the caller
/// loads with `tradocraft_core::translations::document_labels` in the document's language.
pub async fn render_pdf<T: Serialize>(
    templates: &Templates,
    template: &str,
    data: &T,
    labels: &Catalogue,
) -> anyhow::Result<Vec<u8>> {
    render_pdf_with_files(templates, template, data, labels, &[]).await
}

/// Like [`render_pdf`], with extra files (images) placed next to `data.json`. `files` are
/// `(name, bytes)` pairs; a name must be a plain file name.
pub async fn render_pdf_with_files<T: Serialize>(
    templates: &Templates,
    template: &str,
    data: &T,
    labels: &Catalogue,
    files: &[(String, Vec<u8>)],
) -> anyhow::Result<Vec<u8>> {
    let config = &templates.config;
    let work = tempfile::tempdir().context("creating temp dir")?;
    let main = work.path().join("main.typ");
    match templates.own.get(template) {
        Some(source) => tokio::fs::write(&main, source).await?,
        None => {
            let template_path = config.template_dir.join(format!("{template}.typ"));
            tokio::fs::copy(&template_path, &main)
                .await
                .with_context(|| format!("reading template {}", template_path.display()))?;
        }
    }
    tokio::fs::write(work.path().join("data.json"), serde_json::to_vec(data)?).await?;
    tokio::fs::write(
        work.path().join("labels.json"),
        serde_json::to_vec(&labels.section(template))?,
    )
    .await?;
    for (name, bytes) in files {
        if name.contains(['/', '\\']) || name.starts_with('.') {
            bail!("invalid attachment name {name}");
        }
        tokio::fs::write(work.path().join(name), bytes).await?;
    }
    let out = work.path().join("out.pdf");

    let child = tokio::process::Command::new(executable(&config.typst_bin))
        .arg("compile")
        .arg("--root")
        .arg(work.path())
        .arg(&main)
        .arg(&out)
        // Typst names files relative to where it runs: `main.typ:12:4` in its messages.
        .current_dir(work.path())
        .kill_on_drop(true)
        .output();
    let output = tokio::time::timeout(Duration::from_secs(30), child)
        .await
        .context("typst timed out")?
        .with_context(|| format!("running {}", config.typst_bin.display()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if templates.own.contains_key(template) {
            let said = typst_message(&stderr, work.path());
            return Err(anyhow::Error::new(Repairable(format!(
                "The company's own document template `{template}` has a mistake, so the document \
                 could not be made. An administrator can correct it or return to the shipped \
                 template under Administration, Document templates. Typst says: {said}"
            )))
            .context(format!("typst failed: {stderr}")));
        }
        bail!("typst failed: {stderr}");
    }
    Ok(tokio::fs::read(&out).await?)
}

/// The binary to run from another directory: a relative path with a directory in it
/// (`bin/typst`) is resolved against the current one first, as the child starts elsewhere; a
/// bare name (`typst`) stays a lookup in `PATH`.
fn executable(bin: &std::path::Path) -> std::path::PathBuf {
    if bin.is_relative()
        && bin.components().count() > 1
        && let Ok(here) = std::env::current_dir()
    {
        return here.join(bin);
    }
    bin.to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_relative_binary_path_is_resolved_and_a_bare_name_is_not() {
        let here = std::env::current_dir().unwrap();
        assert_eq!(
            super::executable(std::path::Path::new("bin/typst")),
            here.join("bin/typst")
        );
        assert_eq!(
            super::executable(std::path::Path::new("typst")),
            std::path::PathBuf::from("typst")
        );
        assert_eq!(
            super::executable(std::path::Path::new("/usr/local/bin/typst")),
            std::path::PathBuf::from("/usr/local/bin/typst")
        );
    }
    use rust_decimal_macros::dec;

    #[test]
    fn a_template_of_a_company_has_a_known_name_and_a_plain_source() {
        assert!(check_template("quotation", "#let d = json(\"data.json\")").is_ok());
        assert!(check_template("invoice", "x")
            .unwrap_err()
            .contains("quotation"));
        assert!(check_template("../quotation", "x").is_err());
        assert!(check_template("quotation", "  \n").is_err());
        assert!(check_template("quotation", "a\0b").is_err());
        assert!(check_template("quotation", &"x".repeat(MAX_TEMPLATE_BYTES + 1)).is_err());
    }

    #[test]
    fn what_typst_said_is_shown_without_the_working_folder() {
        let said = typst_message(
            "error: unclosed delimiter\n  ┌─ /tmp/x1/main.typ:2:9\n",
            Path::new("/tmp/x1"),
        );
        assert_eq!(said, "error: unclosed delimiter\n  ┌─ main.typ:2:9");
        let long = typst_message(&"é".repeat(5000), Path::new("/tmp/x1"));
        assert_eq!(long.chars().count(), 1203);
    }

    fn typst_installed() -> bool {
        let bin = std::env::var("TYPST_BIN").unwrap_or_else(|_| "typst".into());
        let found = std::process::Command::new(bin)
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success());
        assert!(
            found || std::env::var_os("CI").is_none(),
            "typst is not installed: set TYPST_BIN"
        );
        found
    }

    fn test_config() -> DocumentConfig {
        DocumentConfig {
            typst_bin: std::env::var("TYPST_BIN")
                .unwrap_or_else(|_| "typst".into())
                .into(),
            template_dir: concat!(env!("CARGO_MANIFEST_DIR"), "/../../templates").into(),
        }
    }

    #[test]
    fn every_template_has_sample_data() {
        for name in TEMPLATE_NAMES {
            let data = sample_data(name).unwrap_or_else(|| panic!("no sample for {name}"));
            assert!(data["language"].is_string(), "{name}");
        }
        assert!(sample_data("nothing").is_none());
    }

    #[tokio::test]
    async fn every_shipped_template_makes_a_document_of_its_sample() {
        if !typst_installed() {
            eprintln!("typst not installed; skipping");
            return;
        }
        let config = test_config();
        for language in ["en", "nl"] {
            let labels =
                Catalogue::shipped(tradocraft_core::translations::Domain::Documents, language);
            for name in TEMPLATE_NAMES {
                let source = shipped_source(&config, name).await.unwrap();
                let pdf = render_preview(&config, name, &source, &labels, language)
                    .await
                    .unwrap_or_else(|e| panic!("{name} in {language}: {e:#}"));
                assert!(pdf.starts_with(b"%PDF"), "{name}");
            }
        }
    }

    #[tokio::test]
    async fn a_mistake_in_a_previewed_source_is_told() {
        if !typst_installed() {
            eprintln!("typst not installed; skipping");
            return;
        }
        let labels = Catalogue::shipped(tradocraft_core::translations::Domain::Documents, "en");
        let err = render_preview(&test_config(), "quotation", "#nonsense(", &labels, "en")
            .await
            .unwrap_err();
        let told = err.chain().find_map(|c| c.downcast_ref::<Repairable>());
        assert!(
            told.is_some_and(|r| r.0.contains("Typst says: error")),
            "{err:#}"
        );
    }

    #[test]
    fn every_template_name_is_a_shipped_file() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../templates");
        let mut shipped: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .filter_map(|e| {
                e.ok()?
                    .file_name()
                    .to_str()?
                    .strip_suffix(".typ")
                    .map(String::from)
            })
            .collect();
        shipped.sort();
        assert_eq!(shipped, TEMPLATE_NAMES);
    }

    #[test]
    fn amounts_use_belgian_notation() {
        assert_eq!(format_amount(dec!(0)), "0,00");
        assert_eq!(format_amount(dec!(12.5)), "12,50");
        assert_eq!(format_amount(dec!(999.999)), "1.000,00");
        assert_eq!(format_amount(dec!(1234567.891)), "1.234.567,89");
        assert_eq!(format_amount(dec!(-1234.5)), "-1.234,50");
    }

    #[test]
    fn unit_prices_keep_significant_decimals() {
        assert_eq!(format_unit_price(dec!(12.5000)), "12,50");
        assert_eq!(format_unit_price(dec!(0.3125)), "0,3125");
        assert_eq!(format_unit_price(dec!(1500)), "1.500,00");
    }

    #[test]
    fn numbers_drop_trailing_zeros() {
        assert_eq!(format_number(dec!(2.0000)), "2");
        assert_eq!(format_number(dec!(2.5)), "2,5");
        assert_eq!(format_number(dec!(1000)), "1.000");
    }
}
