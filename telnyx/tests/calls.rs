//! Call Control: command_id auto-generation semantics, the dial→answer→
//! speak→gather flow, conferences, and applications.

mod common;

use serde_json::{Value, json};
use telnyx::calls::{
    AnswerParams, CallControlApplicationParams, ClientStateUpdateParams, CreateConferenceParams,
    DialParams, GatherUsingSpeakParams, HangupParams, JoinConferenceParams, ParticipantsParams,
    SpeakParams, client_state,
};
use wiremock::matchers::{body_json, body_partial_json, method, path};
use wiremock::{Mock, ResponseTemplate};

const CALL_CONTROL_ID: &str = "v3:MdI91X4v9F5jerIMALL6dmChR2Y9dSVOFyLpvkjGivfoNW1KzZKJhA";

fn ok_result() -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({"data": {"result": "ok"}}))
}

fn dial_response() -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({
        "data": {
            "record_type": "call",
            "call_control_id": CALL_CONTROL_ID,
            "call_leg_id": "428c31b6-7af4-4bcb-b7f5-5013ef9657c1",
            "call_session_id": "428c31b6-abf3-3bc1-b7f4-5013ef9657c1",
            "is_alive": true
        }
    }))
}

/// Loose UUIDv4 shape check without pulling uuid into dev-deps.
fn assert_uuid_like(s: &str) {
    assert_eq!(s.len(), 36, "not a uuid: {s}");
    assert_eq!(s.split('-').count(), 5, "not a uuid: {s}");
}

#[tokio::test]
async fn dial_gets_an_auto_command_id() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/calls"))
        .and(body_partial_json(json!({
            "to": "+13125550101",
            "from": "+13125550102",
            "connection_id": "conn_1"
        })))
        .respond_with(dial_response())
        .expect(1)
        .mount(&server)
        .await;

    let call = client
        .calls()
        .dial(DialParams::new("+13125550101", "+13125550102", "conn_1"))
        .await
        .unwrap();
    assert_eq!(call.call_control_id.as_deref(), Some(CALL_CONTROL_ID));
    assert_eq!(call.is_alive, Some(true));

    let body: Value =
        serde_json::from_slice(&server.received_requests().await.unwrap()[0].body).unwrap();
    assert_uuid_like(body["command_id"].as_str().expect("command_id injected"));
}

