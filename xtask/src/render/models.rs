//! Schema → draft Rust type emission (models in Deserialize mode, params in
//! Serialize mode), with allOf merging, 3.1 nullable-type normalization, and
//! `open_enum!` generation.

use crate::{naming, spec};
use serde_json::Value;
use std::collections::{BTreeMap, VecDeque};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Response model: `Deserialize`, `#[non_exhaustive]`, all fields `Option`.
    Model,
    /// Request params: `Serialize`, `Default`, `skip_serializing_if`, all fields `Option`.
    Params,
    /// Generated tier: one struct usable in both directions —
    /// `Serialize + Deserialize + Default`, constructible (no
    /// `non_exhaustive`), timestamps as `String`.
    Dual,
}

struct Rendered {
    code: String,
    mode: Mode,
}

pub struct Emitter<'a> {
    spec: &'a Value,
    emitted: BTreeMap<String, Rendered>,
    queue: VecDeque<(String, Value, Mode)>,
    pub notes: Vec<String>,
    name_fixup: Option<fn(&str) -> String>,
}

impl<'a> Emitter<'a> {
    pub fn new(spec: &'a Value) -> Self {
        Self {
            spec,
            emitted: BTreeMap::new(),
            queue: VecDeque::new(),
            notes: Vec::new(),
            name_fixup: None,
        }
    }

    /// Resolve the Rust type for a request-body schema, enqueueing emission.
    pub fn request_type(&mut self, name_hint: &str, schema: &Value) -> String {
        self.rust_type(schema, name_hint, Mode::Params)
    }

    /// Resolve the Rust type for a response schema, enqueueing emission.
    pub fn response_type(&mut self, name_hint: &str, schema: &Value) -> String {
        self.rust_type(schema, name_hint, Mode::Model)
    }

    /// Concatenate every emitted item regardless of mode (generated tier).
    pub fn into_output(self) -> String {
        self.emitted.into_values().map(|r| r.code).collect()
    }

    /// Rename map applied to generated type names (reserved-name fixups),
    /// checked before emission. Set by the generator.
    pub fn set_name_fixup(&mut self, fixup: fn(&str) -> String) {
        self.name_fixup = Some(fixup);
    }

    fn fixed_pascal(&self, raw: &str) -> String {
        let name = naming::pascal(raw);
        match self.name_fixup {
            Some(f) => f(&name),
            None => name,
        }
    }

    /// Emit a params struct for a set of query parameters (`name` → parameter object).
    pub fn emit_query_params(&mut self, name: &str, params: &[(String, Value)]) {
        if self.emitted.contains_key(name) {
            return;
        }
        self.emitted.insert(
            name.to_string(),
            Rendered {
                code: String::new(),
                mode: Mode::Params,
            },
        );
        let mut body = String::new();
        for (wire, param) in params {
            let (ident, needs_rename) = naming::field(wire);
            let schema = param.get("schema").cloned().unwrap_or(Value::Null);
            let hint = format!("{name}{}", naming::pascal(wire));
            let ty = self.rust_type(&schema, &hint, Mode::Params);
            match doc_line(param.get("description")) {
                Some(d) => body.push_str(&format!("    /// {d}\n")),
                None => body.push_str(&format!("    /// `{wire}` (undocumented by the spec).\n")),
            }
            // Record per-endpoint page-size defaults/maxima — they vary across the API.
            if wire == "page[size]" {
                let default = schema.get("default").map(|v| v.to_string());
                let max = schema.get("maximum").map(|v| v.to_string());
                if default.is_some() || max.is_some() {
                    body.push_str(&format!(
                        "    /// Server default: {}, maximum: {}.\n",
                        default.as_deref().unwrap_or("?"),
                        max.as_deref().unwrap_or("?")
                    ));
                }
            }
            let mut attrs = Vec::new();
            if needs_rename {
                attrs.push(format!("rename = \"{wire}\""));
            }
            attrs.push("skip_serializing_if = \"Option::is_none\"".to_string());
            body.push_str(&format!("    #[serde({})]\n", attrs.join(", ")));
            body.push_str(&format!("    pub {ident}: Option<{ty}>,\n"));
        }
        let code = format!(
            "/// Query parameters for the corresponding operation.\n#[derive(Debug, Clone, Default, serde::Serialize)]\npub struct {name} {{\n{body}}}\n\n"
        );
        self.emitted.insert(
            name.to_string(),
            Rendered {
                code,
                mode: Mode::Params,
            },
        );
    }

