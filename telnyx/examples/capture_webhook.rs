//! Capture a REAL Telnyx webhook delivery: verify its signature, parse it,
//! and save a redacted copy for use as a committed test fixture.
//!
//! ```console
//! # 1. Run this server (uses TELNYX_PUBLIC_KEY when set — recommended):
//! TELNYX_PUBLIC_KEY=… cargo run -p telnyx --example capture_webhook
//!
//! # 2. Expose it publicly in a second terminal:
//! ngrok http 8787
//!
//! # 3. Point something at it and trigger one event, e.g. set the ngrok URL
//! #    as a messaging profile's webhook_url and send yourself an SMS, or as
//! #    a Call Control application's webhook and dial its number.
//! ```
//!
//! Captures land in `captured_webhooks/` (gitignored). Review one, confirm
//! the redaction, then promote it into `telnyx/tests/fixtures/` as a
//! production-truth fixture.

use axum::Router;
use axum::body::Bytes;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::any;
use telnyx::webhooks::{Verifier, unsafe_unwrap};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let verifier = match Verifier::from_env() {
        Ok(v) => {
            println!("signature verification: ON (TELNYX_PUBLIC_KEY found)");
            Some(v)
        }
        Err(_) => {
            println!(
                "signature verification: OFF — set TELNYX_PUBLIC_KEY to prove real deliveries"
            );
            None
        }
    };

    std::fs::create_dir_all("captured_webhooks")?;
    let app = Router::new().fallback(any(move |headers: HeaderMap, body: Bytes| {
        let verifier = verifier.clone();
        async move { capture(verifier.as_ref(), &headers, &body) }
    }));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8787").await?;
    println!("listening on http://0.0.0.0:8787 — expose it with: ngrok http 8787");
    axum::serve(listener, app).await?;
    Ok(())
}

fn capture(verifier: Option<&Verifier>, headers: &HeaderMap, body: &[u8]) -> StatusCode {
    let verified = match verifier {
        Some(v) => match v.unwrap_headers(headers, body) {
            Ok(_) => {
                println!("✓ signature VERIFIED against your public key");
                true
            }
            Err(e) => {
                println!("✗ signature verification FAILED: {e}");
                false
            }
        },
        None => false,
    };

    let Ok(event) = unsafe_unwrap(body) else {
        println!("  body did not parse as a Telnyx event envelope; ignoring");
        return StatusCode::OK;
    };
    println!(
        "  event: {} (id {}, payload {})",
        event.event_type,
        event.id,
        match &event.payload {
            telnyx::webhooks::EventPayload::Other(_) => "raw",
            _ => "typed",
        }
    );

    // Redact before anything touches disk.
    let mut value: serde_json::Value = match serde_json::from_slice(body) {
        Ok(v) => v,
        Err(_) => return StatusCode::OK,
    };
    redact(&mut value);

    let name = format!(
        "captured_webhooks/{}_{}{}.json",
        event.event_type.as_str().replace('.', "_"),
        event.id,
        if verified { "" } else { "_UNVERIFIED" }
    );
    match serde_json::to_string_pretty(&value) {
        Ok(pretty) => match std::fs::write(&name, pretty + "\n") {
            Ok(()) => println!("  saved {name}"),
            Err(e) => println!("  failed to save capture: {e}"),
        },
        Err(e) => println!("  failed to serialize capture: {e}"),
    }
    StatusCode::OK
}

/// Mask obviously sensitive values and phone numbers before saving.
fn redact(value: &mut serde_json::Value) {
    const SENSITIVE: &[&str] = &["password", "secret", "token", "api_key", "authorization"];
    match value {
        serde_json::Value::Object(map) => {
            for (key, v) in map.iter_mut() {
                let lower = key.to_ascii_lowercase();
                if SENSITIVE.iter().any(|s| lower.contains(s)) {
                    *v = serde_json::Value::String("«redacted»".into());
                } else if (lower == "from" || lower == "to" || lower.contains("phone_number"))
                    && v.is_string()
                {
                    *v = serde_json::Value::String("+13125550100".into());
                } else {
                    redact(v);
                }
            }
        }
        serde_json::Value::Array(items) => items.iter_mut().for_each(redact),
        _ => {}
    }
}
