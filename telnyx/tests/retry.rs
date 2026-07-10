//! Retry/backoff behavior: which failures retry, budget exhaustion,
//! rate-limit reset handling, and timeout classification.

mod common;

use serde_json::{Value, json};
use std::time::{Duration, Instant};
use wiremock::matchers::{method, path};
use wiremock::{Mock, ResponseTemplate};

#[tokio::test]
async fn retries_5xx_then_succeeds_in_exactly_three_requests() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/flaky"))
        .respond_with(ResponseTemplate::new(500))
        .up_to_n_times(2)
        .expect(2)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/flaky"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true})))
        .expect(1)
        .mount(&server)
        .await;

    let v: Value = client.get("/flaky").await.unwrap();
    assert_eq!(v["ok"], json!(true));
    // Mock expectations verify exactly 2 + 1 requests on drop.
}

#[tokio::test]
async fn gives_up_after_retry_budget() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/down"))
        .respond_with(ResponseTemplate::new(503))
        .expect(3) // initial + default 2 retries
        .mount(&server)
        .await;

    let err = client.get::<Value>("/down").await.unwrap_err();
    assert_eq!(err.status().map(|s| s.as_u16()), Some(503));
}

#[tokio::test]
async fn max_retries_zero_disables_retries() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/down"))
        .respond_with(ResponseTemplate::new(500))
        .expect(1)
        .mount(&server)
        .await;

    let err = client
        .get::<Value>("/down")
        .max_retries(0)
        .await
        .unwrap_err();
    assert_eq!(err.status().map(|s| s.as_u16()), Some(500));
}

#[tokio::test]
async fn per_request_budget_overrides_client_default() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/down"))
        .respond_with(ResponseTemplate::new(500))
        .expect(5) // initial + 4 retries
        .mount(&server)
        .await;

    let _ = client
        .get::<Value>("/down")
        .max_retries(4)
        .await
        .unwrap_err();
}

#[tokio::test]
async fn post_is_retried_like_the_official_sdks() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/things"))
        .respond_with(ResponseTemplate::new(502))
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/things"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"data": {"id": "t_1"}})))
        .expect(1)
        .mount(&server)
        .await;

    let v: telnyx::types::Data<Value> = client.post("/things", &json!({"n": 1})).await.unwrap();
    assert_eq!(v.data["id"], json!("t_1"));
}

#[tokio::test]
async fn rate_limited_request_waits_for_the_reset_hint() {
    let (server, client) = common::start().await;
    // x-ratelimit-reset says 1 second; the test backoff caps the wait at 60 ms,
    // far above the ≤5 ms jitter — elapsed time proves the hint was honored.
    Mock::given(method("GET"))
        .and(path("/limited"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("x-ratelimit-reset", "1")
                .set_body_json(
                    json!({"errors": [{"code": "10011", "title": "Too many requests"}]}),
                ),
        )
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/limited"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true})))
        .expect(1)
        .mount(&server)
        .await;

    let started = Instant::now();
    let v: Value = client.get("/limited").await.unwrap();
    let elapsed = started.elapsed();
    assert_eq!(v["ok"], json!(true));
    assert!(
        elapsed >= Duration::from_millis(50),
        "should have waited for the capped reset hint, elapsed {elapsed:?}"
    );
    assert!(
        elapsed < Duration::from_secs(1),
        "cap failed, elapsed {elapsed:?}"
    );
}

#[tokio::test]
async fn timeouts_are_classified_and_carry_the_deadline() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/slow"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!(null))
                .set_delay(Duration::from_millis(400)),
        )
        .mount(&server)
        .await;

    let err = client
        .get::<Value>("/slow")
        .timeout(Duration::from_millis(50))
        .max_retries(0)
        .await
        .unwrap_err();
    assert!(err.is_timeout(), "{err}");
    assert!(matches!(
        err,
        telnyx::Error::Timeout { after, .. } if after == Duration::from_millis(50)
    ));
}

#[tokio::test]
async fn timeouts_are_retried() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/slow-then-fast"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!(null))
                .set_delay(Duration::from_millis(200)),
        )
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/slow-then-fast"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true})))
        .expect(1)
        .mount(&server)
        .await;

    let v: Value = client
        .get("/slow-then-fast")
        .timeout(Duration::from_millis(60))
        .await
        .unwrap();
    assert_eq!(v["ok"], json!(true));
}

#[tokio::test]
async fn connection_errors_surface_as_transport() {
    let client = telnyx::Client::builder()
        .api_key("KEYtest")
        .base_url("http://127.0.0.1:1") // nothing listens on port 1
        .backoff(common::test_backoff())
        .build()
        .unwrap();

    let err = client.get::<Value>("/x").max_retries(0).await.unwrap_err();
    assert!(matches!(err, telnyx::Error::Transport(_)), "{err}");
    assert!(!err.is_timeout());
}
