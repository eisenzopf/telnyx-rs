//! SIP trunking resources: connection CRUD, outbound voice profiles, and
//! telephony credentials (including the plain-text token endpoint).
// The production-shape regression fixture is a deeply nested json! literal.
#![recursion_limit = "256"]

mod common;

use serde_json::json;
use telnyx::sip::{
    ConnectionOutbound, CreateTelephonyCredentialParams, CredentialConnectionParams,
    FqdnConnectionParams, IpConnectionParams, ListConnectionsParams, OutboundVoiceProfileParams,
};
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

#[tokio::test]
async fn credential_connection_create_wires_outbound_profile() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/credential_connections"))
        .and(body_json(json!({
            "user_name": "myuser42",
            "password": "s3cret-s3cret",
            "connection_name": "prod-trunk",
            "outbound": {"outbound_voice_profile_id": "ovp_1"}
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "data": {"record_type": "credential_connection", "id": "cc_1",
                     "connection_name": "prod-trunk", "user_name": "myuser42",
                     "active": true,
                     "inbound": {"channel_limit": 10, "codecs": ["G722", "PCMU"]},
                     "outbound": {"outbound_voice_profile_id": "ovp_1"},
                     "created_at": "2026-07-10T18:00:00.000000Z"}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let connection = client
        .credential_connections()
        .create(CredentialConnectionParams {
            outbound: Some(ConnectionOutbound {
                outbound_voice_profile_id: Some("ovp_1".into()),
                ..Default::default()
            }),
            ..CredentialConnectionParams::new("myuser42", "s3cret-s3cret", "prod-trunk")
        })
        .await
        .unwrap();

    assert_eq!(connection.id.as_deref(), Some("cc_1"));
    assert_eq!(
        connection
            .inbound
            .as_ref()
            .unwrap()
            .codecs
            .as_ref()
            .unwrap()[0],
        "G722"
    );
    assert_eq!(
        connection
            .outbound
            .as_ref()
            .unwrap()
            .outbound_voice_profile_id
            .as_deref(),
        Some("ovp_1")
    );
}

#[tokio::test]
async fn connection_list_update_delete_roundtrip() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/credential_connections"))
        .and(query_param("filter[connection_name][contains]", "prod"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"record_type": "credential_connection", "id": "cc_1",
                      "connection_name": "prod-trunk"}],
            "meta": {"total_pages": 1, "total_results": 1, "page_number": 1, "page_size": 20}
        })))
        .expect(1)
        .mount(&server)
        .await;
    let updated = json!({
        "data": {"record_type": "credential_connection", "id": "cc_1",
                 "connection_name": "prod-trunk", "active": false}
    });
    Mock::given(method("PATCH"))
        .and(path("/credential_connections/cc_1"))
        .and(body_json(json!({"active": false})))
        .respond_with(ResponseTemplate::new(200).set_body_json(updated.clone()))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/credential_connections/cc_1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(updated))
        .expect(1)
        .mount(&server)
        .await;

    let page = client
        .credential_connections()
        .list(ListConnectionsParams {
            filter_connection_name_contains: Some("prod".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(page.data.len(), 1);

    let conn = client
        .credential_connections()
        .update(
            "cc_1",
            CredentialConnectionParams {
                active: Some(false),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(conn.active, Some(false));

    client
        .credential_connections()
        .delete("cc_1")
        .await
        .unwrap();
}

#[tokio::test]
async fn fqdn_and_ip_connections_hit_their_paths() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/fqdn_connections"))
        .and(body_json(json!({
            "connection_name": "teams-sbc",
            "transport_protocol": "TLS",
            "microsoft_teams_sbc": true
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "data": {"record_type": "fqdn_connection", "id": "fc_1",
                     "connection_name": "teams-sbc", "transport_protocol": "TLS",
                     "microsoft_teams_sbc": true, "txt_name": "example", "txt_value": "v=abc"}
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/ip_connections"))
        .and(body_json(json!({"connection_name": "dc-trunk"})))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "data": {"record_type": "ip_connection", "id": "ic_1", "connection_name": "dc-trunk"}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let fqdn = client
        .fqdn_connections()
        .create(FqdnConnectionParams {
            transport_protocol: Some("TLS".into()),
            microsoft_teams_sbc: Some(true),
            ..FqdnConnectionParams::new("teams-sbc")
        })
        .await
        .unwrap();
    assert_eq!(fqdn.txt_value.as_deref(), Some("v=abc"));

    let ip = client
        .ip_connections()
        .create(IpConnectionParams::new("dc-trunk"))
        .await
        .unwrap();
    assert_eq!(ip.id.as_deref(), Some("ic_1"));
}

#[tokio::test]
async fn outbound_voice_profile_crud() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/outbound_voice_profiles"))
        .and(body_json(json!({
            "name": "prod-outbound",
            "traffic_type": "conversational",
            "whitelisted_destinations": ["US", "CA"]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"record_type": "outbound_voice_profile", "id": "ovp_1",
                     "name": "prod-outbound", "enabled": true,
                     "traffic_type": "conversational", "service_plan": "global",
                     "concurrent_call_limit": null, "connections_count": 0,
                     "max_destination_rate": 10.0}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let profile = client
        .outbound_voice_profiles()
        .create(OutboundVoiceProfileParams {
            traffic_type: Some("conversational".into()),
            whitelisted_destinations: Some(vec!["US".into(), "CA".into()]),
            ..OutboundVoiceProfileParams::new("prod-outbound")
        })
        .await
        .unwrap();
    assert_eq!(profile.id.as_deref(), Some("ovp_1"));
    assert_eq!(profile.max_destination_rate, Some(10.0));
}

#[tokio::test]
async fn telephony_credentials_and_plain_text_token() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/telephony_credentials"))
        .and(body_json(
            json!({"connection_id": "cc_1", "name": "webrtc-user"}),
        ))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "data": {"record_type": "telephony_credential", "id": "tc_1",
                     "name": "webrtc-user", "sip_username": "gencred123",
                     "sip_password": "genpass456", "resource_id": "cc_1",
                     "expired": false}
        })))
        .expect(1)
        .mount(&server)
        .await;
    // The token endpoint returns a bare JWT as text/plain — not JSON.
    Mock::given(method("POST"))
        .and(path("/telephony_credentials/tc_1/token"))
        .respond_with(ResponseTemplate::new(201).set_body_raw("eyJhbGciOi.fake.jwt", "text/plain"))
        .expect(1)
        .mount(&server)
        .await;

    let credential = client
        .telephony_credentials()
        .create(CreateTelephonyCredentialParams {
            name: Some("webrtc-user".into()),
            ..CreateTelephonyCredentialParams::on_connection("cc_1")
        })
        .await
        .unwrap();
    assert_eq!(credential.sip_username.as_deref(), Some("gencred123"));

    let token = client
        .telephony_credentials()
        .create_token("tc_1")
        .await
        .unwrap();
    assert_eq!(token, "eyJhbGciOi.fake.jwt");
}

/// Regression: production returns `simultaneous_ringing` as the string enum
/// `"enabled"/"disabled"`, not a boolean. Caught by the live smoke suite on a
/// real account (the pinned spec agrees with production; the SDK had it
/// mis-typed as bool). Body shape mirrors the real response, values redacted.
#[tokio::test]
async fn credential_connection_parses_production_shape() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/credential_connections"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": "2984541343243568826",
                "record_type": "credential_connection",
                "active": true,
                "user_name": "REDACTED_USER",
                "registration_status": "Not Applicable",
                "registration_status_updated_at": null,
                "password": "REDACTED_PASS",
                "anchorsite_override": "Latency",
                "connection_name": "Forward Only",
                "sip_uri_calling_preference": null,
                "default_on_hold_comfort_noise_enabled": true,
                "dtmf_type": "RFC 2833",
                "encode_contact_header_enabled": false,
                "encrypted_media": null,
                "onnet_t38_passthrough_enabled": false,
                "ios_push_credential_id": null,
                "android_push_credential_id": null,
                "webhook_event_url": null,
                "webhook_event_failover_url": "",
                "webhook_api_version": "1",
                "webhook_timeout_secs": null,
                "rtcp_settings": {"port": "rtcp-mux", "capture_enabled": false, "report_frequency_secs": 5},
                "inbound": {
                    "ani_number_format": "+E.164",
                    "dnis_number_format": "+e164",
                    "codecs": ["G722", "G711U", "G711A"],
                    "default_routing_method": null,
                    "channel_limit": null,
                    "generate_ringback_tone": false,
                    "isup_headers_enabled": false,
                    "prack_enabled": false,
                    "shaken_stir_enabled": false,
                    "sip_compact_headers_enabled": true,
                    "sip_region": "US",
                    "sip_subdomain": null,
                    "sip_subdomain_receive_settings": "only_my_connections",
                    "timeout_1xx_secs": 3,
                    "timeout_2xx_secs": 90,
                    "simultaneous_ringing": "disabled"
                },
                "outbound": {
                    "ani_override": "",
                    "ani_override_type": "always",
                    "call_parking_enabled": null,
                    "channel_limit": null,
                    "generate_ringback_tone": false,
                    "instant_ringback_enabled": true,
                    "localization": "US",
                    "outbound_voice_profile_id": "1293384261075731499",
                    "t38_reinvite_source": "customer"
                },
                "created_at": "2022-03-09T18:57:59.187Z",
                "updated_at": "2024-11-01T09:00:00.000Z",
                "tags": []
            }],
            "meta": {"total_pages": 1, "total_results": 1, "page_number": 1, "page_size": 25}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let page = client
        .credential_connections()
        .list(Default::default())
        .await
        .unwrap();
    let connection = &page.data[0];
    assert_eq!(
        connection.inbound.as_ref().unwrap().simultaneous_ringing,
        Some(telnyx::sip::SimultaneousRinging::Disabled)
    );
}
