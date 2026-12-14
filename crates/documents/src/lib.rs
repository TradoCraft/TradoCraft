//! PDF rendering with Typst.
//!
//! Templates live in `templates/*.typ` and read their data from `data.json`. A company may
//! have its own source for a template in the database, which then replaces the file (ADR 0114).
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

pub mod price_list;

/// The documents a template exists for: the names of the shipped `templates/<name>.typ`.
pub const TEMPLATE_NAMES: [&str; 8] = [
    "customer_invoice",
    "delivery_note",
    "order_confirmation",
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

    let child = tokio::process::Command::new(&config.typst_bin)
        .arg("compile")
        .arg("--root")
        .arg(work.path())
        .arg(&main)
        .arg(&out)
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

#[cfg(test)]
mod tests {
    use super::*;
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
