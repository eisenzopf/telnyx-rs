//! Typed payloads for `call.*`, `conference.*` webhook events (dispatched by
//! [`crate::webhooks::EventPayload`]).
//!
//! Every payload carries the leg's `call_control_id` (feed it to
//! [`Calls::control`](super::Calls::control) to issue commands) plus your
//! `client_state` (see [`client_state`](super::client_state)).

use super::models::CustomSipHeader;
use crate::open_enum;

open_enum! {
    /// Direction of a call leg.
    pub enum CallDirection {
        /// Someone called you.
        Incoming => "incoming",
        /// You dialed out.
        Outgoing => "outgoing",
    }
}

/// `call.initiated` — an incoming call arrived, or your dialed leg was created.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CallInitiated {
    /// Handle for issuing commands against this leg.
    pub call_control_id: Option<String>,
    /// Identifies this leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session (shared by bridged legs).
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// Caller, E.164 or SIP URI.
    pub from: Option<String>,
    /// Callee, E.164 or SIP URI.
    pub to: Option<String>,
    /// `incoming` or `outgoing`.
    pub direction: Option<CallDirection>,
    /// Leg state (e.g. `parked`, `bridging`).
    pub state: Option<String>,
    /// Caller id name, when available.
    pub caller_id_name: Option<String>,
    /// Custom headers received with the INVITE.
    pub custom_headers: Option<Vec<CustomSipHeader>>,
    /// SIP headers received (e.g. `User-to-User`).
    pub sip_headers: Option<Vec<CustomSipHeader>>,
    /// SHAKEN/STIR attestation of the caller (`A`/`B`/`C`).
    pub shaken_stir_attestation: Option<String>,
    /// Whether SHAKEN/STIR validation passed.
    pub shaken_stir_validated: Option<bool>,
    /// Result of inbound call screening, when enabled.
    pub call_screening_result: Option<String>,
    /// Codecs offered by the far end.
    pub offered_codecs: Option<String>,
    /// Codecs configured on the connection.
    pub connection_codecs: Option<String>,
    /// Tags on the number that received the call.
    pub tags: Option<Vec<String>>,
    /// When the leg started (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub start_time: Option<chrono::DateTime<chrono::Utc>>,
}

/// `call.answered` — the call was answered.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CallAnswered {
    /// Handle for issuing commands against this leg.
    pub call_control_id: Option<String>,
    /// Identifies this leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// Caller.
    pub from: Option<String>,
    /// Callee.
    pub to: Option<String>,
    /// Leg state (`answered`).
    pub state: Option<String>,
    /// Custom headers received with the answer.
    pub custom_headers: Option<Vec<CustomSipHeader>>,
    /// SIP headers received.
    pub sip_headers: Option<Vec<CustomSipHeader>>,
    /// Tags on the number.
    pub tags: Option<Vec<String>>,
    /// When the leg started (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub start_time: Option<chrono::DateTime<chrono::Utc>>,
}

/// `call.hangup` — the call ended.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CallHangup {
    /// Handle of the ended leg.
    pub call_control_id: Option<String>,
    /// Identifies this leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// Caller.
    pub from: Option<String>,
    /// Callee.
    pub to: Option<String>,
    /// Leg state (`hangup`).
    pub state: Option<String>,
    /// Why the call ended (`normal_clearing`, `busy`, `call_rejected`, …).
    pub hangup_cause: Option<String>,
    /// Which side ended it: `caller`, `callee`, or `unknown`.
    pub hangup_source: Option<String>,
    /// The SIP response that ended the call (e.g. `486`).
    pub sip_hangup_cause: Option<String>,
    /// MOS and jitter statistics, when available.
    pub call_quality_stats: Option<serde_json::Value>,
    /// Custom headers.
    pub custom_headers: Option<Vec<CustomSipHeader>>,
    /// SIP headers.
    pub sip_headers: Option<Vec<CustomSipHeader>>,
    /// Tags on the number.
    pub tags: Option<Vec<String>>,
    /// When the leg started (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub start_time: Option<chrono::DateTime<chrono::Utc>>,
}

/// `call.bridged` — this leg was bridged.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CallBridged {
    /// Handle of the bridged leg.
    pub call_control_id: Option<String>,
    /// Identifies this leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// Caller.
    pub from: Option<String>,
    /// Callee.
    pub to: Option<String>,
}

