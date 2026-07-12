//! Draft-vs-shipped type-conformance lint.
//!
//! The hybrid strategy's one human step — curating scaffolded drafts into
//! `telnyx/src/` — can flatten types (the `simultaneous_ringing` incident:
//! draft said string-enum, shipped code said `bool`, production agreed with
//! the draft). This lint re-scaffolds every shipped tag and flags fields
//! whose *type kind* is irreconcilable between draft and shipped source.
//!
//! Conservative by design: a field name may appear in many structs, so a
//! finding is only reported when NO shipped kind is compatible with ANY
//! draft kind for that name. Deliberate curation choices (String instead of
//! an enum, String instead of chrono) are treated as compatible.

use crate::{Result, render, repo_root, spec};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// Tags whose curated code ships in `telnyx/src`. Unknown names are skipped
/// with a warning (tag names drift upstream too).
const SHIPPED_TAGS: &[&str] = &[
    "Messages",
    "Messaging Profiles",
    "Call Commands",
    "Conference Commands",
    "Call Control Applications",
    "Queue Commands",
    "Phone Numbers",
    "Phone Number Search",
    "Phone Number Orders",
    "Phone Number Reservations",
    "Phone Number Configurations",
    "Number Configurations",
    "Voicemail",
    "Credential Connections",
    "FQDN Connections",
    "IP Connections",
    "Outbound Voice Profiles",
    "Credentials",
    "Verify",
    "Number Lookup",
    "Detail Records",
    "Programmable Fax Commands",
    "TeXML Applications",
    "Media Storage API",
    "Brands",
    "Campaign",
    "Phone Number Campaigns",
    "Porting Orders",
    "Number Portout",
    "SIM Cards",
    "SIM Card Groups",
    "Chat",
];

/// Coarse type shape used for compatibility checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Bool,
    Number,
    Str,
    DateTime,
    /// A named struct/enum type.
    Named,
    /// `serde_json::Value` / maps — compatible with everything.
    Any,
}

fn classify(ty: &str) -> (Kind, bool /* is_list */) {
    let mut t = ty.trim();
    // Unwrap Option<…> layers.
    while let Some(inner) = t.strip_prefix("Option<").and_then(|s| s.strip_suffix('>')) {
        t = inner.trim();
    }
    let mut is_list = false;
    while let Some(inner) = t.strip_prefix("Vec<").and_then(|s| s.strip_suffix('>')) {
        is_list = true;
        t = inner.trim();
    }
    let kind = if t == "bool" {
        Kind::Bool
    } else if matches!(
        t,
        "i8" | "i16" | "i32" | "i64" | "u8" | "u16" | "u32" | "u64" | "f32" | "f64" | "usize"
    ) {
        Kind::Number
    } else if t == "String" || t == "&str" {
        Kind::Str
    } else if t.contains("DateTime") {
        Kind::DateTime
    } else if t.contains("serde_json") || t.contains("HashMap") || t.contains("Map<") {
        Kind::Any
    } else {
        Kind::Named
    };
    (kind, is_list)
}

/// Can a shipped kind be a legitimate curation of a draft kind?
fn compatible(draft: Kind, shipped: Kind) -> bool {
    use Kind::*;
    if draft == shipped || draft == Any || shipped == Any {
        return true;
    }
    matches!(
        (draft, shipped),
        // String for an enum (or vice versa: we introduced an enum the spec
        // types as plain string) is a legitimate curation choice.
        (Named, Str) | (Str, Named)
        // Draft chrono → shipped String is the documented defensive policy.
        | (DateTime, Str)
    )
}

/// Extract `pub name: Type,` fields from Rust source text.
fn extract_fields(
    source: &str,
    origin: &str,
    out: &mut BTreeMap<String, BTreeSet<(String, String)>>,
) {
    for line in source.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("pub ") else {
            continue;
        };
        // Fields only: `ident: Type,` — functions and consts don't match.
        let Some((name, ty)) = rest.split_once(':') else {
            continue;
        };
        let name = name.trim();
        if !name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            || name.is_empty()
        {
            continue;
        }
        let ty = ty.trim().trim_end_matches(',');
        if ty.is_empty() || ty.contains("fn ") || ty.contains("->") {
            continue;
        }
        out.entry(name.to_string())
            .or_default()
            .insert((ty.to_string(), origin.to_string()));
    }
}

