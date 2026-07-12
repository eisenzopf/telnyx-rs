//! Live tests against production Telnyx — the ONLY test binary that can touch
//! a real account, structured so it cannot cause an incident by construction
//! (see `harness.rs` and CONTRIBUTING.md).
//!
//! Everything is `#[ignore]`d and env-gated. The ladder is additive:
//!
//! ```console
//! # S0 — read-only (curated reads + generated sweep):
//! TELNYX_TEST_API_KEY=KEY… cargo test -p telnyx --all-features --test live -- --ignored
//!
//! # S1 — + reversible write cycles (telnyx-rs-smoke-*, janitor-protected):
//! TELNYX_TEST_API_KEY=KEY… TELNYX_TEST_WRITE=1 cargo test -p telnyx --all-features --test live -- --ignored
//!
//! # S2 — + spend-capped billables (own verified number only):
//! TELNYX_TEST_API_KEY=KEY… TELNYX_TEST_WRITE=1 TELNYX_TEST_SPEND_CENTS=25 \
//!     cargo test -p telnyx --all-features --test live -- --ignored
//!
//! # Orphan recovery only:
//! TELNYX_TEST_API_KEY=KEY… TELNYX_TEST_WRITE=1 cargo test -p telnyx --all-features --test live -- --ignored sweeper
//! ```
//!
//! S3 (never-automate) operations have no tests here at all — they live as
//! confirmed runbooks under `examples/`.

mod harness;
mod kinds;

mod billable;
#[cfg(feature = "generated")]
mod generated_read_sweep; // emitted by `cargo xtask generate`
mod read_curated;
mod sweeper;
mod write_cycles;
