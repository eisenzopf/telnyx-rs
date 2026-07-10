#![warn(missing_docs)]
#![deny(unsafe_code)]

//! Axum extractor for verified Telnyx webhooks.
//!
//! [`TelnyxEvent`] pulls a [`telnyx::webhooks::Verifier`] out of your app
//! state (via [`FromRef`]), verifies the `telnyx-signature-ed25519` /
//! `telnyx-timestamp` headers against the **raw** request body, parses the
//! typed [`Event`], and rejects everything else with `401 Unauthorized` —
//! before your handler runs.
//!
//! ```no_run
//! use axum::{Router, routing::post};
//! use telnyx::webhooks::{EventPayload, Verifier};
//! use telnyx_axum::TelnyxEvent;
//!
//! #[derive(Clone, axum::extract::FromRef)]
//! struct AppState {
//!     verifier: Verifier,
//! }
//!
//! async fn hook(TelnyxEvent(event): TelnyxEvent) {
//!     match event.payload {
//!         EventPayload::MessageReceived(msg) => println!("inbound: {:?}", msg.text),
//!         other => println!("unhandled: {other:?}"),
//!     }
//! }
//!
//! # async fn demo() -> Result<(), Box<dyn std::error::Error>> {
//! let state = AppState {
//!     verifier: Verifier::from_env()?, // TELNYX_PUBLIC_KEY
//! };
//! let app: Router = Router::new()
//!     .route("/webhooks/telnyx", post(hook))
//!     .with_state(state);
//! # let _ = app;
//! # Ok(())
//! # }
//! ```
//!
//! Remember that Telnyx retries deliveries and they can arrive out of order —
//! dedupe on [`Event::id`](telnyx::webhooks::Event) when your handler isn't
//! idempotent.

use axum::extract::rejection::BytesRejection;
use axum::extract::{FromRef, FromRequest, Request};
use axum::response::{IntoResponse, Response};
use bytes::Bytes;
use telnyx::webhooks::{Event, Verifier, WebhookError};

/// A verified, parsed Telnyx webhook. See the [crate docs](crate) for setup.
#[derive(Debug, Clone)]
pub struct TelnyxEvent(pub Event);

impl TelnyxEvent {
    /// Consume the extractor, returning the [`Event`].
    pub fn into_inner(self) -> Event {
        self.0
    }
}

/// Why a request was rejected before reaching the handler.
#[derive(Debug)]
#[non_exhaustive]
pub enum TelnyxEventRejection {
    /// The body could not be buffered.
    BodyRead(BytesRejection),
    /// Signature/timestamp verification or event parsing failed.
    Verification(WebhookError),
}

impl std::fmt::Display for TelnyxEventRejection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BodyRead(e) => write!(f, "failed to read webhook body: {e}"),
            Self::Verification(e) => write!(f, "webhook rejected: {e}"),
        }
    }
}

impl std::error::Error for TelnyxEventRejection {}

impl IntoResponse for TelnyxEventRejection {
    fn into_response(self) -> Response {
        let status = match &self {
            // Never echo verification details back to the caller.
            Self::Verification(_) => http::StatusCode::UNAUTHORIZED,
            Self::BodyRead(_) => http::StatusCode::BAD_REQUEST,
        };
        status.into_response()
    }
}

impl<S> FromRequest<S> for TelnyxEvent
where
    Verifier: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = TelnyxEventRejection;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let verifier = Verifier::from_ref(state);
        let headers = req.headers().clone();
        // Raw bytes, exactly as received — verification fails on any
        // re-serialization.
        let body = Bytes::from_request(req, state)
            .await
            .map_err(TelnyxEventRejection::BodyRead)?;
        let event = verifier
            .unwrap_headers(&headers, &body)
            .map_err(TelnyxEventRejection::Verification)?;
        Ok(TelnyxEvent(event))
    }
}
