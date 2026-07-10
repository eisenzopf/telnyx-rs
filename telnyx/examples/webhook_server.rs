//! Receive Telnyx webhooks with axum: verify the Ed25519 signature, then
//! dispatch on the typed event.
//!
//! ```console
//! $ export TELNYX_PUBLIC_KEY=...   # portal → Account Settings → Keys & Credentials
//! $ cargo run --example webhook_server
//! ```
//!
//! Point a messaging profile's webhook URL at `https://<your-host>/webhooks/telnyx`
//! (e.g. via a tunnel) and text one of its numbers.

use axum::Router;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use bytes::Bytes;
use telnyx::webhooks::{EventPayload, Verifier};

#[derive(Clone)]
struct App {
    verifier: Verifier,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let app = App {
        verifier: Verifier::from_env()?,
    };
    let router = Router::new()
        .route("/webhooks/telnyx", post(telnyx_hook))
        .with_state(app);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    println!("listening on http://{}", listener.local_addr()?);
    axum::serve(listener, router).await?;
    Ok(())
}

// Take the raw body as Bytes — verification needs the exact bytes Telnyx
// signed, never a re-serialized copy.
async fn telnyx_hook(State(app): State<App>, headers: HeaderMap, body: Bytes) -> StatusCode {
    let event = match app.verifier.unwrap_headers(&headers, &body) {
        Ok(event) => event,
        Err(err) => {
            eprintln!("rejected webhook: {err}");
            return StatusCode::UNAUTHORIZED;
        }
    };

    // Telnyx retries until it sees a 2xx within ~2s: keep handlers fast and
    // idempotent (deliveries can arrive out of order and more than once —
    // dedupe on event.id).
    match &event.payload {
        EventPayload::MessageReceived(msg) => {
            println!(
                "inbound message from {}: {:?}",
                msg.from
                    .as_ref()
                    .and_then(|f| f.phone_number.as_deref())
                    .unwrap_or("?"),
                msg.text.as_deref().unwrap_or("")
            );
        }
        EventPayload::MessageFinalized(msg) => {
            let status = msg
                .to
                .as_ref()
                .and_then(|to| to.first())
                .and_then(|r| r.status.as_ref());
            println!("message {} finalized: {status:?}", event.id);
        }
        _ => println!("{} (payload untyped or unhandled)", event.event_type),
    }
    StatusCode::OK
}
