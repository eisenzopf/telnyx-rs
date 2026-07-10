//! Request construction: auth, user-agent, bodies, queries, base-URL prefixes,
//! raw responses, and empty-body decoding.

mod common;

use serde_json::{Value, json};
use telnyx::types::Data;
use wiremock::matchers::{body_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn sends_bearer_auth_accept_and_user_agent() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/whoami"))
        .and(header("authorization", "Bearer KEYtest"))
        .and(header("accept", "application/json"))
        .and(header(
            "user-agent",
            format!("telnyx-rs/{}", env!("CARGO_PKG_VERSION")).as_str(),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true})))
        .expect(1)
        .mount(&server)
        .await;

    let v: Value = client.get("/whoami").await.unwrap();
    assert_eq!(v["ok"], json!(true));
}

#[tokio::test]
async fn user_agent_suffix_is_appended() {
    let server = MockServer::start().await;
    let client = telnyx::Client::builder()
        .api_key("KEYtest")
        .base_url(server.uri())
        .user_agent_suffix("my-app/2.0")
        .build()
        .unwrap();
    Mock::given(header(
        "user-agent",
        format!("telnyx-rs/{} my-app/2.0", env!("CARGO_PKG_VERSION")).as_str(),
    ))
    .respond_with(ResponseTemplate::new(200).set_body_json(json!(null)))
    .expect(1)
    .mount(&server)
    .await;

    let _: Value = client.get("/x").await.unwrap();
}

#[tokio::test]
async fn post_sends_exact_json_body_and_unwraps_data() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/things"))
        .and(header("content-type", "application/json"))
        .and(body_json(json!({"name": "widget", "count": 2})))
        .respond_with(
            ResponseTemplate::new(201)
                .set_body_json(json!({"data": {"id": "t_1", "name": "widget"}})),
        )
        .expect(1)
        .mount(&server)
        .await;

    // Escape hatch deserializes the whole body — Data<T> unwraps manually.
    let created: Data<Value> = client
        .post("/things", &json!({"name": "widget", "count": 2}))
        .await
        .unwrap();
    assert_eq!(created.data["id"], json!("t_1"));
}

#[tokio::test]
async fn query_params_and_extra_pairs_are_sent() {
    let (server, client) = common::start().await;

    #[derive(serde::Serialize)]
    struct P {
        #[serde(rename = "page[number]")]
        page_number: u32,
        #[serde(rename = "filter[features]")]
        features: Vec<String>,
    }

    Mock::given(method("GET"))
        .and(path("/widgets"))
        .and(query_param("page[number]", "2"))
        .and(query_param("extra", "1"))
        // Repeated-key arrays: wiremock's query_param matches single values;
        // assert the raw query contains both entries instead.
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .expect(1)
        .mount(&server)
        .await;

    let _: Value = client
        .get("/widgets")
        .query(&P {
            page_number: 2,
            features: vec!["sms".into(), "voice".into()],
        })
        .query_pair("extra", "1")
        .await
        .unwrap();

    let received = &server.received_requests().await.unwrap()[0];
    let raw_query = received.url.query().unwrap();
    assert!(
        raw_query.contains("filter%5Bfeatures%5D=sms"),
        "{raw_query}"
    );
    assert!(
        raw_query.contains("filter%5Bfeatures%5D=voice"),
        "{raw_query}"
    );
    assert!(raw_query.contains("page%5Bnumber%5D=2"), "{raw_query}");
}

#[tokio::test]
async fn base_url_path_prefix_is_preserved() {
    let server = MockServer::start().await;
    let client = telnyx::Client::builder()
        .api_key("KEYtest")
        .base_url(format!("{}/v2", server.uri()))
        .build()
        .unwrap();

    Mock::given(method("GET"))
        .and(path("/v2/messages/abc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": {}})))
        .expect(1)
        .mount(&server)
        .await;

    let _: Data<Value> = client.get("/messages/abc").await.unwrap();
}

#[tokio::test]
async fn send_raw_exposes_status_headers_body_and_request_id() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/raw"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("x-request-id", "req_42")
                .insert_header("x-custom", "yes")
                .set_body_json(json!({"data": {"id": 1}})),
        )
        .mount(&server)
        .await;

    let raw = client.get::<Value>("/raw").send_raw().await.unwrap();
    assert_eq!(raw.status, 200);
    assert_eq!(raw.request_id.as_deref(), Some("req_42"));
    assert_eq!(raw.headers.get("x-custom").unwrap(), "yes");
    let parsed: Data<Value> = raw.json().unwrap();
    assert_eq!(parsed.data["id"], json!(1));
}

#[tokio::test]
async fn extra_headers_are_sent() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(header("x-custom-header", "on"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!(null)))
        .expect(1)
        .mount(&server)
        .await;

    let _: Value = client
        .get("/h")
        .header(
            http::HeaderName::from_static("x-custom-header"),
            http::HeaderValue::from_static("on"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn empty_body_decodes_as_unit() {
    let (server, client) = common::start().await;
    Mock::given(method("DELETE"))
        .and(path("/things/t_1"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;

    client.delete::<()>("/things/t_1").await.unwrap();
}

#[tokio::test]
async fn path_segments_get_percent_encoded_upstream_of_url() {
    let (server, client) = common::start().await;
    // The escape hatch passes paths through as given; Url::set_path
    // percent-encodes what a raw path cannot carry (the server sees %20).
    Mock::given(method("GET"))
        .and(path("/things/weird%20id"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!(null)))
        .expect(1)
        .mount(&server)
        .await;

    let _: Value = client.get("/things/weird id").await.unwrap();
}