    fn enqueue(&mut self, name: String, schema: Value, mode: Mode) {
        if !self.emitted.contains_key(&name) && !self.queue.iter().any(|(n, _, _)| *n == name) {
            self.queue.push_back((name, schema, mode));
        }
    }

    pub fn drain_queue(&mut self) {
        while let Some((name, schema, mode)) = self.queue.pop_front() {
            self.emit(&name, &schema, mode);
        }
    }

    /// (models.rs contents, params.rs contents)
    pub fn split_output(self) -> (String, String) {
        let mut models = String::new();
        let mut params = String::new();
        for r in self.emitted.values() {
            match r.mode {
                Mode::Model | Mode::Dual => models.push_str(&r.code),
                Mode::Params => params.push_str(&r.code),
            }
        }
        (models, params)
    }

    pub fn rust_type(&mut self, schema: &Value, hint: &str, mode: Mode) -> String {
        // Named reference → PascalCase name, emitted separately.
        if let Some(rn) = spec::ref_name(schema) {
            let name = self.fixed_pascal(rn);
            let resolved = spec::resolve(self.spec, schema).clone();
            self.enqueue(name.clone(), resolved, mode);
            return name;
        }

        // OpenAPI 3.1: `type` may be an array including "null" — strip null; every
        // field is Option<T> regardless (the daily-synced spec's `required` lies).
        let type_str = match schema.get("type") {
            Some(Value::String(s)) => Some(s.as_str()),
            Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).find(|t| *t != "null"),
            _ => None,
        };

        if schema.get("enum").is_some() && matches!(type_str, Some("string") | None) {
            let name = self.fixed_pascal(hint);
            self.enqueue(name.clone(), schema.clone(), mode);
            return name;
        }

        if let Some(t) = type_str {
            return match t {
                "string" => match schema.get("format").and_then(Value::as_str) {
                    // Generated tier keeps timestamps as raw wire strings —
                    // Telnyx mixes RFC 3339 and naive datetimes across surfaces.
                    Some("date-time") if mode == Mode::Dual => "String".to_string(),
                    Some("date-time") => {
                        self.notes.push(format!(
                            "`{hint}`: mapped `date-time` to chrono — confirm the wire format is really RFC3339 before shipping"
                        ));
                        "chrono::DateTime<chrono::Utc>".to_string()
                    }
                    _ => "String".to_string(),
                },
                "integer" => "i64".to_string(),
                "number" => "f64".to_string(),
                "boolean" => "bool".to_string(),
                "array" => {
                    let items = schema.get("items").cloned().unwrap_or(Value::Null);
                    let inner = self.rust_type(&items, &format!("{hint}Item"), mode);
                    format!("Vec<{inner}>")
                }
                "object" => {
                    if schema.get("properties").is_some() || schema.get("allOf").is_some() {
                        let name = self.fixed_pascal(hint);
                        self.enqueue(name.clone(), schema.clone(), mode);
                        name
                    } else {
                        "std::collections::HashMap<String, serde_json::Value>".to_string()
                    }
                }
                _ => "serde_json::Value".to_string(),
            };
        }

