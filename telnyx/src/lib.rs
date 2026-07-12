#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(missing_docs)]
#![deny(unsafe_code)]

//! Async Rust SDK for the [Telnyx API](https://developers.telnyx.com) —
//! messaging, voice / Call Control, phone numbers, SIP trunking, and Ed25519
//! webhook verification.
//!
//! # Quickstart
//!
//! Create a **v2** API key in the Mission Control Portal (under **Auth**),
//! export it as `TELNYX_API_KEY`, and:
//!
//! ```no_run
//! use telnyx::messaging::SendMessageParams;
//!
//! # async fn demo() -> Result<(), telnyx::Error> {
//! let client = telnyx::Client::from_env()?;
//!
//! let message = client
//!     .messages()
//!     .send(SendMessageParams::sms(
//!         "+13125550101",
//!         "+13125550102",
//!         "hello from telnyx-rs",
//!     ))
//!     .await?;
//! println!("queued {}", message.id.as_deref().unwrap_or("?"));
//! # Ok(())
//! # }
//! ```
//!
//! Or configure explicitly:
//!
//! ```no_run
//! # fn demo() -> Result<(), telnyx::Error> {
//! let client = telnyx::Client::builder()
//!     .api_key("KEY_from_portal")
//!     .max_retries(3)
//!     .build()?;
//! # Ok(())
//! # }
//! ```
//!
//! Every operation returns a lazy [`ApiRequest`]: `.await` it for the typed
//! result, or chain [`timeout`](ApiRequest::timeout) /
//! [`max_retries`](ApiRequest::max_retries) /
//! [`send_raw`](ApiRequest::send_raw) for per-request control.
//!
//! # Receiving webhooks
//!
//! Telnyx signs webhooks with your account's Ed25519 key;
//! [`webhooks::Verifier`] checks the signature and parses the typed
//! [`Event`](webhooks::Event) in one call (see `examples/webhook_server.rs`
//! for a full axum server):
//!
//! ```no_run
//! # fn demo(headers: http::HeaderMap, raw_body: &[u8]) -> Result<(), telnyx::webhooks::WebhookError> {
//! use telnyx::webhooks::{EventPayload, Verifier};
//!
//! let verifier = Verifier::from_env()?; // TELNYX_PUBLIC_KEY
//! match verifier.unwrap_headers(&headers, raw_body)?.payload {
//!     EventPayload::MessageReceived(msg) => {
//!         println!("got: {:?}", msg.text);
//!     }
//!     other => println!("unhandled: {other:?}"),
//! }
//! # Ok(())
//! # }
//! ```
//!
//! # Behavior you get on every request
//!
//! - **Auth**: `Authorization: Bearer KEY…` (v2 keys only; the legacy V1
//!   `x-api-user`/`x-api-token` scheme is deliberately unsupported).
//! - **Retries**: 2 by default with jittered exponential backoff, on
//!   connection errors, timeouts, 408, 409, 429, and 5xx. A 429's
//!   `x-ratelimit-reset` raises the wait. Note that `POST /messages` has no
//!   server-side idempotency mechanism, so a retry after a network failure
//!   can duplicate a send — pass `.max_retries(0)` per request to opt out.
//!   Call Control commands are retry-safe via auto-generated `command_id`s.
//! - **Typed errors**: non-2xx responses parse the `{"errors": […]}` envelope
//!   into [`Error::Api`], keeping the HTTP status, Telnyx error codes, the
//!   request id, and rate-limit headers. See [`Error`]'s helpers.
//! - **Forward compatibility**: response models are `#[non_exhaustive]` with
//!   `Option` fields, and string enums preserve unknown values losslessly —
//!   new API fields and enum values never break deployed binaries.
//!
//! # Uncovered endpoints (escape hatch)
//!
//! Typed coverage grows release by release; anything not yet typed is
//! reachable with the same machinery via [`Client::request`],
//! [`Client::get`], [`Client::post`], … — see [`types::Data`] and
//! [`ListResponse`] for the envelope shapes, and
//! [`pagination::stream_pages`] to auto-paginate uncovered list endpoints.
//!
//! # Cargo features
//!
//! | Feature | Default | What it enables |
//! |---|---|---|
//! | `messaging`, `calls`, `numbers`, `sip` | ✔ | The core product areas (messaging includes 10DLC + hosted numbers) |
//! | `verify`, `lookup`, `reporting`, `fax`, `texml`, `storage`, `porting`, `wireless`, `ai` | ✔ | The remaining product areas |
//! | `webhooks` | ✔ | Ed25519 signature verification + typed events |
//! | `rustls-aws-lc` | ✔ | TLS via rustls + aws-lc-rs (reqwest's default; needs cmake/C toolchain) |
//! | `rustls-ring` | | TLS via rustls + ring (no cmake requirement) |
//! | `native-tls` | | TLS via the platform stack (OpenSSL/Secure Transport/SChannel) |
//! | `tracing` | | `tracing` debug events on every request/retry |
//! | `blocking` | | The synchronous [`blocking::BlockingClient`] facade |
//! | `generated` | | [`generated`]: machine-generated coverage for **every remaining API operation** (~976 more; adds compile time) |
//!
//! Enable exactly one TLS feature. With `default-features = false`, pick your
//! products and a TLS backend, e.g.
//! `features = ["messaging", "webhooks", "rustls-ring"]`.
//!
//! Receiving webhooks with axum? The
//! [`telnyx-axum`](https://crates.io/crates/telnyx-axum) companion crate
//! provides a verified-event extractor.