/// `call.dtmf.received` — a DTMF digit arrived.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CallDtmfReceived {
    /// Handle of the leg.
    pub call_control_id: Option<String>,
    /// Identifies this leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// The digit that was pressed.
    pub digit: Option<String>,
    /// Caller.
    pub from: Option<String>,
    /// Callee.
    pub to: Option<String>,
}

/// `call.gather.ended` — digit collection finished.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CallGatherEnded {
    /// Handle of the leg.
    pub call_control_id: Option<String>,
    /// Identifies this leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// The digits collected.
    pub digits: Option<String>,
    /// Why the gather ended: `valid`, `invalid`, `call_hangup`,
    /// `timeout`, `cancelled`, `cancelled_amd`.
    pub status: Option<String>,
    /// Caller.
    pub from: Option<String>,
    /// Callee.
    pub to: Option<String>,
}

/// `call.speak.started` — TTS playback began.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CallSpeakStarted {
    /// Handle of the leg.
    pub call_control_id: Option<String>,
    /// Identifies this leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
}

/// `call.speak.ended` — TTS playback finished.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CallSpeakEnded {
    /// Handle of the leg.
    pub call_control_id: Option<String>,
    /// Identifies this leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// `completed`, `call_hangup`, or `cancelled`.
    pub status: Option<String>,
}

/// `call.playback.started` — audio playback began.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CallPlaybackStarted {
    /// Handle of the leg.
    pub call_control_id: Option<String>,
    /// Identifies this leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// URL of the audio being played.
    pub media_url: Option<String>,
    /// Stored media name being played.
    pub media_name: Option<String>,
    /// Whether it overlays the call audio.
    pub overlay: Option<bool>,
}

/// `call.playback.ended` — audio playback finished.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CallPlaybackEnded {
    /// Handle of the leg.
    pub call_control_id: Option<String>,
    /// Identifies this leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// URL of the audio that played.
    pub media_url: Option<String>,
    /// Stored media name that played.
    pub media_name: Option<String>,
    /// Whether it overlaid the call audio.
    pub overlay: Option<bool>,
    /// `completed`, `call_hangup`, `cancelled`, `failed`, …
    pub status: Option<String>,
    /// Extra detail when playback failed.
    pub status_detail: Option<String>,
}

/// `call.recording.saved` — a recording is ready to download.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CallRecordingSaved {
    /// Identifies the recorded leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// `single` or `dual`.
    pub channels: Option<String>,
    /// Short-lived download URLs (`wav`/`mp3` keys).
    pub recording_urls: Option<serde_json::Value>,
    /// Public download URLs, when configured.
    pub public_recording_urls: Option<serde_json::Value>,
    /// When recording started (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub recording_started_at: Option<chrono::DateTime<chrono::Utc>>,
    /// When recording ended (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub recording_ended_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// `call.machine.detection.ended` / `call.machine.premium.detection.ended` —
/// answering-machine detection finished.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CallMachineDetectionEnded {
    /// Handle of the leg.
    pub call_control_id: Option<String>,
    /// Identifies this leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// `human`, `machine`, `not_sure` (premium adds
    /// `human_residence`, `human_business`, `fax_detected`, …).
    pub result: Option<String>,
    /// Caller.
    pub from: Option<String>,
    /// Callee.
    pub to: Option<String>,
}

/// `call.enqueued` — the call joined a queue.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CallEnqueued {
    /// Handle of the leg.
    pub call_control_id: Option<String>,
    /// Identifies this leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// The queue name.
    pub queue: Option<String>,
    /// Position in the queue (1-based).
    pub current_position: Option<i64>,
    /// Average wait in this queue, seconds.
    pub queue_avg_wait_time_secs: Option<i64>,
}

/// `call.dequeued` — the call left a queue.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CallDequeued {
    /// Handle of the leg.
    pub call_control_id: Option<String>,
    /// Identifies this leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// The queue name.
    pub queue: Option<String>,
    /// Position the call had.
    pub queue_position: Option<i64>,
    /// Why it left (`bridged`, `leave`, `hangup`, `timeout`, …).
    pub reason: Option<String>,
    /// How long it waited, seconds.
    pub wait_time_secs: Option<i64>,
}

/// Shared shape of `conference.created`, `conference.ended`, and
/// `conference.participant.{joined,left}` payloads.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct ConferenceEvent {
    /// The conference id.
    pub conference_id: Option<String>,
    /// The leg the event refers to (creator/participant).
    pub call_control_id: Option<String>,
    /// Identifies that leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application involved.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// When it happened (RFC 3339; `created`/`ended` events).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub occurred_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Why the conference ended (`ended` events).
    pub reason: Option<String>,
}

