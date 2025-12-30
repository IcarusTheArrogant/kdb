use crate::model::Snippet;
use crate::store::Store;
use anyhow::{Context, Result};
use colored::*;
use inquire::Text;

pub fn run(store: &mut Store) -> Result<()> {
    println!("{}", "Adding new snippet...".green());
    let description = Text::new("Description:").prompt().context("Failed input")?;
    let command = Text::new("Command/Data:")
        .prompt()
        .context("Failed input")?;
    let tags_input = Text::new("Tags (comma separated):")
        .with_default("misc")
        .prompt()?;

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
