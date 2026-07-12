//! Outbound IVR: dial a number; when it answers, speak a menu, gather a
//! digit, react, and hang up — all driven by webhooks.
//!
//! You need a public URL for the webhook server (e.g. a tunnel):
//!
//! ```console
//! $ export TELNYX_API_KEY=KEY... TELNYX_PUBLIC_KEY=...
//! $ export TELNYX_CALL_TO=+13125550101 TELNYX_CALL_FROM=+13125550102
//! $ export TELNYX_CONNECTION_ID=1234567890 TELNYX_WEBHOOK_URL=https://your-tunnel.example/webhooks/telnyx
//! $ cargo run --example outbound_ivr        # add --yes to skip the prompt
//! ```

mod common;

use axum::Router;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use bytes::Bytes;
use telnyx::calls::{DialParams, GatherUsingSpeakParams, HangupParams, SpeakParams};
use telnyx::webhooks::{EventPayload, Verifier};

#[derive(Clone)]
struct App {
    client: telnyx::Client,
    verifier: Verifier,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Runbook conventions (S3): everything comes from validated env vars —
    // the webhook URL validator is exactly where a `<your-subdomain>`
    // placeholder once slipped into live config.
    let to = common::env_e164("TELNYX_CALL_TO")?;
    let from = common::env_e164("TELNYX_CALL_FROM")?;
    let connection_id = common::env_id("TELNYX_CONNECTION_ID")?;
    let webhook_url = common::env_url("TELNYX_WEBHOOK_URL")?;

    common::Plan {
        title: "dial one outbound IVR call",
        actions: vec![
            format!("POST /calls: {from} → {to} on connection {connection_id}"),
            format!("events to {webhook_url}; speak a menu, gather a digit, hang up"),
        ],
        est_cost: Some("per-minute voice rate for one short call (~1¢)".into()),
    }
    .confirm()?;

    let app = App {
        client: telnyx::Client::from_env()?,
        verifier: Verifier::from_env()?,
    };

    let call = app
        .client
        .calls()
        .dial(DialParams {
            webhook_url: Some(webhook_url),
            ..DialParams::new(to, from, connection_id)
        })
        .await?;
    println!(
        "dialing… call_control_id={}",
        call.call_control_id.as_deref().unwrap_or("?")
    );

    let router = Router::new()
        .route("/webhooks/telnyx", post(telnyx_hook))
        .with_state(app);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    println!("webhook server on http://{}", listener.local_addr()?);
    axum::serve(listener, router).await?;
    Ok(())
}

async fn telnyx_hook(State(app): State<App>, headers: HeaderMap, body: Bytes) -> StatusCode {
    let event = match app.verifier.unwrap_headers(&headers, &body) {
        Ok(event) => event,
        Err(err) => {
            eprintln!("rejected webhook: {err}");
            return StatusCode::UNAUTHORIZED;
        }
    };

    // Commands are issued from the webhook loop; keep the handler fast.
    match &event.payload {
        EventPayload::CallAnswered(p) => {
            println!("answered — presenting menu");
            let control = app
                .client
                .calls()
                .control(p.call_control_id.clone().unwrap_or_default());
            let result = control
                .gather_using_speak(GatherUsingSpeakParams {
                    payload: Some("Press 1 to hear a fun fact. Press 2 to hang up.".into()),
                    voice: Some("female".into()),
                    valid_digits: Some("12".into()),
                    maximum_digits: Some(1),
                    ..Default::default()
                })
                .await;
            if let Err(err) = result {
                eprintln!("gather failed: {err}");
            }
        }
        EventPayload::CallGatherEnded(p) => {
            let control = app
                .client
                .calls()
                .control(p.call_control_id.clone().unwrap_or_default());
            let speak = match p.digits.as_deref() {
                Some("1") => "Rust has been voted the most loved language for years. Goodbye!",
                _ => "Goodbye!",
            };
            let _ = control.speak(SpeakParams::text(speak, "female")).await;
        }
        EventPayload::CallSpeakEnded(p) => {
            let control = app
                .client
                .calls()
                .control(p.call_control_id.clone().unwrap_or_default());
            let _ = control.hangup(HangupParams::default()).await;
        }
        EventPayload::CallHangup(p) => {
            println!(
                "call ended: {} (by {})",
                p.hangup_cause.as_deref().unwrap_or("?"),
                p.hangup_source.as_deref().unwrap_or("?"),
            );
        }
        _ => println!("event: {}", event.event_type),
    }
    StatusCode::OK
}