/// Generic call-event payload: the shared core fields, used by events whose
/// payload carries nothing product-specific (`call.hold`, `call.unhold`, …).
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CallEventBase {
    /// Handle of the leg.
    pub call_control_id: Option<String>,
    /// Identifies this leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// Caller, when present.
    pub from: Option<String>,
    /// Callee, when present.
    pub to: Option<String>,
}

/// `call.cost` — billing information for a leg (when enabled on the
/// application).
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CallCost {
    /// Handle of the leg.
    pub call_control_id: Option<String>,
    /// Identifies this leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// Billing group of the call.
    pub billing_group_id: Option<String>,
    /// Seconds billed.
    pub billed_duration_secs: Option<i64>,
    /// Total cost (decimal string).
    pub total_cost: Option<String>,
    /// Per-component cost breakdown.
    pub cost_parts: Option<serde_json::Value>,
    /// Cost record status.
    pub status: Option<String>,
}

/// `call.fork.started` / `call.fork.stopped` — media forking state.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CallForkEvent {
    /// Handle of the leg.
    pub call_control_id: Option<String>,
    /// Identifies this leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// `raw` or `decrypted`.
    pub stream_type: Option<String>,
}

/// `call.refer.{started,completed,failed}` — SIP REFER progress.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CallReferEvent {
    /// Handle of the leg.
    pub call_control_id: Option<String>,
    /// Identifies this leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// Caller.
    pub from: Option<String>,
    /// Callee.
    pub to: Option<String>,
    /// SIP NOTIFY response code for the REFER.
    pub sip_notify_response: Option<i64>,
}

/// `call.transcription` — a chunk of live transcription.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CallTranscription {
    /// Handle of the leg.
    pub call_control_id: Option<String>,
    /// Identifies this leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// The transcript chunk: typically `{transcript, confidence, is_final,
    /// transcription_track}` (engine-dependent shape).
    pub transcription_data: Option<serde_json::Value>,
}

/// `streaming.{started,stopped,failed}` — WebSocket media streaming state.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct StreamingEvent {
    /// Handle of the leg.
    pub call_control_id: Option<String>,
    /// Identifies this leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// The `wss://` destination.
    pub stream_url: Option<String>,
    /// Identifies the stream (`failed` events).
    pub stream_id: Option<String>,
    /// The stream configuration (`failed` events).
    pub stream_params: Option<serde_json::Value>,
    /// The stream type (`failed` events).
    pub stream_type: Option<String>,
    /// Why the stream failed.
    pub failure_reason: Option<String>,
}

/// `siprec.{started,stopped,failed}` — SIPREC session state.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct SiprecEvent {
    /// Handle of the leg.
    pub call_control_id: Option<String>,
    /// Identifies this leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// Why the session failed, when it did.
    pub failure_cause: Option<String>,
}

/// `conference.{playback,speak}.{started,ended}` — conference-wide audio.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct ConferenceMediaEvent {
    /// The conference id.
    pub conference_id: Option<String>,
    /// The Call Control application involved.
    pub connection_id: Option<String>,
    /// Session id of the conference creator.
    pub creator_call_session_id: Option<String>,
    /// Stored media name being played (playback events).
    pub media_name: Option<String>,
    /// URL of the audio being played (playback events).
    pub media_url: Option<String>,
    /// When it happened (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub occurred_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// `conference.recording.saved` — a conference recording is ready.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct ConferenceRecordingSaved {
    /// The conference id.
    pub conference_id: Option<String>,
    /// The recording id.
    pub recording_id: Option<String>,
    /// The leg that triggered recording.
    pub call_control_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application involved.
    pub connection_id: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// `single` or `dual`.
    pub channels: Option<String>,
    /// `wav` or `mp3`.
    pub format: Option<String>,
    /// Short-lived download URLs.
    pub recording_urls: Option<serde_json::Value>,
    /// Public download URLs, when configured.
    pub public_recording_urls: Option<serde_json::Value>,
    /// When recording started (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub recording_started_at: Option<chrono::DateTime<chrono::Utc>>,
    /// When recording ended (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub recording_ended_at: Option<chrono::DateTime<chrono::Utc>>,
}
