//! Error types: transport failures, decode failures, and the Telnyx
//! `{"errors": […]}` envelope, parsed defensively against known spec quirks.

use std::fmt;
use std::time::Duration;

/// Any error produced by this SDK.
///
/// The variants are the error kinds; the helper predicates
/// ([`is_rate_limit`](Error::is_rate_limit), [`status`](Error::status),
/// [`request_id`](Error::request_id), …) cover the common checks without
/// matching.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The API answered with a non-2xx status. Boxed to keep `Result<T, Error>` small.
    #[error(transparent)]
    Api(Box<ApiErrorResponse>),

    /// The request never produced an HTTP response (DNS, connect, TLS, …).
    #[error("transport error: {0}")]
    Transport(#[source] reqwest::Error),

    /// The request exceeded its timeout (default 60 s; see
    /// [`ClientBuilder::timeout`](crate::ClientBuilder::timeout) and
    /// [`ApiRequest::timeout`](crate::ApiRequest::timeout)).
    #[error("request timed out after {after:?}")]
    Timeout {
        /// The timeout that was exceeded.
        after: Duration,
        /// The underlying reqwest error.
        #[source]
        source: reqwest::Error,
    },

    /// A 2xx response body failed to deserialize into the expected type.
    /// Carries the status and a body snippet — please include both in bug reports.
    #[error(
        "failed to decode response body (status {status}): {source}; body starts: {body_snippet:?}"
    )]
    Decode {
        /// HTTP status of the response that failed to decode.
        status: http::StatusCode,
        /// Request id extracted from the response headers, when present.
        request_id: Option<String>,
        /// The first bytes of the body (lossy UTF-8, truncated).
        body_snippet: String,
        /// The underlying serde error.
        #[source]
        source: serde_json::Error,
    },

    /// Webhook signature verification or event parsing failed.
    #[cfg(feature = "webhooks")]
    #[cfg_attr(docsrs, doc(cfg(feature = "webhooks")))]
    #[error(transparent)]
    Webhook(#[from] crate::webhooks::WebhookError),

    /// Request parameters could not be encoded (query string or JSON body).
    #[error("cannot encode request: {0}")]
    Encode(String),

    /// Client construction or configuration problem (missing API key,
    /// unparseable base URL, missing environment variable, …).
    #[error("configuration error: {0}")]
    Config(String),
}

impl Error {
    /// The HTTP status, for [`Api`](Error::Api) and [`Decode`](Error::Decode) errors.
    pub fn status(&self) -> Option<http::StatusCode> {
        match self {
            Error::Api(e) => Some(e.status),
            Error::Decode { status, .. } => Some(*status),
            _ => None,
        }
    }

    /// The request id Telnyx attached to the response, when one was found.
    /// Include it when contacting Telnyx support about a failed request.
    pub fn request_id(&self) -> Option<&str> {
        match self {
            Error::Api(e) => e.request_id.as_deref(),
            Error::Decode { request_id, .. } => request_id.as_deref(),
            _ => None,
        }
    }

    /// The parsed entries of the `{"errors": […]}` envelope (empty for
    /// non-API errors or unparseable bodies).
    pub fn api_errors(&self) -> &[ApiError] {
        match self {
            Error::Api(e) => &e.errors,
            _ => &[],
        }
    }

    /// True for HTTP 429 or any error entry with Telnyx code `10011`
    /// ("Too many requests").
    pub fn is_rate_limit(&self) -> bool {
        match self {
            Error::Api(e) => {
                e.status == http::StatusCode::TOO_MANY_REQUESTS
                    || e.errors
                        .iter()
                        .any(|err| err.code.as_deref() == Some("10011"))
            }
            _ => false,
        }
    }

    /// True when the request timed out.
    pub fn is_timeout(&self) -> bool {
        matches!(self, Error::Timeout { .. })
    }

    /// True for HTTP 404.
    pub fn is_not_found(&self) -> bool {
        self.status() == Some(http::StatusCode::NOT_FOUND)
    }

    /// True for HTTP 401/403 (bad or unauthorized API key).
    pub fn is_auth(&self) -> bool {
        matches!(
            self.status(),
            Some(http::StatusCode::UNAUTHORIZED) | Some(http::StatusCode::FORBIDDEN)
        )
    }

    /// Seconds until the rate-limit window resets, when the server said
    /// (parsed from the `x-ratelimit-reset` header of a 429).
    pub fn retry_after(&self) -> Option<Duration> {
        match self {
            Error::Api(e) => e.rate_limit.as_ref().and_then(|rl| rl.reset),
            _ => None,
        }
    }
}

/// A non-2xx API response: status, parsed error entries, request id, and
/// rate-limit headers.
#[derive(Debug)]
#[non_exhaustive]
pub struct ApiErrorResponse {
    /// The HTTP status code.
    pub status: http::StatusCode,
    /// Parsed entries of the `{"errors": […]}` envelope. Empty when the body
    /// was missing or unparseable (see [`raw_body`](Self::raw_body)).
    pub errors: Vec<ApiError>,
    /// Request id extracted from the response headers, when present.
    pub request_id: Option<String>,
    /// Parsed `x-ratelimit-*` headers, when present.
    pub rate_limit: Option<RateLimitInfo>,
    /// The (truncated) response body — only set when the error envelope
    /// failed to parse, so the information is not lost.
    pub raw_body: Option<String>,
}

