//! Fax, TeXML applications, media storage, and the expanded typed events.

mod common;

use serde_json::{Value, json};
use telnyx::fax::{FaxStatus, ListFaxesParams, SendFaxParams};
use telnyx::storage::UploadMediaParams;
use telnyx::texml::TexmlApplicationParams;
use telnyx::webhooks::{EventPayload, EventType, unsafe_unwrap};
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

#[tokio::test]
async fn send_fax_and_list() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/faxes"))
        .and(body_json(json!({
            "connection_id": "fax_app_1",
            "from": "+13125550102",
            "to": "+13125550101",
            "media_url": "https://example.com/contract.pdf",
            "store_media": true
        })))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "data": {"record_type": "fax", "id": "fax_1", "connection_id": "fax_app_1",
                     "direction": "outbound", "from": "+13125550102", "to": "+13125550101",
                     "status": "queued", "media_url": "https://example.com/contract.pdf",
                     "quality": "high", "store_media": true,
                     "created_at": "2026-07-10T18:00:00.000000Z"}
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/faxes"))
        .and(query_param("filter[direction]", "outbound"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [], "meta": {"total_pages": 0, "total_results": 0, "page_number": 1, "page_size": 20}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let fax = client
        .faxes()
        .send(SendFaxParams {
            store_media: Some(true),
            ..SendFaxParams::new(
                "fax_app_1",
                "+13125550102",
                "+13125550101",
                "https://example.com/contract.pdf",
            )
        })
        .await
        .unwrap();
    assert_eq!(fax.status, Some(FaxStatus::Queued));

    client
        .faxes()
        .list(ListFaxesParams {
            filter_direction: Some("outbound".into()),
            ..Default::default()
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn fax_cancel_returns_empty_body() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/faxes/fax_1/actions/cancel"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;
    client.faxes().cancel("fax_1").await.unwrap();
}

#[tokio::test]
async fn texml_application_crud() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/texml_applications"))
        .and(body_json(json!({
            "friendly_name": "ivr-texml",
            "voice_url": "https://example.com/texml",
            "voice_method": "post"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"record_type": "texml_application", "id": "texml_1",
                     "friendly_name": "ivr-texml", "active": true,
                     "voice_url": "https://example.com/texml", "voice_method": "post",
                     "inbound": {"channel_limit": 5, "sip_subdomain": "ivr-texml"},
                     "outbound": {"outbound_voice_profile_id": "ovp_1"}}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let app = client
        .texml_applications()
        .create(TexmlApplicationParams {
            voice_method: Some("post".into()),
            ..TexmlApplicationParams::new("ivr-texml", "https://example.com/texml")
        })
        .await
        .unwrap();
    assert_eq!(app.id.as_deref(), Some("texml_1"));
    assert_eq!(
        app.inbound.as_ref().unwrap().sip_subdomain.as_deref(),
        Some("ivr-texml")
    );
}

#[tokio::test]
async fn media_upload_get_and_download() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/media"))
        .and(body_json(json!({
            "media_url": "https://example.com/welcome.mp3",
            "media_name": "welcome-prompt"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"media_name": "welcome-prompt", "content_type": "audio/mpeg",
                     "expires_at": "2026-08-10T18:00:00.000000Z"}
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/media/welcome-prompt/download"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(b"ID3fakemp3".to_vec(), "audio/mpeg"))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/media/welcome-prompt"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;

    let media = client
        .media()
        .upload(UploadMediaParams {
            media_name: Some("welcome-prompt".into()),
            ..UploadMediaParams::from_url("https://example.com/welcome.mp3")
        })
        .await
        .unwrap();
    assert_eq!(media.content_type.as_deref(), Some("audio/mpeg"));

    let bytes = client.media().download("welcome-prompt").await.unwrap();
    assert_eq!(&bytes[..], b"ID3fakemp3");

    client.media().delete("welcome-prompt").await.unwrap();
}

fn event(event_type: &str, payload: Value) -> Vec<u8> {
    json!({
        "data": {
            "record_type": "event",
            "event_type": event_type,
            "id": "e_1",
            "occurred_at": "2026-07-10T18:00:00Z",
            "payload": payload
        }
    })
    .to_string()
    .into_bytes()
}

#[test]
fn fax_events_parse_typed() {
    let body = event(
        "fax.delivered",
        json!({
            "fax_id": "fax_1", "connection_id": "fax_app_1", "direction": "outbound",
            "from": "+13125550102", "to": "+13125550101", "status": "delivered",
            "page_count": 3, "call_duration_secs": 45
        }),
    );
    let parsed = unsafe_unwrap(&body).unwrap();
    assert_eq!(parsed.event_type, EventType::FaxDelivered);
    let EventPayload::FaxDelivered(fax) = &parsed.payload else {
        panic!("expected typed FaxDelivered, got {:?}", parsed.payload);
    };
    assert_eq!(fax.page_count, Some(3));
    assert_eq!(fax.status, Some(FaxStatus::Delivered));

    let failed = event(
        "fax.failed",
        json!({"fax_id": "fax_1", "failure_reason": "receiver_call_dropped"}),
    );
    let parsed = unsafe_unwrap(&failed).unwrap();
    let EventPayload::FaxFailed(fax) = &parsed.payload else {
        panic!("expected typed FaxFailed");
    };
    assert_eq!(fax.failure_reason.as_deref(), Some("receiver_call_dropped"));
}

#[test]
fn expanded_call_events_parse_typed() {
    // streaming.failed
    let body = event(
        "streaming.failed",
        json!({
            "call_control_id": "v3:X", "stream_id": "st_1",
            "failure_reason": "connection_failed", "stream_type": "websocket",
            "stream_params": {"stream_url": "wss://example.com", "track": "inbound_track"}
        }),
    );
    let parsed = unsafe_unwrap(&body).unwrap();
    let EventPayload::StreamingFailed(s) = &parsed.payload else {
        panic!("expected typed StreamingFailed, got {:?}", parsed.payload);
    };
    assert_eq!(s.failure_reason.as_deref(), Some("connection_failed"));

    // call.cost
    let body = event(
        "call.cost",
        json!({
            "call_control_id": "v3:X", "billed_duration_secs": 65,
            "total_cost": "0.0110",
            "cost_parts": [{"billed_duration_secs": 65, "cost_type": "call-control"}]
        }),
    );
    let parsed = unsafe_unwrap(&body).unwrap();
    let EventPayload::CallCost(c) = &parsed.payload else {
        panic!("expected typed CallCost");
    };
    assert_eq!(c.total_cost.as_deref(), Some("0.0110"));

    // call.transcription
    let body = event(
        "call.transcription",
        json!({
            "call_control_id": "v3:X",
            "transcription_data": {"transcript": "hello world", "is_final": true}
        }),
    );
    let parsed = unsafe_unwrap(&body).unwrap();
    let EventPayload::CallTranscription(t) = &parsed.payload else {
        panic!("expected typed CallTranscription");
    };
    assert_eq!(
        t.transcription_data.as_ref().unwrap()["transcript"],
        json!("hello world")
    );

    // call.refer.completed
    let body = event(
        "call.refer.completed",
        json!({"call_control_id": "v3:X", "sip_notify_response": 200}),
    );
    let parsed = unsafe_unwrap(&body).unwrap();
    let EventPayload::CallReferCompleted(r) = &parsed.payload else {
        panic!("expected typed CallReferCompleted");
    };
    assert_eq!(r.sip_notify_response, Some(200));

    // call.hold → CallEventBase
    let body = event("call.hold", json!({"call_control_id": "v3:X"}));
    let parsed = unsafe_unwrap(&body).unwrap();
    assert!(matches!(parsed.payload, EventPayload::CallHold(_)));

    // conference.playback.ended
    let body = event(
        "conference.playback.ended",
        json!({"conference_id": "conf_1", "media_url": "https://example.com/a.mp3"}),
    );
    let parsed = unsafe_unwrap(&body).unwrap();
    let EventPayload::ConferencePlaybackEnded(p) = &parsed.payload else {
        panic!("expected typed ConferencePlaybackEnded");
    };
    assert_eq!(p.conference_id.as_deref(), Some("conf_1"));

    // machine premium greeting maps onto the greeting variant
    let body = event(
        "call.machine.premium.greeting.ended",
        json!({"call_control_id": "v3:X", "result": "beep_detected"}),
    );
    let parsed = unsafe_unwrap(&body).unwrap();
    assert!(matches!(
        parsed.payload,
        EventPayload::CallMachineGreetingEnded(_)
    ));
}

#[test]
fn porting_event_types_are_known_with_raw_payloads() {
    let body = event(
        "porting_order.status_changed",
        json!({"id": "po_1", "status": "ported"}),
    );
    let parsed = unsafe_unwrap(&body).unwrap();
    assert_eq!(parsed.event_type, EventType::PortingOrderStatusChanged);
    assert!(matches!(parsed.payload, EventPayload::Other(_)));
}
