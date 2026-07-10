# telnyx-rs

An async Rust SDK for the [Telnyx API](https://developers.telnyx.com) — messaging,
voice / Call Control, phone numbers, SIP trunking, and Ed25519 webhook verification.

> **Status: under construction.** Core client, Messaging, and webhooks are
> implemented; Phone Numbers, Call Control, and SIP land next — see
> [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md) for the roadmap.

## Quickstart

```toml
[dependencies]
telnyx = "0.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

```rust,no_run
use telnyx::messaging::SendMessageParams;

#[tokio::main]
async fn main() -> Result<(), telnyx::Error> {
    // Reads TELNYX_API_KEY (create a v2 key in the Mission Control Portal).
    let client = telnyx::Client::from_env()?;

    let message = client
        .messages()
        .send(SendMessageParams::sms(
            "+13125550101",
            "+13125550102",
            "hello from telnyx-rs",
        ))
        .await?;

    println!("queued {}", message.id.as_deref().unwrap_or("?"));
    Ok(())
}
```

Every request gets bearer auth, retries with jittered exponential backoff
(rate-limit aware), typed errors carrying the Telnyx error codes and request
id, and per-request overrides (`.timeout(…)`, `.max_retries(…)`,
`.send_raw()`).

## Receiving webhooks

Telnyx signs every webhook with your account's Ed25519 key. Verify and parse
in one call (full axum server in
[`examples/webhook_server.rs`](telnyx/examples/webhook_server.rs)):

```rust,no_run
use telnyx::webhooks::{EventPayload, Verifier};

# fn handler(headers: http::HeaderMap, raw_body: &[u8]) -> Result<(), telnyx::webhooks::WebhookError> {
let verifier = Verifier::from_env()?; // TELNYX_PUBLIC_KEY from the portal

match verifier.unwrap_headers(&headers, raw_body)?.payload {
    EventPayload::MessageReceived(msg) => println!("inbound: {:?}", msg.text),
    other => println!("unhandled: {other:?}"),
}
# Ok(())
# }
```

Verification needs the **raw request body** exactly as received.

## Uncovered endpoints

Telnyx's API has 1,100+ operations; typed coverage grows release by release.
Anything not yet typed is reachable **today** with the same auth, retries, and
error parsing via the escape hatch:

```rust,no_run
# async fn demo(client: telnyx::Client) -> Result<(), telnyx::Error> {
use telnyx::{ListResponse, types::Data};

let balance: Data<serde_json::Value> = client.get("/balance").await?;
let sims: ListResponse<serde_json::Value> = client.get("/sim_cards").await?;
# Ok(())
# }
```

## Examples

```console
$ cargo run --example send_sms -- +13125550101 +13125550102 "hi"
$ cargo run --example webhook_server
```

## Cargo features

| Feature | Default | What it enables |
|---|---|---|
| `messaging`, `calls`, `numbers`, `sip` | ✔ | Product areas |
| `webhooks` | ✔ | Ed25519 verification + typed events |
| `rustls-aws-lc` | ✔ | TLS via rustls + aws-lc-rs (needs cmake/C toolchain at build time) |
| `rustls-ring` | | TLS via rustls + ring (no cmake requirement) |
| `native-tls` | | Platform TLS (OpenSSL / Secure Transport / SChannel) |
| `tracing` | | `tracing` debug events for every request/retry |

Enable exactly one TLS backend. Lean build example:

```toml
telnyx = { version = "0.1", default-features = false, features = ["messaging", "webhooks", "rustls-ring"] }
```

## Contributing

The client core is hand-written; resource models are drafted from Telnyx's
OpenAPI spec by `cargo xtask scaffold` and curated by hand. See
[CONTRIBUTING.md](CONTRIBUTING.md) for the workflow and the add-a-resource
recipe.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
