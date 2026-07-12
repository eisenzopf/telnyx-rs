//! telnyx-rs dev tool. Run via `cargo xtask <command>` (alias in `.cargo/config.toml`).
//!
//! The scaffolder implements the hybrid strategy from IMPLEMENTATION_PLAN.md: it emits
//! *draft* Rust code from the pinned Telnyx OpenAPI spec into a gitignored scratch
//! directory. Drafts are curated by hand into `telnyx/src/` — never committed as-is.

mod conformance;
mod drift;
mod fetch;
mod fixtures;
mod generate;
mod naming;
mod render;
mod safety;
mod spec;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const HELP: &str = "\
cargo xtask — telnyx-rs dev tool

USAGE:
    cargo xtask <COMMAND>

COMMANDS:
    fetch-spec
        Download the OpenAPI spec at the SHA pinned in spec/SPEC_SHA into
        spec/spec3.json (gitignored), verifying its sha256.

    bump-spec [--sha <SHA> | --latest]
        Re-pin spec/SPEC_SHA to the given commit (or the latest master commit
        of team-telnyx/openapi) and re-fetch the spec.

    list-tags
        List every spec tag with its operation count.

    scaffold <TAG> [--out <DIR>]
        Emit draft models/params/ops for one tag into <DIR>/<tag_snake>/
        (default: scaffold-out/). Drafts are raw material for curation.

    fixtures <TAG>
        Extract the spec's inline response examples for one tag into
        telnyx/tests/fixtures/<tag_snake>/*.json (committed; feed wiremock).

    drift <TAG> [--against <SHA|latest>]
        Scaffold the tag at the pinned SHA and at another commit, and print a
        unified diff — the maintenance radar for upstream spec churn.

    conformance [--strict]
        Re-scaffold every shipped tag and flag fields whose type shape is
        irreconcilable between the draft and telnyx/src (catches curation
        typos like bool-vs-enum). --strict exits non-zero on findings.
";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result {
    let mut args = pico_args::Arguments::from_env();
    if args.contains(["-h", "--help"]) {
        print!("{HELP}");
        return Ok(());
    }
    let Some(cmd) = args.subcommand()? else {
        print!("{HELP}");
        return Ok(());
    };
    match cmd.as_str() {
        "fetch-spec" => fetch::fetch_spec(),
        "bump-spec" => {
            let sha: Option<String> = args.opt_value_from_str("--sha")?;
            let latest = args.contains("--latest");
            fetch::bump_spec(sha, latest)
        }
        "list-tags" => spec::print_tags(),
        "scaffold" => {
            let out: Option<PathBuf> = args.opt_value_from_str("--out")?;
            let tag: String = args
                .free_from_str()
                .map_err(|_| "scaffold needs a <TAG> argument")?;
            render::scaffold_cmd(&tag, out)
        }
        "fixtures" => {
            let tag: String = args
                .free_from_str()
                .map_err(|_| "fixtures needs a <TAG> argument")?;
            fixtures::extract(&tag)
        }
        "drift" => {
            let against: Option<String> = args.opt_value_from_str("--against")?;
            let tag: String = args
                .free_from_str()
                .map_err(|_| "drift needs a <TAG> argument")?;
            drift::drift(&tag, against.as_deref().unwrap_or("latest"))
        }
        "conformance" => {
            let strict = args.contains("--strict");
            conformance::conformance(strict)
        }
        "generate" => generate::generate(),
        "safety" => {
            let strict = args.contains("--strict");
            let do_seed = args.contains("--seed");
            safety::safety_cmd(strict, do_seed)
        }
        other => {
            eprint!("{HELP}");
            Err(format!("unknown command `{other}`").into())
        }
    }
}

/// The repository root (xtask lives one level below it).
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives one level below the repo root")
        .to_path_buf()
}
