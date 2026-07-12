//! The generated tier: emit COMPILING, documented, tested modules for every
//! spec operation the curated modules don't cover.
//!
//! Unlike `scaffold` (drafts for hand-curation), `generate` writes committed
//! source under `telnyx/src/generated/` plus a wire-level test table under
//! `telnyx/tests/generated_api.rs`. Regenerate after bumping the spec pin;
//! never edit the output by hand.

use crate::render::models::{Emitter, Mode, doc_line};
use crate::{Result, fetch, naming, repo_root, spec};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// PascalCase names that would shadow prelude/crate items inside a generated
/// module. Fixed up by suffixing `Schema`.
fn fixup_type_name(name: &str) -> String {
    const RESERVED: &[&str] = &[
        "String", "Option", "Vec", "Box", "Result", "Client", "Error", "Default", "Clone", "Debug",
        "Send", "Sync", "Copy", "Self",
    ];
    if RESERVED.contains(&name) {
        format!("{name}Schema")
    } else {
        name.to_string()
    }
}

/// How a response body is extracted, plus the canned JSON that must parse in
/// the generated test.
struct ResponseInfo {
    rust_type: String,
    /// `op_data`, `op_body`, or `op_empty`.
    ctor: &'static str,
    /// Canned test response: (status, body). `None` body = empty.
    canned_status: u16,
    canned_body: Option<String>,
}

/// One generated operation, accumulated for the test table.
struct GeneratedOp {
    module: String,
    accessor: String,
    fn_name: String,
    method: String,
    /// Concrete test path with every `{param}` replaced by `x`.
    test_path: String,
    /// Argument list for the test call, e.g. `"x", Default::default()`.
    test_args: String,
    canned_status: u16,
    canned_body: Option<String>,
    /// Full call expression for the live S0 read sweep, when this op
    /// qualifies (parameterless GET, no required query, classified S0).
    sweep_call: Option<String>,
}

