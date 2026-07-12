//! The live-test harness: env-gating ladder, serial execution, crash-safe
//! cleanup (the janitor), spend metering, tolerance, and config validators.
//!
//! Safety is structural: the tier contexts nest (`SpendCtx` contains
//! `WriteCtx` contains `ReadCtx`), env vars are read in exactly one place,
//! and every context holds the process-wide serial lock — so a later tier
//! cannot exist without the earlier ones and live tests can never run
//! concurrently against the account, whatever `--test-threads` says.

use futures_util::FutureExt;
use serde_json::{Value, json};
use std::future::Future;
use std::io::Write as _;
use std::panic::AssertUnwindSafe;
use std::path::PathBuf;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use crate::kinds::KindSpec;

// ---------------------------------------------------------------------------
// Naming
// ---------------------------------------------------------------------------

/// Every resource a live test creates carries this prefix — it is the
/// contract that makes sweeping safe. (Duplicated in `examples/common/mod.rs`;
/// keep in sync.)
pub const SMOKE_PREFIX: &str = "telnyx-rs-smoke-";

pub fn smoke_name(kind: &str) -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{SMOKE_PREFIX}{kind}-{nanos}")
}

// ---------------------------------------------------------------------------
// Serialization + courtesy pacing
// ---------------------------------------------------------------------------

static LIVE_SERIAL: LazyLock<tokio::sync::Mutex<()>> =
    LazyLock::new(|| tokio::sync::Mutex::new(()));
pub type SerialGuard = tokio::sync::MutexGuard<'static, ()>;

