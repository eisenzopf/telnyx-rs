//! Webhook verification vectors (deterministic Ed25519 key) and typed event
//! parsing, including forward-compat degradation paths.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use ed25519_dalek::{Signer, SigningKey};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use telnyx::webhooks::{
    DEFAULT_TOLERANCE, EventPayload, EventType, SIGNATURE_HEADER, TIMESTAMP_HEADER, Verifier,
    WebhookError, unsafe_unwrap,
};

const MESSAGE_RECEIVED: &str = include_str!("fixtures/webhooks/message_received.json");
const CALL_ANSWERED: &str = include_str!("fixtures/webhooks/call_answered.json");

fn signing_key() -> SigningKey {
    SigningKey::from_bytes(&[7u8; 32]) // fixed seed → deterministic vectors
}

fn verifier_for(key: &SigningKey) -> Verifier {
    Verifier::new(&BASE64.encode(key.verifying_key().to_bytes())).unwrap()
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}

fn sign(key: &SigningKey, timestamp: &str, body: &[u8]) -> String {
    let mut message = timestamp.as_bytes().to_vec();
    message.push(b'|');
    message.extend_from_slice(body);
    BASE64.encode(key.sign(&message).to_bytes())
}

#[test]
fn valid_signature_verifies_and_parses_typed_event() {
    let key = signing_key();
    let verifier = verifier_for(&key);
    let ts = now().to_string();
    let sig = sign(&key, &ts, MESSAGE_RECEIVED.as_bytes());

    let event = verifier
        .unwrap(&sig, &ts, MESSAGE_RECEIVED.as_bytes())
        .unwrap();
    assert_eq!(event.event_type, EventType::MessageReceived);
    assert_eq!(event.id, "0ccc7b54-4df3-4bca-a65a-3da1ecc777f0");
    let EventPayload::MessageReceived(msg) = &event.payload else {
        panic!(
            "expected typed MessageReceived payload, got {:?}",
            event.payload
        );
    };
    assert_eq!(msg.text.as_deref(), Some("hi there!"));
    assert_eq!(
        msg.from.as_ref().unwrap().phone_number.as_deref(),
        Some("+13125550101")
    );
    let meta = event.meta.unwrap();
    assert_eq!(meta.attempt, Some(1));
    assert_eq!(
        meta.delivered_to.as_deref(),
        Some("https://example.com/hooks/telnyx")
    );
}

#[test]
fn tampered_body_fails() {
    let key = signing_key();
    let verifier = verifier_for(&key);
    let ts = now().to_string();
    let sig = sign(&key, &ts, MESSAGE_RECEIVED.as_bytes());

    let tampered = MESSAGE_RECEIVED.replace("hi there!", "send money");
    let err = verifier.verify(&sig, &ts, tampered.as_bytes()).unwrap_err();
    assert!(matches!(err, WebhookError::SignatureMismatch), "{err}");
}

#[test]
fn tampered_signature_fails() {
    let key = signing_key();
    let verifier = verifier_for(&key);
    let ts = now().to_string();
    let sig = sign(&key, &ts, b"payload");
    let mut bytes = BASE64.decode(&sig).unwrap();
    bytes[0] ^= 0xFF;
    let bad = BASE64.encode(bytes);

    let err = verifier.verify(&bad, &ts, b"payload").unwrap_err();
    assert!(matches!(err, WebhookError::SignatureMismatch), "{err}");
}

#[test]
fn wrong_key_fails() {
    let key = signing_key();
    let other = SigningKey::from_bytes(&[9u8; 32]);
    let verifier = verifier_for(&other);
    let ts = now().to_string();
    let sig = sign(&key, &ts, b"payload");

    let err = verifier.verify(&sig, &ts, b"payload").unwrap_err();
    assert!(matches!(err, WebhookError::SignatureMismatch), "{err}");
}