mod client;
mod error;
mod macros;
mod query;
mod transport;

pub mod pagination;
pub mod types;

#[cfg(feature = "calls")]
#[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
pub mod calls;

#[cfg(feature = "messaging")]
#[cfg_attr(docsrs, doc(cfg(feature = "messaging")))]
pub mod messaging;

#[cfg(feature = "numbers")]
#[cfg_attr(docsrs, doc(cfg(feature = "numbers")))]
pub mod numbers;

#[cfg(feature = "sip")]
#[cfg_attr(docsrs, doc(cfg(feature = "sip")))]
pub mod sip;

#[cfg(feature = "verify")]
#[cfg_attr(docsrs, doc(cfg(feature = "verify")))]
pub mod verify;

#[cfg(feature = "lookup")]
#[cfg_attr(docsrs, doc(cfg(feature = "lookup")))]
pub mod lookup;

#[cfg(feature = "reporting")]
#[cfg_attr(docsrs, doc(cfg(feature = "reporting")))]
pub mod reporting;

#[cfg(feature = "fax")]
#[cfg_attr(docsrs, doc(cfg(feature = "fax")))]
pub mod fax;

#[cfg(feature = "texml")]
#[cfg_attr(docsrs, doc(cfg(feature = "texml")))]
pub mod texml;

#[cfg(feature = "storage")]
#[cfg_attr(docsrs, doc(cfg(feature = "storage")))]
pub mod storage;

#[cfg(feature = "porting")]
#[cfg_attr(docsrs, doc(cfg(feature = "porting")))]
pub mod porting;

#[cfg(feature = "wireless")]
#[cfg_attr(docsrs, doc(cfg(feature = "wireless")))]
pub mod wireless;

#[cfg(feature = "ai")]
#[cfg_attr(docsrs, doc(cfg(feature = "ai")))]
pub mod ai;

#[cfg(feature = "blocking")]
#[cfg_attr(docsrs, doc(cfg(feature = "blocking")))]
pub mod blocking;

#[cfg(feature = "generated")]
#[cfg_attr(docsrs, doc(cfg(feature = "generated")))]
pub mod generated;

#[cfg(feature = "webhooks")]
#[cfg_attr(docsrs, doc(cfg(feature = "webhooks")))]
pub mod webhooks;

pub use client::{ApiKey, BackoffConfig, Client, ClientBuilder, DEFAULT_BASE_URL};
pub use error::{ApiError, ApiErrorResponse, Error, ErrorSource, RateLimitInfo};
pub use pagination::{ListResponse, PageMeta};
pub use transport::{ApiRequest, RawResponse};

/// Re-export of the [`http`] crate (for `Method`, `HeaderName`, `StatusCode`,
/// … in escape-hatch and error-inspection code).
pub use http;

/// `Result` alias with this crate's [`Error`].
pub type Result<T> = std::result::Result<T, Error>;

// Wired into resource modules as product phases land.
#[cfg(feature = "calls")]
pub(crate) use macros::impl_call_command;
#[allow(unused_imports)]
pub(crate) use macros::{impl_cursor_params, impl_page_params, open_enum};
