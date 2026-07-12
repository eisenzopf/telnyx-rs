//! The request pipeline: lazy [`ApiRequest`]s, the `{"data": …}` envelope
//! extraction, and the retry/backoff loop.

use crate::client::{BackoffConfig, Client};
use crate::error::{Error, RateLimitInfo, truncate_lossy};
use crate::types::Data;
use std::future::{Future, IntoFuture};
use std::marker::PhantomData;
use std::pin::Pin;
use std::time::Duration;

/// Percent-encode a path segment (for interpolating ids into URL paths).
#[allow(dead_code)] // used by resource modules as product phases land
pub(crate) fn pct(segment: &str) -> String {
    use percent_encoding::{AsciiSet, CONTROLS};
    // Everything a raw path segment cannot safely carry.
    const SEGMENT: &AsciiSet = &CONTROLS
        .add(b' ')
        .add(b'"')
        .add(b'#')
        .add(b'<')
        .add(b'>')
        .add(b'?')
        .add(b'`')
        .add(b'{')
        .add(b'}')
        .add(b'/')
        .add(b'%')
        .add(b'[')
        .add(b']')
        .add(b'\\')
        .add(b'^')
        .add(b'|');
    percent_encoding::utf8_percent_encode(segment, SEGMENT).to_string()
}

/// How the 2xx response body maps to the operation's return type.
#[derive(Debug, Clone, Copy)]
#[allow(dead_code)] // Data/Empty are constructed by resource modules as product phases land
pub(crate) enum Extract {
    /// Deserialize `{"data": T}` and return the inner `T` (single resources).
    Data,
    /// Deserialize the whole body as `T` ([`ListResponse`](crate::ListResponse), odd shapes).
    Body,
    /// The endpoint returns 204 / an empty body; `T` is `()`. An empty body is
    /// decoded as JSON `null`.
    Empty,
}

/// Status/headers/bytes of a raw 2xx response, plus the extracted request id.
///
/// Produced by [`ApiRequest::send_raw`] — the escape from typed decoding.
#[derive(Debug, Clone)]
pub struct RawResponse {
    /// HTTP status code (always 2xx — error statuses become [`Error::Api`]).
    pub status: http::StatusCode,
    /// All response headers.
    pub headers: http::HeaderMap,
    /// The unparsed response body.
    pub body: bytes::Bytes,
    /// Request id extracted from the response headers, when present.
    pub request_id: Option<String>,
}

impl RawResponse {
    /// Deserialize the body into `T` (same decoding used by typed operations).
    pub fn json<T: serde::de::DeserializeOwned>(&self) -> Result<T, Error> {
        decode(self)
    }
}

#[derive(Default)]
struct RequestOverrides {
    timeout: Option<Duration>,
    max_retries: Option<u32>,
    headers: Vec<(http::HeaderName, http::HeaderValue)>,
    query_pairs: Vec<(String, String)>,
}

pub(crate) struct RequestParts {
    pub(crate) method: http::Method,
    pub(crate) url: url::Url,
    pub(crate) body: Option<bytes::Bytes>,
    pub(crate) headers: Vec<(http::HeaderName, http::HeaderValue)>,
    pub(crate) timeout: Duration,
}

/// A prepared API call. Lazy: nothing is sent until you `.await` it (or call
/// [`send_raw`](Self::send_raw)).
///
/// Every operation in this SDK returns one of these, which is what provides
/// per-request overrides and raw-response access uniformly:
///
/// ```no_run
/// # async fn demo() -> Result<(), telnyx::Error> {
/// # let client = telnyx::Client::from_env()?;
/// // Typed await:
/// let v: telnyx::types::Data<serde_json::Value> = client.get("/balance").await?;
///
/// // Per-request overrides + raw access:
/// let raw = client
///     .get::<serde_json::Value>("/balance")
///     .max_retries(0)
///     .timeout(std::time::Duration::from_secs(5))
///     .send_raw()
///     .await?;
/// println!("{} bytes, request_id={:?}", raw.body.len(), raw.request_id);
/// # Ok(())
/// # }
/// ```
#[must_use = "ApiRequest does nothing until awaited or sent with send_raw()"]
pub struct ApiRequest<'a, T> {
    client: &'a Client,
    method: http::Method,
    path: String,
    query: Result<Option<String>, Error>,
    body: Result<Option<bytes::Bytes>, Error>,
    extract: Extract,
    overrides: RequestOverrides,
    _marker: PhantomData<fn() -> T>,
}