fn walk_shipped(dir: &Path, out: &mut BTreeMap<String, BTreeSet<(String, String)>>) -> Result {
    const SKIP: &[&str] = &[
        "client.rs",
        "transport.rs",
        "error.rs",
        "pagination.rs",
        "macros.rs",
        "types.rs",
        "query.rs",
        "blocking.rs",
        "lib.rs",
    ];
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        if path.is_dir() {
            // The generated tier IS scaffolder output — comparing it to
            // itself would be meaningless.
            if name != "generated" {
                walk_shipped(&path, out)?;
            }
        } else if name.ends_with(".rs") && !SKIP.contains(&name.as_str()) {
            let rel = path
                .strip_prefix(repo_root())
                .unwrap_or(&path)
                .display()
                .to_string();
            extract_fields(&fs::read_to_string(&path)?, &rel, out);
        }
    }
    Ok(())
}

/// Reviewed exceptions: `spec/conformance-allow.txt`, one `field # reason`
/// per line. Every entry must carry its justification.
fn allowlist() -> Result<BTreeMap<String, String>> {
    let path = repo_root().join("spec/conformance-allow.txt");
    let mut out = BTreeMap::new();
    let Ok(text) = fs::read_to_string(&path) else {
        return Ok(out);
    };
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (field, reason) = line.split_once('#').unwrap_or((line, ""));
        out.insert(field.trim().to_string(), reason.trim().to_string());
    }
    Ok(out)
}

pub fn conformance(strict: bool) -> Result {
    let spec_v = spec::load()?;
    let allow = allowlist()?;

    // Draft side: every shipped tag, re-scaffolded from the pinned spec.
    let mut draft: BTreeMap<String, BTreeSet<(String, String)>> = BTreeMap::new();
    let mut scaffolded = 0usize;
    for tag in SHIPPED_TAGS {
        match render::scaffold_tag(&spec_v, tag) {
            Ok(files) => {
                scaffolded += 1;
                for (file, contents) in &files {
                    if file.ends_with(".rs") {
                        extract_fields(contents, &format!("{tag} draft"), &mut draft);
                    }
                }
            }
            Err(_) => eprintln!("note: tag `{tag}` not found in the spec — skipped"),
        }
    }

    // Shipped side.
    let mut shipped: BTreeMap<String, BTreeSet<(String, String)>> = BTreeMap::new();
    walk_shipped(&repo_root().join("telnyx/src"), &mut shipped)?;

    // Compare: flag fields where no shipped kind is compatible with any
    // draft kind (list-ness must match too, unless either side is Any).
    let mut findings = 0usize;
    let mut allowed = 0usize;
    for (field, shipped_types) in &shipped {
        let Some(draft_types) = draft.get(field) else {
            continue;
        };
        if allow.contains_key(field) {
            allowed += 1;
            continue;
        }
        let any_compatible = shipped_types.iter().any(|(sty, _)| {
            let (sk, sl) = classify(sty);
            draft_types.iter().any(|(dty, _)| {
                let (dk, dl) = classify(dty);
                compatible(dk, sk) && (sl == dl || sk == Kind::Any || dk == Kind::Any)
            })
        });
        if any_compatible {
            continue;
        }
        findings += 1;
        println!("CONFLICT `{field}`:");
        for (ty, origin) in shipped_types {
            println!("    shipped {ty:40} ({origin})");
        }
        for (ty, origin) in draft_types {
            println!("    draft   {ty:40} ({origin})");
        }
    }

    println!(
        "\nconformance: {findings} conflict(s) across {} shipped field name(s), \
         {scaffolded} tag(s) scaffolded, {allowed} reviewed exception(s) skipped",
        shipped.len()
    );
    if strict && findings > 0 {
        return Err(format!("{findings} type conflict(s) found").into());
    }
    Ok(())
}