impl fmt::Display for ApiErrorResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Telnyx API error (status {})", self.status.as_u16())?;
        if let Some(first) = self.errors.first() {
            write!(f, ": ")?;
            if let Some(code) = &first.code {
                write!(f, "[{code}] ")?;
            }
            match (first.title.as_deref(), first.detail()) {
                (Some(t), Some(d)) => write!(f, "{t} — {d}")?,
                (Some(t), None) => write!(f, "{t}")?,
                (None, Some(d)) => write!(f, "{d}")?,
                (None, None) => write!(f, "(no detail)")?,
            }
            if self.errors.len() > 1 {
                write!(f, " (+{} more)", self.errors.len() - 1)?;
            }
        } else if let Some(raw) = &self.raw_body {
            write!(f, ": {raw}")?;
        }
        if let Some(id) = &self.request_id {
            write!(f, " (request_id: {id})")?;
        }
        Ok(())
    }
}

impl std::error::Error for ApiErrorResponse {}

/// One entry of the `{"errors": […]}` envelope.
///
/// Parsed defensively: `code` is documented as a numeric string but some spec
/// schemas emit an integer, and some responses use `description` instead of
/// `detail` — [`detail()`](Self::detail) merges the two.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct ApiError {
    /// Telnyx error code, e.g. `"10015"`. See
    /// <https://developers.telnyx.com/docs/overview/errors> for the catalog.
    #[serde(default, deserialize_with = "de_opt_string_or_int")]
    pub code: Option<String>,
    /// Short human-readable summary.
    pub title: Option<String>,
    detail: Option<String>,
    description: Option<String>,
    /// Where in the request the error originated.
    pub source: Option<ErrorSource>,
    /// Free-form extra context (often a documentation URL).
    pub meta: Option<serde_json::Value>,
}

impl ApiError {
    /// The long-form description. Merges the spec's `detail` / `description`
    /// inconsistency (some error schemas use one name, some the other).
    pub fn detail(&self) -> Option<&str> {
        self.detail.as_deref().or(self.description.as_deref())
    }
}

/// Pointer to the part of the request an [`ApiError`] refers to.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct ErrorSource {
    /// JSON pointer (RFC 6901) to the offending body field.
    pub pointer: Option<String>,
    /// The query parameter that caused the error.
    pub parameter: Option<String>,
}

/// Parsed `x-ratelimit-*` response headers.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct RateLimitInfo {
    /// The applicable request limit (`x-ratelimit-limit`).
    pub limit: Option<u64>,
    /// Requests remaining in the current window (`x-ratelimit-remaining`).
    pub remaining: Option<u64>,
    /// Time until the window resets (`x-ratelimit-reset`, seconds).
    pub reset: Option<Duration>,
}

impl RateLimitInfo {
    pub(crate) fn from_headers(headers: &http::HeaderMap) -> Option<Self> {
        let get = |name: &str| {
            headers
                .get(name)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.trim().parse::<u64>().ok())
        };
        let limit = get("x-ratelimit-limit");
        let remaining = get("x-ratelimit-remaining");
        let reset = get("x-ratelimit-reset").map(Duration::from_secs);
        if limit.is_none() && remaining.is_none() && reset.is_none() {
            None
        } else {
            Some(Self {
                limit,
                remaining,
                reset,
            })
        }
    }
}

/// Accept both `"10011"` and `10011` for error codes (the spec is inconsistent).
pub(crate) fn de_opt_string_or_int<'de, D>(d: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum Raw {
        S(String),
        I(i64),
        U(u64),
    }
    let raw = <Option<Raw> as serde::Deserialize>::deserialize(d)?;
    Ok(raw.map(|r| match r {
        Raw::S(s) => s,
        Raw::I(i) => i.to_string(),
        Raw::U(u) => u.to_string(),
    }))
}

/// Truncate a byte slice into a lossy UTF-8 string of at most `max`
/// characters, with values of secret-bearing JSON keys masked.
///
/// Error snippets end up in logs, terminals, and bug reports; Telnyx
/// response bodies can contain live credentials (e.g. a credential
/// connection's SIP `password`). Masking runs on the full body *before*
/// truncation so a secret can't survive by straddling the cut.
pub(crate) fn truncate_lossy(bytes: &[u8], max: usize) -> String {
    let s = mask_sensitive(&String::from_utf8_lossy(bytes));
    let mut out: String = s.chars().take(max).collect();
    if s.chars().count() > max {
        out.push('…');
    }
    out
}