/// Courtesy delay between consecutive live calls in sweeps/replays — trial
/// accounts have tight per-product rate buckets. Tune with
/// `TELNYX_TEST_INTEROP_DELAY_MS` (default 250).
pub async fn interop_delay() {
    let ms = std::env::var("TELNYX_TEST_INTEROP_DELAY_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(250);
    tokio::time::sleep(Duration::from_millis(ms)).await;
}

// ---------------------------------------------------------------------------
// Gates
// ---------------------------------------------------------------------------

/// The three ladder variables, parsed from a pluggable lookup so the matrix
/// is unit-testable without mutating process env.
pub struct Gates {
    pub key: Option<String>,
    pub write: bool,
    pub spend_cents: Option<u32>,
}

impl Gates {
    pub fn from_env() -> Self {
        Self::from_lookup(|k| std::env::var(k).ok())
    }

    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Self {
        Self {
            key: get("TELNYX_TEST_API_KEY").filter(|k| !k.is_empty()),
            write: get("TELNYX_TEST_WRITE").as_deref() == Some("1"),
            spend_cents: get("TELNYX_TEST_SPEND_CENTS").and_then(|v| v.parse().ok()),
        }
    }
}

/// S0: a live client + the serial lock.
pub struct ReadCtx {
    pub client: telnyx::Client,
    _serial: SerialGuard,
}

/// S1: read tier + the janitor.
pub struct WriteCtx {
    pub read: ReadCtx,
    pub janitor: Janitor,
}

impl std::ops::Deref for WriteCtx {
    type Target = ReadCtx;
    fn deref(&self) -> &ReadCtx {
        &self.read
    }
}

/// S2: write tier + the spend meter's target — the ONLY destination billable
/// tests may use is `own_number` (the account's verified number).
pub struct SpendCtx {
    pub write: WriteCtx,
    pub own_number: String,
}

impl std::ops::Deref for SpendCtx {
    type Target = WriteCtx;
    fn deref(&self) -> &WriteCtx {
        &self.write
    }
}

pub async fn require_read() -> Option<ReadCtx> {
    let gates = Gates::from_env();
    let Some(key) = gates.key else {
        eprintln!("skipping: TELNYX_TEST_API_KEY is not set");
        return None;
    };
    if !key.starts_with("KEY") {
        eprintln!("warning: TELNYX_TEST_API_KEY does not start with `KEY` — wrong secret pasted?");
    }
    let serial = LIVE_SERIAL.lock().await;
    Some(ReadCtx {
        client: telnyx::Client::new(key),
        _serial: serial,
    })
}

pub async fn require_write() -> Option<WriteCtx> {
    let gates = Gates::from_env();
    if !gates.write {
        if gates.spend_cents.is_some() {
            eprintln!(
                "skipping: TELNYX_TEST_SPEND_CENTS is set but TELNYX_TEST_WRITE=1 is not — \
                 the ladder is additive (read → write → spend)"
            );
        } else {
            eprintln!("skipping: TELNYX_TEST_WRITE=1 not set (write tier is opt-in)");
        }
        return None;
    }
    let read = require_read().await?;
    let janitor = Janitor::open();
    janitor.replay(&read.client).await;
    Some(WriteCtx { read, janitor })
}

pub async fn require_spend() -> Option<SpendCtx> {
    let gates = Gates::from_env();
    let Some(cap) = gates.spend_cents else {
        eprintln!("skipping: TELNYX_TEST_SPEND_CENTS not set (spend tier is opt-in)");
        return None;
    };
    let write = require_write().await?; // also refuses spend-without-write
    METER.init(cap);
    let own_number = match resolve_verified_number(&write.read.client).await {
        Some(n) => n,
        None => {
            eprintln!(
                "skipping: the account has no verified number — verify one first \
                 (portal → Verified Numbers, or POST /verified_numbers)"
            );
            return None;
        }
    };
    Some(SpendCtx { write, own_number })
}

async fn resolve_verified_number(client: &telnyx::Client) -> Option<String> {
    let page: Value = client
        .get::<Value>("/verified_numbers")
        .await
        .map_err(|e| eprintln!("could not list verified numbers: {e}"))
        .ok()?;
    page["data"]
        .as_array()?
        .first()?
        .get("phone_number")?
        .as_str()
        .map(str::to_string)
}

// ---------------------------------------------------------------------------
// Spend meter (S2)
// ---------------------------------------------------------------------------

/// Static cost estimates in whole cents, rounded UP. A billable test that
/// isn't in this table must not exist (unit-tested below).
pub const COSTS: &[(&str, u32)] = &[
    ("verify.sms", 5),
    ("lookup.carrier", 2),
    ("ai.completion", 1),
];

pub fn cost_of(what: &str) -> u32 {
    COSTS
        .iter()
        .find(|(k, _)| *k == what)
        .map(|(_, c)| *c)
        .unwrap_or_else(|| panic!("`{what}` has no entry in harness::COSTS — add one"))
}

pub struct SpendMeter {
    cap: AtomicU32,
    spent: AtomicU32,
}

static METER: SpendMeter = SpendMeter {
    cap: AtomicU32::new(0),
    spent: AtomicU32::new(0),
};

impl SpendMeter {
    fn init(&self, cap: u32) {
        self.cap.store(cap, Ordering::SeqCst);
    }

    /// Reserve `what`'s estimated cost BEFORE the API call. `false` means the
    /// cap would be exceeded — the caller must skip, not proceed.
    pub fn try_charge(&self, what: &str) -> bool {
        let cents = cost_of(what);
        let cap = self.cap.load(Ordering::SeqCst);
        loop {
            let spent = self.spent.load(Ordering::SeqCst);
            if spent + cents > cap {
                eprintln!("[spend] cap {cap}¢: spent {spent}¢, `{what}` needs {cents}¢ — skipping");
                return false;
            }
            if self
                .spent
                .compare_exchange(spent, spent + cents, Ordering::SeqCst, Ordering::SeqCst)
                .is_ok()
            {
                eprintln!(
                    "[spend] charged {cents}¢ for `{what}` ({}¢ of {cap}¢ used)",
                    spent + cents
                );
                return true;
            }
        }
    }

    pub fn report(&self) {
        eprintln!(
            "[spend] total {}¢ of {}¢ cap",
            self.spent.load(Ordering::SeqCst),
            self.cap.load(Ordering::SeqCst)
        );
    }
}

pub fn meter() -> &'static SpendMeter {
    &METER
}

// ---------------------------------------------------------------------------
// Tolerance
// ---------------------------------------------------------------------------

/// Statuses that mean the account can't reach this operation: product not
/// provisioned, or feature tier-gated (Telnyx 403 code 10038 "Feature not
/// permitted" — observed flipping ON for billed lookups between two trial
/// runs a day apart, so this can change server-side without an SDK change).
/// Deliberately narrow: `Error::Decode` is a different variant and can never
/// be swallowed here — catching production drift is this suite's job.
pub fn is_unprovisioned(e: &telnyx::Error) -> bool {
    matches!(e, telnyx::Error::Api(api) if matches!(api.status.as_u16(), 401 | 403 | 404))
}

