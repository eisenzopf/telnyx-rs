//! Read-only smoke tests against the real Telnyx API.
//!
//! All `#[ignore]`d: they only run via `cargo test -- --ignored` (the
//! live-smoke workflow), and they skip gracefully unless `TELNYX_TEST_API_KEY`
//! is set. Read-only operations only — never anything that sends, buys, or
//! mutates.

use futures_util::TryStreamExt;

fn live_client() -> Option<telnyx::Client> {
    let key = std::env::var("TELNYX_TEST_API_KEY").ok()?;
    if key.is_empty() {
        return None;
    }
    Some(telnyx::Client::new(key))
}

macro_rules! skip_without_key {
    () => {
        match live_client() {
            Some(client) => client,
            None => {
                eprintln!("skipping: TELNYX_TEST_API_KEY is not set");
                return;
            }
        }
    };
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn balance_is_reachable_and_request_id_header_is_confirmed() {
    let client = skip_without_key!();
    let raw = client
        .get::<serde_json::Value>("/balance")
        .send_raw()
        .await
        .expect("GET /balance should succeed with a valid key");
    assert!(raw.status.is_success());
    // Empirically confirms the request-id header candidates in transport.rs.
    if raw.request_id.is_none() {
        eprintln!(
            "note: no request-id header matched; headers seen: {:?}",
            raw.headers.keys().map(|k| k.as_str()).collect::<Vec<_>>()
        );
    }
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn phone_numbers_list_parses() {
    let client = skip_without_key!();
    let page = client
        .phone_numbers()
        .list(telnyx::numbers::ListPhoneNumbersParams {
            page_size: Some(5),
            ..Default::default()
        })
        .await
        .expect("list phone numbers");
    eprintln!("{} number(s) on page 1", page.data.len());
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn messaging_profiles_stream_parses() {
    let client = skip_without_key!();
    let profiles: Vec<_> = client
        .messaging_profiles()
        .list_stream(Default::default())
        .try_collect()
        .await
        .expect("stream messaging profiles");
    eprintln!("{} messaging profile(s)", profiles.len());
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn available_numbers_search_parses() {
    let client = skip_without_key!();
    let found = client
        .available_phone_numbers()
        .list(telnyx::numbers::SearchAvailablePhoneNumbersParams {
            filter_limit: Some(3),
            ..telnyx::numbers::SearchAvailablePhoneNumbersParams::in_country(
                "US",
                [telnyx::numbers::NumberFeatureName::Sms],
            )
        })
        .await
        .expect("search available numbers");
    eprintln!("search returned {} candidate(s)", found.data.len());
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn connections_list_parses() {
    let client = skip_without_key!();
    let page = client
        .credential_connections()
        .list(Default::default())
        .await
        .expect("list credential connections");
    eprintln!("{} credential connection(s) on page 1", page.data.len());
}
