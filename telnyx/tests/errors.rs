//! Error parsing: the {"errors": […]} envelope, spec quirks (int codes,
//! description-instead-of-detail), rate-limit headers, and decode failures.

mod common;

use serde_json::{Value, json};
use std::time::Duration;
use wiremock::matchers::{method, path};
use wiremock::{Mock, ResponseTemplate};

#[tokio::test]
async fn api_error_carries_status_codes_detail_source_and_request_id() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/messages"))
        .respond_with(
            ResponseTemplate::new(422)
                .insert_header("x-request-id", "req-1")
                .set_body_json(json!({
                    "errors": [{
                        "code": "10015",
                        "title": "Invalid parameter",
                        "detail": "The 'to' field is required",
                        "source": {"pointer": "/to"},
                        "meta": {"url": "https://developers.telnyx.com/docs/overview/errors/10015"}
                    }]
                })),
        )
        .mount(&server)
        .await;

    let err = client
        .post::<Value>("/messages", &json!({}))
        .max_retries(0)
        .await
        .unwrap_err();

    assert_eq!(err.status().map(|s| s.as_u16()), Some(422));
    assert_eq!(err.request_id(), Some("req-1"));
    assert!(!err.is_rate_limit());
    let entries = err.api_errors();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].code.as_deref(), Some("10015"));
    assert_eq!(entries[0].title.as_deref(), Some("Invalid parameter"));
    assert_eq!(entries[0].detail(), Some("The 'to' field is required"));
    assert_eq!(
        entries[0].source.as_ref().unwrap().pointer.as_deref(),
        Some("/to")
    );

    let display = err.to_string();
    assert!(display.contains("422"), "{display}");
    assert!(display.contains("10015"), "{display}");
    assert!(display.contains("req-1"), "{display}");
}

#[tokio::test]
async fn integer_codes_and_description_fallback_parse() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/quirky"))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({
            "errors": [{"code": 10011, "title": "Quirky", "description": "spec drift happens"}]
        })))
        .mount(&server)
        .await;

    let err = client
        .get::<Value>("/quirky")
        .max_retries(0)
        .await
        .unwrap_err();
    let entries = err.api_errors();
    assert_eq!(entries[0].code.as_deref(), Some("10011"));
    assert_eq!(entries[0].detail(), Some("spec drift happens"));
    // Code 10011 == "Too many requests" even without HTTP 429.
    assert!(err.is_rate_limit());
}

#[tokio::test]
async fn unparseable_error_bodies_are_preserved() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/html-error"))
        .respond_with(ResponseTemplate::new(502).set_body_string("<html>Bad Gateway</html>"))
        .mount(&server)
        .await;

    let err = client
        .get::<Value>("/html-error")
        .max_retries(0)
        .await
        .unwrap_err();
    assert!(err.api_errors().is_empty());
    match &err {
        telnyx::Error::Api(resp) => {
            assert_eq!(resp.raw_body.as_deref(), Some("<html>Bad Gateway</html>"));
        }
        other => panic!("expected Api error, got {other}"),
    }
    assert!(err.to_string().contains("Bad Gateway"), "{err}");
}

#[tokio::test]
async fn rate_limit_headers_are_parsed() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/limited"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("x-ratelimit-limit", "10")
                .insert_header("x-ratelimit-remaining", "0")
                .insert_header("x-ratelimit-reset", "7")
                .set_body_json(
                    json!({"errors": [{"code": "10011", "title": "Too many requests"}]}),
                ),
        )
        .mount(&server)
        .await;

    let err = client
        .get::<Value>("/limited")
        .max_retries(0)
        .await
        .unwrap_err();
    assert!(err.is_rate_limit());
    assert_eq!(err.retry_after(), Some(Duration::from_secs(7)));
    match &err {
        telnyx::Error::Api(resp) => {
            let rl = resp.rate_limit.as_ref().unwrap();
            assert_eq!(rl.limit, Some(10));
            assert_eq!(rl.remaining, Some(0));
        }
        other => panic!("expected Api error, got {other}"),
    }
}

