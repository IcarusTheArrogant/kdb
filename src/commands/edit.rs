use crate::model::Snippet;
use crate::store::Store;
use crate::ui;
use anyhow::{Context, Result};
use colored::*;
use inquire::{Editor, Text}; // Added Editor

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
    println!("  Current Description: {}", snippet.description.cyan());

    let description = Text::new("Description:")
        .with_default(&snippet.description)
        .prompt()?;

    // CHANGE: Use Editor to preserve multi-line formatting
    let command = Editor::new("Command/Data:")
        .with_predefined_text(&snippet.command) // Pre-fill with existing command
        .with_help_message("Opens editor. Save and close to update.")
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