/// Unwrap a live response, tolerating only what the account can't reach.
pub fn ok_or_unprovisioned<T>(what: &str, result: Result<T, telnyx::Error>) -> Option<T> {
    match result {
        Ok(v) => Some(v),
        Err(e) if is_unprovisioned(&e) => {
            eprintln!("{what}: not available on this account ({e}) — skipping");
            None
        }
        Err(other) => panic!("{what}: {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// Validators (the placeholder-URL lesson)
// ---------------------------------------------------------------------------

pub fn validate_url(s: &str) -> Result<(), String> {
    if s.contains('<') || s.contains('>') || s.contains(char::is_whitespace) {
        return Err(format!("`{s}` contains placeholder text or whitespace"));
    }
    if !s.starts_with("http://") && !s.starts_with("https://") {
        return Err(format!("`{s}` is not an http(s) URL"));
    }
    Ok(())
}

pub fn validate_e164(s: &str) -> Result<(), String> {
    let ok = s.starts_with('+')
        && s.len() >= 8
        && s.len() <= 16
        && s[1..].chars().all(|c| c.is_ascii_digit())
        && s.as_bytes()[1] != b'0';
    if ok {
        Ok(())
    } else {
        Err(format!("`{s}` is not E.164 (+15551234567 form)"))
    }
}

// ---------------------------------------------------------------------------
// The janitor: intent ledger + replay + cycle combinator
// ---------------------------------------------------------------------------

fn ledger_path() -> PathBuf {
    // telnyx/../target/telnyx-live/janitor.jsonl
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target/telnyx-live/janitor.jsonl")
}

pub struct Janitor {
    path: PathBuf,
    lock: std::sync::Mutex<()>,
}

impl Janitor {
    pub fn open() -> Self {
        Self::open_at(ledger_path())
    }

    pub fn open_at(path: PathBuf) -> Self {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        Self {
            path,
            lock: std::sync::Mutex::new(()),
        }
    }

    fn append(&self, event: Value) {
        let _guard = self.lock.lock().unwrap();
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(&self.path)
        {
            let _ = writeln!(file, "{event}");
        }
    }

    pub fn intend(&self, kind: &str, name: &str) {
        self.append(json!({"event": "intend", "kind": kind, "name": name}));
    }

    pub fn created(&self, kind: &str, name: &str, id: &str) {
        self.append(json!({"event": "created", "kind": kind, "name": name, "id": id}));
    }

    pub fn deleted(&self, kind: &str, name: &str) {
        self.append(json!({"event": "deleted", "kind": kind, "name": name}));
    }

    /// Open entries (intend/created without a matching deleted), oldest first:
    /// `(kind, name, Option<id>)`.
    pub fn open_entries(&self) -> Vec<(String, String, Option<String>)> {
        let _guard = self.lock.lock().unwrap();
        let Ok(text) = std::fs::read_to_string(&self.path) else {
            return Vec::new();
        };
        let mut open: Vec<(String, String, Option<String>)> = Vec::new();
        for line in text.lines() {
            let Ok(v) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            let (kind, name) = match (v["kind"].as_str(), v["name"].as_str()) {
                (Some(k), Some(n)) => (k.to_string(), n.to_string()),
                _ => continue,
            };
            match v["event"].as_str() {
                Some("intend") => open.push((kind, name, None)),
                Some("created") => {
                    let id = v["id"].as_str().map(str::to_string);
                    match open.iter_mut().find(|(k, n, _)| *k == kind && *n == name) {
                        Some(entry) => entry.2 = id,
                        None => open.push((kind, name, id)),
                    }
                }
                Some("deleted") => open.retain(|(k, n, _)| !(*k == kind && *n == name)),
                _ => {}
            }
        }
        open
    }

    /// Delete every open entry (by id when known, by smoke-name match
    /// otherwise) and compact the ledger to whatever still failed.
    pub async fn replay(&self, client: &telnyx::Client) {
        let open = self.open_entries();
        if open.is_empty() {
            return;
        }
        eprintln!("[janitor] replaying {} open ledger entr(ies)", open.len());
        let mut still_open: Vec<(String, String, Option<String>)> = Vec::new();
        for (kind_name, name, id) in open {
            let Some(kind) = crate::kinds::by_name(&kind_name) else {
                eprintln!("[janitor] unknown kind `{kind_name}` — keeping entry");
                still_open.push((kind_name, name, id));
                continue;
            };
            let ok = match &id {
                Some(id) => delete_tolerant(client, kind, id).await,
                None => match (kind.list_smoke_named)(client).await {
                    Ok(entries) => {
                        let mut all_ok = true;
                        for (found_id, found_name) in entries {
                            if found_name == name {
                                all_ok &= delete_tolerant(client, kind, &found_id).await;
                            }
                        }
                        all_ok
                    }
                    Err(e) => {
                        eprintln!("[janitor] list {kind_name} failed: {e}");
                        is_unprovisioned(&e) // unprovisioned ⇒ nothing to clean
                    }
                },
            };
            if ok {
                eprintln!("[janitor] recovered orphan {kind_name} `{name}`");
            } else {
                still_open.push((kind_name, name, id));
            }
            interop_delay().await;
        }
        self.compact(&still_open);
    }

    fn compact(&self, still_open: &[(String, String, Option<String>)]) {
        let _guard = self.lock.lock().unwrap();
        let mut out = String::new();
        for (kind, name, id) in still_open {
            let event = match id {
                Some(id) => json!({"event": "created", "kind": kind, "name": name, "id": id}),
                None => json!({"event": "intend", "kind": kind, "name": name}),
            };
            out.push_str(&event.to_string());
            out.push('\n');
        }
        let tmp = self.path.with_extension("tmp");
        if std::fs::write(&tmp, out).is_ok() {
            let _ = std::fs::rename(&tmp, &self.path);
        }
    }
}

async fn delete_tolerant(client: &telnyx::Client, kind: &KindSpec, id: &str) -> bool {
    match (kind.delete)(client, id).await {
        Ok(()) => true,
        Err(e) if is_unprovisioned(&e) => true, // 404 = already gone
        Err(e) => {
            eprintln!("[janitor] delete {} {id} failed: {e}", kind.kind);
            false
        }
    }
}

/// Attempts per delete before the ledger keeps the entry for replay.
pub const DELETE_ATTEMPTS: u32 = 4;
/// Spacing production call sites pass to [`delete_with_retries`]; unit tests
/// pass `Duration::ZERO`.
pub const DELETE_RETRY_SPACING: Duration = Duration::from_secs(1);

/// Run a delete until it succeeds, the resource is already gone (404), or
/// [`DELETE_ATTEMPTS`] spaced tries are exhausted, printing every failure.
/// Deleting a resource moments after creating it can hit read-after-write
/// lag or a transient 429/5xx (a production run lost
/// `DELETE /telephony_credentials/{id}` this way seconds after the create).
/// A final `Err` must leave the caller's ledger entry open for replay.
pub async fn delete_with_retries<F, Fut>(
    what: &str,
    spacing: Duration,
    mut attempt: F,
) -> Result<(), telnyx::Error>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<(), telnyx::Error>>,
{
    let mut last = None;
    for try_no in 1..=DELETE_ATTEMPTS {
        match attempt().await {
            Ok(()) => return Ok(()),
            // Already gone — including the delete-landed-but-response-failed
            // case, where the retry observes the 404.
            Err(telnyx::Error::Api(api)) if api.status.as_u16() == 404 => return Ok(()),
            Err(e) => {
                eprintln!("[delete] {what}: attempt {try_no}/{DELETE_ATTEMPTS} failed: {e}");
                last = Some(e);
            }
        }
        if try_no < DELETE_ATTEMPTS {
            tokio::time::sleep(spacing).await;
        }
    }
    Err(last.expect("DELETE_ATTEMPTS is at least 1"))
}

/// Outcome of a write cycle.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Ok,
    Unprovisioned,
}

impl WriteCtx {
    /// The S1 create→mutate→delete combinator with every cleanup guarantee
    /// this project has needed in production:
    ///
    /// 1. the ledger records intent BEFORE the create request (a create whose
    ///    response fails to parse still leaves a recoverable trace);
    /// 2. a panic inside `mutate` is caught, the delete still runs, then the
    ///    panic resumes;
    /// 3. deletion happens BEFORE `mutate`'s checks are asserted, so a failed
    ///    expectation can't orphan the resource;
    /// 4. the delete itself retries transients ([`delete_with_retries`]) and
    ///    treats 404 as already gone.
    pub async fn cycle<T, CF, MF>(
        &self,
        kind: &'static KindSpec,
        create: impl FnOnce(telnyx::Client, String) -> CF,
        extract_id: impl FnOnce(&T) -> Option<String>,
        mutate: impl FnOnce(telnyx::Client, String) -> MF,
    ) -> Outcome
    where
        CF: Future<Output = Result<T, telnyx::Error>>,
        MF: Future<Output = Vec<(&'static str, bool)>>,
    {
        let name = smoke_name(kind.kind);
        self.janitor.intend(kind.kind, &name);

        let created = match create(self.client.clone(), name.clone()).await {
            Ok(t) => t,
            Err(e) if is_unprovisioned(&e) => {
                eprintln!("{}: not provisioned — skipping cycle", kind.kind);
                self.janitor.deleted(kind.kind, &name); // nothing was created
                return Outcome::Unprovisioned;
            }
            Err(e) => {
                // Includes Decode: the resource MAY exist server-side without
                // us knowing its id — the intent stays ledgered; replay will
                // sweep it by name on the next run.
                panic!(
                    "{} create failed: {e:?} (intent ledgered; the janitor will sweep `{name}` by name)",
                    kind.kind
                );
            }
        };

        let id = extract_id(&created);
        if let Some(id) = &id {
            self.janitor.created(kind.kind, &name, id);
        }

        // Crash drill: prove the replay path against production on demand.
        if std::env::var("TELNYX_TEST_CRASH_AFTER_CREATE").as_deref() == Ok(kind.kind) {
            eprintln!(
                "[drill] aborting after create of `{name}` — rerun to watch the janitor recover it"
            );
            std::process::abort();
        }

        let (mutate_result, delete_err) = match &id {
            Some(id) => {
                let mutate_result = AssertUnwindSafe(mutate(self.client.clone(), id.clone()))
                    .catch_unwind()
                    .await;
                // Delete BEFORE asserting anything — with retries, so a
                // transient right after create can't orphan or flake.
                let delete_err = delete_with_retries(kind.kind, DELETE_RETRY_SPACING, || {
                    (kind.delete)(&self.client, id)
                })
                .await
                .err();
                if delete_err.is_none() {
                    self.janitor.deleted(kind.kind, &name);
                }
                (mutate_result, delete_err)
            }
            None => (Ok(Vec::new()), None),
        };

        match mutate_result {
            Err(panic) => std::panic::resume_unwind(panic),
            Ok(checks) => {
                let failed: Vec<&&str> = checks
                    .iter()
                    .filter(|(_, ok)| !ok)
                    .map(|(label, _)| label)
                    .collect();
                assert!(
                    failed.is_empty(),
                    "{} cycle checks failed: {failed:?}",
                    kind.kind
                );
            }
        }
        if let Some(e) = delete_err {
            panic!(
                "{} delete failed: {e:?} (entry stays ledgered for replay)",
                kind.kind
            );
        }
        assert!(
            id.is_some(),
            "{}: created resource exposed no id (intent stays ledgered)",
            kind.kind
        );
        Outcome::Ok
    }
}

// ---------------------------------------------------------------------------
// Offline unit tests for the harness itself (run in the plain suite).
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn gates(vars: &[(&str, &str)]) -> Gates {
        Gates::from_lookup(|k| {
            vars.iter()
                .find(|(name, _)| *name == k)
                .map(|(_, v)| v.to_string())
        })
    }

    #[test]
    fn gate_matrix() {
        let none = gates(&[]);
        assert!(none.key.is_none() && !none.write && none.spend_cents.is_none());

        let read = gates(&[("TELNYX_TEST_API_KEY", "KEYx")]);
        assert!(read.key.is_some() && !read.write);

        let write = gates(&[("TELNYX_TEST_API_KEY", "KEYx"), ("TELNYX_TEST_WRITE", "1")]);
        assert!(write.write);

        // write must be exactly "1"
        let not_write = gates(&[
            ("TELNYX_TEST_API_KEY", "KEYx"),
            ("TELNYX_TEST_WRITE", "true"),
        ]);
        assert!(!not_write.write);

        let spend = gates(&[
            ("TELNYX_TEST_API_KEY", "KEYx"),
            ("TELNYX_TEST_WRITE", "1"),
            ("TELNYX_TEST_SPEND_CENTS", "25"),
        ]);
        assert_eq!(spend.spend_cents, Some(25));

        // spend without write parses but require_write refuses at runtime;
        // the gate struct itself must still expose the mismatch.
        let mismatch = gates(&[
            ("TELNYX_TEST_API_KEY", "KEYx"),
            ("TELNYX_TEST_SPEND_CENTS", "25"),
        ]);
        assert!(mismatch.spend_cents.is_some() && !mismatch.write);

        let empty_key = gates(&[("TELNYX_TEST_API_KEY", "")]);
        assert!(empty_key.key.is_none());
    }

    fn decode_error() -> telnyx::Error {
        telnyx::Error::Decode {
            status: http::StatusCode::OK,
            request_id: None,
            body_snippet: "x".into(),
            source: serde_json::from_str::<i32>("x").unwrap_err(),
        }
    }

    #[test]
    fn tolerance_never_swallows_decode() {
        let decode = decode_error();
        assert!(!is_unprovisioned(&decode));
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            ok_or_unprovisioned("t", Err::<(), _>(decode))
        }));
        assert!(
            caught.is_err(),
            "Decode must panic through the tolerance helper"
        );
    }

    #[tokio::test]
    async fn delete_retries_transients_then_succeeds() {
        let calls = AtomicU32::new(0);
        let result = delete_with_retries("t", Duration::ZERO, || {
            let n = calls.fetch_add(1, Ordering::SeqCst) + 1;
            async move { if n < 3 { Err(decode_error()) } else { Ok(()) } }
        })
        .await;
        assert!(result.is_ok());
        assert_eq!(calls.load(Ordering::SeqCst), 3);
    }

    #[tokio::test]
    async fn delete_retries_exhaust_and_surface_the_error() {
        let calls = AtomicU32::new(0);
        let result = delete_with_retries("t", Duration::ZERO, || {
            calls.fetch_add(1, Ordering::SeqCst);
            async { Err(decode_error()) }
        })
        .await;
        assert!(matches!(result, Err(telnyx::Error::Decode { .. })));
        assert_eq!(calls.load(Ordering::SeqCst), DELETE_ATTEMPTS);
    }

    #[test]
    fn ledger_fold_and_compaction_round_trip() {
        let dir = std::env::temp_dir().join(format!("telnyx-janitor-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let janitor = Janitor::open_at(dir.join("ledger.jsonl"));

        janitor.intend("messaging_profile", "telnyx-rs-smoke-a");
        janitor.created("messaging_profile", "telnyx-rs-smoke-a", "id_a");
        janitor.intend("billing_group", "telnyx-rs-smoke-b"); // id never learned
        janitor.intend("address", "telnyx-rs-smoke-c");
        janitor.created("address", "telnyx-rs-smoke-c", "id_c");
        janitor.deleted("address", "telnyx-rs-smoke-c");

        let open = janitor.open_entries();
        assert_eq!(open.len(), 2);
        assert_eq!(
            open[0],
            (
                "messaging_profile".into(),
                "telnyx-rs-smoke-a".into(),
                Some("id_a".into())
            )
        );
        assert_eq!(
            open[1],
            ("billing_group".into(), "telnyx-rs-smoke-b".into(), None)
        );

        // Compaction preserves exactly the open set.
        janitor.compact(&open);
        assert_eq!(janitor.open_entries(), open);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn spend_meter_refuses_over_cap() {
        let meter = SpendMeter {
            cap: AtomicU32::new(6),
            spent: AtomicU32::new(0),
        };
        assert!(meter.try_charge("verify.sms")); // 5 of 6
        assert!(!meter.try_charge("lookup.carrier")); // 5 + 2 > 6
        assert!(meter.try_charge("ai.completion")); // 6 of 6
        assert!(!meter.try_charge("ai.completion"));
    }

    #[test]
    fn validators_reject_placeholders_and_garbage() {
        assert!(validate_url("https://example.com/hook").is_ok());
        assert!(validate_url("https://<your-subdomain>.trycloudflare.com").is_err());
        assert!(validate_url("ftp://example.com").is_err());
        assert!(validate_e164("+14152143669").is_ok());
        assert!(validate_e164("14152143669").is_err());
        assert!(validate_e164("+0123").is_err());
        assert!(validate_e164("+1415CALLME").is_err());
    }
}
