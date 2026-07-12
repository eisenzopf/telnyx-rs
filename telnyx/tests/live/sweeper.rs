//! Standalone orphan recovery: replay the janitor ledger, then sweep every
//! registered kind for `telnyx-rs-smoke-*` leftovers. Run explicitly with:
//!
//! ```console
//! TELNYX_TEST_API_KEY=… TELNYX_TEST_WRITE=1 \
//!     cargo test -p telnyx --all-features --test live -- --ignored sweeper
//! ```
//!
//! (`require_write` already replays the ledger before every write test; this
//! test adds the full name-prefix sweep across all kinds.)

use crate::harness;
use crate::kinds;

#[tokio::test]
#[ignore = "live API writes; see harness.rs"]
async fn sweep_all_smoke_resources() {
    let Some(ctx) = harness::require_write().await else {
        return;
    };
    let mut recovered = 0usize;
    let mut failures: Vec<String> = Vec::new();
    for kind in kinds::ALL {
        let listed = match (kind.list_smoke_named)(&ctx.client).await {
            Ok(entries) => entries,
            Err(e) if harness::is_unprovisioned(&e) => {
                eprintln!("{}: not provisioned — nothing to sweep", kind.kind);
                continue;
            }
            Err(e) => {
                failures.push(format!("{} list failed: {e:?}", kind.kind));
                continue;
            }
        };
        for (id, name) in listed {
            match (kind.delete)(&ctx.client, &id).await {
                Ok(()) => {
                    eprintln!("[sweeper] deleted {} `{name}` ({id})", kind.kind);
                    recovered += 1;
                }
                Err(e) if harness::is_unprovisioned(&e) => {} // already gone
                Err(e) => failures.push(format!("{} delete {id} failed: {e:?}", kind.kind)),
            }
            harness::interop_delay().await;
        }
        harness::interop_delay().await;
    }
    eprintln!("[sweeper] recovered {recovered} smoke resource(s)");
    assert!(
        failures.is_empty(),
        "sweeper failures:\n{}",
        failures.join("\n")
    );
}
