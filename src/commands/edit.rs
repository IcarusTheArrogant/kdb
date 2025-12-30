use crate::model::Snippet;
use crate::store::Store;
use crate::ui;
use anyhow::{Context, Result};
use colored::*;
use inquire::Text;

pub fn run(store: &mut Store) -> Result<()> {
    if store.snippets().is_empty() {
        println!(
            "{}",
            "No snippets to edit. Use 'kdb add' to create one.".yellow()
        );
        return Ok(());
    }

    println!("{}", "Select snippet to edit...".blue());
    let snippet_id = ui::selector::select_snippet(store.snippets())?;
    let snippet = store.find_by_id(snippet_id).context("Snippet not found")?;

    println!("\n{}", "Editing snippet:".green().bold());
    println!("  Current: {}", snippet.description.cyan());

    let description = Text::new("Description:")
        .with_default(&snippet.description)
        .prompt()?;

    let command = Text::new("Command/Data:")
        .with_default(&snippet.command)
        .prompt()?;

    let tags_str = snippet.tags.join(", ");
    let tags_input = Text::new("Tags (comma separated):")
        .with_default(&tags_str)
        .prompt()?;

    let tags: Vec<String> = tags_input
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let updated_snippet = Snippet {
        id: snippet_id,
        description,
        command,
        tags,
        created_at: snippet.created_at,
    };

    store.update(snippet_id, updated_snippet)?;
    println!("{}", "✓ Snippet updated successfully.".green().bold());
    Ok(())
}