        // No `type`: allOf composition, unions, or free-form.
        if schema.get("properties").is_some() || schema.get("allOf").is_some() {
            let name = self.fixed_pascal(hint);
            self.enqueue(name.clone(), schema.clone(), mode);
            return name;
        }
        if let Some(branches) = union_branches(schema) {
            let non_null: Vec<&Value> = branches
                .iter()
                .filter(|b| {
                    let r = spec::resolve(self.spec, b);
                    r.get("type").and_then(Value::as_str) != Some("null")
                })
                .collect();
            if non_null.len() == 1 {
                return self.rust_type(non_null[0], hint, mode);
            }
            self.notes.push(format!(
                "`{hint}`: oneOf/anyOf union with {} branches left as serde_json::Value — curation \
                 decides between an untagged enum and a merged struct",
                non_null.len()
            ));
            return "serde_json::Value".to_string();
        }
        "serde_json::Value".to_string()
    }

    fn emit(&mut self, name: &str, schema: &Value, mode: Mode) {
        if self.emitted.contains_key(name) {
            return;
        }
        // Placeholder first: breaks $ref cycles.
        self.emitted.insert(
            name.to_string(),
            Rendered {
                code: String::new(),
                mode,
            },
        );
        let code = if schema.get("enum").is_some() {
            self.render_enum(name, schema)
        } else {
            self.render_struct(name, schema, mode)
        };
        self.emitted
            .insert(name.to_string(), Rendered { code, mode });
    }

    fn render_enum(&mut self, name: &str, schema: &Value) -> String {
        let values: Vec<&str> = schema
            .get("enum")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        if values.is_empty() {
            self.notes.push(format!(
                "`{name}`: enum with non-string values — left as an alias to serde_json::Value"
            ));
            return format!(
                "/// Enum with non-string values in the spec; kept as raw JSON.\npub type {name} = serde_json::Value;\n\n"
            );
        }
        let mut seen = BTreeMap::new();
        let mut body = String::new();
        for wire in values {
            let mut variant = naming::pascal(wire);
            // `Self` is an unusable identifier; `Unknown` collides with the
            // open_enum catch-all variant.
            match variant.as_str() {
                "Self" => variant = "SelfValue".to_string(),
                "Unknown" => variant = "UnknownValue".to_string(),
                _ => {}
            }
            if seen.insert(variant.clone(), wire).is_some() {
                self.notes.push(format!(
                    "`{name}`: enum values collide on variant `{variant}` — resolve by hand"
                ));
                continue;
            }
            body.push_str(&format!(
                "        /// `{wire}`.\n        {variant} => \"{wire}\",\n"
            ));
        }
        let doc = doc_line(schema.get("description"))
            .map(|d| format!("    /// {d}\n"))
            .unwrap_or_else(|| format!("    /// Values of `{name}` (open enum).\n"));
        format!("crate::open_enum! {{\n{doc}    pub enum {name} {{\n{body}    }}\n}}\n\n")
    }

    fn render_struct(&mut self, name: &str, schema: &Value, mode: Mode) -> String {
        let mut props = BTreeMap::new();
        self.collect_props(schema, &mut props, 0);
        if props.is_empty() {
            self.notes.push(format!(
                "`{name}`: schema had no resolvable properties — left as an alias to serde_json::Value"
            ));
            return format!(
                "/// Free-form schema in the spec; kept as raw JSON.\npub type {name} = serde_json::Value;\n\n"
            );
        }
        let doc = doc_line(schema.get("description"))
            .map(|d| format!("/// {d}\n"))
            .unwrap_or_else(|| format!("/// Generated from the OpenAPI schema for `{name}`.\n"));
        let derive = match mode {
            Mode::Model => {
                "#[derive(Debug, Clone, serde::Deserialize)]\n#[non_exhaustive]".to_string()
            }
            Mode::Params => "#[derive(Debug, Clone, Default, serde::Serialize)]".to_string(),
            Mode::Dual => {
                "#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]".to_string()
            }
        };
        let mut body = String::new();
        for (wire, prop) in &props {
            let (ident, needs_rename) = naming::field(wire);
            let hint = format!("{name}{}", naming::pascal(wire));
            let mut ty = self.rust_type(prop, &hint, mode);
            if mode == Mode::Dual && ty == *name {
                // Self-referential schema — box to keep the type finite.
                ty = format!("Box<{ty}>");
            }
            match doc_line(prop.get("description")) {
                Some(d) => body.push_str(&format!("    /// {d}\n")),
                None => body.push_str("    /// Undocumented by the spec.\n"),
            }
            let mut attrs = Vec::new();
            if needs_rename {
                attrs.push(format!("rename = \"{wire}\""));
            }
            if matches!(mode, Mode::Params | Mode::Dual) {
                attrs.push("skip_serializing_if = \"Option::is_none\"".to_string());
            }
            if !attrs.is_empty() {
                body.push_str(&format!("    #[serde({})]\n", attrs.join(", ")));
            }
            body.push_str(&format!("    pub {ident}: Option<{ty}>,\n"));
        }
        format!("{doc}{derive}\npub struct {name} {{\n{body}}}\n\n")
    }

    /// Merge properties across allOf branches (depth-capped, ref-resolving).
    fn collect_props(&mut self, node: &Value, out: &mut BTreeMap<String, Value>, depth: u8) {
        if depth > 8 {
            self.notes
                .push("allOf nesting deeper than 8 levels — truncated".to_string());
            return;
        }
        let node = spec::resolve(self.spec, node);
        if let Some(all) = node.get("allOf").and_then(Value::as_array) {
            for part in all {
                self.collect_props(part, out, depth + 1);
            }
        }
        if let Some(props) = node.get("properties").and_then(Value::as_object) {
            for (k, v) in props {
                out.entry(k.clone()).or_insert_with(|| v.clone());
            }
        }
    }
}

