use crate::store::Store;
use crate::util::git;
use anyhow::Result;
use colored::*;

const GIT_COMMIT_MESSAGE: &str = "Auto-sync from kdb";
const SNIPPETS_FILE: &str = "snippets.json";

pub fn run(store: &Store) -> Result<()> {
    println!("{}", "Syncing with remote repository...".blue().bold());
    let git_dir = store.dir.join(".git");
    if !git_dir.exists() {
        return Err(anyhow::anyhow!(
            "Git repository not initialized in {}\nPlease run 'git init' and setup remote.",
            store.dir.display()
        ));
    }

    // Only stage the snippets file
    git::run_cmd(&store.dir, &["add", SNIPPETS_FILE])?;

    let status = git::run_cmd(&store.dir, &["status", "--porcelain"])?;
    if !status.trim().is_empty() {
        println!("  → Committing changes...");
        let _ = git::run_cmd(&store.dir, &["commit", "-m", GIT_COMMIT_MESSAGE]);
    }

    println!("  → Pulling remote changes...");
    git::run_cmd(&store.dir, &["pull", "--rebase"])?;
    println!("  → Pushing to remote...");
    git::run_cmd(&store.dir, &["push"])?;

    println!("{}", "✓ Sync complete.".green().bold());
    Ok(())
}
