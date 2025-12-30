use crate::model::Snippet;
use crate::store::Store;
use crate::util::browser;
use anyhow::{Context, Result};
use askama::Template;
use colored::*;
use std::fs;

#[derive(Template)]
#[template(path = "report.html")]
struct ReportTemplate<'a> {
    snippets: &'a [Snippet],
    total_count: usize,
}

pub fn run(store: &Store) -> Result<()> {
    if store.snippets().is_empty() {
        println!(
            "{}",
            "No snippets to view. Use 'kdb add' to create one.".yellow()
        );
        return Ok(());
    }

    println!("{}", "Generating HTML report...".blue());
    let report_path = std::env::temp_dir().join("kdb-report.html");

    let template = ReportTemplate {
        snippets: store.snippets(), // Patch: Use getter, not direct field access
        total_count: store.snippets().len(),
    };

    let html = template.render().context("Failed to render HTML report")?;
    fs::write(&report_path, html).context("Failed to write HTML report")?;

    println!("✓ Report generated at: {}", report_path.display());
    println!("{}", "Opening in default browser...".green());
    browser::open(&report_path)?;
    Ok(())
}
