# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0](https://github.com/eisenzopf/telnyx-rs/releases/tag/telnyx-v0.1.0) - 2026-07-12

### Added

- safety-classified live-testing architecture
- full API parity — generated tier covering all remaining operations
- full-module live smoke, opt-in write cycles, webhook capture, conformance lint
- blocking facade + telnyx-axum webhook extractor crate
- 10DLC compliance, hosted numbers, porting, wireless, AI inference
- Fax, TeXML applications, media storage, complete typed event coverage
- Verify 2FA, Number Lookup, Detail Records, Queues, Voicemail
- SIP trunking — connections, outbound voice profiles, telephony credentials
- Call Control — dial, 27 commands, conferences, applications, typed events
- phone numbers — search, orders, reservations, number management
- messaging + Ed25519 webhook verification with typed events
- core client — transport, retries, typed errors, pagination
- repo bootstrap — workspace, CI, licenses, spec pinning, xtask scaffolder

### Fixed

- retry live deletes, tolerate account-tier gates in billables
- live-test findings from the first production run of the new harness
- accept Telnyx's naive datetimes on every timestamp field
- verify-profile creation requires a channel configuration
- /ai/models sends created as a naive ISO string; enrich the model catalog
- simultaneous_ringing is a string enum, not a bool; mask secrets in error snippets

### Other

- fill in the GitHub owner and enable README badges for release
- write cycles sweep their own leftovers and assert after delete
- coverage tables, changelog, and drift list for the full backlog
- final README, changelog, release process; live smoke suite; package licenses
