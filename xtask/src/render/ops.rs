//! Operation-stub rendering: fn signature drafts + response-envelope detection.

use super::models::{Emitter, doc_line};
use crate::{naming, spec};
use serde_json::Value;

pub fn render_op(em: &mut Emitter<'_>, spec_v: &Value, op: &spec::Op<'_>) -> String {
    let fn_name = op.slug();
    let mut args: Vec<String> = vec!["&self".to_string()];
    let mut query_struct: Option<String> = None;

    let mut query_params: Vec<(String, Value)> = Vec::new();
    for p in op
        .value
        .get("parameters")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let p = spec::resolve(spec_v, p);
        let name = p.get("name").and_then(Value::as_str).unwrap_or("param");
        match p.get("in").and_then(Value::as_str) {
            Some("path") => args.push(format!("{}: &str", naming::field(name).0)),
            Some("query") => query_params.push((name.to_string(), p.clone())),
            _ => {}
        }
    }
    if !query_params.is_empty() {
        let name = format!("{}Params", naming::pascal(&fn_name));
        em.emit_query_params(&name, &query_params);
        args.push(format!("params: {name}"));
        query_struct = Some(name);
    }

    let mut body_struct: Option<String> = None;
    if let Some(body_schema) = op
        .value
        .pointer("/requestBody/content/application~1json/schema")
    {
        let base = format!("{}Params", naming::pascal(&fn_name));
        let hint = if query_struct.is_some() {
            format!("{base}Body")
        } else {
            base
        };
        let ty = em.request_type(&hint, body_schema);
        args.push(format!("params: {ty}"));
        body_struct = Some(ty);
    }

    let (resp_ty, extract) = response_type(em, spec_v, op);

    let summary = doc_line(op.value.get("summary")).unwrap_or_default();
    let mut out = String::new();
    if !summary.is_empty() {
        out.push_str(&format!("/// {summary}\n///\n"));
    }
    out.push_str(&format!("/// `{} {}`\n", op.method.to_uppercase(), op.path));
    out.push_str(&format!(
        "pub fn {fn_name}({}) -> ApiRequest<'a, {resp_ty}> {{\n",
        args.join(", ")
    ));
    out.push_str(&format!("    // extraction: {extract}\n"));
    if let Some(q) = &query_struct {
        out.push_str(&format!("    // query params: {q} (use .query(&params))\n"));
    }
    if let Some(b) = &body_struct {
        out.push_str(&format!("    // JSON body: {b} (use .json(&params))\n"));
    }
    out.push_str("    todo!()\n}\n\n");
    out
}

/// Detect the `{"data": …}` envelope and pick (rust type, Extract mode).
fn response_type(em: &mut Emitter<'_>, spec_v: &Value, op: &spec::Op<'_>) -> (String, String) {
    let responses = op.value.get("responses");
    let schema = ["200", "201", "202", "default"].iter().find_map(|code| {
        responses?
            .get(*code)
            .map(|r| spec::resolve(spec_v, r))
            .and_then(|r| r.pointer("/content/application~1json/schema"))
    });
    let Some(schema) = schema else {
        return (
            "()".to_string(),
            "Extract::Empty (204/empty body)".to_string(),
        );
    };
    let resolved = spec::resolve(spec_v, schema);
    let hint = format!("{}Response", naming::pascal(&op.slug()));

    if let Some(data) = resolved.pointer("/properties/data") {
        let data_resolved = spec::resolve(spec_v, data);
        let is_array = data_resolved.get("type").and_then(Value::as_str) == Some("array")
            || data_resolved.get("items").is_some();
        if is_array {
            let items = data_resolved.get("items").cloned().unwrap_or(Value::Null);
            let item_ty = em.response_type(&format!("{hint}Item"), &items);
            let has_meta = resolved.pointer("/properties/meta").is_some();
            let extract = if has_meta {
                "Extract::Body → ListResponse<T> (data + meta)"
            } else {
                "Extract::Body → ListResponse<T> (data array, no meta seen)"
            };
            return (format!("ListResponse<{item_ty}>"), extract.to_string());
        }
        let ty = em.response_type(&format!("{hint}Data"), data);
        return (ty, "Extract::Data → unwraps {\"data\": T}".to_string());
    }
    let ty = em.response_type(&hint, schema);
    (
        ty,
        "Extract::Body → whole body (no data envelope)".to_string(),
    )
}
