//! Spec-drift radar: scaffold a tag at the pinned SHA and at another commit,
//! then print a unified diff of the drafts. Run for every shipped tag before a
//! release (after `cargo xtask bump-spec --latest`).

use crate::{Result, fetch, render, spec};
use std::collections::BTreeSet;

pub fn drift(tag: &str, against: &str) -> Result {
    let pinned_spec = spec::load()?;
    let pin = fetch::read_pin()?;
    let other_commit = if against == "latest" {
        fetch::latest_commit()?
    } else {
        against.to_string()
    };
    if other_commit == pin.commit {
        println!("comparison commit equals the pinned commit — nothing to diff");
        return Ok(());
    }
    eprintln!(
        "comparing scaffold at pinned {} vs {}",
        &pin.commit[..12.min(pin.commit.len())],
        &other_commit[..12.min(other_commit.len())]
    );
    let other_bytes = fetch::download_at(&other_commit)?;
    let other_spec = spec::parse(&other_bytes)?;

    let a = render::scaffold_tag(&pinned_spec, tag)?;
    let b = render::scaffold_tag(&other_spec, tag)?;

    let names: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    let mut changed = 0usize;
    for name in names {
        let old = a.get(name).map(String::as_str).unwrap_or("");
        let new = b.get(name).map(String::as_str).unwrap_or("");
        if old == new {
            continue;
        }
        changed += 1;
        let diff = similar::TextDiff::from_lines(old, new);
        print!(
            "{}",
            diff.unified_diff().context_radius(3).header(
                &format!("pinned/{name}"),
                &format!("{}/{name}", &other_commit[..12.min(other_commit.len())])
            )
        );
        println!();
    }
    if changed == 0 {
        println!("no drift for tag `{tag}`");
    } else {
        println!(
            "{changed} file(s) drifted for tag `{tag}` — review and hand-apply meaningful changes"
        );
    }
    Ok(())
}
