use crate::commands::list;
use crate::store::Store;
use crate::ui;
use anyhow::{Context, Result};
use colored::*;
use inquire::Confirm;

pub fn run(store: &mut Store) -> Result<()> {
    list::run(store)?;
    if store.snippets().is_empty() {
        return Ok(());
    }

    println!("\n{}", "Select snippet to delete...".yellow());
    let snippet_id = ui::selector::select_snippet(store.snippets())?;
    let snippet = store.find_by_id(snippet_id).context("Snippet not found")?;

    println!("\n{}", "You are about to delete:".yellow().bold());
    println!("  {}: {}", "Description".bold(), snippet.description);
    println!("  {}: {}", "Command".bold(), snippet.command);

    if Confirm::new("Are you sure?").with_default(false).prompt()? {
        store.remove_by_id(snippet_id)?;
        println!("{}", "✓ Snippet deleted.".red().bold());
    } else {
        println!("{}", "Deletion cancelled.".yellow());
    }
    Ok(())
}
