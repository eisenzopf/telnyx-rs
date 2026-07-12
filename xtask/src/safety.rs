//! Safety classification for live testing.
//!
//! Every one of the spec's operations gets a safety class that decides how it
//! may be exercised against production (see CONTRIBUTING.md):
//!
//! - **S0** read — GET, no side effects, no per-call billing → read tier
//! - **S1** reversible-write — free account-local config CRUD → write tier
//! - **S2** billable-benign — small bounded cost, own-number-only → spend tier
//! - **S3** never-automate — everything else → `examples/` runbooks only
//!
//! Classification is a **total, fail-safe function**: a committed manifest
//! (`spec/safety-classes.txt`) overrides; otherwise GET ⇒ S0 and any write ⇒
//! S3. New spec operations are therefore safe by default. GETs can only be
//! demoted (S2/S3/`live-skip`), never promoted.

use crate::generate::normalize_template;
use crate::{Result, repo_root, spec};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    S0,
    S1,
    S2,
    S3,
    /// An S0 op deliberately excluded from the generated read sweep.
    LiveSkip,
}

impl Class {
    fn parse(s: &str) -> Option<Class> {
        match s {
            "S1" => Some(Class::S1),
            "S2" => Some(Class::S2),
            "S3" => Some(Class::S3),
            "live-skip" => Some(Class::LiveSkip),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Class::S0 => "S0",
            Class::S1 => "S1",
            Class::S2 => "S2",
            Class::S3 => "S3",
            Class::LiveSkip => "live-skip",
        }
    }
}

pub struct Entry {
    pub class: Class,
    pub justification: String,
    pub line: usize,
}

/// Key form everywhere: `"METHOD /normalized/{}/path"`.
pub struct Manifest {
    pub entries: BTreeMap<String, Entry>,
}

pub fn manifest_path() -> std::path::PathBuf {
    repo_root().join("spec/safety-classes.txt")
}

/// Parse the manifest. A missing file is an empty manifest (everything
/// defaults). Structural problems are hard errors.
pub fn load_manifest() -> Result<Manifest> {
    let mut entries = BTreeMap::new();
    let Ok(text) = fs::read_to_string(manifest_path()) else {
        return Ok(Manifest { entries });
    };
    let mut errors = Vec::new();
    for (idx, raw) in text.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (body, justification) = match line.split_once('#') {
            Some((b, j)) if !j.trim().is_empty() => (b.trim(), j.trim().to_string()),
            _ => {
                errors.push(format!(
                    "line {line_no}: every entry needs a `# justification`"
                ));
                continue;
            }
        };
        let mut parts = body.split_whitespace();
        let (Some(class_s), Some(method), Some(path)) = (parts.next(), parts.next(), parts.next())
        else {
            errors.push(format!(
                "line {line_no}: expected `<class> <METHOD> <path> # justification`"
            ));
            continue;
        };
        let Some(class) = Class::parse(class_s) else {
            errors.push(format!(
                "line {line_no}: unknown class `{class_s}` (S1|S2|S3|live-skip; S0 is implicit for GETs)"
            ));
            continue;
        };
        if !matches!(method, "GET" | "POST" | "PATCH" | "PUT" | "DELETE") {
            errors.push(format!("line {line_no}: unknown method `{method}`"));
            continue;
        }
        if class == Class::S1 && method == "GET" {
            errors.push(format!(
                "line {line_no}: S1 (reversible-write) cannot apply to a GET"
            ));
            continue;
        }
        if class == Class::LiveSkip && method != "GET" {
            errors.push(format!(
                "line {line_no}: live-skip only applies to GETs (writes are never swept)"
            ));
            continue;
        }
        let key = format!("{method} {}", normalize_template(path));
        if entries
            .insert(
                key.clone(),
                Entry {
                    class,
                    justification,
                    line: line_no,
                },
            )
            .is_some()
        {
            errors.push(format!("line {line_no}: duplicate entry for `{key}`"));
        }
    }
    if errors.is_empty() {
        Ok(Manifest { entries })
    } else {
        Err(format!(
            "spec/safety-classes.txt is invalid:\n  {}",
            errors.join("\n  ")
        )
        .into())
    }
}