pub fn generate() -> Result {
    let spec_v = spec::load()?;
    let pin = fetch::read_pin()?;
    let curated = curated_ops()?;
    // The safety manifest gates the live read sweep; structural problems and
    // stale entries fail generation outright.
    let manifest = crate::safety::load_manifest()?;
    crate::safety::validate(&spec_v, &manifest, false)?;

    // Group every uncovered operation by its first tag; merge tags that
    // collapse to the same module name (the spec has near-duplicate tags).
    let mut modules: BTreeMap<String, (BTreeSet<String>, Vec<OwnedOp>)> = BTreeMap::new();
    let Some(paths) = spec_v.get("paths").and_then(Value::as_object) else {
        return Err("spec has no paths".into());
    };
    let mut total = 0usize;
    for (path, item) in paths {
        let path_level_params = item.get("parameters").cloned().unwrap_or(Value::Null);
        for method in spec::METHODS {
            let Some(op) = item.get(method) else { continue };
            let key = format!("{} {}", method.to_uppercase(), normalize_template(path));
            if curated.contains(&key) {
                continue;
            }
            let tag = op
                .get("tags")
                .and_then(Value::as_array)
                .and_then(|t| t.first())
                .and_then(Value::as_str)
                .unwrap_or("Uncategorized")
                .to_string();
            let module = module_ident(&tag);
            let entry = modules.entry(module).or_default();
            entry.0.insert(tag);
            entry.1.push(OwnedOp {
                method: method.to_string(),
                path: path.clone(),
                op: op.clone(),
                path_level_params: path_level_params.clone(),
            });
            total += 1;
        }
    }

    let out_dir = repo_root().join("telnyx/src/generated");
    let _ = fs::remove_dir_all(&out_dir);
    fs::create_dir_all(&out_dir)?;

    let short = &pin.commit[..12.min(pin.commit.len())];
    let mut all_ops: Vec<GeneratedOp> = Vec::new();
    let mut mod_rs = format!(
        "//! Machine-generated coverage for every Telnyx operation outside the curated\n\
         //! modules — {total} operations from spec commit `{short}`.\n\
         //!\n\
         //! Same transport, auth, retries, and error handling as the rest of the SDK,\n\
         //! with generated-tier conventions: every field is `Option`, unions are\n\
         //! `serde_json::Value`, string enums are open enums, and timestamps stay raw\n\
         //! `String`s (Telnyx mixes RFC 3339 and naive datetimes across surfaces).\n\
         //!\n\
         //! Entry point: [`Client::generated`](crate::Client::generated). Regenerate\n\
         //! with `cargo xtask generate`; do not edit by hand.\n\n"
    );
    let mut accessors = String::new();

    for (module, (tags, ops)) in &modules {
        let (source, mut gen_ops) = render_module(&spec_v, &manifest, module, tags, ops, short)?;
        fs::write(out_dir.join(format!("{module}.rs")), source)?;
        all_ops.append(&mut gen_ops);

        let api = format!("{}Api", naming::pascal(module));
        mod_rs.push_str(&format!("pub mod {module};\n"));
        let tag_list = tags.iter().cloned().collect::<Vec<_>>().join("`, `");
        accessors.push_str(&format!(
            "    /// Operations tagged `{tag_list}`.\n    pub fn {module}(&self) -> {module}::{api}<'a> {{\n        {module}::{api} {{ client: self.client }}\n    }}\n\n",
        ));
    }

    mod_rs.push_str(&format!(
        "\n/// Access point for the generated tier — one method per API area.\n\
         /// Obtained from [`Client::generated`](crate::Client::generated).\n\
         #[derive(Clone, Copy, Debug)]\n\
         pub struct Generated<'a> {{\n    pub(crate) client: &'a crate::Client,\n}}\n\n\
         impl<'a> Generated<'a> {{\n{accessors}}}\n"
    ));
    fs::write(out_dir.join("mod.rs"), mod_rs)?;

    // The wire-level test table.
    fs::write(
        repo_root().join("telnyx/tests/generated_api.rs"),
        render_tests(&all_ops, short),
    )?;

    // The live S0 read sweep (part of the tests/live binary).
    let sweep_ops: Vec<&GeneratedOp> = all_ops
        .iter()
        .filter(|op| op.sweep_call.is_some())
        .collect();
    fs::write(
        repo_root().join("telnyx/tests/live/generated_read_sweep.rs"),
        render_live_sweep(&sweep_ops, short),
    )?;

    // Best-effort formatting.
    let mut files: Vec<_> = fs::read_dir(&out_dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    files.push(repo_root().join("telnyx/tests/generated_api.rs"));
    files.push(repo_root().join("telnyx/tests/live/generated_read_sweep.rs"));
    let _ = std::process::Command::new("rustfmt")
        .arg("--edition")
        .arg("2024")
        .args(&files)
        .status();

    println!(
        "generated {} module(s), {} operation(s), {} test entries, {} live-sweep read(s)",
        modules.len(),
        total,
        all_ops.len(),
        sweep_ops.len()
    );
    Ok(())
}

struct OwnedOp {
    method: String,
    path: String,
    op: Value,
    path_level_params: Value,
}

/// `METHOD /path` pairs already covered by curated modules (from their
/// rustdoc lines), excluding the generated dir itself.
fn curated_ops() -> Result<BTreeSet<String>> {
    let mut out = BTreeSet::new();
    fn walk(dir: &Path, out: &mut BTreeSet<String>) -> Result {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                if path.file_name().and_then(|n| n.to_str()) != Some("generated") {
                    walk(&path, out)?;
                }
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                let text = fs::read_to_string(&path)?;
                for line in text.lines() {
                    // Any backticked `METHOD /path` occurrence counts,
                    // including ones with surrounding prose.
                    for m in ["GET", "POST", "PATCH", "PUT", "DELETE"] {
                        let needle = format!("`{m} /");
                        let mut rest = line;
                        while let Some(pos) = rest.find(&needle) {
                            let after = &rest[pos + 1..];
                            if let Some(end) = after.find('`') {
                                let op = &after[..end];
                                if let Some((_, p)) = op.split_once(' ') {
                                    out.insert(format!("{m} {}", normalize_template(p)));
                                }
                                rest = &after[end..];
                            } else {
                                break;
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }
    walk(&repo_root().join("telnyx/src"), &mut out)?;
    Ok(out)
}

/// A valid, unique snake_case module ident for a tag (keyword-guarded).
fn module_ident(tag: &str) -> String {
    let mut ident = naming::field(&naming::snake(tag)).0;
    if ident.is_empty() {
        ident = "misc".into();
    }
    ident
}

/// Erase parameter names from a path template so curated and spec paths
/// compare equal regardless of how the placeholder was named
/// (`/phone_numbers/{id}` == `/phone_numbers/{phone_number_id}`).
pub fn normalize_template(path: &str) -> String {
    let mut out = String::new();
    let mut rest = path;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        out.push_str("{}");
        match rest[start..].find('}') {
            Some(end_rel) => rest = &rest[start + end_rel + 1..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

fn render_module(
    spec_v: &Value,
    manifest: &crate::safety::Manifest,
    module: &str,
    tags: &BTreeSet<String>,
    ops: &[OwnedOp],
    short: &str,
) -> Result<(String, Vec<GeneratedOp>)> {
    let api = format!("{}Api", naming::pascal(module));
    let tag_list = tags.iter().cloned().collect::<Vec<_>>().join("`, `");

    let mut em = Emitter::new(spec_v);
    em.set_name_fixup(fixup_type_name);

    let mut fns = String::new();
    let mut gen_ops = Vec::new();
    let mut used_names: BTreeSet<String> = BTreeSet::new();

    for owned in ops {
        let mut fn_name = naming::field(&op_slug(owned)).0;
        while used_names.contains(&fn_name) {
            fn_name.push('_');
        }
        used_names.insert(fn_name.clone());

        // Path args, in template order — the template is the source of truth.
        let path_args = template_args(&owned.path);
        let mut args = String::new();
        let mut test_args: Vec<String> = Vec::new();
        for (ident, _) in &path_args {
            args.push_str(&format!(", {ident}: &str"));
            test_args.push("\"x\"".to_string());
        }

        // Query params (path-level + op-level).
        let mut query_fields: Vec<(String, Value)> = Vec::new();
        for source in [&owned.path_level_params, &owned.op["parameters"]] {
            for p in source.as_array().into_iter().flatten() {
                let p = spec::resolve(spec_v, p);
                if p.get("in").and_then(Value::as_str) == Some("query") {
                    if let Some(name) = p.get("name").and_then(Value::as_str) {
                        query_fields.push((name.to_string(), p.clone()));
                    }
                }
            }
        }
        let query_struct = if query_fields.is_empty() {
            None
        } else {
            let name = fixup_type_name(&format!("{}Params", naming::pascal(&fn_name)));
            em.emit_query_params(&name, &query_fields);
            args.push_str(&format!(", params: {name}"));
            test_args.push("Default::default()".to_string());
            Some(name)
        };

        // JSON request body.
        let body_type = owned
            .op
            .pointer("/requestBody/content/application~1json/schema")
            .map(|schema| {
                let hint = format!("{}Body", naming::pascal(&fn_name));
                em.rust_type(schema, &hint, Mode::Dual)
            });
        if let Some(ty) = &body_type {
            args.push_str(&format!(", body: {ty}"));
            test_args.push("Default::default()".to_string());
        }

        let resp = response_info(&mut em, spec_v, owned);

        // Docs.
        let summary = doc_line(owned.op.get("summary"))
            .or_else(|| doc_line(owned.op.get("description")))
            .unwrap_or_else(|| "Undocumented operation.".to_string());
        let method_upper = owned.method.to_uppercase();
        fns.push_str(&format!("    /// {summary}\n    ///\n"));
        fns.push_str(&format!("    /// `{method_upper} {}`\n", owned.path));
        if resp.ctor == "op_empty" {
            fns.push_str(
                "    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)\n",
            );
        }

        // Body.
        let path_expr = path_expression(&owned.path, &path_args);
        let mut call = format!(
            "self.client.{}(http::Method::{method_upper}, {path_expr})",
            resp.ctor
        );
        if query_struct.is_some() {
            call.push_str(".query(&params)");
        }
        if body_type.is_some() {
            call.push_str(".json(&body)");
        }
        fns.push_str(&format!(
            "    pub fn {fn_name}(&self{args}) -> crate::ApiRequest<'a, {}> {{\n        {call}\n    }}\n\n",
            resp.rust_type
        ));

        // Live S0 read-sweep qualification: parameterless GET, no *required*
        // query parameter, classified S0 in the safety manifest.
        let has_required_query = query_fields
            .iter()
            .any(|(_, p)| p.get("required").and_then(Value::as_bool) == Some(true));
        let sweep_call = if owned.method == "get"
            && path_args.is_empty()
            && !has_required_query
            && manifest.classify("GET", &normalize_template(&owned.path))
                == crate::safety::Class::S0
        {
            let call_args = match &query_struct {
                None => String::new(),
                Some(qs) => {
                    let has_page_size = query_fields.iter().any(|(name, _)| name == "page[size]");
                    if has_page_size {
                        format!(
                            "telnyx::generated::{module}::{qs} {{ page_size: Some(1), ..Default::default() }}"
                        )
                    } else {
                        "Default::default()".to_string()
                    }
                }
            };
            Some(format!("c.generated().{module}().{fn_name}({call_args})"))
        } else {
            None
        };

        gen_ops.push(GeneratedOp {
            module: module.to_string(),
            accessor: module.to_string(),
            fn_name,
            method: method_upper,
            test_path: test_path(&owned.path),
            test_args: test_args.join(", "),
            canned_status: resp.canned_status,
            canned_body: resp.canned_body,
            sweep_call,
        });
    }

    em.drain_queue();
    let types = em.into_output();
    let source = format!(
        "//! `{tag_list}` — machine-generated from spec commit `{short}`.\n\
         //!\n\
         //! Generated-tier conventions apply (see [`crate::generated`]). Regenerate\n\
         //! with `cargo xtask generate`; do not edit by hand.\n\n\
         /// Operations tagged `{tag_list}` (machine-generated).\n\
         #[derive(Clone, Copy, Debug)]\n\
         pub struct {api}<'a> {{\n    pub(crate) client: &'a crate::Client,\n}}\n\n\
         impl<'a> {api}<'a> {{\n{fns}}}\n\n{types}"
    );
    Ok((source, gen_ops))
}

fn op_slug(owned: &OwnedOp) -> String {
    match owned.op.get("operationId").and_then(Value::as_str) {
        Some(id) => naming::snake(id),
        None => naming::snake(&format!("{}_{}", owned.method, owned.path)),
    }
}

/// `{param}` occurrences in template order → (rust ident, wire name).
fn template_args(path: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut rest = path;
    while let Some(start) = rest.find('{') {
        let Some(end_rel) = rest[start..].find('}') else {
            break;
        };
        let wire = &rest[start + 1..start + end_rel];
        let mut ident = naming::field(wire).0;
        while out.iter().any(|(i, _)| *i == ident) {
            ident.push('_');
        }
        out.push((ident, wire.to_string()));
        rest = &rest[start + end_rel + 1..];
    }
    out
}

fn path_expression(path: &str, args: &[(String, String)]) -> String {
    if args.is_empty() {
        return format!("\"{path}\"");
    }
    let mut template = path.to_string();
    for (_, wire) in args {
        template = template.replace(&format!("{{{wire}}}"), "{}");
    }
    let fmt_args = args
        .iter()
        .map(|(ident, _)| format!("crate::transport::pct({ident})"))
        .collect::<Vec<_>>()
        .join(", ");
    format!("format!(\"{template}\", {fmt_args})")
}

fn test_path(path: &str) -> String {
    let mut out = String::new();
    let mut rest = path;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let Some(end_rel) = rest[start..].find('}') else {
            rest = "";
            break;
        };
        out.push('x');
        rest = &rest[start + end_rel + 1..];
    }
    out.push_str(rest);
    out
}

/// Canned JSON that a schema-shaped type must parse in tests.
fn canned_for_shape(spec_v: &Value, schema: &Value) -> &'static str {
    let resolved = spec::resolve(spec_v, schema);
    let ty = match resolved.get("type") {
        Some(Value::String(s)) => Some(s.as_str()),
        Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).find(|t| *t != "null"),
        _ => None,
    };
    match ty {
        Some("string") => "\"\"",
        Some("integer") => "0",
        Some("number") => "0.0",
        Some("boolean") => "false",
        Some("array") => "[]",
        _ => "{}",
    }
}

fn response_info(em: &mut Emitter<'_>, spec_v: &Value, owned: &OwnedOp) -> ResponseInfo {
    let responses = owned.op.get("responses");
    let schema = ["200", "201", "202", "default"].iter().find_map(|code| {
        responses?
            .get(*code)
            .map(|r| spec::resolve(spec_v, r))
            .and_then(|r| r.pointer("/content/application~1json/schema"))
    });
    let Some(schema) = schema else {
        return ResponseInfo {
            rust_type: "()".to_string(),
            ctor: "op_empty",
            canned_status: 204,
            canned_body: None,
        };
    };
    let resolved = spec::resolve(spec_v, schema);
    let hint = format!("{}Response", naming::pascal(&op_slug(owned)));

    if let Some(data) = resolved.pointer("/properties/data") {
        let data_resolved = spec::resolve(spec_v, data);
        let is_array = data_resolved.get("type").and_then(Value::as_str) == Some("array")
            || data_resolved.get("items").is_some();
        if is_array {
            let items = data_resolved.get("items").cloned().unwrap_or(Value::Null);
            let item_ty = em.rust_type(&items, &format!("{hint}Item"), Mode::Dual);
            return ResponseInfo {
                rust_type: format!("crate::ListResponse<{item_ty}>"),
                ctor: "op_body",
                canned_status: 200,
                canned_body: Some("{\"data\":[]}".to_string()),
            };
        }
        let ty = em.rust_type(data, &format!("{hint}Data"), Mode::Dual);
        let inner = canned_for_shape(spec_v, data);
        return ResponseInfo {
            rust_type: ty,
            ctor: "op_data",
            canned_status: 200,
            canned_body: Some(format!("{{\"data\":{inner}}}")),
        };
    }
    let ty = em.rust_type(schema, &hint, Mode::Dual);
    let canned = canned_for_shape(spec_v, schema);
    ResponseInfo {
        rust_type: ty,
        ctor: "op_body",
        canned_status: 200,
        canned_body: Some(canned.to_string()),
    }
}

fn render_tests(ops: &[GeneratedOp], short: &str) -> String {
    let mut out = format!(
        "#![cfg(feature = \"generated\")]\n\
         //! Machine-generated wire-level checks: every generated operation is called\n\
         //! against a mock server asserting method, path, auth header, and that a\n\
         //! minimal spec-shaped response parses. Regenerated by `cargo xtask generate`\n\
         //! from spec commit `{short}`; do not edit by hand.\n\n\
         use futures_util::future::BoxFuture;\n\
         use wiremock::matchers::{{header, method, path}};\n\
         use wiremock::{{Mock, MockServer, ResponseTemplate}};\n\n\
         type Call = for<'a> fn(&'a telnyx::Client) -> BoxFuture<'a, Result<(), telnyx::Error>>;\n\n\
         struct Entry {{\n    name: &'static str,\n    method: &'static str,\n    path: &'static str,\n    status: u16,\n    body: Option<&'static str>,\n    call: Call,\n}}\n\n"
    );

    let mut fns = String::new();
    let mut entries = String::new();
    for (i, op) in ops.iter().enumerate() {
        let name = format!("{}::{}", op.module, op.fn_name);
        fns.push_str(&format!(
            "fn call_{i}<'a>(c: &'a telnyx::Client) -> BoxFuture<'a, Result<(), telnyx::Error>> {{\n    Box::pin(async move {{ c.generated().{}().{}({}).await.map(|_| ()) }})\n}}\n",
            op.accessor, op.fn_name, op.test_args
        ));
        let body = match &op.canned_body {
            Some(b) => format!("Some({b:?})"),
            None => "None".to_string(),
        };
        entries.push_str(&format!(
            "    Entry {{ name: {name:?}, method: {:?}, path: {:?}, status: {}, body: {body}, call: call_{i} }},\n",
            op.method, op.test_path, op.canned_status
        ));
    }
    out.push_str(&fns);
    out.push_str(&format!("\nstatic ENTRIES: &[Entry] = &[\n{entries}];\n\n"));

    // Chunked runners for parallelism across the test harness's threads.
    let chunk = 100usize;
    let chunks = ops.len().div_ceil(chunk);
    out.push_str(
        "async fn run_range(range: std::ops::Range<usize>) {\n\
         \x20   for entry in &ENTRIES[range] {\n\
         \x20       let server = MockServer::start().await;\n\
         \x20       let mut template = ResponseTemplate::new(entry.status);\n\
         \x20       if let Some(body) = entry.body {\n\
         \x20           template = template.set_body_raw(body.as_bytes().to_vec(), \"application/json\");\n\
         \x20       }\n\
         \x20       Mock::given(method(entry.method))\n\
         \x20           .and(path(entry.path))\n\
         \x20           .and(header(\"authorization\", \"Bearer KEYtest\"))\n\
         \x20           .respond_with(template)\n\
         \x20           .expect(1)\n\
         \x20           .mount(&server)\n\
         \x20           .await;\n\
         \x20       let client = telnyx::Client::builder()\n\
         \x20           .api_key(\"KEYtest\")\n\
         \x20           .base_url(server.uri())\n\
         \x20           .build()\n\
         \x20           .unwrap();\n\
         \x20       if let Err(e) = (entry.call)(&client).await {\n\
         \x20           panic!(\"{}: {e:?}\", entry.name);\n\
         \x20       }\n\
         \x20   }\n\
         }\n\n",
    );
    for k in 0..chunks {
        let start = k * chunk;
        let end = ((k + 1) * chunk).min(ops.len());
        out.push_str(&format!(
            "#[tokio::test]\nasync fn generated_ops_{start:04}_{end:04}() {{\n    run_range({start}..{end}).await;\n}}\n\n"
        ));
    }
    out
}

fn render_live_sweep(ops: &[&GeneratedOp], short: &str) -> String {
    let mut out = format!(
        "//! GENERATED by `cargo xtask generate` from spec commit `{short}` — do not edit.\n\
         //!\n\
         //! The live S0 read sweep: every parameterless generated-tier GET that\n\
         //! `spec/safety-classes.txt` classifies S0, called once against production.\n\
         //!\n\
         //! This sweep's ONE job is catching response **decode drift** (a 2xx body\n\
         //! that no longer matches the generated type). Request construction is\n\
         //! already covered by the mocked wire tests, so any `Error::Api` here —\n\
         //! provisioning (401/403/404), server-state or missing-parameter 400s, or a\n\
         //! transient upstream 5xx — is tolerated and merely reported. It HARD-FAILS\n\
         //! only on decode errors and transport/timeout failures (broken machinery).\n\
         //! Endpoints with known, unfixable generated-type drift are excluded via\n\
         //! `live-skip` in the manifest.\n\n\
         use futures_util::future::BoxFuture;\n\n\
         type Call = for<'a> fn(&'a telnyx::Client) -> BoxFuture<'a, Result<(), telnyx::Error>>;\n\n\
         struct SweepEntry {{\n    name: &'static str,\n    path: &'static str,\n    call: Call,\n}}\n\n"
    );

    let mut fns = String::new();
    let mut entries = String::new();
    for (i, op) in ops.iter().enumerate() {
        let name = format!("{}::{}", op.module, op.fn_name);
        let call = op.sweep_call.as_deref().expect("sweep ops carry a call");
        fns.push_str(&format!(
            "fn sweep_{i}<'a>(c: &'a telnyx::Client) -> BoxFuture<'a, Result<(), telnyx::Error>> {{\n    Box::pin(async move {{ {call}.await.map(|_| ()) }})\n}}\n"
        ));
        entries.push_str(&format!(
            "    SweepEntry {{ name: {name:?}, path: {:?}, call: sweep_{i} }},\n",
            op.test_path
        ));
    }
    out.push_str(&fns);
    out.push_str(&format!(
        "\nstatic ENTRIES: &[SweepEntry] = &[\n{entries}];\n\n"
    ));
    out.push_str(
        "async fn run_range(range: std::ops::Range<usize>) {\n\
         \x20   let Some(ctx) = crate::harness::require_read().await else {\n\
         \x20       return;\n\
         \x20   };\n\
         \x20   let mut ok = 0usize;\n\
         \x20   let mut tolerated: std::collections::BTreeMap<u16, usize> = std::collections::BTreeMap::new();\n\
         \x20   let mut failures: Vec<String> = Vec::new();\n\
         \x20   for entry in &ENTRIES[range] {\n\
         \x20       match (entry.call)(&ctx.client).await {\n\
         \x20           Ok(()) => ok += 1,\n\
         \x20           // Any API rejection is out of scope for a decode sweep — report it.\n\
         \x20           Err(telnyx::Error::Api(api)) => {\n\
         \x20               *tolerated.entry(api.status.as_u16()).or_default() += 1;\n\
         \x20           }\n\
         \x20           // Decode / transport / timeout: the sweep's actual quarry.\n\
         \x20           Err(e) => failures.push(format!(\"{} ({}): {e:?}\", entry.name, entry.path)),\n\
         \x20       }\n\
         \x20       crate::harness::interop_delay().await;\n\
         \x20   }\n\
         \x20   eprintln!(\"[sweep] {ok} ok, tolerated by status: {tolerated:?}\");\n\
         \x20   assert!(\n\
         \x20       failures.is_empty(),\n\
         \x20       \"sweep decode/transport failures (real drift — fix the generated type or live-skip it):\\n{}\",\n\
         \x20       failures.join(\"\\n\")\n\
         \x20   );\n\
         }\n\n",
    );
    let chunk = 25usize;
    let chunks = ops.len().div_ceil(chunk);
    for k in 0..chunks {
        let start = k * chunk;
        let end = ((k + 1) * chunk).min(ops.len());
        out.push_str(&format!(
            "#[tokio::test]\n#[ignore = \"live API; requires TELNYX_TEST_API_KEY\"]\nasync fn read_sweep_{start:04}_{end:04}() {{\n    run_range({start}..{end}).await;\n}}\n\n"
        ));
    }
    out
}
