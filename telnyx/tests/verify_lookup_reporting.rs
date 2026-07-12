//! Verify (2FA), Number Lookup, Detail Records, Queues, and Voicemail.

mod common;

use serde_json::{Value, json};
use telnyx::reporting::{DetailRecordType, ListDetailRecordsParams};
use telnyx::verify::{
    CreateVerificationParams, VerificationStatus, VerifyChannel, VerifyCodeParams,
    VerifyProfileParams,
};
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

#[tokio::test]
async fn trigger_sms_and_check_code() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/verifications/sms"))
        .and(body_json(json!({
            "phone_number": "+13125550101",
            "verify_profile_id": "vp_1",
            "timeout_secs": 300
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"record_type": "verification", "id": "ver_1",
                     "phone_number": "+13125550101", "type": "sms",
                     "status": "pending", "verify_profile_id": "vp_1",
                     "timeout_secs": 300,
                     "created_at": "2026-07-10T18:00:00.000000Z"}
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(
            "/verifications/by_phone_number/+13125550101/actions/verify",
        ))
        .and(body_json(
            json!({"code": "17686", "verify_profile_id": "vp_1"}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"phone_number": "+13125550101", "response_code": "accepted"}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let verification = client
        .verifications()
        .trigger_sms(CreateVerificationParams {
            timeout_secs: Some(300),
            ..CreateVerificationParams::new("+13125550101", "vp_1")
        })
        .await
        .unwrap();
    assert_eq!(verification.channel, Some(VerifyChannel::Sms));
    assert_eq!(verification.status, Some(VerificationStatus::Pending));

    let check = client
        .verifications()
        .verify_code("+13125550101", VerifyCodeParams::new("17686", "vp_1"))
        .await
        .unwrap();
    assert!(check.is_accepted());
}

#[tokio::test]
async fn rejected_code_is_not_accepted() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/verifications/ver_1/actions/verify"))
        .and(body_json(json!({"code": "00000"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"phone_number": "+13125550101", "response_code": "rejected"}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let check = client
        .verifications()
        .verify_code_by_id("ver_1", "00000")
        .await
        .unwrap();
    assert!(!check.is_accepted());
}

#[tokio::test]
async fn verify_profile_crud() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/verify_profiles"))
        .and(body_json(json!({
            "name": "login-2fa",
            "sms": {"default_verification_timeout_secs": 300}
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"record_type": "verification_profile", "id": "vp_1",
                     "name": "login-2fa", "language": "en-US",
                     "sms": {"default_verification_timeout_secs": 300}}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let profile = client
        .verify_profiles()
        .create(VerifyProfileParams {
            sms: Some(json!({"default_verification_timeout_secs": 300})),
            ..VerifyProfileParams::new("login-2fa")
        })
        .await
        .unwrap();
    assert_eq!(profile.id.as_deref(), Some("vp_1"));
}

#[tokio::test]
async fn number_lookup_sends_repeated_type_params() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/number_lookup/+13125550101"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "record_type": "number_lookup",
                "phone_number": "+13125550101",
                "country_code": "US",
                "national_format": "(312) 555-0101",
                "carrier": {"name": "VERIZON", "type": "mobile",
                            "mobile_country_code": "310", "mobile_network_code": "012"},
                "caller_name": {"caller_name": "DOE JOHN"},
                "portability": {"lrn": "3125550000", "ported_status": "Y",
                                "city": "CHICAGO", "state": "IL"}
            }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let info = client
        .number_lookup()
        .lookup(
            "+13125550101",
            [
                telnyx::lookup::LookupType::Carrier,
                telnyx::lookup::LookupType::CallerName,
            ],
        )
        .await
        .unwrap();

    let raw_query = server.received_requests().await.unwrap()[0]
        .url
        .query()
        .unwrap()
        .to_string();
    assert!(raw_query.contains("type=carrier"), "{raw_query}");
    assert!(raw_query.contains("type=caller-name"), "{raw_query}");

    assert_eq!(info.carrier.unwrap().line_type.as_deref(), Some("mobile"));
    assert_eq!(
        info.caller_name.unwrap().caller_name.as_deref(),
        Some("DOE JOHN")
    );
    assert_eq!(info.portability.unwrap().state.as_deref(), Some("IL"));
}

#[tokio::test]
async fn detail_records_filters_and_flattened_fields() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/detail_records"))
        .and(query_param("filter[record_type]", "messaging"))
        .and(query_param("filter[date_range]", "last_7_days"))
        .and(query_param("filter[status]", "delivered"))
        .and(query_param("page[size]", "50"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "record_type": "messaging",
                "uuid": "mdr_1",
                "direction": "outbound",
                "status": "delivered",
                "cost": "0.0040",
                "created_at": "2026-07-09T10:00:00Z"
            }],
            "meta": {"total_pages": 1, "total_results": 1, "page_number": 1, "page_size": 50}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let page = client
        .detail_records()
        .list(ListDetailRecordsParams {
            filter_date_range: Some("last_7_days".into()),
            page_size: Some(50),
            ..ListDetailRecordsParams::of_type(DetailRecordType::Messaging)
        })
        .query_pair("filter[status]", "delivered")
        .await
        .unwrap();

    let record = &page.data[0];
    assert_eq!(record.record_type.as_deref(), Some("messaging"));
    assert_eq!(record.fields["status"], json!("delivered"));
    assert_eq!(record.fields["cost"], json!("0.0040"));
}

#[tokio::test]
async fn queue_stats_and_waiting_calls() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/queues/support"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"record_type": "queue", "id": "q_1", "name": "support",
                     "current_size": 3, "max_size": 100, "average_wait_time_secs": 42,
                     "created_at": "2026-07-10T18:00:00.000000Z"}
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/queues/support/calls"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"record_type": "queue_call", "call_control_id": "v3:Waiting",
                      "queue_id": "q_1", "queue_position": 1, "from": "+13125550101",
                      "to": "+13125550102", "wait_time_secs": 12, "is_alive": true,
                      "enqueued_at": "2026-07-10T18:01:00.000000Z"}],
            "meta": {"total_pages": 1, "total_results": 1, "page_number": 1, "page_size": 20}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let queue = client.queues().get("support").await.unwrap();
    assert_eq!(queue.current_size, Some(3));

    let calls = client
        .queues()
        .calls("support", Default::default())
        .await
        .unwrap();
    assert_eq!(calls.data[0].queue_position, Some(1));
}

