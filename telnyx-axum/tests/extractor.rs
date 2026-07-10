//! End-to-end extractor behavior against a real axum Router.

use axum::Router;
use axum::body::Body;
use axum::extract::FromRef;
use axum::http::{Request, StatusCode};
use axum::routing::post;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use ed25519_dalek::{Signer, SigningKey};
use std::time::{SystemTime, UNIX_EPOCH};
use telnyx::webhooks::{EventPayload, Verifier};
use telnyx_axum::TelnyxEvent;
use tower::util::ServiceExt;

#[derive(Clone)]
struct AppState {
    verifier: Verifier,
}

impl FromRef<AppState> for Verifier {
    fn from_ref(state: &AppState) -> Verifier {
        state.verifier.clone()
    }
}

fn signing_key() -> SigningKey {
    SigningKey::from_bytes(&[7u8; 32])
}

fn app() -> Router {
    let verifier = Verifier::new(&BASE64.encode(signing_key().verifying_key().to_bytes())).unwrap();
    Router::new()
        .route(
            "/webhooks/telnyx",
            post(|TelnyxEvent(event): TelnyxEvent| async move {
                match event.payload {
                    EventPayload::MessageReceived(msg) => {
                        format!("got: {}", msg.text.as_deref().unwrap_or(""))
                    }
                    _ => "other".to_string(),
                }
            }),
        )
        .with_state(AppState { verifier })
}

fn signed_request(body: &str, tamper: bool) -> Request<Body> {
    let key = signing_key();
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
        .to_string();
    let mut message = ts.as_bytes().to_vec();
    message.push(b'|');
    message.extend_from_slice(body.as_bytes());
    let mut signature = key.sign(&message).to_bytes();
    if tamper {
        signature[0] ^= 0xFF;
    }
    Request::builder()
        .method("POST")
        .uri("/webhooks/telnyx")
        .header("telnyx-signature-ed25519", BASE64.encode(signature))
        .header("telnyx-timestamp", ts)
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn event_body() -> String {
    serde_json::json!({
        "data": {
            "record_type": "event",
            "event_type": "message.received",
            "id": "evt_1",
            "occurred_at": "2026-07-10T18:00:00Z",
            "payload": {"record_type": "message", "direction": "inbound", "text": "hi axum"}
        }
    })
    .to_string()
}

#[tokio::test]
async fn valid_webhook_reaches_the_handler_typed() {
    let response = app()
        .oneshot(signed_request(&event_body(), false))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 1024)
        .await
        .unwrap();
    assert_eq!(&bytes[..], b"got: hi axum");
}

#[tokio::test]
async fn tampered_signature_is_rejected_with_401() {
    let response = app()
        .oneshot(signed_request(&event_body(), true))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn missing_headers_are_rejected_with_401() {
    let request = Request::builder()
        .method("POST")
        .uri("/webhooks/telnyx")
        .body(Body::from(event_body()))
        .unwrap();
    let response = app().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
