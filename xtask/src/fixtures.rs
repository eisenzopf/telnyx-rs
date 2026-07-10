//! Extract the spec's inline response examples into committed JSON fixtures
//! (telnyx/tests/fixtures/<tag_snake>/*.json) that feed the wiremock suites.

use crate::{Result, naming, repo_root, spec};
use serde_json::Value;
use std::fs;

pub fn extract(tag: &str) -> Result {
    let spec_v = spec::load()?;
    let ops = spec::ops_for_tag(&spec_v, tag);
    if ops.is_empty() {
        return Err(format!(
            "no operations found for tag `{tag}` — run `cargo xtask list-tags` to see valid tags"
        )
        .into());
    }
    let dir = repo_root()
        .join("telnyx/tests/fixtures")
        .join(naming::snake(tag));
    fs::create_dir_all(&dir)?;

    let mut count = 0usize;
    for op in &ops {
        let Some(responses) = op.value.get("responses").and_then(Value::as_object) else {
            continue;
        };
        for (code, resp) in responses {
            let resp = spec::resolve(&spec_v, resp);
            // "application/json" as a pointer segment: '/' escapes to "~1".
            let Some(content) = resp.pointer("/content/application~1json") else {
                continue;
            };
            let mut candidates: Vec<(String, &Value)> = Vec::new();
            if let Some(ex) = content.get("example") {
                candidates.push((String::new(), ex));
            }
            if let Some(named) = content.get("examples").and_then(Value::as_object) {
                for (name, wrapper) in named {
                    let ex = wrapper.get("value").unwrap_or(wrapper);
                    candidates.push((format!("_{}", naming::snake(name)), ex));
                }
            }
            if candidates.is_empty() {
                if let Some(ex) = content
                    .get("schema")
                    .map(|s| spec::resolve(&spec_v, s))
                    .and_then(|s| s.get("example"))
                {
                    candidates.push(("_schema".to_string(), ex));
                }
            }
            for (label, ex) in candidates {
                let file = dir.join(format!("{}_{code}{label}.json", op.slug()));
                fs::write(&file, serde_json::to_string_pretty(ex)? + "\n")?;
                count += 1;
            }
        }
    }
    println!("wrote {count} fixture(s) to {}", dir.display());
    if count == 0 {
        println!(
            "(the spec has no inline examples for this tag — capture redacted real responses instead)"
        );
    }
    Ok(())
}
