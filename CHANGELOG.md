# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
(0.x releases may contain breaking changes in minor versions; see README for the
semver policy).

## [Unreleased]

### Added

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
- Escape hatch (`Client::request/get/post/patch/put/delete`) reaching every
  Telnyx endpoint with the same middleware.
- `xtask` scaffolder: spec pinning (`fetch-spec`/`bump-spec`), tag inventory,
  draft-code generation, fixture extraction, and drift diffing.
