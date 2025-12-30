use anyhow::{Context, Result};
use std::path::PathBuf;
use std::process::Command;

pub fn open(path: &PathBuf) -> Result<()> {
    let path_str = path.to_str().context("Invalid UTF-8")?;

    #[cfg(target_os = "linux")]
    Command::new("xdg-open").arg(path_str).spawn()?;

    #[cfg(target_os = "macos")]
    Command::new("open").arg(path_str).spawn()?;

    #[cfg(target_os = "windows")]
    Command::new("cmd")
        .args(&["/C", "start", "", path_str])
        .spawn()?;

    Ok(())
}
