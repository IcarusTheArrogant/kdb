use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "kdb")]
#[command(about = "Knowledge Database for CLI Snippets", long_about = None)]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Add a new snippet
    Add,
    /// Edit an existing snippet
    Edit,
    /// Search and select snippets interactively
    Search,
    /// List all snippets
    List,
    /// Delete a snippet
    Delete,
    /// Generate and open a report in the browser
    View,
    /// Manually trigger a sync with remote repository
    Sync,
    /// Configure background auto-sync via Systemd
    Autosync {
        /// Interval (e.g., "1h", "30m", "10s")
        #[arg(short, long, default_value = "1h")]
        interval: String,
        /// Turn off auto-sync
        #[arg(long)]
        off: bool,
    },
}
