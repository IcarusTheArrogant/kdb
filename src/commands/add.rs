use crate::model::Snippet;
use crate::store::Store;
use anyhow::{Context, Result};
use colored::*;
use inquire::{Editor, Text};

pub fn run(store: &mut Store) -> Result<()> {
    println!("{}", "Adding new snippet...".green());

    let description = Text::new("Description:")
        .with_help_message("Short summary of what this does")
        .prompt()
        .context("Failed to get description input")?;

    // LOGIC: Text prompt first. If empty, launch Editor.
    let cmd_input = Text::new("Command:")
        .with_help_message("Type command OR press Enter to open default editor")
        .prompt()
        .context("Failed to get command input")?;

    let command = if cmd_input.trim().is_empty() {
        Editor::new("Command (Editor Mode):")
            .with_help_message("Save and close file to submit.")
            .prompt()
            .context("Failed to open editor")?
    } else {
        cmd_input
    };

    // Safety check: Don't save empty commands (if they opened editor and saved nothing)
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
