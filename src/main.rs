mod cli;
mod commands;
mod model;
mod store;
mod ui;
mod util;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use store::Store;

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Autosync { interval, off } => {
            commands::autosync::run(&interval, off)?;
        }
        _ => {
            let mut store = Store::load()?;
            commands::dispatch(cli.command, &mut store)?;
        }
    }
    Ok(())
}