impl<'a, T> ApiRequest<'a, T> {
    pub(crate) fn new(
        client: &'a Client,
        method: http::Method,
        path: impl Into<String>,
        extract: Extract,
    ) -> Self {
        Self {
            client,
            method,
            path: path.into(),
            query: Ok(None),
            body: Ok(None),
            extract,
            overrides: RequestOverrides::default(),
            _marker: PhantomData,
        }
    }

    /// Set the JSON request body (replaces any previous body).
    pub fn json(mut self, body: &(impl serde::Serialize + ?Sized)) -> Self {
        self.body = serde_json::to_vec(body)
            .map(|v| Some(bytes::Bytes::from(v)))
            .map_err(|e| Error::Encode(format!("failed to serialize request body: {e}")));
        self
    }

    /// Set the query string from a `Serialize` params struct (replaces any
    /// previous query). See the crate docs for the bracketed-parameter
    /// encoding rules.
    pub fn query(mut self, params: &(impl serde::Serialize + ?Sized)) -> Self {
        self.query = crate::query::to_query_string(params);
        self
    }

    /// Override the timeout for this request only (default: the client's,
    /// normally 60 s).
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.overrides.timeout = Some(timeout);
        self
    }

    /// Override the retry budget for this request only (`0` disables retries;
    /// default: the client's, normally 2).
    pub fn max_retries(mut self, max_retries: u32) -> Self {
        self.overrides.max_retries = Some(max_retries);
        self
    }

    /// Add an extra header to this request.
    pub fn header(mut self, name: http::HeaderName, value: http::HeaderValue) -> Self {
        self.overrides.headers.push((name, value));
        self
    }

    /// Add one extra query pair to this request (appended after
    /// [`query`](Self::query) parameters; both key and value are encoded).
    pub fn query_pair(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.overrides.query_pairs.push((key.into(), value.into()));
        self
    }

    /// Send the request and return the raw 2xx response (status, headers,
    /// bytes, request id) instead of decoding it.
    ///
    /// Retries, auth, and error parsing behave exactly like the typed path:
    /// non-2xx statuses still surface as [`Error::Api`].
    pub async fn send_raw(self) -> Result<RawResponse, Error> {
        let (client, parts, max_retries) = self.into_parts()?;
        client.execute(parts, max_retries).await
    }

    fn into_parts(self) -> Result<(&'a Client, RequestParts, u32), Error> {
        let query = self.query?;
        let body = self.body?;
        let cfg = self.client.config();

        let mut url = cfg.base_url.clone();
        let full_path = format!("{}{}", url.path().trim_end_matches('/'), self.path);
        url.set_path(&full_path);

        let mut qs = query.unwrap_or_default();
        if !self.overrides.query_pairs.is_empty() {
            let mut ser = url::form_urlencoded::Serializer::new(String::new());
            for (k, v) in &self.overrides.query_pairs {
                ser.append_pair(k, v);
            }
            let extra = ser.finish();
            if qs.is_empty() {
                qs = extra;
            } else {
                qs = format!("{qs}&{extra}");
            }
        }
        if !qs.is_empty() {
            url.set_query(Some(&qs));
        }

        let parts = RequestParts {
            method: self.method,
            url,
            body,
            headers: self.overrides.headers,
            timeout: self.overrides.timeout.unwrap_or(cfg.timeout),
        };
        let max_retries = self.overrides.max_retries.unwrap_or(cfg.max_retries);
        Ok((self.client, parts, max_retries))
    }
}

impl<'a, T> IntoFuture for ApiRequest<'a, T>
where
    T: serde::de::DeserializeOwned + 'a,
{
    type Output = Result<T, Error>;
    type IntoFuture = Pin<Box<dyn Future<Output = Result<T, Error>> + Send + 'a>>;

    fn into_future(self) -> Self::IntoFuture {
        let extract = self.extract;
        Box::pin(async move {
            let raw = self.send_raw().await?;
            match extract {
                Extract::Data => Ok(decode::<Data<T>>(&raw)?.data),
                Extract::Body | Extract::Empty => decode::<T>(&raw),
            }
        })
    }
}

