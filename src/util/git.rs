use anyhow::{Context, Result};
use std::path::PathBuf;
use std::process::Command;

pub fn run_cmd(dir: &PathBuf, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .context(format!("Failed to execute git {}", args.join(" ")))?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(anyhow::anyhow!("Git error:\n{}", stderr));
    }
    Ok(stdout)
}
