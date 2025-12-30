use crate::model::Snippet;
use anyhow::{Context, Result};
use skim::prelude::*;
use std::sync::Arc;
use uuid::Uuid;

pub fn select_snippet(snippets: &[Snippet]) -> Result<Uuid> {
    let options = SkimOptionsBuilder::default()
        .height(Some("50%"))
        .multi(false)
        .prompt(Some("Select snippet: "))
        .build()
        .map_err(|e| anyhow::anyhow!("Skim error: {}", e))?;

    let (tx, rx): (SkimItemSender, SkimItemReceiver) = unbounded();
    for snippet in snippets {
        let _ = tx.send(Arc::new(snippet.clone()));
    }
    drop(tx);

    let output = Skim::run_with(&options, Some(rx)).context("Skim failed")?;
    if output.is_abort {
        return Err(anyhow::anyhow!("Cancelled"));
    }

    let item = output.selected_items.first().context("No selection")?;
    let snippet = (**item)
        .as_any()
        .downcast_ref::<Snippet>()
        .context("Downcast failed")?;
    Ok(snippet.id)
}