impl Client {
    pub(crate) fn op<T>(
        &self,
        method: http::Method,
        path: impl Into<String>,
        extract: Extract,
    ) -> ApiRequest<'_, T> {
        ApiRequest::new(self, method, path, extract)
    }

    /// `{"data": T}`-enveloped operation.
    #[allow(dead_code)] // used by resource modules as they land
    pub(crate) fn op_data<T>(
        &self,
        method: http::Method,
        path: impl Into<String>,
    ) -> ApiRequest<'_, T> {
        self.op(method, path, Extract::Data)
    }

    /// Whole-body operation (lists, odd shapes).
    #[allow(dead_code)] // used by resource modules as they land
    pub(crate) fn op_body<T>(
        &self,
        method: http::Method,
        path: impl Into<String>,
    ) -> ApiRequest<'_, T> {
        self.op(method, path, Extract::Body)
    }

    /// Empty-body operation (`T = ()`).
    #[allow(dead_code)] // used by resource modules as they land
    pub(crate) fn op_empty(
        &self,
        method: http::Method,
        path: impl Into<String>,
    ) -> ApiRequest<'_, ()> {
        self.op(method, path, Extract::Empty)
    }

    pub(crate) async fn execute(
        &self,
        parts: RequestParts,
        max_retries: u32,
    ) -> Result<RawResponse, Error> {
        let backoff = &self.config().backoff;
        let mut attempt: u32 = 0;
        loop {
            #[cfg(feature = "tracing")]
            tracing::debug!(method = %parts.method, url = %parts.url, attempt, "telnyx: sending request");

            match self.attempt_once(&parts).await {
                Ok(raw) => {
                    #[cfg(feature = "tracing")]
                    tracing::debug!(
                        status = raw.status.as_u16(),
                        request_id = raw.request_id.as_deref().unwrap_or("-"),
                        attempt,
                        "telnyx: response"
                    );
                    if raw.status.is_success() {
                        return Ok(raw);
                    }
                    let retryable = matches!(raw.status.as_u16(), 408 | 409 | 429 | 500..=599);
                    if !retryable || attempt >= max_retries {
                        return Err(error_from_response(raw));
                    }
                    let hint = reset_hint(&raw.headers);
                    let delay = backoff_delay(attempt, backoff, hint);
                    #[cfg(feature = "tracing")]
                    tracing::debug!(
                        delay_ms = delay.as_millis() as u64,
                        status = raw.status.as_u16(),
                        "telnyx: retrying"
                    );
                    tokio::time::sleep(delay).await;
                }
                Err(e) => {
                    let retryable = e.is_connect() || e.is_timeout();
                    if !retryable || attempt >= max_retries {
                        return Err(map_reqwest_error(e, parts.timeout));
                    }
                    let delay = backoff_delay(attempt, backoff, None);
                    #[cfg(feature = "tracing")]
                    tracing::debug!(delay_ms = delay.as_millis() as u64, error = %e, "telnyx: retrying after transport error");
                    tokio::time::sleep(delay).await;
                }
            }
            attempt += 1;
        }
    }

    async fn attempt_once(&self, parts: &RequestParts) -> Result<RawResponse, reqwest::Error> {
        let inner = self.inner();
        let mut rb = inner
            .http
            .request(parts.method.clone(), parts.url.clone())
            .timeout(parts.timeout)
            .header(http::header::AUTHORIZATION, inner.auth_header.clone())
            .header(http::header::USER_AGENT, inner.cfg.user_agent.clone())
            .header(http::header::ACCEPT, "application/json");
        if let Some(body) = &parts.body {
            rb = rb
                .header(http::header::CONTENT_TYPE, "application/json")
                .body(body.clone());
        }
        for (name, value) in &parts.headers {
            rb = rb.header(name.clone(), value.clone());
        }
        let resp = rb.send().await?;
        let status = resp.status();
        let headers = resp.headers().clone();
        let body = resp.bytes().await?;
        let request_id = extract_request_id(&headers);
        Ok(RawResponse {
            status,
            headers,
            body,
            request_id,
        })
    }
}

/// Ordered candidates for the request-id response header.
/// The exact name is confirmed against live responses before 1.0
/// (worst case: `request_id()` is `None` and headers stay available on
/// [`RawResponse`]).
const REQUEST_ID_HEADERS: [&str; 3] = ["x-request-id", "request-id", "x-telnyx-request-id"];

pub(crate) fn extract_request_id(headers: &http::HeaderMap) -> Option<String> {
    REQUEST_ID_HEADERS
        .iter()
        .find_map(|name| headers.get(*name))
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned)
}

