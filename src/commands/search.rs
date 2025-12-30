use crate::store::Store;
use crate::ui;
use anyhow::{Context, Result};
use arboard::Clipboard;
use colored::*;
use std::io::Write;
use std::process::{Command, Stdio};

pub fn run(store: &Store) -> Result<()> {
    if store.snippets().is_empty() {
        println!(
            "{}",
            "No snippets found. Use 'kdb add' to create one.".yellow()
        );
        return Ok(());
    }

    // 1. Select the snippet
    let snippet = store.select_and_get(|snippets| ui::selector::select_snippet(snippets))?;

    // 2. Try to copy safely (Linux persistence fix)
    copy_to_clipboard_robust(&snippet.command)?;

    // 3. Output
    println!("\n{}", "--- Selected Snippet ---".dimmed());
    println!("{} {}", "Description:".bold(), snippet.description.cyan());
    println!("{} {}", "Command:".bold(), snippet.command.green().bold());
    println!("{} {}", "Tags:".bold(), snippet.tags.join(", ").yellow());
    println!("\n{}", "✓ Copied to clipboard!".green().reversed());
    Ok(())
}

fn copy_to_clipboard_robust(text: &str) -> Result<()> {
    // STRATEGY 1: Wayland (wl-copy)
    // Most robust on Fedora/Niri. Handles lifecycle correctly.
    if std::env::var("WAYLAND_DISPLAY").is_ok() {
        if let Ok(mut child) = Command::new("wl-copy").stdin(Stdio::piped()).spawn() {
            if let Some(mut stdin) = child.stdin.take() {
                stdin.write_all(text.as_bytes())?;
            }
            child.wait()?; // Wait for wl-copy to accept the data
            return Ok(());
        }
    }

    // STRATEGY 2: X11 (xclip)
    // Robust on ZorinOS/Ubuntu (if X11)
    if std::env::var("DISPLAY").is_ok() {
        // Try xclip -selection clipboard
        if let Ok(mut child) = Command::new("xclip")
            .arg("-selection")
            .arg("clipboard")
            .stdin(Stdio::piped())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                stdin.write_all(text.as_bytes())?;
            }
            child.wait()?;
            return Ok(());
        }
    }

    // STRATEGY 3: Arboard (Fallback)
    // Works on macOS/Windows, but flaky on Linux due to process exit
    let mut clipboard = Clipboard::new().context("Failed to initialize clipboard")?;
    clipboard
        .set_text(text)
        .context("Failed to copy to clipboard")?;

    // Brief sleep to allow Wayland compositor to register the event before we die
    // (Only needed if we fell back to Arboard on Linux)
    #[cfg(target_os = "linux")]
    std::thread::sleep(std::time::Duration::from_millis(100));

    Ok(())
}
