//! Auto-pagination against a mock server: numbered pages (mode A) and
//! cursor pages (mode B) via the public stream drivers + the escape hatch.

mod common;

use futures_util::TryStreamExt;
use serde_json::{Value, json};
use telnyx::pagination::{CursorParams, PageParams, stream_cursor, stream_pages};
use telnyx::{Client, ListResponse};
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

#[derive(Clone, Default, serde::Serialize)]
struct Params {
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    page_number: Option<u32>,
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    page_size: Option<u32>,
    #[serde(rename = "page[after]", skip_serializing_if = "Option::is_none")]
    page_after: Option<String>,
}

impl PageParams for Params {
    fn page_number(&self) -> Option<u32> {
        self.page_number
    }
    fn set_page_number(&mut self, n: u32) {
        self.page_number = Some(n);
    }
}

impl CursorParams for Params {
    fn page_after(&self) -> Option<&str> {
        self.page_after.as_deref()
    }
    fn set_page_after(&mut self, cursor: Option<String>) {
        self.page_after = cursor;
    }
}

fn fetch_widgets(
    client: &Client,
) -> impl FnMut(
    Params,
) -> std::pin::Pin<
    Box<dyn std::future::Future<Output = telnyx::Result<ListResponse<Value>>> + Send>,
> + 'static {
    let client = client.clone();
    move |p: Params| {
        let client = client.clone();
        Box::pin(async move {
            client
                .get::<ListResponse<Value>>("/widgets")
                .query(&p)
                .await
        })
    }
}

fn page_body(ids: &[u32], number: u32, total: u32) -> Value {
    json!({
        "data": ids.iter().map(|i| json!({"id": i})).collect::<Vec<_>>(),
        "meta": {"total_pages": total, "total_results": 6, "page_number": number, "page_size": 2}
    })
}

#[tokio::test]
async fn walks_exactly_three_pages_and_flattens_items() {
    let (server, client) = common::start().await;
    for page in 1..=3u32 {
        Mock::given(method("GET"))
            .and(path("/widgets"))
            .and(query_param("page[number]", page.to_string().as_str()))
            .and(query_param("page[size]", "2"))
            .respond_with(ResponseTemplate::new(200).set_body_json(page_body(
                &[page * 10, page * 10 + 1],
                page,
                3,
            )))
            .expect(1) // exactly one request per page — no over-fetch past the end
            .mount(&server)
            .await;
    }

    let params = Params {
        page_size: Some(2),
        ..Default::default()
    };
    let items: Vec<Value> = stream_pages(params, fetch_widgets(&client))
        .try_collect()
        .await
        .unwrap();

    let ids: Vec<u64> = items.iter().map(|v| v["id"].as_u64().unwrap()).collect();
    assert_eq!(ids, vec![10, 11, 20, 21, 30, 31]);
}

#[tokio::test]
async fn stops_on_empty_page_when_meta_is_absent() {
    let (server, client) = common::start().await;
    Mock::given(query_param("page[number]", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": [{"id": 1}]})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(query_param("page[number]", "2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .expect(1)
        .mount(&server)
        .await;

    let items: Vec<Value> = stream_pages(Params::default(), fetch_widgets(&client))
        .try_collect()
        .await
        .unwrap();
    assert_eq!(items.len(), 1);
}

#[tokio::test]
async fn mid_stream_api_errors_propagate() {
    let (server, client) = common::start().await;
    Mock::given(query_param("page[number]", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(page_body(&[1, 2], 1, 3)))
        .mount(&server)
        .await;
    Mock::given(query_param("page[number]", "2"))
        .respond_with(ResponseTemplate::new(500))
        .expect(3) // initial + default 2 retries, then the stream fails
        .mount(&server)
        .await;

    let mut collected = Vec::new();
    let mut stream = std::pin::pin!(stream_pages(Params::default(), fetch_widgets(&client)));
    let err = loop {
        match stream.try_next().await {
            Ok(Some(item)) => collected.push(item),
            Ok(None) => panic!("stream ended without the expected error"),
            Err(e) => break e,
        }
    };
    assert_eq!(collected.len(), 2, "first page should have been yielded");
    assert_eq!(err.status().map(|s| s.as_u16()), Some(500));
}

#[tokio::test]
async fn cursor_mode_follows_after_until_exhausted() {
    let (server, client) = common::start().await;
    // First request: no page[after] param.
    Mock::given(method("GET"))
        .and(path("/records"))
        .and(query_param("page[size]", "2"))
        .and(wiremock::matchers::query_param_is_missing("page[after]"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": 1}, {"id": 2}],
            "meta": {"cursors": {"after": "cur_abc"}}
        })))
        .expect(1)
        .mount(&server)
        .await;
    // Second request: follows the cursor; no further cursor → stop.
    Mock::given(method("GET"))
        .and(path("/records"))
        .and(query_param("page[after]", "cur_abc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": 3}],
            "meta": {"cursors": {"after": null}}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let params = Params {
        page_size: Some(2),
        ..Default::default()
    };
    let client2 = client.clone();
    let items: Vec<Value> = stream_cursor(params, move |p: Params| {
        let client = client2.clone();
        async move {
            client
                .get::<ListResponse<Value>>("/records")
                .query(&p)
                .await
        }
    })
    .try_collect()
    .await
    .unwrap();

    let ids: Vec<u64> = items.iter().map(|v| v["id"].as_u64().unwrap()).collect();
    assert_eq!(ids, vec![1, 2, 3]);
}
