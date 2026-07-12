# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
(0.x releases may contain breaking changes in minor versions; see README for the
semver policy).

## [Unreleased]

## [0.1.0] - 2026-07-12

### Added

- **Full API parity** (`generated` feature): machine-generated, documented,
  wire-tested coverage for the ~976 operations outside the curated modules —
  all 1,148 spec operations reachable as typed calls. Regenerated from the
  pinned spec via `cargo xtask generate`.
- Core client: bearer auth, lazy `ApiRequest` with `IntoFuture`, per-request
  `timeout`/`max_retries`/`send_raw` overrides, automatic retries with jittered
  exponential backoff honoring `x-ratelimit-reset`, typed `{"errors": […]}`
  parsing with request-id capture, bracket-aware query encoding, and
  numbered + cursor auto-pagination streams.
- Messaging: send (+ long code, short code, number pool, group MMS,
  scheduling), retrieve, cancel scheduled; messaging profile CRUD.
- Voice / Call Control: dial, call status, 27 call commands with automatic
  `command_id` dedupe, `client_state` helpers, conferences (create/join/
  mute/hold/speak/play/record/end + participants), Call Control application
  CRUD.
- Phone Numbers: availability search, number orders, reservations (+ extend),
  owned-number management, voice & messaging settings.
- SIP trunking: credential/FQDN/IP connection CRUD, outbound voice profiles,
  telephony credentials + WebRTC access tokens.
- Webhooks: Ed25519 signature verification (`verify_strict`, tunable replay
  tolerance), typed `Event` dispatch with 22 typed payloads and a lossless
  `Other` fallback.
- Verify (2FA): SMS/call/flashcall/WhatsApp triggers, code checks, verify
  profile CRUD.
- Number Lookup: carrier, caller-name, and portability data.
- Detail records: billed-usage search across every product, with
  `query_pair` pass-through for record-type-specific filters.
- Call queues (monitoring) and per-number voicemail settings.
- Programmable fax: send/list/get/delete/cancel/refresh with typed `fax.*`
  events.
- TeXML application CRUD and media storage (upload-by-URL, metadata,
  binary download).
- 10DLC compliance: brands, campaigns (via campaign builder), and
  number-to-campaign assignments (TCR camelCase surface).
- Hosted-messaging number orders.
- Porting orders (create → update → confirm → cancel/activate) and
  port-out tracking, plus `porting_order.*`/`portout.*` event types.
- Wireless: SIM cards (CRUD + enable/disable) and SIM card groups.
- AI: OpenAI-compatible chat completions and the model catalog.
- 45+ typed webhook payloads (all call/conference/streaming/SIPREC/fax
  events), with lossless raw fallback for everything else.
- `blocking` feature: a synchronous `BlockingClient` facade.
- `telnyx-axum` companion crate: a verified-webhook axum extractor.
- Escape hatch (`Client::request/get/post/patch/put/delete`) reaching every
  Telnyx endpoint with the same middleware.
- Secret masking in error output: decode-failure body snippets and raw error
  bodies redact values whose keys look sensitive (`password`, `token`,
  `api_key`, `private_key`, `certificate`, `credential`, …) — proven against
  production responses that embed live SIP passwords and Firebase keys.
- `xtask` scaffolder: spec pinning (`fetch-spec`/`bump-spec`), tag inventory,
  draft-code generation, fixture extraction, and drift diffing.
