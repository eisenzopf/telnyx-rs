//! Messaging resource: request encoding + response decoding against fixtures.

mod common;

use futures_util::TryStreamExt;
use serde_json::json;
use telnyx::messaging::{
    CreateMessagingProfileParams, ListMessagingProfilesParams, MessageDirection, MessageStatus,
    MessageType, SendGroupMmsParams, SendMessageParams, UpdateMessagingProfileParams,
};
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

const OUTBOUND: &str = include_str!("fixtures/messages/outbound_message.json");
const FINALIZED: &str = include_str!("fixtures/messages/finalized_message.json");
const PROFILE: &str = include_str!("fixtures/messaging_profiles/profile.json");

#[tokio::test]
async fn send_posts_exact_body_and_decodes_message() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/messages"))
        .and(body_json(json!({
            "to": "+13125550101",
            "from": "+13125550102",
            "text": "hello from telnyx-rs",
            "webhook_url": "https://example.com/hooks/telnyx"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_raw(OUTBOUND, "application/json"))
        .expect(1)
        .mount(&server)
        .await;

    let msg = client
        .messages()
        .send(SendMessageParams {
            webhook_url: Some("https://example.com/hooks/telnyx".into()),
            ..SendMessageParams::sms("+13125550101", "+13125550102", "hello from telnyx-rs")
        })
        .await
        .unwrap();

    assert_eq!(
        msg.id.as_deref(),
        Some("40385f64-5717-4562-b3fc-2c963f66afa6")
    );
    assert_eq!(msg.direction, Some(MessageDirection::Outbound));
    assert_eq!(msg.message_type, Some(MessageType::Sms));
    let to = &msg.to.as_ref().unwrap()[0];
    assert_eq!(to.status, Some(MessageStatus::Queued));
    assert_eq!(
        msg.received_at.unwrap().to_rfc3339(),
        "2026-07-10T18:10:02.574+00:00"
    );
}

#[tokio::test]
async fn get_decodes_cost_breakdown_and_final_status() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/messages/40385f64-5717-4562-b3fc-2c963f66afa6"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(FINALIZED, "application/json"))
        .expect(1)
        .mount(&server)
        .await;

    let msg = client
        .messages()
        .get("40385f64-5717-4562-b3fc-2c963f66afa6")
        .await
        .unwrap();
    assert_eq!(msg.to.unwrap()[0].status, Some(MessageStatus::Delivered));
    assert_eq!(msg.cost.unwrap().amount.as_deref(), Some("0.0040"));
    let breakdown = msg.cost_breakdown.unwrap();
    assert_eq!(
        breakdown.carrier_fee.unwrap().amount.as_deref(),
        Some("0.0030")
    );
    assert!(msg.completed_at.is_some());
}

#[tokio::test]
async fn group_mms_sends_recipient_array() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/messages/group_mms"))
        .and(body_json(json!({
            "to": ["+13125550101", "+13125550103"],
            "from": "+13125550102",
            "text": "group hello"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_raw(OUTBOUND, "application/json"))
        .expect(1)
        .mount(&server)
        .await;

    client
        .messages()
        .send_group_mms(SendGroupMmsParams {
            to: Some(vec!["+13125550101".into(), "+13125550103".into()]),
            from: Some("+13125550102".into()),
            text: Some("group hello".into()),
            ..Default::default()
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn message_type_serializes_as_wire_value() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/messages"))
        .and(body_json(json!({
            "to": "+13125550101",
            "from": "+13125550102",
            "media_urls": ["https://example.com/cat.png"],
            "type": "MMS"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_raw(OUTBOUND, "application/json"))
        .expect(1)
        .mount(&server)
        .await;

    client
        .messages()
        .send(SendMessageParams {
            to: Some("+13125550101".into()),
            from: Some("+13125550102".into()),
            media_urls: Some(vec!["https://example.com/cat.png".into()]),
            message_type: Some(MessageType::Mms),
            ..Default::default()
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn cancel_scheduled_uses_delete() {
    let (server, client) = common::start().await;
    Mock::given(method("DELETE"))
        .and(path("/messages/msg_123"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(OUTBOUND, "application/json"))
        .expect(1)
        .mount(&server)
        .await;

    client.messages().cancel_scheduled("msg_123").await.unwrap();
}

#[tokio::test]
async fn send_error_surfaces_api_error() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/messages"))
        .respond_with(ResponseTemplate::new(422).set_body_json(json!({
            "errors": [{"code": "10015", "title": "Invalid parameter",
                        "detail": "to must be a valid E.164 number",
                        "source": {"pointer": "/to"}}]
        })))
        .mount(&server)
        .await;

    let err = client
        .messages()
        .send(SendMessageParams::sms("nope", "+13125550102", "x"))
        .max_retries(0)
        .await
        .unwrap_err();
    assert_eq!(err.api_errors()[0].code.as_deref(), Some("10015"));
}

// ---- Messaging profiles ----------------------------------------------------

#[tokio::test]
async fn create_profile_sends_required_fields() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/messaging_profiles"))
        .and(body_json(json!({
            "name": "Summer Campaign",
            "whitelisted_destinations": ["US", "CA"]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_raw(PROFILE, "application/json"))
        .expect(1)
        .mount(&server)
        .await;

    let profile = client
        .messaging_profiles()
        .create(CreateMessagingProfileParams::new(
            "Summer Campaign",
            vec!["US".into(), "CA".into()],
        ))
        .await
        .unwrap();
    assert_eq!(profile.name.as_deref(), Some("Summer Campaign"));
    assert_eq!(
        profile.number_pool_settings.unwrap().toll_free_weight,
        Some(10.0)
    );
}

#[tokio::test]
async fn list_profiles_encodes_page_and_filters() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/messaging_profiles"))
        .and(query_param("page[number]", "2"))
        .and(query_param("page[size]", "10"))
        .and(query_param("filter[name][contains]", "Campaign"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [],
            "meta": {"total_pages": 2, "total_results": 12, "page_number": 2, "page_size": 10}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let page = client
        .messaging_profiles()
        .list(ListMessagingProfilesParams {
            page_number: Some(2),
            page_size: Some(10),
            filter_name_contains: Some("Campaign".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(page.meta.unwrap().total_results, Some(12));
}

#[tokio::test]
async fn list_stream_walks_profile_pages() {
    let (server, client) = common::start().await;
    for page in 1..=2u32 {
        Mock::given(method("GET"))
            .and(path("/messaging_profiles"))
            .and(query_param("page[number]", page.to_string().as_str()))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [{"record_type": "messaging_profile", "id": format!("prof_{page}"), "name": format!("p{page}")}],
                "meta": {"total_pages": 2, "total_results": 2, "page_number": page, "page_size": 1}
            })))
            .expect(1)
            .mount(&server)
            .await;
    }

    let profiles: Vec<_> = client
        .messaging_profiles()
        .list_stream(ListMessagingProfilesParams::default())
        .try_collect()
        .await
        .unwrap();
    let ids: Vec<_> = profiles.iter().filter_map(|p| p.id.as_deref()).collect();
    assert_eq!(ids, vec!["prof_1", "prof_2"]);
}

#[tokio::test]
async fn update_and_delete_profile() {
    let (server, client) = common::start().await;
    Mock::given(method("PATCH"))
        .and(path("/messaging_profiles/prof_1"))
        .and(body_json(json!({"enabled": false})))
        .respond_with(ResponseTemplate::new(200).set_body_raw(PROFILE, "application/json"))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/messaging_profiles/prof_1"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(PROFILE, "application/json"))
        .expect(1)
        .mount(&server)
        .await;

    client
        .messaging_profiles()
        .update(
            "prof_1",
            UpdateMessagingProfileParams {
                enabled: Some(false),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    client.messaging_profiles().delete("prof_1").await.unwrap();
}
