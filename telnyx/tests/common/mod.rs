#![allow(dead_code)] // each integration-test crate uses a subset of these helpers

use std::time::Duration;
use telnyx::{BackoffConfig, Client};
use wiremock::MockServer;

/// A mock server plus a client pointed at it with millisecond backoff so
/// retry tests run fast.
pub async fn start() -> (MockServer, Client) {
    let server = MockServer::start().await;
    let client = client_for(&server);
    (server, client)
}

pub fn client_for(server: &MockServer) -> Client {
    Client::builder()
        .api_key("KEYtest")
        .base_url(server.uri())
        .backoff(test_backoff())
        .build()
        .expect("test client config is valid")
}

pub fn test_backoff() -> BackoffConfig {
    BackoffConfig::new(
        Duration::from_millis(1),
        Duration::from_millis(5),
        Duration::from_millis(60),
    )
}
