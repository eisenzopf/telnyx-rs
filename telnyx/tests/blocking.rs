#![cfg(feature = "blocking")]
//! The synchronous facade drives requests without any user-side async.

use serde_json::{Value, json};
use telnyx::blocking::BlockingClient;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[test]
fn blocking_run_round_trips() {
    // wiremock needs a runtime of its own; the BlockingClient brings its own.
    let server_rt = tokio::runtime::Runtime::new().unwrap();
    let server = server_rt.block_on(async {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/ping"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"pong": true})))
            .expect(2)
            .mount(&server)
            .await;
        server
    });

    let client = BlockingClient::from_builder(
        telnyx::Client::builder()
            .api_key("KEYtest")
            .base_url(server.uri()),
    )
    .unwrap();

    let value: Value = client.run(|c| c.get("/ping")).unwrap();
    assert_eq!(value["pong"], json!(true));

    let raw = client.run_raw(|c| c.get::<Value>("/ping")).unwrap();
    assert_eq!(raw.status, 200);

    // Keep the server runtime alive until the requests are done.
    drop(server);
    drop(server_rt);
}
