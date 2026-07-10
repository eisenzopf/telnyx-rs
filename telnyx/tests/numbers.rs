//! Phone-number resources: search encoding, order bodies, pagination bounds,
//! and settings sub-resources.

mod common;

use futures_util::TryStreamExt;
use serde_json::json;
use telnyx::numbers::{
    CreateNumberOrderParams, CreateNumberReservationParams, ListNumberOrdersParams,
    ListPhoneNumbersParams, NumberFeatureName, NumberOrderStatus, PhoneNumberStatus,
    SearchAvailablePhoneNumbersParams, UpdateMessagingSettingsParams, UpdatePhoneNumberParams,
    UpdateVoiceSettingsParams,
};
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

#[tokio::test]
async fn search_encodes_deep_object_filters_exactly() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/available_phone_numbers"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "record_type": "available_phone_number",
                "phone_number": "+13125550000",
                "features": [{"name": "sms"}, {"name": "voice"}],
                "cost_information": {"upfront_cost": "1.00", "monthly_cost": "1.00", "currency": "USD"},
                "region_information": [{"region_type": "country_code", "region_name": "US"}],
                "quickship": true,
                "reservable": true
            }],
            "meta": {"total_results": 1, "best_effort_results": 0}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let found = client
        .available_phone_numbers()
        .list(SearchAvailablePhoneNumbersParams {
            filter_starts_with: Some("+1312".into()),
            filter_limit: Some(5),
            ..SearchAvailablePhoneNumbersParams::in_country(
                "US",
                [NumberFeatureName::Sms, NumberFeatureName::Voice],
            )
        })
        .await
        .unwrap();

    // Exact encoded query: repeated array keys + nested bracket keys.
    let raw_query = server.received_requests().await.unwrap()[0]
        .url
        .query()
        .unwrap()
        .to_string();
    assert!(
        raw_query.contains("filter%5Bcountry_code%5D=US"),
        "{raw_query}"
    );
    assert!(
        raw_query.contains("filter%5Bfeatures%5D=sms"),
        "{raw_query}"
    );
    assert!(
        raw_query.contains("filter%5Bfeatures%5D=voice"),
        "{raw_query}"
    );
    assert!(
        raw_query.contains("filter%5Bphone_number%5D%5Bstarts_with%5D=%2B1312"),
        "{raw_query}"
    );
    assert!(raw_query.contains("filter%5Blimit%5D=5"), "{raw_query}");

    let number = &found.data[0];
    assert_eq!(number.phone_number.as_deref(), Some("+13125550000"));
    assert_eq!(
        number.features.as_ref().unwrap()[0].name,
        Some(NumberFeatureName::Sms)
    );
    assert_eq!(
        number
            .cost_information
            .as_ref()
            .unwrap()
            .monthly_cost
            .as_deref(),
        Some("1.00")
    );
}