#[tokio::test]
async fn is_auth_and_is_not_found_helpers() {
    let (server, client) = common::start().await;
    Mock::given(path("/secret"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({"errors": []})))
        .mount(&server)
        .await;
    Mock::given(path("/missing"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({"errors": []})))
        .mount(&server)
        .await;

    let e1 = client.get::<Value>("/secret").await.unwrap_err();
    assert!(e1.is_auth());
    let e2 = client.get::<Value>("/missing").await.unwrap_err();
    assert!(e2.is_not_found());
}

#[tokio::test]
async fn decode_errors_carry_status_snippet_and_request_id() {
    let (server, client) = common::start().await;
    Mock::given(path("/not-json"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("x-request-id", "req-9")
                .set_body_string("definitely not json"),
        )
        .mount(&server)
        .await;

    let err = client.get::<Value>("/not-json").await.unwrap_err();
    match &err {
        telnyx::Error::Decode {
            status,
            request_id,
            body_snippet,
            ..
        } => {
            assert_eq!(status.as_u16(), 200);
            assert_eq!(request_id.as_deref(), Some("req-9"));
            assert!(body_snippet.contains("definitely not json"));
        }
        other => panic!("expected Decode error, got {other}"),
    }
    assert_eq!(err.status().map(|s| s.as_u16()), Some(200));
}

#[tokio::test]
async fn shape_mismatch_is_a_decode_error_not_a_panic() {
    let (server, client) = common::start().await;
    Mock::given(path("/shape"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": 5})))
        .mount(&server)
        .await;

    #[derive(serde::Deserialize, Debug)]
    struct Expected {
        #[allow(dead_code)]
        name: String,
    }
    let err = client.get::<Expected>("/shape").await.unwrap_err();
    assert!(matches!(err, telnyx::Error::Decode { .. }), "{err}");
}

/// Secrets in response bodies must never reach error snippets — Telnyx
/// credential-connection bodies contain live SIP passwords.
#[tokio::test]
async fn decode_error_snippet_masks_secrets() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/credential_connections"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "user_name": "someuser",
                "password": "hunter2-super-secret",
                "api_key": "KEYabc123",
                "inbound": {"simultaneous_ringing": 42} // wrong type → Decode error
            }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let err = client
        .credential_connections()
        .list(Default::default())
        .await
        .unwrap_err();
    let telnyx::Error::Decode { body_snippet, .. } = &err else {
        panic!("expected Decode error, got {err:?}");
    };
    assert!(
        !body_snippet.contains("hunter2-super-secret"),
        "{body_snippet}"
    );
    assert!(!body_snippet.contains("KEYabc123"), "{body_snippet}");
    assert!(body_snippet.contains("«redacted»"), "{body_snippet}");
    assert!(
        body_snippet.contains("someuser"),
        "non-secrets stay: {body_snippet}"
    );
}

/// Regression: a push-credential response leaked a Firebase `private_key`
/// into a Decode snippet against production. The masker now covers
/// private_key / certificate / credential keys too.
#[tokio::test]
async fn decode_error_snippet_masks_private_keys() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/x"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "private_key": "-----BEGIN PRIVATE KEY-----\nMIIEvQIBADANBg\n-----END PRIVATE KEY-----",
            "certificate": "-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----",
            "credential": "svc-account-blob",
            "region": "us-central-1",
            "not_a_secret": 5
        })))
        .expect(1)
        .mount(&server)
        .await;

    // A struct that won't match the object → Decode error carrying the snippet.
    #[derive(serde::Deserialize, Debug)]
    struct Wrong {
        #[allow(dead_code)]
        region: Vec<i32>,
    }
    let err = client.get::<Wrong>("/x").await.unwrap_err();
    let telnyx::Error::Decode { body_snippet, .. } = &err else {
        panic!("expected Decode error, got {err:?}");
    };
    assert!(
        !body_snippet.contains("BEGIN PRIVATE KEY"),
        "{body_snippet}"
    );
    assert!(
        !body_snippet.contains("BEGIN CERTIFICATE"),
        "{body_snippet}"
    );
    assert!(!body_snippet.contains("svc-account-blob"), "{body_snippet}");
    assert!(body_snippet.contains("«redacted»"), "{body_snippet}");
    assert!(
        body_snippet.contains("us-central-1"),
        "non-secrets stay: {body_snippet}"
    );
}
