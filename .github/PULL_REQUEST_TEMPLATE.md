<!-- Thanks for contributing! -->

## What does this PR do?

## Checklist

- [ ] `cargo fmt --all` and `cargo clippy --workspace --all-targets --all-features` are clean
- [ ] Tests added/updated (wiremock for API behavior; fixtures under `telnyx/tests/fixtures/`)
- [ ] Public items documented; doc-tests compile
- [ ] Conventional-commit style title (feeds the changelog)

**If this PR adds a new API resource**, follow the add-a-resource recipe in
[CONTRIBUTING.md](../CONTRIBUTING.md): scaffolded from the pinned spec (`spec/SPEC_SHA`),
curated naming, all-`Option` response models, `open_enum!` for string enums,
pagination wired, happy-path + error-path + encoding tests, docs with `METHOD /path`.
