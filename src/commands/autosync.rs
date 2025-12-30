use anyhow::{Context, Result};
use colored::*;
use directories::BaseDirs;
use std::env;
use std::fs;
use std::process::Command;

fn validate_interval(interval: &str) -> Result<()> {
    let valid_suffixes = ["us", "ms", "s", "min", "h", "d", "w", "M", "y"];
    let has_valid_format = valid_suffixes.iter().any(|&suffix| {
        if let Some(stripped) = interval.strip_suffix(suffix) {
            !stripped.is_empty() && stripped.chars().all(|c| c.is_ascii_digit())
        } else {
            false
        }
    });

    if !has_valid_format {
        return Err(anyhow::anyhow!("Invalid interval format: '{}'", interval));
    }
    Ok(())
}

pub fn run(interval: &str, off: bool) -> Result<()> {
    let base_dirs = BaseDirs::new().context("Could not determine base directories")?;
    let systemd_user_dir = base_dirs.config_dir().join("systemd/user");

    fs::create_dir_all(&systemd_user_dir).context("Failed to create systemd user directory")?;
    let service_path = systemd_user_dir.join("kdb-sync.service");
    let timer_path = systemd_user_dir.join("kdb-sync.timer");

    if off {
        println!("{}", "Disabling auto-sync...".yellow());
        let _ = Command::new("systemctl")
            .args(["--user", "stop", "kdb-sync.timer"])
            .output();
        let _ = Command::new("systemctl")
            .args(["--user", "disable", "kdb-sync.timer"])
            .output();
        if service_path.exists() {
            fs::remove_file(&service_path)?;
        }
        if timer_path.exists() {
            fs::remove_file(&timer_path)?;
        }
        let _ = Command::new("systemctl")
            .args(["--user", "daemon-reload"])
            .output();
        println!("{}", "✓ Auto-sync disabled.".red().bold());
        return Ok(());
    }

    validate_interval(interval)?;
    println!(
        "{}",
        format!("Configuring auto-sync every {}...", interval).blue()
    );
    let current_exe = env::current_exe().context("Failed to get executable")?;
    let exe_str = current_exe.to_str().context("Invalid path")?;

    let service_content = format!(
        r#"[Unit]
Description=KDB Knowledge Database Auto-Sync
[Service]
Type=oneshot
ExecStart="{}" sync
StandardOutput=journal
StandardError=journal
"#,
        exe_str
    );
    fs::write(&service_path, service_content)?;

    let timer_content = format!(
        r#"[Unit]
Description=Run KDB sync periodically
[Timer]
OnBootSec=10min
OnUnitActiveSec={}
Persistent=true
[Install]
WantedBy=timers.target
"#,
        interval
    );
    fs::write(&timer_path, timer_content)?;

    Command::new("systemctl")
        .args(["--user", "daemon-reload"])
        .output()?;
    let status = Command::new("systemctl")
        .args(["--user", "enable", "--now", "kdb-sync.timer"])
        .status()?;

    if status.success() {
        println!("{}", "✓ Auto-sync enabled.".green().bold());
    } else {
        return Err(anyhow::anyhow!("Failed to enable timer. Check logs."));
    }
    Ok(())
}
