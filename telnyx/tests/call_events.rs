//! Every committed call/conference event fixture parses into its typed payload.

use telnyx::calls::client_state;
use telnyx::webhooks::{EventPayload, EventType, unsafe_unwrap};

const INITIATED: &str = include_str!("fixtures/webhooks/call_initiated.json");
const ANSWERED: &str = include_str!("fixtures/webhooks/call_answered.json");
const HANGUP: &str = include_str!("fixtures/webhooks/call_hangup.json");
const GATHER_ENDED: &str = include_str!("fixtures/webhooks/call_gather_ended.json");
const RECORDING_SAVED: &str = include_str!("fixtures/webhooks/call_recording_saved.json");
const PARTICIPANT_JOINED: &str =
    include_str!("fixtures/webhooks/conference_participant_joined.json");

#[test]
fn call_initiated_parses_typed() {
    let event = unsafe_unwrap(INITIATED.as_bytes()).unwrap();
    assert_eq!(event.event_type, EventType::CallInitiated);
    let EventPayload::CallInitiated(p) = &event.payload else {
        panic!("expected typed payload, got {:?}", event.payload);
    };
    assert_eq!(
        p.call_control_id.as_deref(),
        Some("v3:MdI91X4v9F5jerIMALL6dmChR2Y9dSVOFyLpvkjGivfoNW1KzZKJhA")
    );
    assert_eq!(
        p.direction,
        Some(telnyx::calls::events::CallDirection::Incoming)
    );
    assert_eq!(p.shaken_stir_attestation.as_deref(), Some("A"));
    let headers = p.custom_headers.as_ref().unwrap();
    assert_eq!(headers[0].name, "X-Campaign");
    assert_eq!(headers[0].value, "42");
}

#[test]
fn call_answered_parses_typed() {
    let event = unsafe_unwrap(ANSWERED.as_bytes()).unwrap();
    assert_eq!(event.event_type, EventType::CallAnswered);
    let EventPayload::CallAnswered(p) = &event.payload else {
        panic!("expected typed payload, got {:?}", event.payload);
    };
    assert_eq!(p.state.as_deref(), Some("answered"));
    // client_state round-trips through the helper.
    let state = client_state::decode(p.client_state.as_deref().unwrap()).unwrap();
    assert_eq!(state, b"have a nice day =]");
}

#[test]
fn call_hangup_parses_typed_with_json_client_state() {
    let event = unsafe_unwrap(HANGUP.as_bytes()).unwrap();
    let EventPayload::CallHangup(p) = &event.payload else {
        panic!("expected typed payload, got {:?}", event.payload);
    };
    assert_eq!(p.hangup_cause.as_deref(), Some("normal_clearing"));
    assert_eq!(p.hangup_source.as_deref(), Some("caller"));
    let state: serde_json::Value =
        client_state::decode_json(p.client_state.as_deref().unwrap()).unwrap();
    assert_eq!(state, serde_json::json!({"order_id": 42}));
}

#[test]
fn call_gather_ended_parses_typed() {
    let event = unsafe_unwrap(GATHER_ENDED.as_bytes()).unwrap();
    let EventPayload::CallGatherEnded(p) = &event.payload else {
        panic!("expected typed payload, got {:?}", event.payload);
    };
    assert_eq!(p.digits.as_deref(), Some("42#"));
    assert_eq!(p.status.as_deref(), Some("valid"));
}

#[test]
fn call_recording_saved_parses_typed() {
    let event = unsafe_unwrap(RECORDING_SAVED.as_bytes()).unwrap();
    let EventPayload::CallRecordingSaved(p) = &event.payload else {
        panic!("expected typed payload, got {:?}", event.payload);
    };
    assert_eq!(p.channels.as_deref(), Some("dual"));
    assert!(
        p.recording_urls.as_ref().unwrap()["wav"]
            .as_str()
            .unwrap()
            .starts_with("https://")
    );
    assert!(p.recording_ended_at.unwrap() > p.recording_started_at.unwrap());
    assert_eq!(event.meta.unwrap().attempt, Some(2));
}

#[test]
fn conference_participant_joined_parses_typed() {
    let event = unsafe_unwrap(PARTICIPANT_JOINED.as_bytes()).unwrap();
    assert_eq!(event.event_type, EventType::ConferenceParticipantJoined);
    let EventPayload::ConferenceParticipantJoined(p) = &event.payload else {
        panic!("expected typed payload, got {:?}", event.payload);
    };
    assert_eq!(p.conference_id.as_deref(), Some("conf_5a8c9d0e"));
    assert_eq!(p.call_control_id.as_deref(), Some("v3:JoinedLegHandle"));
}

#[test]
fn known_but_untyped_call_event_keeps_raw_payload() {
    // call.ai_gather.ended is in EventType but has no typed payload — the raw
    // JSON must be fully preserved.
    let body = serde_json::json!({
        "data": {
            "event_type": "call.ai_gather.ended",
            "id": "e_ai",
            "occurred_at": "2026-07-10T18:00:00Z",
            "payload": {"call_control_id": "v3:X", "result": {"age": 42}}
        }
    })
    .to_string();
    let event = unsafe_unwrap(body.as_bytes()).unwrap();
    assert_eq!(event.event_type, EventType::CallAiGatherEnded);
    let EventPayload::Other(raw) = &event.payload else {
        panic!("expected Other payload");
    };
    assert_eq!(raw["result"]["age"], serde_json::json!(42));
}
