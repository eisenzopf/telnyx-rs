//! Best-effort webhook-event drafts: scans component schema names that look like
//! webhook events and overlap with the tag's words, and emits model structs.

use super::models::{Emitter, Mode};
use crate::naming;
use serde_json::Value;

pub fn events_draft(spec_v: &Value, tag: &str) -> Option<String> {
    let schemas = spec_v.pointer("/components/schemas")?.as_object()?;
    let tag_words: Vec<String> = naming::snake(tag)
        .split('_')
        .map(str::to_string)
        .filter(|w| w.len() > 2 && w != "commands")
        .collect();
    if tag_words.is_empty() {
        return None;
    }

    let mut matches: Vec<&String> = schemas
        .keys()
        .filter(|k| {
            let lk = naming::snake(k);
            let eventish = lk.contains("webhook") || lk.ends_with("_event");
            eventish && tag_words.iter().any(|w| lk.contains(w.as_str()))
        })
        .collect();
    if matches.is_empty() {
        return None;
    }
    matches.sort();
    matches.truncate(120);

    let mut em = Emitter::new(spec_v);
    let mut out = String::from(
        "// Candidate webhook-event payload schemas for this tag.\n\
         // Curate into `<area>/events.rs` + add EventType/EventPayload arms in webhooks/event.rs.\n\n",
    );
    for name in &matches {
        let schema = &schemas[*name];
        let ty = naming::pascal(name);
        out.push_str(&format!("// schema: {name}\n"));
        em.rust_type(
            &serde_json::json!({ "$ref": format!("#/components/schemas/{name}") }),
            &ty,
            Mode::Model,
        );
        let _ = schema; // referenced via $ref above
    }
    em.drain_queue();
    let (models, _) = em.split_output();
    out.push_str(&models);
    Some(out)
}
