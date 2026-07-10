//! Ed25519 signature verification.

use super::event::Event;
use super::{DEFAULT_TOLERANCE, SIGNATURE_HEADER, TIMESTAMP_HEADER, WebhookError};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Verifies Telnyx webhook signatures (and parses events).
///
/// Standalone — receive-only services don't need a [`Client`](crate::Client):
///
/// ```no_run
/// # fn demo(headers: http::HeaderMap, body: &[u8]) -> Result<(), telnyx::webhooks::WebhookError> {
/// use telnyx::webhooks::Verifier;
///
/// let verifier = Verifier::from_env()?; // TELNYX_PUBLIC_KEY
/// let event = verifier.unwrap_headers(&headers, body)?;
/// println!("{} at {}", event.event_type, event.occurred_at);
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct Verifier {
    key: ed25519_dalek::VerifyingKey,
    tolerance: Duration,
}

impl std::fmt::Debug for Verifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Verifier")
            .field("tolerance", &self.tolerance)
            .finish_non_exhaustive()
    }
}

impl Verifier {
    /// Build a verifier from the account's public key: base64 of 32 raw
    /// Ed25519 bytes, from the Mission Control Portal
    /// (<https://portal.telnyx.com/#/api-keys/public-key>).
    pub fn new(public_key_base64: &str) -> Result<Self, WebhookError> {
        let bytes = BASE64
            .decode(public_key_base64.trim())
            .map_err(|_| WebhookError::InvalidPublicKey)?;
        let arr: [u8; 32] = bytes
            .try_into()
            .map_err(|_| WebhookError::InvalidPublicKey)?;
        let key = ed25519_dalek::VerifyingKey::from_bytes(&arr)
            .map_err(|_| WebhookError::InvalidPublicKey)?;
        Ok(Self {
            key,
            tolerance: DEFAULT_TOLERANCE,
        })
    }

    /// Build a verifier from the `TELNYX_PUBLIC_KEY` environment variable.
    pub fn from_env() -> Result<Self, WebhookError> {
        let pk = std::env::var(crate::client::ENV_PUBLIC_KEY)
            .map_err(|_| WebhookError::MissingPublicKey)?;
        Self::new(&pk)
    }

    /// Change the replay-protection window (default 300 s — see
    /// [`DEFAULT_TOLERANCE`]). Unlike the official SDKs, this is tunable.
    #[must_use]
    pub fn with_tolerance(mut self, tolerance: Duration) -> Self {
        self.tolerance = tolerance;
        self
    }

    /// Verify a webhook's signature and timestamp.
    ///
    /// `signature_b64` and `timestamp` are the values of the
    /// [`SIGNATURE_HEADER`] and [`TIMESTAMP_HEADER`] headers; `raw_body` is
    /// the request body **exactly as received** — verification fails on
    /// re-serialized JSON.
    pub fn verify(
        &self,
        signature_b64: &str,
        timestamp: &str,
        raw_body: &[u8],
    ) -> Result<(), WebhookError> {
        let ts: i64 = timestamp
            .trim()
            .parse()
            .map_err(|_| WebhookError::InvalidTimestamp)?;
        let skew = now_unix() - ts;
        if skew.unsigned_abs() > self.tolerance.as_secs() {
            return Err(WebhookError::TimestampOutsideTolerance { skew_secs: skew });
        }

        let sig_bytes = BASE64
            .decode(signature_b64.trim())
            .map_err(|_| WebhookError::InvalidSignatureEncoding)?;
        let sig_arr: [u8; 64] = sig_bytes
            .try_into()
            .map_err(|_| WebhookError::InvalidSignatureEncoding)?;
        let signature = ed25519_dalek::Signature::from_bytes(&sig_arr);

        // Signed message: "{timestamp}|{raw_body}", timestamp exactly as sent.
        let mut message = Vec::with_capacity(timestamp.len() + 1 + raw_body.len());
        message.extend_from_slice(timestamp.as_bytes());
        message.push(b'|');
        message.extend_from_slice(raw_body);

        self.key
            .verify_strict(&message, &signature)
            .map_err(|_| WebhookError::SignatureMismatch)
    }

    /// Verify **and** parse: the equivalent of the official SDKs'
    /// `webhooks.unwrap`.
    pub fn unwrap(
        &self,
        signature_b64: &str,
        timestamp: &str,
        raw_body: &[u8],
    ) -> Result<Event, WebhookError> {
        self.verify(signature_b64, timestamp, raw_body)?;
        Event::from_json(raw_body)
    }

    /// [`verify`](Self::verify) with the headers pulled from an
    /// [`http::HeaderMap`] (axum, hyper, actix, …).
    pub fn verify_headers(
        &self,
        headers: &http::HeaderMap,
        raw_body: &[u8],
    ) -> Result<(), WebhookError> {
        let (sig, ts) = header_pair(headers)?;
        self.verify(sig, ts, raw_body)
    }

    /// [`unwrap`](Self::unwrap) with the headers pulled from an
    /// [`http::HeaderMap`] (axum, hyper, actix, …).
    pub fn unwrap_headers(
        &self,
        headers: &http::HeaderMap,
        raw_body: &[u8],
    ) -> Result<Event, WebhookError> {
        let (sig, ts) = header_pair(headers)?;
        self.unwrap(sig, ts, raw_body)
    }
}

fn header_pair(headers: &http::HeaderMap) -> Result<(&str, &str), WebhookError> {
    let get = |name: &'static str| {
        headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .ok_or(WebhookError::MissingHeader(name))
    };
    Ok((get(SIGNATURE_HEADER)?, get(TIMESTAMP_HEADER)?))
}

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

/// Parse an event **without verifying the signature** — for tests and replay
/// tooling only. Never feed production traffic through this; use
/// [`Verifier::unwrap`] instead.
pub fn unsafe_unwrap(raw_body: &[u8]) -> Result<Event, WebhookError> {
    Event::from_json(raw_body)
}

impl crate::Client {
    /// A [`Verifier`] built from the client's configured public key
    /// ([`ClientBuilder::public_key`](crate::ClientBuilder::public_key) or
    /// `TELNYX_PUBLIC_KEY` via [`Client::from_env`](crate::Client::from_env)).
    ///
    /// Errors with [`Error::Config`](crate::Error::Config) when no public key
    /// is configured, and [`Error::Webhook`](crate::Error::Webhook) when the
    /// key doesn't decode.
    pub fn webhooks(&self) -> Result<Verifier, crate::Error> {
        let pk = self.config().public_key.as_deref().ok_or_else(|| {
            crate::Error::Config(
                "no webhook public key configured — set ClientBuilder::public_key \
                 (or TELNYX_PUBLIC_KEY with Client::from_env)"
                    .into(),
            )
        })?;
        Ok(Verifier::new(pk)?)
    }
}
