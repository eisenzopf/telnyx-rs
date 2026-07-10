//! Outbound IVR: dial a number; when it answers, speak a menu, gather a
//! digit, react, and hang up — all driven by webhooks.
//!
//! You need a public URL for the webhook server (e.g. a tunnel):
//!
//! ```console
//! $ export TELNYX_API_KEY=KEY... TELNYX_PUBLIC_KEY=...
//! $ cargo run --example outbound_ivr -- \
//!       +13125550101 +13125550102 <connection_id> https://your-tunnel.example/webhooks/telnyx
//! ```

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
    let mut args = std::env::args().skip(1);
    let (Some(to), Some(from), Some(connection_id), Some(webhook_url)) =
        (args.next(), args.next(), args.next(), args.next())
    else {
        anyhow::bail!("usage: outbound_ivr <to> <from> <connection_id> <public webhook url>");
    };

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