/// Like [`truncate_lossy`], but centered on `column` (a serde parse-error
/// position) so the snippet shows the offending region instead of the body's
/// start — a naive-datetime at byte 2000 is invisible in a head-truncated
/// snippet.
pub(crate) fn snippet_around(bytes: &[u8], column: usize, max: usize) -> String {
    let s = String::from_utf8_lossy(bytes);
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max {
        return mask_sensitive(&s);
    }
    let half = max / 2;
    let center = column.min(chars.len());
    let start = center.saturating_sub(half);
    let end = (center + half).min(chars.len());
    let mut out = String::new();
    if start > 0 {
        out.push('…');
    }
    out.push_str(&mask_sensitive(
        &chars[start..end].iter().collect::<String>(),
    ));
    if end < chars.len() {
        out.push('…');
    }
    out
}

/// JSON keys whose string values are masked in error snippets
/// (case-insensitive substring match).
const SENSITIVE_KEY_PARTS: &[&str] = &[
    "password",
    "secret",
    "token",
    "api_key",
    "authorization",
    "private_key",
    "certificate",
    "credential",
];

fn is_sensitive_key(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    SENSITIVE_KEY_PARTS.iter().any(|p| lower.contains(p))
}

/// Read a JSON string literal starting at the `"` at `start`; returns the
/// index one past the closing quote. `None` when unterminated (truncation).
fn read_json_string(bytes: &[u8], start: usize) -> Option<usize> {
    debug_assert_eq!(bytes.get(start), Some(&b'"'));
    let mut i = start + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'"' => return Some(i + 1),
            _ => i += 1,
        }
    }
    None
}

/// Replace `"…"` values of sensitive-looking keys with `"«redacted»"`.
/// Best-effort JSON-ish scan; non-JSON input passes through unchanged.
fn mask_sensitive(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'"' {
            // Copy up to the next quote (or the end) in one go.
            let next = s[i..].find('"').map_or(s.len(), |off| i + off);
            out.push_str(&s[i..next]);
            i = next;
            continue;
        }
        let Some(key_end) = read_json_string(bytes, i) else {
            // Unterminated string (truncated input) — copy the rest.
            out.push_str(&s[i..]);
            break;
        };
        out.push_str(&s[i..key_end]);
        let key = &s[i + 1..key_end - 1];
        i = key_end;

        // Only strings in key position (followed by `:`) are candidates.
        let mut j = i;
        while j < bytes.len() && bytes[j].is_ascii_whitespace() {
            j += 1;
        }
        if j >= bytes.len() || bytes[j] != b':' || !is_sensitive_key(key) {
            continue;
        }
        let mut k = j + 1;
        while k < bytes.len() && bytes[k].is_ascii_whitespace() {
            k += 1;
        }
        if k < bytes.len() && bytes[k] == b'"' {
            match read_json_string(bytes, k) {
                Some(value_end) => {
                    out.push_str(&s[i..k]);
                    out.push_str("\"«redacted»\"");
                    i = value_end;
                }
                None => {
                    // Value got cut off mid-secret — drop the partial value.
                    out.push_str(&s[i..k]);
                    out.push_str("\"«redacted»");
                    i = bytes.len();
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_accepts_string_and_int() {
        let a: ApiError = serde_json::from_str(r#"{"code": "10011", "title": "t"}"#).unwrap();
        assert_eq!(a.code.as_deref(), Some("10011"));
        let b: ApiError = serde_json::from_str(r#"{"code": 10011, "title": "t"}"#).unwrap();
        assert_eq!(b.code.as_deref(), Some("10011"));
        let c: ApiError = serde_json::from_str(r#"{"title": "t"}"#).unwrap();
        assert_eq!(c.code, None);
    }

    #[test]
    fn detail_merges_description() {
        let a: ApiError = serde_json::from_str(r#"{"code":"1","detail":"from detail"}"#).unwrap();
        assert_eq!(a.detail(), Some("from detail"));
        let b: ApiError =
            serde_json::from_str(r#"{"code":"1","description":"from description"}"#).unwrap();
        assert_eq!(b.detail(), Some("from description"));
        let c: ApiError =
            serde_json::from_str(r#"{"code":"1","detail":"d","description":"x"}"#).unwrap();
        assert_eq!(c.detail(), Some("d"));
    }

    #[test]
    fn display_is_informative() {
        let e = ApiErrorResponse {
            status: http::StatusCode::UNPROCESSABLE_ENTITY,
            errors: vec![
                serde_json::from_str(
                    r#"{"code":"10015","title":"Invalid parameter","detail":"The 'to' field is required"}"#,
                )
                .unwrap(),
                serde_json::from_str(r#"{"code":"10016","title":"Other"}"#).unwrap(),
            ],
            request_id: Some("req_123".into()),
            rate_limit: None,
            raw_body: None,
        };
        let s = e.to_string();
        assert!(s.contains("422"), "{s}");
        assert!(s.contains("10015"), "{s}");
        assert!(s.contains("The 'to' field is required"), "{s}");
        assert!(s.contains("+1 more"), "{s}");
        assert!(s.contains("req_123"), "{s}");
    }
}
