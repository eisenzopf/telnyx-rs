# telnyx-axum

An [axum](https://docs.rs/axum) extractor for
[Telnyx](https://developers.telnyx.com) webhooks: verifies the Ed25519
signature against your account's public key and hands your handler a typed
[`telnyx::webhooks::Event`](https://docs.rs/telnyx/latest/telnyx/webhooks/struct.Event.html) —
invalid or unsigned deliveries are rejected with `401` before your code runs.

```rust,no_run
use axum::{routing::post, Router};
use telnyx::webhooks::{EventPayload, Verifier};
use telnyx_axum::TelnyxEvent;

#[derive(Clone, axum::extract::FromRef)]
struct AppState {
    verifier: Verifier,
}

async fn hook(TelnyxEvent(event): TelnyxEvent) {
    match event.payload {
        EventPayload::MessageReceived(msg) => println!("inbound: {:?}", msg.text),
        other => println!("unhandled: {other:?}"),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let state = AppState {
        verifier: Verifier::from_env()?, // TELNYX_PUBLIC_KEY
    };
    let app = Router::new()
        .route("/webhooks/telnyx", post(hook))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
```

Licensed under MIT OR Apache-2.0, like the [telnyx](../README.md) crate.
