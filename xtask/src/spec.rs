//! Loading and walking the OpenAPI 3.1 spec as raw `serde_json::Value`.
//!
//! Deliberately no OpenAPI-crate dependency: the spec is 3.1 (which most Rust
//! OpenAPI crates cannot parse) and we only need a narrow slice of the format.

use crate::{Result, fetch};
use serde_json::Value;
use std::collections::BTreeMap;

pub fn load() -> Result<Value> {
    let path = fetch::spec_file();
    let bytes = std::fs::read(&path).map_err(|_| {
        format!(
            "{} not found — run `cargo xtask fetch-spec` first",
            path.display()
        )
    })?;
    parse(&bytes)
}

pub fn parse(bytes: &[u8]) -> Result<Value> {
    Ok(serde_json::from_slice(bytes)?)
}

pub const METHODS: [&str; 5] = ["get", "post", "put", "patch", "delete"];

pub struct Op<'a> {
    pub method: &'a str,
    pub path: &'a str,
    pub operation_id: Option<&'a str>,
    pub value: &'a Value,
}

impl Op<'_> {
    /// A stable identifier for file names: operationId if present, else METHOD_path.
    pub fn slug(&self) -> String {
        match self.operation_id {
            Some(id) => crate::naming::snake(id),
            None => crate::naming::snake(&format!("{}_{}", self.method, self.path)),
        }
    }
}

pub fn ops_for_tag<'a>(spec: &'a Value, tag: &str) -> Vec<Op<'a>> {
    let mut ops = Vec::new();
    let Some(paths) = spec.get("paths").and_then(Value::as_object) else {
        return ops;
    };
    for (path, item) in paths {
        for method in METHODS {
            let Some(op) = item.get(method) else { continue };
            let tagged = op
                .get("tags")
                .and_then(Value::as_array)
                .is_some_and(|t| t.iter().any(|v| v.as_str() == Some(tag)));
            if tagged {
                ops.push(Op {
                    method,
                    path,
                    operation_id: op.get("operationId").and_then(Value::as_str),
                    value: op,
                });
            }
        }
    }
    ops.sort_by(|a, b| (a.path, method_rank(a.method)).cmp(&(b.path, method_rank(b.method))));
    ops
}

fn method_rank(m: &str) -> u8 {
    match m {
        "get" => 0,
        "post" => 1,
        "patch" => 2,
        "put" => 3,
        "delete" => 4,
        _ => 5,
    }
}

pub fn print_tags() -> Result {
    let spec = load()?;
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    if let Some(paths) = spec.get("paths").and_then(Value::as_object) {
        for item in paths.values() {
            for method in METHODS {
                let Some(op) = item.get(method) else { continue };
                for t in op
                    .get("tags")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    if let Some(t) = t.as_str() {
                        *counts.entry(t.to_string()).or_default() += 1;
                    }
                }
            }
        }
    }
    let total: usize = counts.values().sum();
    println!("{} tags, {} operations\n", counts.len(), total);
    for (tag, n) in &counts {
        println!("{n:>4}  {tag}");
    }
    Ok(())
}

/// Resolve a local `$ref` (one level); returns the node unchanged if it is not a ref.
pub fn resolve<'a>(spec: &'a Value, node: &'a Value) -> &'a Value {
    match node.get("$ref").and_then(Value::as_str) {
        Some(r) if r.starts_with('#') => spec.pointer(&r[1..]).unwrap_or(node),
        _ => node,
    }
}

/// The last path segment of a `$ref`, e.g. `#/components/schemas/Message` → `Message`.
pub fn ref_name(node: &Value) -> Option<&str> {
    node.get("$ref")?.as_str()?.rsplit('/').next()
}
