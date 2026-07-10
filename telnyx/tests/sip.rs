//! SIP trunking resources: connection CRUD, outbound voice profiles, and
//! telephony credentials (including the plain-text token endpoint).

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
