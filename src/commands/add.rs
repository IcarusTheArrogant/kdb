use crate::model::Snippet;
use crate::store::Store;
use anyhow::{Context, Result};
use colored::*;
use inquire::{Editor, Text}; // Added Editor

pub fn run(store: &mut Store) -> Result<()> {
    println!("{}", "Adding new snippet...".green());

    let description = Text::new("Description:")
        .with_help_message("Short summary of what this does")
        .prompt()
        .context("Failed to get description input")?;

    // CHANGE: Use Editor instead of Text for multi-line support
    let command = Editor::new("Command/Data:")
        .with_help_message("Opens your default editor. Save and close to submit.")
        .prompt()
        .context("Failed to get command input")?;

    // Safety check: Don't save empty commands
    if command.trim().is_empty() {
        println!("{}", "Command cannot be empty. Aborted.".red());
        return Ok(());
    }

    let tags_input = Text::new("Tags (comma separated):")
        .with_default("misc")
        .prompt()
        .context("Failed to get tags input")?;

    let tags: Vec<String> = tags_input
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let snippet = Snippet::new(description, command, tags);
    store.add(snippet)?;

    println!("{}", "✓ Snippet saved successfully.".green().bold());
    Ok(())
}