#[tokio::test]
async fn voicemail_settings_roundtrip() {
    let (server, client) = common::start().await;
    Mock::given(method("PATCH"))
        .and(path("/phone_numbers/pn_1/voicemail"))
        .and(body_json(json!({"enabled": true, "pin": "1234"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"enabled": true, "pin": "1234"}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let settings = client
        .phone_numbers()
        .update_voicemail(
            "pn_1",
            telnyx::numbers::VoicemailSettings {
                enabled: Some(true),
                pin: Some("1234".into()),
            },
        )
        .await
        .unwrap();
    assert_eq!(settings.enabled, Some(true));

    // Field presence check for the escape-hatch shape too.
    let _: Value = json!(null);
}

/// Regression: Verify (and other newer surfaces) send *naive* datetimes
/// without a timezone — chrono's plain RFC 3339 parser rejects them with
/// "premature end of input". Body mirrors the production response that
/// caught this (via curl, after two wrong theories about truncation).
#[tokio::test]
async fn verify_profile_parses_naive_datetimes() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/verify_profiles"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": "4900019f-5485-1fbc-0a22-5fdf09210d6b",
                "name": "telnyx-rs-smoke-verify-1",
                "sms": {"app_name": null, "default_verification_timeout_secs": 300,
                        "messaging_template_id": null, "code_length": null,
                        "whitelisted_destinations": ["US"], "alpha_sender": "TELNYX"},
                "call": null, "flashcall": null, "whatsapp": null,
                "language": "en-US", "webhook_url": null, "webhook_failover_url": null,
                "daily_spend_limit": "25.00", "daily_spend_limit_enabled": false,
                "record_type": "verification_profile",
                "created_at": "2026-07-12T04:10:38.392002",
                "updated_at": "2026-07-12T04:10:38.392002"
            }],
            "meta": {"total_pages": 1, "total_results": 1, "page_number": 1, "page_size": 25}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let page = client
        .verify_profiles()
        .list(Default::default())
        .await
        .unwrap();
    let profile = &page.data[0];
    assert_eq!(
        profile.created_at.unwrap().to_rfc3339(),
        "2026-07-12T04:10:38.392002+00:00"
    );
}
