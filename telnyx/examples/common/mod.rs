//! Shared runbook guardrails for the side-effectful examples (the S3 tier —
//! operations that are never automated; see CONTRIBUTING.md).
//!
//! Conventions every side-effectful example follows:
//! 1. print an explicit **plan** (actions, resolved destinations, estimated
//!    cost) before doing anything;
//! 2. require confirmation — `--yes` on the command line, or an interactive
//!    typed `yes` (non-TTY without `--yes` aborts);
//! 3. take every destination/id from **validated env vars** — placeholder
//!    text like `<your-subdomain>` is rejected (that mistake happened);
//! 4. smoke-tag created resources where the API allows it.
#![allow(dead_code)]

use std::io::{BufRead, IsTerminal, Write};

/// Keep in sync with `telnyx/tests/live/harness.rs` — the sweeper keys off it.
pub const SMOKE_PREFIX: &str = "telnyx-rs-smoke-";

pub fn smoke_name(kind: &str) -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{SMOKE_PREFIX}{kind}-{nanos}")
}

/// The printed plan of record for a runbook.
pub struct Plan {
    pub title: &'static str,
    pub actions: Vec<String>,
    pub est_cost: Option<String>,
}

impl Plan {
    /// Print the plan and require confirmation. Returns `Err` (aborting the
    /// runbook) unless the user passed `--yes` or types `yes`.
    pub fn confirm(&self) -> anyhow::Result<()> {
        eprintln!("\n=== {} ===", self.title);
        for (i, action) in self.actions.iter().enumerate() {
            eprintln!("  {}. {action}", i + 1);
        }
        if let Some(cost) = &self.est_cost {
            eprintln!("  estimated cost: {cost}");
        }
        if std::env::args().any(|a| a == "--yes") {
            eprintln!("(--yes given — proceeding)\n");
            return Ok(());
        }
        if !std::io::stdin().is_terminal() {
            anyhow::bail!("refusing to run without confirmation: pass --yes or run interactively");
        }
        eprint!("\nType `yes` to proceed: ");
        std::io::stderr().flush().ok();
        let mut line = String::new();
        std::io::stdin().lock().read_line(&mut line)?;
        if line.trim() != "yes" {
            anyhow::bail!("aborted (you typed {:?})", line.trim());
        }
        Ok(())
    }
}

fn env(name: &str) -> anyhow::Result<String> {
    let value = std::env::var(name)
        .map_err(|_| anyhow::anyhow!("env var {name} is required for this runbook"))?;
    let value = value.trim().to_string();
    if value.is_empty() {
        anyhow::bail!("env var {name} is empty");
    }
    if value.contains('<') || value.contains('>') {
        anyhow::bail!("env var {name} contains placeholder text: {value:?}");
    }
    Ok(value)
}

/// A required env var holding an E.164 phone number.
pub fn env_e164(name: &str) -> anyhow::Result<String> {
    let value = env(name)?;
    let ok = value.starts_with('+')
        && value.len() >= 8
        && value.len() <= 16
        && value[1..].chars().all(|c| c.is_ascii_digit())
        && value.as_bytes()[1] != b'0';
    if !ok {
        anyhow::bail!("env var {name}={value:?} is not E.164 (+15551234567 form)");
    }
    Ok(value)
}

/// A required env var holding an http(s) URL.
pub fn env_url(name: &str) -> anyhow::Result<String> {
    let value = env(name)?;
    if value.contains(char::is_whitespace)
        || (!value.starts_with("http://") && !value.starts_with("https://"))
    {
        anyhow::bail!("env var {name}={value:?} is not an http(s) URL");
    }
    Ok(value)
}

/// A required env var holding an opaque id.
pub fn env_id(name: &str) -> anyhow::Result<String> {
    env(name)
}