#[test]
fn malformed_signatures_are_rejected_before_crypto() {
    let verifier = verifier_for(&signing_key());
    let ts = now().to_string();

    let err = verifier.verify("!!!not-base64!!!", &ts, b"x").unwrap_err();
    assert!(
        matches!(err, WebhookError::InvalidSignatureEncoding),
        "{err}"
    );

    let short = BASE64.encode([1u8; 16]);
    let err = verifier.verify(&short, &ts, b"x").unwrap_err();
    assert!(
        matches!(err, WebhookError::InvalidSignatureEncoding),
        "{err}"
    );
}

#[test]
fn stale_and_future_timestamps_are_rejected() {
    let key = signing_key();
    let verifier = verifier_for(&key);

    let stale = (now() - DEFAULT_TOLERANCE.as_secs() as i64 - 100).to_string();
    let sig = sign(&key, &stale, b"x");
    match verifier.verify(&sig, &stale, b"x").unwrap_err() {
        WebhookError::TimestampOutsideTolerance { skew_secs } => assert!(skew_secs > 0),
        other => panic!("expected tolerance error, got {other}"),
    }

    let future = (now() + DEFAULT_TOLERANCE.as_secs() as i64 + 100).to_string();
    let sig = sign(&key, &future, b"x");
    match verifier.verify(&sig, &future, b"x").unwrap_err() {
        WebhookError::TimestampOutsideTolerance { skew_secs } => assert!(skew_secs < 0),
        other => panic!("expected tolerance error, got {other}"),
    }
}

#[test]
fn tolerance_is_tunable_in_both_directions() {
    let key = signing_key();
    let ts = (now() - 400).to_string();
    let sig = sign(&key, &ts, b"x");

    // Default 300 s rejects a 400 s-old event…
    assert!(verifier_for(&key).verify(&sig, &ts, b"x").is_err());
    // …a 600 s window accepts it…
    verifier_for(&key)
        .with_tolerance(Duration::from_secs(600))
        .verify(&sig, &ts, b"x")
        .unwrap();
    // …and a tight 10 s window rejects a 30 s-old event.
    let ts_recent = (now() - 30).to_string();
    let sig_recent = sign(&key, &ts_recent, b"x");
    assert!(
        verifier_for(&key)
            .with_tolerance(Duration::from_secs(10))
            .verify(&sig_recent, &ts_recent, b"x")
            .is_err()
    );
}

#[test]
fn non_numeric_timestamp_is_rejected() {
    let verifier = verifier_for(&signing_key());
    let err = verifier.verify("aGk=", "yesterday", b"x").unwrap_err();
    assert!(matches!(err, WebhookError::InvalidTimestamp), "{err}");
}

#[test]
fn invalid_public_keys_are_rejected() {
    assert!(matches!(
        Verifier::new("not base64!!!").unwrap_err(),
        WebhookError::InvalidPublicKey
    ));
    let wrong_len = BASE64.encode([1u8; 16]);
    assert!(matches!(
        Verifier::new(&wrong_len).unwrap_err(),
        WebhookError::InvalidPublicKey
    ));
}

#[test]
fn unwrap_headers_reads_the_telnyx_headers() {
    let key = signing_key();
    let verifier = verifier_for(&key);
    let ts = now().to_string();
    let sig = sign(&key, &ts, MESSAGE_RECEIVED.as_bytes());

    let mut headers = http::HeaderMap::new();
    headers.insert(SIGNATURE_HEADER, sig.parse().unwrap());
    headers.insert(TIMESTAMP_HEADER, ts.parse().unwrap());

    let event = verifier
        .unwrap_headers(&headers, MESSAGE_RECEIVED.as_bytes())
        .unwrap();
    assert_eq!(event.event_type, EventType::MessageReceived);

    headers.remove(SIGNATURE_HEADER);
    let err = verifier
        .unwrap_headers(&headers, MESSAGE_RECEIVED.as_bytes())
        .unwrap_err();
    assert!(matches!(err, WebhookError::MissingHeader(h) if h == SIGNATURE_HEADER));
}