#[tokio::test]
async fn create_order_sends_number_objects() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/number_orders"))
        .and(body_json(json!({
            "phone_numbers": [{"phone_number": "+13125550000"}, {"phone_number": "+13125550001"}],
            "connection_id": "conn_1",
            "customer_reference": "campaign-42"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "record_type": "number_order",
                "id": "order_1",
                "status": "pending",
                "phone_numbers_count": 2,
                "requirements_met": true,
                "phone_numbers": [
                    {"record_type": "number_order_phone_number", "phone_number": "+13125550000",
                     "status": "pending", "country_iso_alpha2": "US", "phone_number_type": "local"}
                ],
                "created_at": "2026-07-10T18:00:00.000000Z"
            }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let order = client
        .number_orders()
        .create(CreateNumberOrderParams {
            connection_id: Some("conn_1".into()),
            customer_reference: Some("campaign-42".into()),
            ..CreateNumberOrderParams::for_numbers(["+13125550000", "+13125550001"])
        })
        .await
        .unwrap();

    assert_eq!(order.id.as_deref(), Some("order_1"));
    assert_eq!(order.status, Some(NumberOrderStatus::Pending));
    assert_eq!(
        order.phone_numbers.unwrap()[0].phone_number.as_deref(),
        Some("+13125550000")
    );
}

#[tokio::test]
async fn order_list_filters_encode() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/number_orders"))
        .and(query_param("filter[status]", "pending"))
        .and(query_param("filter[requirements_met]", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": [], "meta": {}})))
        .expect(1)
        .mount(&server)
        .await;

    client
        .number_orders()
        .list(ListNumberOrdersParams {
            filter_status: Some("pending".into()),
            filter_requirements_met: Some(true),
            ..Default::default()
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn reservation_create_and_extend() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/number_reservations"))
        .and(body_json(json!({
            "phone_numbers": [{"phone_number": "+13125550000"}]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"record_type": "number_reservation", "id": "res_1", "status": "pending",
                     "phone_numbers": [{"phone_number": "+13125550000", "status": "pending",
                                        "expired_at": "2026-07-10T19:00:00.000000Z"}]}
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/number_reservations/res_1/actions/extend"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"record_type": "number_reservation", "id": "res_1", "status": "success"}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let reservation = client
        .number_reservations()
        .create(CreateNumberReservationParams::for_numbers(["+13125550000"]))
        .await
        .unwrap();
    assert!(
        reservation.phone_numbers.unwrap()[0].expired_at.is_some(),
        "expiry should parse"
    );
    client.number_reservations().extend("res_1").await.unwrap();
}

#[tokio::test]
async fn phone_number_list_stream_walks_exactly_three_pages() {
    let (server, client) = common::start().await;
    for page in 1..=3u32 {
        Mock::given(method("GET"))
            .and(path("/phone_numbers"))
            .and(query_param("page[number]", page.to_string().as_str()))
            .and(query_param("page[size]", "1"))
            .and(query_param("filter[status]", "active"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [{"record_type": "phone_number", "id": format!("pn_{page}"),
                          "phone_number": format!("+1312555000{page}"), "status": "active"}],
                "meta": {"total_pages": 3, "total_results": 3, "page_number": page, "page_size": 1}
            })))
            .expect(1) // exactly one request per page
            .mount(&server)
            .await;
    }

    let numbers: Vec<_> = client
        .phone_numbers()
        .list_stream(ListPhoneNumbersParams {
            page_size: Some(1),
            filter_status: Some(PhoneNumberStatus::Active),
            ..Default::default()
        })
        .try_collect()
        .await
        .unwrap();

    assert_eq!(numbers.len(), 3);
    assert_eq!(numbers[2].id.as_deref(), Some("pn_3"));
}

#[tokio::test]
async fn update_and_delete_return_the_resource() {
    let (server, client) = common::start().await;
    let body = json!({
        "data": {"record_type": "phone_number", "id": "pn_1", "phone_number": "+13125550000",
                 "status": "active", "tags": ["prod"],
                 "purchased_at": "2026-01-01T00:00:00.000000Z"}
    });
    Mock::given(method("PATCH"))
        .and(path("/phone_numbers/pn_1"))
        .and(body_json(
            json!({"tags": ["prod"], "connection_id": "conn_9"}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(body.clone()))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/phone_numbers/pn_1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .expect(1)
        .mount(&server)
        .await;

    let updated = client
        .phone_numbers()
        .update(
            "pn_1",
            UpdatePhoneNumberParams {
                tags: Some(vec!["prod".into()]),
                connection_id: Some("conn_9".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.status, Some(PhoneNumberStatus::Active));

    // DELETE returns the deleted resource in the data envelope.
    let deleted = client.phone_numbers().delete("pn_1").await.unwrap();
    assert_eq!(deleted.id.as_deref(), Some("pn_1"));
}

#[tokio::test]
async fn voice_and_messaging_settings_roundtrip() {
    let (server, client) = common::start().await;
    Mock::given(method("PATCH"))
        .and(path("/phone_numbers/pn_1/voice"))
        .and(body_json(json!({
            "call_forwarding": {"call_forwarding_enabled": true,
                                 "forwards_to": "+13125559999",
                                 "forwarding_type": "always"}
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"record_type": "voice_settings", "id": "pn_1",
                     "phone_number": "+13125550000",
                     "call_forwarding": {"call_forwarding_enabled": true,
                                          "forwards_to": "+13125559999",
                                          "forwarding_type": "always"},
                     "usage_payment_method": "pay-per-minute"}
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/phone_numbers/pn_1/messaging"))
        .and(body_json(json!({"messaging_profile_id": "prof_1"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"record_type": "messaging_phone_number", "id": "pn_1",
                     "phone_number": "+13125550000", "messaging_profile_id": "prof_1",
                     "type": "long-code", "eligible_messaging_products": ["A2P"]}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let voice = client
        .phone_numbers()
        .update_voice_settings(
            "pn_1",
            UpdateVoiceSettingsParams {
                call_forwarding: Some(telnyx::numbers::CallForwardingSettings {
                    call_forwarding_enabled: Some(true),
                    forwards_to: Some("+13125559999".into()),
                    forwarding_type: Some("always".into()),
                }),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(
        voice.call_forwarding.unwrap().forwards_to.as_deref(),
        Some("+13125559999")
    );

    let messaging = client
        .phone_numbers()
        .update_messaging_settings(
            "pn_1",
            UpdateMessagingSettingsParams {
                messaging_profile_id: Some("prof_1".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(messaging.messaging_profile_id.as_deref(), Some("prof_1"));
}

#[tokio::test]
async fn e164_ids_pass_through_the_path_intact() {
    let (server, client) = common::start().await;
    // Looking a number up by its E.164 form: '+' is a legal raw path
    // character and must arrive unchanged (it only means space in queries).
    Mock::given(method("GET"))
        .and(path("/phone_numbers/+13125550000"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"record_type": "phone_number", "id": "pn_1", "phone_number": "+13125550000"}
        })))
        .expect(1)
        .mount(&server)
        .await;

    client.phone_numbers().get("+13125550000").await.unwrap();
}
