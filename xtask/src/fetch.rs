//! Spec download + SHA pinning. The upstream spec syncs multiple times per day,
//! so everything derived from it must come from the commit pinned in spec/SPEC_SHA.

use crate::{Result, repo_root};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::time::Duration;

const REPO: &str = "team-telnyx/openapi";
const SPEC_PATH_IN_REPO: &str = "openapi/spec3.json";

pub struct Pin {
    pub commit: String,
    pub sha256: String,
}

pub fn pin_file() -> PathBuf {
    repo_root().join("spec/SPEC_SHA")
}

pub fn spec_file() -> PathBuf {
    repo_root().join("spec/spec3.json")
}

pub fn read_pin() -> Result<Pin> {
    let path = pin_file();
    let text =
        fs::read_to_string(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let mut commit = None;
    let mut sha256 = None;
    for line in text.lines() {
        let line = line.trim();
        if let Some(v) = line.strip_prefix("commit =") {
            commit = Some(v.trim().to_string());
        } else if let Some(v) = line.strip_prefix("sha256 =") {
            sha256 = Some(v.trim().to_string());
        }
    }
    Ok(Pin {
        commit: commit.ok_or("spec/SPEC_SHA is missing a `commit =` line")?,
        sha256: sha256.ok_or("spec/SPEC_SHA is missing a `sha256 =` line")?,
    })
}

fn write_pin(pin: &Pin) -> Result {
    let contents = format!(
        "# Pinned commit of github.com/team-telnyx/openapi used for scaffolding and fixtures.\n\
         # The upstream spec is auto-synced multiple times per day; never scaffold from a\n\
         # floating ref. Update the pin with: cargo xtask bump-spec --latest\n\
         commit = {}\n\
         sha256 = {}\n",
        pin.commit, pin.sha256
    );
    fs::write(pin_file(), contents)?;
    Ok(())
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(300))
        .user_agent("telnyx-rs-xtask")
        .build()
}

fn download(commit: &str) -> Result<Vec<u8>> {
    let url = format!("https://raw.githubusercontent.com/{REPO}/{commit}/{SPEC_PATH_IN_REPO}");
    eprintln!("downloading {url}");
    let resp = agent().get(&url).call()?;
    let mut bytes = Vec::with_capacity(6 * 1024 * 1024);
    // The spec is ~5.3 MB; cap the read defensively.
    resp.into_reader()
        .take(64 * 1024 * 1024)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Download the spec at an arbitrary commit (used by `drift`).
pub fn download_at(commit: &str) -> Result<Vec<u8>> {
    download(commit)
}

fn hex_digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub fn fetch_spec() -> Result {
    let pin = read_pin()?;
    if let Ok(existing) = fs::read(spec_file()) {
        if hex_digest(&existing) == pin.sha256 {
            eprintln!("spec/spec3.json already matches the pinned sha256 — nothing to do");
            return Ok(());
        }
    }
    let bytes = download(&pin.commit)?;
    let digest = hex_digest(&bytes);
    if digest != pin.sha256 {
        return Err(format!(
            "sha256 mismatch for commit {}\n  pinned:     {}\n  downloaded: {}\n\
             If the pin was edited by hand, re-pin with `cargo xtask bump-spec --sha {}`.",
            pin.commit, pin.sha256, digest, pin.commit
        )
        .into());
    }
    fs::write(spec_file(), &bytes)?;
    eprintln!(
        "wrote spec/spec3.json ({} bytes, sha256 verified)",
        bytes.len()
    );
    Ok(())
}

pub fn bump_spec(sha: Option<String>, latest: bool) -> Result {
    let commit = match (sha, latest) {
        (Some(s), false) => s,
        (None, true) => latest_commit()?,
        (Some(_), true) => return Err("pass either --sha <SHA> or --latest, not both".into()),
        (None, false) => return Err("pass --sha <SHA> or --latest".into()),
    };
    let bytes = download(&commit)?;
    let digest = hex_digest(&bytes);
    fs::write(spec_file(), &bytes)?;
    write_pin(&Pin {
        commit: commit.clone(),
        sha256: digest.clone(),
    })?;
    eprintln!(
        "pinned commit {commit}\nsha256 {digest}\nwrote spec/spec3.json ({} bytes)",
        bytes.len()
    );
    eprintln!("run `cargo xtask drift <tag>` for shipped tags to review upstream changes");
    Ok(())
}

pub fn latest_commit() -> Result<String> {
    let url = format!("https://api.github.com/repos/{REPO}/commits/master");
    let resp = agent().get(&url).call()?;
    let v: serde_json::Value = serde_json::from_reader(resp.into_reader())?;
    Ok(v.get("sha")
        .and_then(|s| s.as_str())
        .ok_or("GitHub API response had no `sha` field")?
        .to_string())
}