impl Manifest {
    /// The total classification function. Fail-safe: unknown write ⇒ S3.
    pub fn classify(&self, method: &str, normalized_path: &str) -> Class {
        let key = format!("{method} {normalized_path}");
        if let Some(entry) = self.entries.get(&key) {
            return entry.class;
        }
        if method == "GET" {
            Class::S0
        } else {
            Class::S3
        }
    }
}

/// Every `METHOD /normalized/path` in the pinned spec.
fn spec_ops(spec_v: &Value) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    if let Some(paths) = spec_v.get("paths").and_then(Value::as_object) {
        for (path, item) in paths {
            for method in spec::METHODS {
                if item.get(method).is_some() {
                    out.insert(format!(
                        "{} {}",
                        method.to_uppercase(),
                        normalize_template(path)
                    ));
                }
            }
        }
    }
    out
}

/// Validate the manifest against the pinned spec and (in strict mode) refuse
/// unreviewed seeds. Called by `cargo xtask generate` (non-strict) and
/// `cargo xtask safety [--strict]` / CI (strict).
pub fn validate(spec_v: &Value, manifest: &Manifest, strict: bool) -> Result {
    let ops = spec_ops(spec_v);
    let mut errors = Vec::new();
    let mut unreviewed = 0usize;
    for (key, entry) in &manifest.entries {
        if !ops.contains(key) {
            errors.push(format!(
                "line {}: `{key}` is not in the pinned spec — stale entry (spec bump?)",
                entry.line
            ));
        }
        if entry.justification.contains("SEED(unreviewed)") {
            unreviewed += 1;
            if strict {
                errors.push(format!(
                    "line {}: `{key}` still carries SEED(unreviewed) — review it and write a real justification",
                    entry.line
                ));
            }
        }
    }

    // Census.
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    let mut demoted_gets = 0usize;
    for op in &ops {
        let (method, path) = op.split_once(' ').unwrap_or(("GET", op));
        let class = manifest.classify(method, path);
        *counts.entry(class.as_str()).or_default() += 1;
        if method == "GET" && class != Class::S0 {
            demoted_gets += 1;
        }
    }
    println!(
        "safety census over {} spec ops: {} (demoted GETs: {demoted_gets}, unreviewed seeds: {unreviewed})",
        ops.len(),
        counts
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join(", ")
    );

    if strict {
        errors.extend(marker_cross_check(manifest)?);
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(format!("safety validation failed:\n  {}", errors.join("\n  ")).into())
    }
}

/// Cross-check `/// covers: METHOD /path (Sx)` markers in hand-written live
/// tests against the manifest: a live test exercising an op whose class
/// disagrees with its marker is a build failure.
fn marker_cross_check(manifest: &Manifest) -> Result<Vec<String>> {
    let mut errors = Vec::new();
    let live_dir = repo_root().join("telnyx/tests/live");
    let Ok(read_dir) = fs::read_dir(&live_dir) else {
        return Ok(errors); // live dir not built yet
    };
    for entry in read_dir {
        let path = entry?.path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if !name.ends_with(".rs") || name == "generated_read_sweep.rs" {
            continue;
        }
        let text = fs::read_to_string(&path)?;
        for (idx, line) in text.lines().enumerate() {
            let Some(rest) = line.trim().strip_prefix("/// covers: ") else {
                continue;
            };
            // "METHOD /path (Sx)"
            let Some((op, class_part)) = rest.rsplit_once(" (") else {
                errors.push(format!("{name}:{}: malformed covers marker", idx + 1));
                continue;
            };
            let claimed = class_part.trim_end_matches(')');
            let Some((method, p)) = op.split_once(' ') else {
                errors.push(format!("{name}:{}: malformed covers marker", idx + 1));
                continue;
            };
            let actual = manifest.classify(method, &normalize_template(p));
            let matches = match claimed {
                "S0" => actual == Class::S0,
                "S1" => actual == Class::S1,
                "S2" => actual == Class::S2,
                other => {
                    errors.push(format!(
                        "{name}:{}: covers marker claims `{other}` — live tests may only cover S0/S1/S2",
                        idx + 1
                    ));
                    continue;
                }
            };
            if !matches {
                errors.push(format!(
                    "{name}:{}: `{op}` is classified {} but the test claims {claimed}",
                    idx + 1,
                    actual.as_str()
                ));
            }
        }
    }
    Ok(errors)
}

