# Contributing to telnyx-rs

Thanks for helping! This repo is a Cargo workspace: the published `telnyx` crate
plus an `xtask` dev tool that implements the **hybrid strategy** — the client
core is hand-written, while resource models are *drafted* from Telnyx's OpenAPI
spec and then curated by hand. Generated output is never committed directly.

## Dev setup

```console
$ git clone <this repo> && cd telnyx-rs
$ cargo xtask fetch-spec      # downloads the pinned OpenAPI spec (gitignored)
$ cargo test -p telnyx --all-features
```

### Live test tiers (optional, need a Telnyx account)

| Tier | Command | Needs | Does |
|---|---|---|---|
| Read-only smoke | `TELNYX_TEST_API_KEY=… cargo test -p telnyx --all-features -- --ignored` | free API key | one cheap read per product module against production |
| Write cycles | add `TELNYX_TEST_WRITE=1` to the above | same key | create→delete cycles on free resources (`telnyx-rs-smoke-*` names) |
| Webhook capture | `cargo run -p telnyx --example capture_webhook` + a tunnel | `TELNYX_PUBLIC_KEY` | verifies + saves a redacted real delivery for promotion into fixtures |

Everything CI checks, you can run locally:

```console
$ cargo fmt --all
$ cargo clippy --workspace --all-targets --all-features -- -D warnings
$ cargo test -p telnyx --all-features
$ RUSTDOCFLAGS="-D warnings" cargo doc -p telnyx --all-features --no-deps
```

## The xtask scaffolder

| Command | Purpose |
|---|---|
| `cargo xtask fetch-spec` | Download the spec at the SHA pinned in `spec/SPEC_SHA` (sha256-verified) |
| `cargo xtask bump-spec --latest` | Re-pin to the newest upstream commit |
| `cargo xtask list-tags` | Inventory of all spec tags + operation counts |
| `cargo xtask scaffold <TAG>` | Emit draft models/params/ops into `scaffold-out/` |
| `cargo xtask fixtures <TAG>` | Extract spec examples into `telnyx/tests/fixtures/` |
| `cargo xtask drift <TAG>` | Diff scaffold output between the pin and a newer commit |
| `cargo xtask conformance [--strict]` | Flag type-shape mismatches between drafts and shipped code (runs in CI; reviewed exceptions live in `spec/conformance-allow.txt` with justifications) |
| `cargo xtask generate` | Regenerate the **generated tier** (`telnyx/src/generated/` + `telnyx/tests/generated_api.rs`): compiling, documented, wire-tested modules for every operation the curated modules don't cover. Committed output; never edit by hand. Curated ops are excluded by the `METHOD /path` lines in their rustdoc — keep those accurate |

The upstream spec syncs multiple times per day — always work from the pinned
SHA, and bump it deliberately (in its own commit, with `drift` reviewed).

## Add-a-resource recipe

1. `cargo xtask fetch-spec` (confirm `spec/SPEC_SHA` is current for your PR).
2. `cargo xtask scaffold <Tag>` and `cargo xtask fixtures <Tag>`.
3. Create or extend `telnyx/src/<area>/`; move curated code in:
   - PascalCase types, snake_case fields, `open_enum!` for string enums;
   - every response field `Option<T>`; params derive `Default` and are
     constructed with `..Default::default()` (document this on the struct);
   - doc comment per operation: summary, `METHOD /path`, and a link to the
     matching page on developers.telnyx.com;
   - convenience constructors for the common case (like `SendMessageParams::sms`).
4. Add the accessor on `Client` behind the right feature flag.
5. Wire pagination (`impl_page_params!` + `list_stream`) for list endpoints.
6. Tests: happy path, error path, and encoding assertions against the fixtures;
   a doc-test on the main entry point.
7. If the resource has webhooks: payload structs in `<area>/events.rs`, arms in
   `EventType`/`EventPayload`, and a fixture-driven parse test.
8. Example if it's a headline feature; README coverage row; conventional-commit
   message (feeds the release-plz changelog).

## Commit style

Conventional commits (`feat:`, `fix:`, `docs:`, `chore:`…) — release-plz builds
the changelog and picks version bumps from them.

## Releasing (maintainers)

Releases are automated by [release-plz](https://release-plz.dev) once the
GitHub repo has a `CARGO_REGISTRY_TOKEN` secret (a crates.io API token):
merging to `main` opens/updates a Release PR (version bump + changelog);
merging the Release PR publishes to crates.io and tags the release. Before
merging a Release PR:

1. `cargo xtask bump-spec --latest`, then `cargo xtask drift <tag>` for each
   shipped tag (`Messages`, `Profiles`, `Call Commands`, `Conference Commands`,
   `Call Control Applications`, `Queue Commands`, `Phone Number Search`,
   `Phone Number Orders`, `Phone Number Reservations`,
   `Phone Number Configurations`, `Credential Connections`,
   `FQDN Connections`, `IP Connections`, `Outbound Voice Profiles`,
   `Credentials`, `Verify`, `Number Lookup`, `Detail Records`,
   `Programmable Fax Commands`, `TeXML Applications`, `Media Storage API`,
   `Brands`, `Campaign`, `Phone Number Campaigns`, `Porting Orders`,
   `Number Portout`, `SIM Cards`, `SIM Card Groups`, `Chat`) — review and
   hand-apply meaningful upstream changes.
2. Run the live smoke suite against a test account:
   `TELNYX_TEST_API_KEY=… cargo test -p telnyx -- --ignored` (or trigger the
   `live smoke` workflow).
3. `cargo package -p telnyx` must pass cleanly. (`cargo package -p
   telnyx-axum` only works once `telnyx` is on crates.io — it depends on the
   published version. release-plz publishes the workspace in dependency
   order automatically.)
