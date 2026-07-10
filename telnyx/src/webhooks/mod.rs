//! Webhook signature verification (Ed25519) and typed event parsing.
//!
//! Telnyx signs every webhook with your account's Ed25519 key pair: the
//! signature (base64) arrives in the [`SIGNATURE_HEADER`] and the unix
//! timestamp in the [`TIMESTAMP_HEADER`]; the signed message is the exact
//! byte string `{timestamp}|{raw_body}`. Verification therefore needs the
//! **raw request body** — never a re-serialized copy.

mod event;
mod verify;

pub use event::{DeliveryMeta, Event, EventPayload, EventType};
pub use verify::{Verifier, unsafe_unwrap};

use std::time::Duration;

/// Header carrying the base64 Ed25519 signature (64 bytes decoded).
pub const SIGNATURE_HEADER: &str = "telnyx-signature-ed25519";
/// Header carrying the unix timestamp (seconds) the webhook was signed at.
pub const TIMESTAMP_HEADER: &str = "telnyx-timestamp";
/// Default replay-protection window: reject events whose timestamp is more
/// than this far from now, in either direction. Matches the official SDKs.
pub const DEFAULT_TOLERANCE: Duration = Duration::from_secs(300);

/// Why a webhook failed verification or parsing.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum WebhookError {
    /// The public key was not valid base64 of 32 raw Ed25519 bytes.
    #[error("invalid public key (expected base64 of 32 raw Ed25519 bytes)")]
    InvalidPublicKey,
    /// `TELNYX_PUBLIC_KEY` is not set (from [`Verifier::from_env`]).
    #[error("TELNYX_PUBLIC_KEY is not set")]
    MissingPublicKey,
    /// A required header was missing.
    #[error("missing header `{0}`")]
    MissingHeader(&'static str),
    /// The signature header was not valid base64 of 64 bytes.
    #[error("signature is not valid base64 of 64 bytes")]
    InvalidSignatureEncoding,
    /// The signature did not verify against the payload — the event did not
    /// come from Telnyx (or the wrong public key is configured).
    #[error("signature verification failed")]
    SignatureMismatch,
    /// The timestamp header was not a unix-seconds integer.
    #[error("timestamp is not a unix-seconds integer")]
    InvalidTimestamp,
    /// The timestamp was outside the allowed tolerance (replay protection).
    /// Positive skew = the event is older than now by that many seconds.
    #[error("timestamp outside tolerance (skew: {skew_secs}s)")]
    TimestampOutsideTolerance {
        /// Seconds between now and the event timestamp (positive = stale).
        skew_secs: i64,
    },
    /// The payload was not a parseable event envelope.
    #[error("failed to parse event: {0}")]
    Parse(#[from] serde_json::Error),
}