#[test]
fn call_events_parse_typed_when_calls_feature_is_on() {
    let event = unsafe_unwrap(CALL_ANSWERED.as_bytes()).unwrap();
    assert_eq!(event.event_type, EventType::CallAnswered);
    let EventPayload::CallAnswered(payload) = &event.payload else {
        panic!(
            "expected typed CallAnswered payload, got {:?}",
            event.payload
        );
    };
    assert_eq!(
        payload.call_control_id.as_deref(),
        Some("v3:MdI91X4v9F5jerIMALL6dmChR2Y9dSVOFyLpvkjGivfoNW1KzZKJhA")
    );
}

#[test]
fn unknown_event_type_is_preserved() {
    let body = serde_json::json!({
        "data": {
            "record_type": "event",
            "event_type": "quantum.entanglement.detected",
            "id": "e_1",
            "occurred_at": "2026-07-10T18:00:00Z",
            "payload": {"anything": true}
        }
    })
    .to_string();
    let event = unsafe_unwrap(body.as_bytes()).unwrap();
    assert_eq!(
        event.event_type,
        EventType::Unknown("quantum.entanglement.detected".into())
    );
    assert_eq!(event.event_type.as_str(), "quantum.entanglement.detected");
    assert!(matches!(event.payload, EventPayload::Other(_)));
}

#[test]
fn known_type_with_drifted_payload_degrades_to_other() {
    let body = serde_json::json!({
        "data": {
            "event_type": "message.received",
            "id": "e_2",
            "occurred_at": "2026-07-10T18:00:00Z",
            "payload": 42 // not an object — upstream drift simulation
        }
    })
    .to_string();
    let event = unsafe_unwrap(body.as_bytes()).unwrap();
    assert_eq!(event.event_type, EventType::MessageReceived);
    let EventPayload::Other(raw) = &event.payload else {
        panic!("expected degraded Other payload");
    };
    assert_eq!(raw, &serde_json::json!(42));
}

#[test]
fn garbage_envelopes_are_parse_errors() {
    assert!(matches!(
        unsafe_unwrap(b"not json").unwrap_err(),
        WebhookError::Parse(_)
    ));
    // Envelope missing required `id`.
    let body =
        br#"{"data": {"event_type": "message.received", "occurred_at": "2026-07-10T18:00:00Z"}}"#;
    assert!(matches!(
        unsafe_unwrap(body).unwrap_err(),
        WebhookError::Parse(_)
    ));
}

#[test]
fn client_webhooks_accessor_uses_configured_key() {
    let key = signing_key();
    let pk = BASE64.encode(key.verifying_key().to_bytes());

    let client = telnyx::Client::builder()
        .api_key("KEYtest")
        .public_key(pk)
        .build()
        .unwrap();
    let verifier = client.webhooks().unwrap();
    let ts = now().to_string();
    let sig = sign(&key, &ts, b"x");
    verifier.verify(&sig, &ts, b"x").unwrap();

    // No key configured → Config error.
    let bare = telnyx::Client::builder()
        .api_key("KEYtest")
        .build()
        .unwrap();
    assert!(matches!(
        bare.webhooks().unwrap_err(),
        telnyx::Error::Config(_)
    ));
}

#[test]
fn naive_occurred_at_parses_as_utc() {
    // Newer Telnyx surfaces emit naive datetimes (no timezone) — the event
    // envelope must tolerate both forms.
    let body = serde_json::json!({
        "data": {
            "record_type": "event",
            "event_type": "message.finalized",
            "id": "evt_naive",
            "occurred_at": "2026-07-12T04:10:38.392002",
            "payload": {"record_type": "message"}
        }
    })
    .to_string();
    let event = telnyx::webhooks::unsafe_unwrap(body.as_bytes()).unwrap();
    assert_eq!(
        event.occurred_at.to_rfc3339(),
        "2026-07-12T04:10:38.392002+00:00"
    );
}