/// Seed the manifest (only if absent) with the known-safe families, each line
/// marked `SEED(unreviewed)` so `--strict` forces human review.
pub fn seed(spec_v: &Value) -> Result {
    let path = manifest_path();
    if path.exists() {
        return Err("spec/safety-classes.txt already exists — refusing to overwrite".into());
    }
    let ops = spec_ops(spec_v);
    const S1_FAMILIES: &[&str] = &[
        "/messaging_profiles",
        "/outbound_voice_profiles",
        "/texml_applications",
        "/verify_profiles",
        "/call_control_applications",
        "/credential_connections",
        "/fqdn_connections",
        "/ip_connections",
        "/telephony_credentials",
        "/billing_groups",
        "/sim_card_groups",
        "/addresses",
    ];
    let mut lines = vec![
        "# Safety-class overrides for live testing — see CONTRIBUTING.md.".to_string(),
        "# Grammar:  <S1|S2|S3|live-skip> <METHOD> <path-template>  # justification".to_string(),
        "# Paths use {} placeholders. Anything not listed: GET => S0, any write => S3.".to_string(),
        "# GETs can only be demoted. `live-skip` excludes a GET from the read sweep.".to_string(),
        String::new(),
    ];
    for family in S1_FAMILIES {
        for method in ["POST", "PATCH", "PUT", "DELETE"] {
            for key in [
                format!("{method} {family}"),
                format!("{method} {family}/{{}}"),
            ] {
                if ops.contains(&key) {
                    lines.push(format!("S1 {key}  # SEED(unreviewed): free config CRUD"));
                }
            }
        }
    }
    lines.push(String::new());
    lines.push(
        "S2 POST /verifications/sms  # SEED(unreviewed): ~5c, own verified number only".into(),
    );
    lines.push(
        "S2 GET /number_lookup/{}  # SEED(unreviewed): billed when data sets requested".into(),
    );
    lines.push("S2 POST /ai/chat/completions  # SEED(unreviewed): ~1c capped completion".into());
    lines.push(String::new());
    lines.push("live-skip GET /oauth/authorize  # SEED(unreviewed): interactive OAuth page".into());
    fs::write(&path, lines.join("\n") + "\n")?;
    println!(
        "seeded {} — review every SEED(unreviewed) line",
        path.display()
    );
    Ok(())
}

pub fn safety_cmd(strict: bool, do_seed: bool) -> Result {
    let spec_v = spec::load()?;
    if do_seed {
        return seed(&spec_v);
    }
    let manifest = load_manifest()?;
    validate(&spec_v, &manifest, strict)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest_from(lines: &[(&str, Class)]) -> Manifest {
        let entries = lines
            .iter()
            .enumerate()
            .map(|(i, (key, class))| {
                (
                    key.to_string(),
                    Entry {
                        class: *class,
                        justification: "test".into(),
                        line: i + 1,
                    },
                )
            })
            .collect();
        Manifest { entries }
    }

    #[test]
    fn classification_is_fail_safe() {
        let m = manifest_from(&[
            ("POST /messaging_profiles", Class::S1),
            ("GET /number_lookup/{}", Class::S2),
        ]);
        // Manifest wins.
        assert_eq!(m.classify("POST", "/messaging_profiles"), Class::S1);
        // GET demotion works.
        assert_eq!(m.classify("GET", "/number_lookup/{}"), Class::S2);
        // Unlisted GET => S0.
        assert_eq!(m.classify("GET", "/balance"), Class::S0);
        // Unlisted write => S3, always.
        assert_eq!(m.classify("POST", "/messages"), Class::S3);
        assert_eq!(m.classify("DELETE", "/phone_numbers/{}"), Class::S3);
    }
}
