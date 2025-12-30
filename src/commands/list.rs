use crate::store::Store;
use anyhow::Result;
use colored::*;

pub fn run(store: &Store) -> Result<()> {
    let snippets = store.snippets();
    if snippets.is_empty() {
        println!(
            "{}",
            "No snippets found. Use 'kdb add' to create one.".yellow()
        );
        return Ok(());
    }

    println!(
        "\n{:<40} {:<40} {:<20}",
        "Description".bold(),
        "Command".bold(),
        "Tags".bold()
    );
    println!("{}", "-".repeat(100));

    for snippet in store.snippets_sorted() {
        let desc: String = snippet.description.chars().take(37).collect();
        let desc = if snippet.description.len() > 37 {
            format!("{}...", desc)
        } else {
            desc
        };

        let cmd: String = snippet.command.chars().take(37).collect();
        let cmd = if snippet.command.len() > 37 {
            format!("{}...", cmd)
        } else {
            cmd
        };

        let tags: String = snippet.tags.join(", ").chars().take(17).collect();
        let tags = if snippet.tags.join(", ").len() > 17 {
            format!("{}...", tags)
        } else {
            tags
        };

        println!("{:<40} {:<40} {:<20}", desc, cmd, tags);
    }
    println!("\n{} {}", "Total:".bold(), snippets.len());
    Ok(())
}