/// `x-ratelimit-reset` is documented (seconds until the window resets);
/// `Retry-After` is honored opportunistically if Telnyx ever sends it.
fn reset_hint(headers: &http::HeaderMap) -> Option<Duration> {
    let parse = |name: &str| headers.get(name)?.to_str().ok()?.trim().parse::<u64>().ok();
    parse("x-ratelimit-reset")
        .or_else(|| parse("retry-after"))
        .map(Duration::from_secs)
}

/// Exponential backoff with full jitter; a 429's reset hint raises the wait
/// (capped separately so a large window cannot stall callers for minutes).
pub(crate) fn backoff_delay(
    attempt: u32,
    cfg: &BackoffConfig,
    reset_hint: Option<Duration>,
) -> Duration {
    let exp = cfg
        .base
        .saturating_mul(2u32.saturating_pow(attempt.min(16)));
    let jittered = exp.mul_f64(fastrand::f64());
    let delay = jittered.min(cfg.max_delay);
    match reset_hint {
        Some(reset) => delay.max(reset).min(cfg.max_ratelimit_wait),
        None => delay,
    }
}

fn map_reqwest_error(e: reqwest::Error, timeout: Duration) -> Error {
    if e.is_timeout() {
        Error::Timeout {
            after: timeout,
            source: e,
        }
    } else {
        Error::Transport(e)
    }
}

fn error_from_response(raw: RawResponse) -> Error {
    #[derive(serde::Deserialize)]
    struct Envelope {
        #[serde(default)]
        errors: Vec<crate::error::ApiError>,
    }
    let rate_limit = RateLimitInfo::from_headers(&raw.headers);
    let parsed: Option<Envelope> = serde_json::from_slice(&raw.body).ok();
    let (errors, raw_body) = match parsed {
        Some(env) if !env.errors.is_empty() => (env.errors, None),
        _ => (Vec::new(), Some(truncate_lossy(&raw.body, 2000))),
    };
    Error::Api(Box::new(crate::error::ApiErrorResponse {
        status: raw.status,
        errors,
        request_id: raw.request_id,
        rate_limit,
        raw_body,
    }))
}

/// Decode a 2xx body; an empty body is treated as JSON `null` (so `()` and
/// `Option<T>` targets work for 204-style responses).
fn decode<T: serde::de::DeserializeOwned>(raw: &RawResponse) -> Result<T, Error> {
    let bytes: &[u8] = if raw.body.is_empty() {
        b"null"
    } else {
        &raw.body
    };
    serde_json::from_slice(bytes).map_err(|source| Error::Decode {
        status: raw.status,
        request_id: raw.request_id.clone(),
        // Centered on the parse error so the offending field is visible.
        body_snippet: crate::error::snippet_around(&raw.body, source.column(), 400),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pct_escapes_path_hostiles() {
        assert_eq!(pct("abc-123_ok.~"), "abc-123_ok.~");
        assert_eq!(pct("a/b"), "a%2Fb");
        assert_eq!(pct("a b%c"), "a%20b%25c");
        assert_eq!(pct("v3:K+x?"), "v3:K+x%3F");
    }

    #[test]
    fn backoff_respects_caps_and_reset() {
        let cfg = BackoffConfig::new(
            Duration::from_millis(100),
            Duration::from_millis(500),
            Duration::from_millis(800),
        );
        for attempt in 0..10 {
            let d = backoff_delay(attempt, &cfg, None);
            assert!(d <= Duration::from_millis(500), "attempt {attempt}: {d:?}");
        }
        // A reset hint raises the delay to at least the hint…
        let d = backoff_delay(0, &cfg, Some(Duration::from_millis(600)));
        assert!(d >= Duration::from_millis(600), "{d:?}");
        // …but never past the rate-limit cap.
        let d = backoff_delay(0, &cfg, Some(Duration::from_secs(3600)));
        assert_eq!(d, Duration::from_millis(800));
    }

    #[test]
    fn request_id_candidates_in_order() {
        let mut h = http::HeaderMap::new();
        assert_eq!(extract_request_id(&h), None);
        h.insert("x-telnyx-request-id", "later".parse().unwrap());
        assert_eq!(extract_request_id(&h).as_deref(), Some("later"));
        h.insert("x-request-id", "first".parse().unwrap());
        assert_eq!(extract_request_id(&h).as_deref(), Some("first"));
    }
}
