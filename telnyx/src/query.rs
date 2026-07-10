//! Query-string encoding for Telnyx's bracketed parameter style.
//!
//! Why not `serde_urlencoded` (what reqwest's `query` feature uses): it rejects
//! sequence values, and Telnyx list endpoints take array filters such as
//! `filter[features]`. This encoder serializes params to a JSON map and encodes:
//!
//! - `null` → skipped
//! - scalars → `key=value`
//! - arrays of scalars → the key repeated per item (OpenAPI `form`/`explode`
//!   default, e.g. `filter[features]=sms&filter[features]=voice`)
//! - nested objects/arrays → [`Error::Encode`]
//!
//! Bracketed keys are declared as literal `#[serde(rename = "filter[x]")]`
//! attributes on params structs — never `#[serde(flatten)]`. Keys and values
//! are percent-encoded (`page[number]` → `page%5Bnumber%5D`), which the API
//! accepts.

use crate::error::Error;
use serde_json::Value;

/// Encode a `Serialize` params struct into a query string (no leading `?`).
/// Returns `Ok(None)` when nothing would be emitted.
pub(crate) fn to_query_string<P: serde::Serialize + ?Sized>(
    params: &P,
) -> Result<Option<String>, Error> {
    let value = serde_json::to_value(params)
        .map_err(|e| Error::Encode(format!("failed to serialize query parameters: {e}")))?;
    let map = match value {
        Value::Null => return Ok(None),
        Value::Object(m) => m,
        other => {
            return Err(Error::Encode(format!(
                "query parameters must serialize to a JSON object, got {}",
                json_type_name(&other)
            )));
        }
    };
    let mut ser = url::form_urlencoded::Serializer::new(String::new());
    let mut any = false;
    for (key, v) in &map {
        match v {
            Value::Null => {}
            Value::Array(items) => {
                for item in items {
                    append_scalar(&mut ser, key, item)?;
                    any = true;
                }
            }
            Value::Object(_) => {
                return Err(Error::Encode(format!(
                    "cannot encode nested object `{key}` as a query parameter"
                )));
            }
            scalar => {
                append_scalar(&mut ser, key, scalar)?;
                any = true;
            }
        }
    }
    Ok(any.then(|| ser.finish()))
}

fn append_scalar(
    ser: &mut url::form_urlencoded::Serializer<'_, String>,
    key: &str,
    v: &Value,
) -> Result<(), Error> {
    let s = match v {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::Null => return Ok(()),
        Value::Array(_) | Value::Object(_) => {
            return Err(Error::Encode(format!(
                "cannot encode nested value inside query parameter `{key}`"
            )));
        }
    };
    ser.append_pair(key, &s);
    Ok(())
}

fn json_type_name(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "a boolean",
        Value::Number(_) => "a number",
        Value::String(_) => "a string",
        Value::Array(_) => "an array",
        Value::Object(_) => "an object",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(serde::Serialize, Default)]
    struct P {
        #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
        page_number: Option<u32>,
        #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
        page_size: Option<u32>,
        #[serde(rename = "filter[features]", skip_serializing_if = "Option::is_none")]
        features: Option<Vec<String>>,
        #[serde(
            rename = "filter[phone_number][contains]",
            skip_serializing_if = "Option::is_none"
        )]
        contains: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        best_effort: Option<bool>,
    }

    #[test]
    fn brackets_are_percent_encoded() {
        let q = to_query_string(&P {
            page_number: Some(2),
            ..Default::default()
        })
        .unwrap()
        .unwrap();
        assert_eq!(q, "page%5Bnumber%5D=2");
    }

    #[test]
    fn arrays_repeat_the_key() {
        let q = to_query_string(&P {
            features: Some(vec!["sms".into(), "voice".into()]),
            ..Default::default()
        })
        .unwrap()
        .unwrap();
        assert_eq!(q, "filter%5Bfeatures%5D=sms&filter%5Bfeatures%5D=voice");
    }

    #[test]
    fn scalars_and_bools_and_special_chars() {
        let q = to_query_string(&P {
            contains: Some("+1 555".into()),
            best_effort: Some(true),
            ..Default::default()
        })
        .unwrap()
        .unwrap();
        // Alphabetical key order (serde_json map): best_effort < filter[…].
        assert_eq!(
            q,
            "best_effort=true&filter%5Bphone_number%5D%5Bcontains%5D=%2B1+555"
        );
    }

    #[test]
    fn empty_params_are_none() {
        assert!(to_query_string(&P::default()).unwrap().is_none());
    }

    #[test]
    fn nested_objects_error() {
        #[derive(serde::Serialize)]
        struct Bad {
            nested: std::collections::BTreeMap<String, String>,
        }
        let err = to_query_string(&Bad {
            nested: [("a".to_string(), "b".to_string())].into(),
        })
        .unwrap_err();
        assert!(matches!(err, Error::Encode(_)), "{err}");
    }
}