#[tokio::test]
async fn explicit_command_id_is_preserved() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path(format!("/calls/{CALL_CONTROL_ID}/actions/speak")))
        .and(body_json(json!({
            "payload": "Hello!",
            "voice": "female",
            "command_id": "my-own-id"
        })))
        .respond_with(ok_result())
        .expect(1)
        .mount(&server)
        .await;

    client
        .calls()
        .control(CALL_CONTROL_ID)
        .speak(SpeakParams {
            command_id: Some("my-own-id".into()),
            ..SpeakParams::text("Hello!", "female")
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn auto_command_id_can_be_disabled() {
    let server = wiremock::MockServer::start().await;
    let client = telnyx::Client::builder()
        .api_key("KEYtest")
        .base_url(server.uri())
        .auto_command_id(false)
        .build()
        .unwrap();

    // Exact body match: no command_id key at all.
    Mock::given(method("POST"))
        .and(path(format!("/calls/{CALL_CONTROL_ID}/actions/hangup")))
        .and(body_json(json!({})))
        .respond_with(ok_result())
        .expect(1)
        .mount(&server)
        .await;

    client
        .calls()
        .control(CALL_CONTROL_ID)
        .hangup(HangupParams::default())
        .await
        .unwrap();
}

#[tokio::test]
async fn client_state_update_uses_put_without_command_id() {
    let (server, client) = common::start().await;
    let state = client_state::encode("step-2");
    Mock::given(method("PUT"))
        .and(path(format!(
            "/calls/{CALL_CONTROL_ID}/actions/client_state_update"
        )))
        .and(body_json(json!({"client_state": state})))
        .respond_with(ok_result())
        .expect(1)
        .mount(&server)
        .await;

    client
        .calls()
        .control(CALL_CONTROL_ID)
        .update_client_state(ClientStateUpdateParams {
            client_state: Some(state.clone()),
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn dial_answer_speak_gather_flow() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/calls"))
        .respond_with(dial_response())
        .expect(1)
        .mount(&server)
        .await;
    for action in ["answer", "gather_using_speak", "hangup"] {
        Mock::given(method("POST"))
            .and(path(format!("/calls/{CALL_CONTROL_ID}/actions/{action}")))
            .respond_with(ok_result())
            .expect(1)
            .mount(&server)
            .await;
    }

    let call = client
        .calls()
        .dial(DialParams::new("+13125550101", "+13125550102", "conn_1"))
        .await
        .unwrap();
    let control = client.calls().control(call.call_control_id.unwrap());

    control.answer(AnswerParams::default()).await.unwrap();
    control
        .gather_using_speak(GatherUsingSpeakParams {
            payload: Some("Press 1 for sales, 2 for support.".into()),
            voice: Some("female".into()),
            valid_digits: Some("12".into()),
            maximum_digits: Some(1),
            ..Default::default()
        })
        .await
        .unwrap();
    control.hangup(HangupParams::default()).await.unwrap();
}

#[tokio::test]
async fn conference_create_join_and_mute() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/conferences"))
        .and(body_partial_json(json!({
            "call_control_id": CALL_CONTROL_ID,
            "name": "support-room"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"record_type": "conference", "id": "conf_1", "name": "support-room",
                     "status": "init", "expires_at": "2026-07-10T20:00:00.000000Z"}
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/conferences/conf_1/actions/join"))
        .and(body_partial_json(
            json!({"call_control_id": "v3:SecondLeg"}),
        ))
        .respond_with(ok_result())
        .expect(1)
        .mount(&server)
        .await;
    // Mute carries no auto command_id — exact body.
    Mock::given(method("POST"))
        .and(path("/conferences/conf_1/actions/mute"))
        .and(body_json(json!({"call_control_ids": ["v3:SecondLeg"]})))
        .respond_with(ok_result())
        .expect(1)
        .mount(&server)
        .await;

    let conference = client
        .conferences()
        .create(CreateConferenceParams::new(CALL_CONTROL_ID, "support-room"))
        .await
        .unwrap();
    let conf_id = conference.id.unwrap();

    // Join body gets an auto command_id.
    client
        .conferences()
        .join(&conf_id, JoinConferenceParams::leg("v3:SecondLeg"))
        .await
        .unwrap();
    let join_body: Value =
        serde_json::from_slice(&server.received_requests().await.unwrap()[1].body).unwrap();
    assert_uuid_like(join_body["command_id"].as_str().unwrap());

    client
        .conferences()
        .mute(&conf_id, ParticipantsParams::legs(["v3:SecondLeg"]))
        .await
        .unwrap();
}

#[tokio::test]
async fn application_create_and_delete() {
    let (server, client) = common::start().await;
    let app_body = json!({
        "data": {"record_type": "call_control_application", "id": "app_1",
                 "application_name": "ivr", "active": true,
                 "webhook_event_url": "https://example.com/hooks",
                 "inbound": {"channel_limit": 10, "sip_subdomain": "ivr-demo"},
                 "outbound": {"outbound_voice_profile_id": "ovp_1"}}
    });
    Mock::given(method("POST"))
        .and(path("/call_control_applications"))
        .and(body_json(json!({
            "application_name": "ivr",
            "webhook_event_url": "https://example.com/hooks"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(app_body.clone()))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/call_control_applications/app_1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(app_body))
        .expect(1)
        .mount(&server)
        .await;

    let app = client
        .call_control_applications()
        .create(CallControlApplicationParams::new(
            "ivr",
            "https://example.com/hooks",
        ))
        .await
        .unwrap();
    assert_eq!(
        app.inbound.as_ref().unwrap().sip_subdomain.as_deref(),
        Some("ivr-demo")
    );
    client
        .call_control_applications()
        .delete("app_1")
        .await
        .unwrap();
}
