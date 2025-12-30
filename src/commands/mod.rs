pub mod add;
pub mod autosync;
pub mod delete;
pub mod edit;
pub mod list;
pub mod search;
pub mod sync;
pub mod view;

use crate::cli::Commands;
use crate::store::Store;
use anyhow::Result;

pub fn dispatch(command: Commands, store: &mut Store) -> Result<()> {
    match command {
        Commands::Add => add::run(store),
        Commands::Edit => edit::run(store),
        Commands::Search => search::run(store),
        Commands::List => list::run(store),
        Commands::Delete => delete::run(store),
        Commands::View => view::run(store),
        Commands::Sync => sync::run(store),
        Commands::Autosync { .. } => unreachable!("Handled in main"),
    }
}
