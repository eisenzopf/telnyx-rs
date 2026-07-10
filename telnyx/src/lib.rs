#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(missing_docs)]
#![deny(unsafe_code)]

//! Async Rust SDK for the [Telnyx API](https://developers.telnyx.com) —
//! messaging, voice / Call Control, phone numbers, SIP trunking, and Ed25519
//! webhook verification.
//!
//! # Setup
//!
//! Create a **v2** API key in the Mission Control Portal (under **Auth**) and
//! build a client:
//!
//! ```no_run
//! # async fn demo() -> Result<(), telnyx::Error> {
//! // Reads TELNYX_API_KEY (+ optional TELNYX_BASE_URL, TELNYX_PUBLIC_KEY):
//! let client = telnyx::Client::from_env()?;
//! // …or configure explicitly:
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
//! | `messaging`, `calls`, `numbers`, `sip` | ✔ | The product areas |
//! | `webhooks` | ✔ | Ed25519 signature verification + typed events |
//! | `rustls-aws-lc` | ✔ | TLS via rustls + aws-lc-rs (reqwest's default; needs cmake/C toolchain) |
//! | `rustls-ring` | | TLS via rustls + ring (no cmake requirement) |
//! | `native-tls` | | TLS via the platform stack (OpenSSL/Secure Transport/SChannel) |
//! | `tracing` | | `tracing` debug events on every request/retry |
//!
//! Enable exactly one TLS feature. With `default-features = false`, pick your
//! products and a TLS backend, e.g.
//! `features = ["messaging", "webhooks", "rustls-ring"]`.

mod client;
mod error;
mod macros;
mod query;
mod transport;

pub mod pagination;
pub mod types;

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
#[allow(unused_imports)]
pub(crate) use macros::{impl_cursor_params, impl_page_params, open_enum};
