# telnyx-rs

<!-- TODO(release): replace OWNER and uncomment once published
[![crates.io](https://img.shields.io/crates/v/telnyx.svg)](https://crates.io/crates/telnyx)
[![docs.rs](https://img.shields.io/docsrs/telnyx)](https://docs.rs/telnyx)
[![CI](https://github.com/OWNER/telnyx-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/OWNER/telnyx-rs/actions/workflows/ci.yml)
-->

An async Rust SDK for the [Telnyx API](https://developers.telnyx.com) —
messaging, voice / Call Control, phone numbers, SIP trunking, and Ed25519
webhook verification.

- **Typed, curated API** for the core telephony products, hand-written against
  Telnyx's OpenAPI spec — not machine-generated bloat.
- **Production behavior built in**: retries with jittered exponential backoff
  (rate-limit aware), 60 s timeouts, typed errors carrying Telnyx error codes +
  request ids, connection pooling.
- **Webhooks done right**: Ed25519 signature verification (tunable replay
  window) and a typed event enum with a lossless fallback.
- **Forward compatible by construction**: `#[non_exhaustive]` models, all-
  `Option` response fields, and open enums that preserve unknown values — new
  API fields and enum values never break deployed binaries.
- **An escape hatch** to every one of Telnyx's 1,100+ endpoints with the same
  auth/retry/error machinery, while typed coverage grows.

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

Every operation returns a lazy `ApiRequest`: `.await` it, or chain
`.timeout(…)` / `.max_retries(…)` / `.send_raw()` for per-request control.

## Voice / Call Control

Call Control is webhook-driven: dial (or receive) a call, get events at your
webhook, respond with commands. Commands carry an auto-generated `command_id`
so retries never double-execute.

```rust,no_run
use telnyx::calls::{DialParams, SpeakParams};

# async fn demo(client: telnyx::Client) -> Result<(), telnyx::Error> {
let call = client
    .calls()
    .dial(DialParams::new("+13125550101", "+13125550102", "connection-id"))
    .await?;

let control = client.calls().control(call.call_control_id.unwrap_or_default());
control.speak(SpeakParams::text("Hello from Rust!", "female")).await?;
# Ok(())
# }
```

See [`examples/outbound_ivr.rs`](telnyx/examples/outbound_ivr.rs) for a full
dial → answer → gather → speak flow.

## Receiving webhooks

Telnyx signs every webhook with your account's Ed25519 key. Verify and parse
in one call — the verifier needs the **raw request body** exactly as received:

```rust,no_run
use telnyx::webhooks::{EventPayload, Verifier};

# fn handler(headers: http::HeaderMap, raw_body: &[u8]) -> Result<(), telnyx::webhooks::WebhookError> {
let verifier = Verifier::from_env()?; // TELNYX_PUBLIC_KEY from the portal

match verifier.unwrap_headers(&headers, raw_body)?.payload {
    EventPayload::MessageReceived(msg) => println!("inbound: {:?}", msg.text),
    EventPayload::CallInitiated(call) => println!("ring ring: {:?}", call.from),
    other => println!("unhandled: {other:?}"),
}
# Ok(())
# }
```

Full axum server: [`examples/webhook_server.rs`](telnyx/examples/webhook_server.rs).

## API coverage

| Product | Module | Highlights |
|---|---|---|
| Messaging | `telnyx::messaging` | send (+ long/short code, number pool, group MMS, scheduling), get/cancel, messaging profiles, 10DLC brands/campaigns, hosted numbers |
| Voice / Call Control | `telnyx::calls` | dial + 27 commands (answer, bridge, gather, speak, playback, record, transfer, streaming, transcription, …), conferences, queues, applications, `client_state` helpers |
| Phone Numbers | `telnyx::numbers` | inventory search, orders, reservations, owned-number management, voice/messaging/voicemail settings |
| SIP Trunking | `telnyx::sip` | credential/FQDN/IP connections, outbound voice profiles, telephony credentials + WebRTC tokens |
| Verify (2FA) | `telnyx::verify` | SMS/call/flashcall/WhatsApp triggers, code checks, verify profiles |
| Number Lookup | `telnyx::lookup` | carrier, caller-name, portability data |
| Detail Records | `telnyx::reporting` | billed usage (CDR/MDR) search across every product |
| Fax | `telnyx::fax` | send/list/cancel/refresh + typed `fax.*` events |
| TeXML | `telnyx::texml` | TeXML application CRUD |
| Media storage | `telnyx::storage` | upload-by-URL, metadata, binary download |
| Porting | `telnyx::porting` | porting orders (create → confirm → activate), port-out tracking |
| Wireless / IoT | `telnyx::wireless` | SIM cards (+ enable/disable), SIM card groups |
| AI | `telnyx::ai` | OpenAI-compatible chat completions, model catalog |
| Webhooks | `telnyx::webhooks` | Ed25519 verification, 45+ typed event payloads, lossless fallback |

| **Everything else** | `telnyx::generated` (feature `generated`) | **Full API parity**: machine-generated, documented, wire-tested coverage for all ~976 remaining operations (email, video rooms, networking, AI platform, reporting, …) — 1,148/1,148 spec operations total |

Receiving webhooks with axum? The
[`telnyx-axum`](telnyx-axum/README.md) companion crate provides a
one-line verified-event extractor. Prefer sync code? Enable the `blocking`
feature for `telnyx::blocking::BlockingClient`.

The generated tier trades polish for breadth (all-optional fields, raw-string
timestamps, `serde_json::Value` unions) and regenerates from the pinned spec
via `cargo xtask generate`. Prefer raw HTTP? The escape hatch shares the same
auth, retries, and error parsing:

```rust,no_run
# async fn demo(client: telnyx::Client) -> Result<(), telnyx::Error> {
use telnyx::{ListResponse, types::Data};

let balance: Data<serde_json::Value> = client.get("/balance").await?;
let sims: ListResponse<serde_json::Value> = client.get("/sim_cards").await?;
# Ok(())
# }
```

Auto-paginate uncovered list endpoints with
[`telnyx::pagination::stream_pages`](https://docs.rs/telnyx/latest/telnyx/pagination/fn.stream_pages.html).
Typed coverage grows by demand — open an issue for the endpoints you need
next.

## Examples

Read-only examples run directly; side-effectful ones are **runbooks** that
print a plan (actions + estimated cost) and require confirmation, with every
destination coming from validated env vars:

```console
$ cargo run --example search_and_order_number -- US            # read-only search
$ cargo run --example list_all_numbers                         # read-only
$ cargo run --example webhook_server                           # local server
$ TELNYX_SMS_TO=+1… TELNYX_SMS_FROM=+1… cargo run --example send_sms -- "hi"   # confirmed runbook
$ cargo run --example buy_and_release_number -- US             # confirmed runbook (spends money)
$ cargo run --example tendlc_dry_run                           # validates 10DLC payloads; never submits
```

## Cargo features

| Feature | Default | What it enables |
|---|---|---|
| `messaging`, `calls`, `numbers`, `sip` | ✔ | Core product areas |
| `verify`, `lookup`, `reporting`, `fax`, `texml`, `storage`, `porting`, `wireless`, `ai` | ✔ | The remaining product areas |
| `webhooks` | ✔ | Ed25519 verification + typed events |
| `rustls-aws-lc` | ✔ | TLS via rustls + aws-lc-rs (reqwest's default; needs cmake/C toolchain at build time) |
| `rustls-ring` | | TLS via rustls + ring (no cmake requirement) |
| `native-tls` | | Platform TLS (OpenSSL / Secure Transport / SChannel) |
| `tracing` | | `tracing` debug events for every request/retry |
| `blocking` | | Synchronous `BlockingClient` facade |
| `generated` | | Machine-generated coverage for every remaining API operation (full parity; adds compile time) |

Enable exactly one TLS backend. Lean build example:

```toml
telnyx = { version = "0.1", default-features = false, features = ["messaging", "webhooks", "rustls-ring"] }
```

## Behavior notes

- **Retries**: default 2, on connection errors, timeouts, 408, 409, 429, and
  5xx (matching the official Telnyx SDKs), honoring `x-ratelimit-reset`.
  `POST /messages` has no server-side idempotency, so a retried send can
  duplicate — use `.max_retries(0)` per request to opt out. Call Control
  commands are retry-safe via `command_id` dedupe.
- **Environment variables**: `TELNYX_API_KEY`, `TELNYX_PUBLIC_KEY`,
  `TELNYX_BASE_URL` — read only by `Client::from_env()` /
  `Verifier::from_env()`; the builder is fully explicit.
- **MSRV**: 1.85 (Rust edition 2024). Bumps are minor-version changes, noted
  in the changelog.
- **SemVer**: pre-1.0, breaking changes only in 0.x minor bumps, checked with
  cargo-semver-checks. Additive API drift (new fields, new enum values) is
  non-breaking by construction.

## Testing

Every operation has a mocked wire test (no network needed): `cargo test -p
telnyx --all-features`. Live testing against production is a four-tier,
env-gated safety ladder — read-only → reversible writes → spend-capped
billables → human-confirmed runbooks — where the automated tiers are
incident-proof by classification: every operation carries a reviewed safety
class ([`spec/safety-classes.txt`](spec/safety-classes.txt)) and unclassified
writes are never automated. Details in [CONTRIBUTING.md](CONTRIBUTING.md);
the dangerous flows (real sends, purchases) live as confirmed runbooks under
[`telnyx/examples/`](telnyx/examples/).

## Contributing

The client core is hand-written; resource models are drafted from Telnyx's
pinned OpenAPI spec by `cargo xtask scaffold` and curated by hand. See
[CONTRIBUTING.md](CONTRIBUTING.md) for the workflow and the add-a-resource
recipe.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

*This is a community SDK and is not maintained by Telnyx.*