fn union_branches(schema: &Value) -> Option<&Vec<Value>> {
    schema
        .get("oneOf")
        .or_else(|| schema.get("anyOf"))
        .and_then(Value::as_array)
}

/// Rewrite markdown links `[text](url)` as `text (`url`)` — escaping the
/// brackets would break the link and leave a bare URL, which rustdoc's
/// `bare_urls` lint rejects.
fn strip_markdown_links(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(open) = rest.find('[') {
        if let Some(mid_rel) = rest[open..].find("](") {
            let mid = open + mid_rel;
            if let Some(close_rel) = rest[mid + 2..].find(')') {
                let text = &rest[open + 1..mid];
                let url = &rest[mid + 2..mid + 2 + close_rel];
                out.push_str(&rest[..open]);
                out.push_str(text);
                out.push_str(" (`");
                out.push_str(&url.replace('`', ""));
                out.push_str("`)");
                rest = &rest[mid + 2 + close_rel + 1..];
                continue;
            }
        }
        out.push_str(&rest[..=open]);
        rest = &rest[open + 1..];
    }
    out.push_str(rest);
    out
}

/// Single-line, length-capped doc text from a spec `description`, sanitized
/// so it can't trip rustdoc's warn-by-default lints (`bare_urls`,
/// `invalid_html_tags`, `broken_intra_doc_links`) in generated code: URLs
/// become code spans; `<`, `>`, `[`, `]` are escaped elsewhere.
pub fn doc_line(desc: Option<&Value>) -> Option<String> {
    let s = desc?.as_str()?.trim();
    if s.is_empty() {
        return None;
    }
    let s = strip_markdown_links(s);
    let one_line = s
        .split_whitespace()
        .map(|w| {
            if w.contains('`') {
                // Already a code span (e.g. a link URL from the pre-pass).
                w.to_string()
            } else if w.contains("://") {
                format!("`{}`", w.replace('`', ""))
            } else {
                w.replace('<', "\\<")
                    .replace('>', "\\>")
                    .replace('[', "\\[")
                    .replace(']', "\\]")
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    let mut out: String = one_line.chars().take(300).collect();
    if one_line.chars().count() > 300 {
        // Never end inside a code span — unbalanced backticks break rustdoc.
        if out.matches('`').count() % 2 == 1 {
            out.push('`');
        }
        out.push('…');
    }
    Some(out)
}
