//! Call Control request parameters.
//!
//! Every command struct carries `client_state` (your opaque per-call state,
//! base64 — see [`client_state`](super::client_state)) and `command_id`
//! (Telnyx ignores a command with a `command_id` it has already seen for the
//! same call — the SDK fills in a UUID automatically unless
//! [`auto_command_id(false)`](crate::ClientBuilder::auto_command_id)).
//!
//! Construct with struct-update syntax; complex one-off configuration objects
//! (answering-machine config, Dialogflow, …) are typed as
//! `serde_json::Value` — see the field docs on developers.telnyx.com for
//! their shapes.

use super::models::{AudioFormat, AudioTrack, CustomSipHeader, RecordingChannels};
use crate::impl_call_command;

/// Body for [`Calls::dial`](super::Calls::dial) (`POST /calls`).
///
/// The API requires `to`, `from`, and `connection_id` — see
/// [`DialParams::new`].
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct DialParams {
    /// Destination: E.164 number or SIP URI. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Caller id: E.164 number or SIP URI. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The Call Control application (connection) to dial through. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// Display name for `from` (SIP destinations).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_display_name: Option<String>,
    /// Your opaque state (base64), echoed on every event for this call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
    /// Seconds to wait for an answer before giving up (default 30).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_secs: Option<i64>,
    /// Hard cap on call duration in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_limit_secs: Option<i64>,
    /// Answering-machine detection: `premium`, `detect`, `detect_beep`,
    /// `detect_words`, `greeting_end`, or `disabled`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answering_machine_detection: Option<String>,
    /// Fine-tuning for answering-machine detection (see API docs for shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answering_machine_detection_config: Option<serde_json::Value>,
    /// Audio URL to play to the callee on answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_url: Option<String>,
    /// Stored media name to play on answer (alternative to `audio_url`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_name: Option<String>,
    /// DTMF digits to send once answered (e.g. `1w2ww3`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_digits_on_answer: Option<String>,
    /// Custom `X-` headers for the INVITE.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_headers: Option<Vec<CustomSipHeader>>,
    /// SIP headers to add (currently `User-to-User` and `Diversion`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_headers: Option<Vec<CustomSipHeader>>,
    /// SIP auth username for SIP-URI destinations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_auth_username: Option<String>,
    /// SIP auth password for SIP-URI destinations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_auth_password: Option<String>,
    /// `UDP`, `TCP`, or `TLS` for SIP destinations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_transport_protocol: Option<String>,
    /// Region to originate SIP traffic from: `US`, `Europe`, `Canada`,
    /// `Australia`, or `Middle East`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_region: Option<String>,
    /// Media encryption: `disabled`, `SRTP`, or `DTLS`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_encryption: Option<String>,
    /// Comma-separated codec preference, e.g. `G722,PCMU,PCMA`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preferred_codecs: Option<String>,
    /// Caller-id privacy: `id` or `none`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privacy: Option<String>,
    /// Billing group for this call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_group_id: Option<String>,
    /// Start recording on answer (`record-from-answer`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record: Option<String>,
    /// Recording channels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_channels: Option<RecordingChannels>,
    /// Recording format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_format: Option<AudioFormat>,
    /// Which audio to record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_track: Option<AudioTrack>,
    /// Max recording length in seconds (0 = infinite).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_max_length: Option<i64>,
    /// Stop recording after this much silence (0 = infinite).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_timeout_secs: Option<i64>,
    /// Trim silence: `trim-silence`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_trim: Option<String>,
    /// Custom recording file name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_custom_file_name: Option<String>,
    /// WebSocket URL to stream call media to (voice-AI integrations).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_url: Option<String>,
    /// Which audio to stream: `inbound_track`, `outbound_track`, or
    /// `both_tracks`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_track: Option<String>,
    /// Codec for the stream (`PCMU`, `PCMA`, `G722`, …).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_codec: Option<String>,
    /// Bidirectional stream mode (`mp3`, `rtp`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_bidirectional_mode: Option<String>,
    /// Codec Telnyx expects on audio you send back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_bidirectional_codec: Option<String>,
    /// Sampling rate for bidirectional RTP (8000/16000/22050/24000/48000).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_bidirectional_sampling_rate: Option<i64>,
    /// Which legs hear the returned audio: `mtp`, `self`, `opposite`, `both`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_bidirectional_target_legs: Option<String>,
    /// Auth token presented by the streaming WebSocket connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_auth_token: Option<String>,
    /// Establish the media stream before the call is originated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_establish_before_call_originate: Option<bool>,
    /// Start live transcription on answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription: Option<bool>,
    /// Transcription configuration (see API docs for shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription_config: Option<serde_json::Value>,
    /// Send comfort silence to the callee while no media flows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_silence_when_idle: Option<bool>,
    /// Webhook URL overriding the application's, for this call only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    /// `POST` or `GET`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url_method: Option<String>,
    /// Park instead of hanging up after an unbridge (`self`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub park_after_unbridge: Option<String>,
    /// Prevent this leg from being bridged twice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prevent_double_bridge: Option<bool>,
    /// Bridge this leg to the given `call_control_id` on answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_to: Option<String>,
    /// Set an intent to bridge (advanced bridging orchestration).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bridge_intent: Option<bool>,
    /// Bridge as soon as the call is answered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bridge_on_answer: Option<bool>,
    /// Create/join a conference on answer (see API docs for shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conference_config: Option<serde_json::Value>,
    /// Existing call to supervise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supervise_call_control_id: Option<String>,
    /// Supervisor mode: `barge`, `whisper`, or `monitor`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supervisor_role: Option<String>,
    /// Enable the Dialogflow integration for this call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_dialogflow: Option<bool>,
    /// Dialogflow configuration (see API docs for shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dialogflow_config: Option<serde_json::Value>,
    /// Sound modifications (pitch/semitone, see API docs for shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound_modifications: Option<serde_json::Value>,
}
impl_call_command!(DialParams);

impl DialParams {
    /// The three fields the API requires: destination, caller id, and the
    /// Call Control application to dial through.
    pub fn new(
        to: impl Into<String>,
        from: impl Into<String>,
        connection_id: impl Into<String>,
    ) -> Self {
        Self {
            to: Some(to.into()),
            from: Some(from.into()),
            connection_id: Some(connection_id.into()),
            ..Default::default()
        }
    }
}

/// Body for [`CallControl::answer`](super::CallControl::answer)
/// (`POST /calls/{call_control_id}/actions/answer`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct AnswerParams {
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
    /// Billing group for this call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_group_id: Option<String>,
    /// Custom `X-` headers for the 200 OK.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_headers: Option<Vec<CustomSipHeader>>,
    /// SIP headers to add (currently `User-to-User` and `Diversion`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_headers: Option<Vec<CustomSipHeader>>,
    /// Comma-separated codec preference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preferred_codecs: Option<String>,
    /// Start recording on answer (`record-from-answer`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record: Option<String>,
    /// Recording channels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_channels: Option<RecordingChannels>,
    /// Recording format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_format: Option<AudioFormat>,
    /// Which audio to record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_track: Option<AudioTrack>,
    /// Max recording length in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_max_length: Option<i64>,
    /// Stop recording after this much silence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_timeout_secs: Option<i64>,
    /// Trim silence: `trim-silence`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_trim: Option<String>,
    /// Custom recording file name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_custom_file_name: Option<String>,
    /// WebSocket URL to stream call media to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_url: Option<String>,
    /// Which audio to stream.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_track: Option<String>,
    /// Codec for the stream.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_codec: Option<String>,
    /// Bidirectional stream mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_bidirectional_mode: Option<String>,
    /// Codec Telnyx expects on audio you send back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_bidirectional_codec: Option<String>,
    /// Which legs hear the returned audio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_bidirectional_target_legs: Option<String>,
    /// Start live transcription on answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription: Option<bool>,
    /// Transcription configuration (see API docs for shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription_config: Option<serde_json::Value>,
    /// Send comfort silence while no media flows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_silence_when_idle: Option<bool>,
    /// Webhook URL overriding the application's, for this call only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    /// `POST` or `GET`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url_method: Option<String>,
    /// Sound modifications (see API docs for shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound_modifications: Option<serde_json::Value>,
}
impl_call_command!(AnswerParams);

/// Body for [`CallControl::bridge`](super::CallControl::bridge)
/// (`POST /calls/{call_control_id}/actions/bridge`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct BridgeParams {
    /// The other leg to bridge with. Required (or use `queue`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_control_id: Option<String>,
    /// Bridge with the top of this queue instead of a specific leg.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queue: Option<String>,
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
    /// Play ringtone while bridging.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub play_ringtone: Option<bool>,
    /// Ringtone country style (e.g. `us`, `de`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ringtone: Option<String>,
    /// If `true`, hold this leg after unbridge instead of hanging it up.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hold_after_unbridge: Option<bool>,
    /// Park instead of hanging up after an unbridge (`self`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub park_after_unbridge: Option<String>,
    /// Mute DTMF from one side: `none`, `both`, `self`, `opposite`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mute_dtmf: Option<String>,
    /// Prevent this leg from being bridged twice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prevent_double_bridge: Option<bool>,
    /// Start recording when the bridge is established.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record: Option<String>,
    /// Recording channels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_channels: Option<RecordingChannels>,
    /// Recording format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_format: Option<AudioFormat>,
    /// Which audio to record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_track: Option<AudioTrack>,
    /// Max recording length in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_max_length: Option<i64>,
    /// Stop recording after this much silence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_timeout_secs: Option<i64>,
    /// Trim silence: `trim-silence`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_trim: Option<String>,
    /// Custom recording file name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_custom_file_name: Option<String>,
    /// Video room context (video bridging).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_room_context: Option<String>,
    /// Video room id (video bridging).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_room_id: Option<String>,
}
impl_call_command!(BridgeParams);

impl BridgeParams {
    /// Bridge with another leg by its `call_control_id`.
    pub fn with(call_control_id: impl Into<String>) -> Self {
        Self {
            call_control_id: Some(call_control_id.into()),
            ..Default::default()
        }
    }
}

/// Body for [`CallControl::update_client_state`](super::CallControl::update_client_state)
/// (`PUT /calls/{call_control_id}/actions/client_state_update`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ClientStateUpdateParams {
    /// The new opaque state (base64). Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
}

/// Body for [`CallControl::enqueue`](super::CallControl::enqueue)
/// (`POST /calls/{call_control_id}/actions/enqueue`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct EnqueueParams {
    /// Queue name (created on first use). Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queue_name: Option<String>,
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
    /// Max calls allowed in the queue.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_size: Option<i64>,
    /// Max seconds a call may wait.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_wait_time_secs: Option<i64>,
    /// Keep the call in the queue after the caller hangs up.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_after_hangup: Option<bool>,
}
impl_call_command!(EnqueueParams);

/// Body for [`CallControl::fork_start`](super::CallControl::fork_start)
/// (`POST /calls/{call_control_id}/actions/fork_start`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ForkStartParams {
    /// UDP address to receive the caller's (rx) RTP.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rx: Option<String>,
    /// UDP address to receive the callee's (tx) RTP.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tx: Option<String>,
    /// `raw` (RTP as-is) or `decrypted`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_type: Option<String>,
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(ForkStartParams);

/// Body for [`CallControl::fork_stop`](super::CallControl::fork_stop)
/// (`POST /calls/{call_control_id}/actions/fork_stop`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ForkStopParams {
    /// Which fork to stop (matches `fork_start`'s `stream_type`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_type: Option<String>,
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(ForkStopParams);

/// Body for [`CallControl::gather`](super::CallControl::gather)
/// (`POST /calls/{call_control_id}/actions/gather`) — collect DTMF digits.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GatherParams {
    /// Digits that count as input (e.g. `0123456789#*`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_digits: Option<String>,
    /// Minimum digits to collect (default 1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_digits: Option<i64>,
    /// Maximum digits to collect (default 128).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum_digits: Option<i64>,
    /// Digit that ends the gather (default `#`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terminating_digit: Option<String>,
    /// Overall timeout in milliseconds (default 60000).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_millis: Option<i64>,
    /// Time allowed before the first digit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_timeout_millis: Option<i64>,
    /// Time allowed between digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inter_digit_timeout_millis: Option<i64>,
    /// Your identifier for this gather, echoed on `call.gather.ended`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gather_id: Option<String>,
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(GatherParams);

/// Body for [`CallControl::gather_stop`](super::CallControl::gather_stop)
/// (`POST /calls/{call_control_id}/actions/gather_stop`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GatherStopParams {
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(GatherStopParams);

/// Body for [`CallControl::gather_using_audio`](super::CallControl::gather_using_audio)
/// (`POST /calls/{call_control_id}/actions/gather_using_audio`) — play a
/// prompt and collect digits.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GatherUsingAudioParams {
    /// Prompt audio URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_url: Option<String>,
    /// Stored media name (alternative to `audio_url`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_name: Option<String>,
    /// Audio for invalid input.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invalid_audio_url: Option<String>,
    /// Stored media name for invalid input.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invalid_media_name: Option<String>,
    /// Digits that count as input.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_digits: Option<String>,
    /// Minimum digits to collect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_digits: Option<i64>,
    /// Maximum digits to collect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum_digits: Option<i64>,
    /// Max prompt replays on invalid/missing input.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum_tries: Option<i64>,
    /// Digit that ends the gather.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terminating_digit: Option<String>,
    /// Overall timeout in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_millis: Option<i64>,
    /// Time allowed between digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inter_digit_timeout_millis: Option<i64>,
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(GatherUsingAudioParams);

/// Body for [`CallControl::gather_using_speak`](super::CallControl::gather_using_speak)
/// (`POST /calls/{call_control_id}/actions/gather_using_speak`) — speak a
/// prompt and collect digits.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GatherUsingSpeakParams {
    /// The text/SSML to speak. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<String>,
    /// `text` (default) or `ssml`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload_type: Option<String>,
    /// The voice, e.g. `female`, `male`, or a provider voice id
    /// (`Polly.Joanna`, `AWS.Polly.Joanna-Neural`, `ElevenLabs.…`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    /// Voice-specific settings (e.g. ElevenLabs api_key_ref; see API docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_settings: Option<serde_json::Value>,
    /// Language when using a basic voice (e.g. `en-US`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// `basic` or `premium`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_level: Option<String>,
    /// Text/SSML for invalid input.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invalid_payload: Option<String>,
    /// Digits that count as input.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_digits: Option<String>,
    /// Minimum digits to collect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_digits: Option<i64>,
    /// Maximum digits to collect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum_digits: Option<i64>,
    /// Max prompt replays on invalid/missing input.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum_tries: Option<i64>,
    /// Digit that ends the gather.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terminating_digit: Option<String>,
    /// Overall timeout in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_millis: Option<i64>,
    /// Time allowed between digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inter_digit_timeout_millis: Option<i64>,
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(GatherUsingSpeakParams);

/// Body for [`CallControl::hangup`](super::CallControl::hangup)
/// (`POST /calls/{call_control_id}/actions/hangup`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct HangupParams {
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
    /// Custom `X-` headers for the BYE.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_headers: Option<Vec<CustomSipHeader>>,
}
impl_call_command!(HangupParams);

/// Body for [`CallControl::leave_queue`](super::CallControl::leave_queue)
/// (`POST /calls/{call_control_id}/actions/leave_queue`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct LeaveQueueParams {
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(LeaveQueueParams);

/// Body for [`CallControl::playback_start`](super::CallControl::playback_start)
/// (`POST /calls/{call_control_id}/actions/playback_start`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct PlaybackStartParams {
    /// Audio URL to play.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_url: Option<String>,
    /// Stored media name (alternative to `audio_url`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_name: Option<String>,
    /// Base64-encoded WAV/MP3 to play directly (up to ~1 MB).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub playback_content: Option<String>,
    /// Times to loop: a number, or `"infinity"`.
    #[serde(rename = "loop", skip_serializing_if = "Option::is_none")]
    pub loop_: Option<serde_json::Value>,
    /// Mix over the call instead of interrupting it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overlay: Option<bool>,
    /// Stop behavior: `current` or `all` queued audio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop: Option<String>,
    /// Which legs hear it: `self`, `opposite`, or `both`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_legs: Option<String>,
    /// Cache the fetched audio (default true).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_audio: Option<bool>,
    /// Declared content type of `audio_url` (`mp3`/`wav`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_type: Option<String>,
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(PlaybackStartParams);

impl PlaybackStartParams {
    /// Play a single audio URL.
    pub fn url(audio_url: impl Into<String>) -> Self {
        Self {
            audio_url: Some(audio_url.into()),
            ..Default::default()
        }
    }
}

/// Body for [`CallControl::playback_stop`](super::CallControl::playback_stop)
/// (`POST /calls/{call_control_id}/actions/playback_stop`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct PlaybackStopParams {
    /// Stop `current` (default) or `all` queued audio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop: Option<String>,
    /// Stop only overlayed audio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overlay: Option<bool>,
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(PlaybackStopParams);

/// Body for [`CallControl::record_start`](super::CallControl::record_start)
/// (`POST /calls/{call_control_id}/actions/record_start`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct RecordStartParams {
    /// Recording format. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<AudioFormat>,
    /// Channel layout. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<RecordingChannels>,
    /// Which audio to record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recording_track: Option<AudioTrack>,
    /// Play a beep when recording starts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub play_beep: Option<bool>,
    /// Max length in seconds (0 = infinite).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_length: Option<i64>,
    /// Stop after this much silence (0 = infinite).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_secs: Option<i64>,
    /// Trim silence: `trim-silence`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trim: Option<String>,
    /// Custom recording file name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_file_name: Option<String>,
    /// Also transcribe the recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription: Option<bool>,
    /// Transcription engine (`A` = Google, `B` = Telnyx).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription_engine: Option<String>,
    /// Transcription language.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription_language: Option<String>,
    /// Diarize speakers in the transcription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription_speaker_diarization: Option<bool>,
    /// Minimum speaker count hint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription_min_speaker_count: Option<i64>,
    /// Maximum speaker count hint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription_max_speaker_count: Option<i64>,
    /// Mask profanity in the transcription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription_profanity_filter: Option<bool>,
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(RecordStartParams);

/// Body for the record stop/pause/resume actions
/// (`POST /calls/{call_control_id}/actions/record_{stop,pause,resume}`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct RecordControlParams {
    /// Target a specific recording (default: the newest one).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recording_id: Option<String>,
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(RecordControlParams);

/// Body for [`CallControl::refer`](super::CallControl::refer)
/// (`POST /calls/{call_control_id}/actions/refer`) — SIP REFER transfer.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ReferParams {
    /// The SIP URI to refer the call to. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_address: Option<String>,
    /// SIP auth username for the referred-to endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_auth_username: Option<String>,
    /// SIP auth password for the referred-to endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_auth_password: Option<String>,
    /// Custom `X-` headers for the REFER.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_headers: Option<Vec<CustomSipHeader>>,
    /// SIP headers to add.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_headers: Option<Vec<CustomSipHeader>>,
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(ReferParams);

/// Body for [`CallControl::reject`](super::CallControl::reject)
/// (`POST /calls/{call_control_id}/actions/reject`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct RejectParams {
    /// `CALL_REJECTED` or `USER_BUSY`. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(RejectParams);

/// Body for [`CallControl::send_dtmf`](super::CallControl::send_dtmf)
/// (`POST /calls/{call_control_id}/actions/send_dtmf`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct SendDtmfParams {
    /// Digits to send (`0-9`, `A-D`, `*`, `#`, `w`/`W` pauses). Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub digits: Option<String>,
    /// Per-digit duration in milliseconds (default 250).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_millis: Option<i64>,
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(SendDtmfParams);

/// Body for [`CallControl::speak`](super::CallControl::speak)
/// (`POST /calls/{call_control_id}/actions/speak`) — text-to-speech.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct SpeakParams {
    /// The text/SSML to speak (up to 3000 characters). Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<String>,
    /// `text` (default) or `ssml`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload_type: Option<String>,
    /// The voice, e.g. `female`, `male`, or a provider voice id
    /// (`Polly.Joanna`, `AWS.Polly.Joanna-Neural`, `ElevenLabs.…`,
    /// `Telnyx.KokoroTTS.…`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    /// Voice-specific settings (see API docs for shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_settings: Option<serde_json::Value>,
    /// Language when using a basic voice (e.g. `en-US`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// `basic` or `premium`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_level: Option<String>,
    /// Times to loop: a number, or `"infinity"`.
    #[serde(rename = "loop", skip_serializing_if = "Option::is_none")]
    pub loop_: Option<serde_json::Value>,
    /// Stop behavior for queued audio: `current` or `all`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop: Option<String>,
    /// Which legs hear it: `self`, `opposite`, or `both`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_legs: Option<String>,
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(SpeakParams);

impl SpeakParams {
    /// Speak plain text with a voice (e.g. `"female"` or `"Polly.Joanna"`).
    pub fn text(payload: impl Into<String>, voice: impl Into<String>) -> Self {
        Self {
            payload: Some(payload.into()),
            voice: Some(voice.into()),
            ..Default::default()
        }
    }
}

/// Body for [`CallControl::streaming_start`](super::CallControl::streaming_start)
/// (`POST /calls/{call_control_id}/actions/streaming_start`) — fork call
/// media to a WebSocket.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct StreamingStartParams {
    /// The `wss://` URL to stream to. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_url: Option<String>,
    /// Which audio to stream: `inbound_track`, `outbound_track`,
    /// `both_tracks`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_track: Option<String>,
    /// Codec for the stream.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_codec: Option<String>,
    /// Bidirectional mode (`mp3`, `rtp`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_bidirectional_mode: Option<String>,
    /// Codec Telnyx expects on audio you send back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_bidirectional_codec: Option<String>,
    /// Sampling rate for bidirectional RTP.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_bidirectional_sampling_rate: Option<i64>,
    /// Which legs hear the returned audio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_bidirectional_target_legs: Option<String>,
    /// Auth token presented by the WebSocket connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_auth_token: Option<String>,
    /// Key/value pairs delivered in the stream's `start` frame.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_parameters: Option<serde_json::Value>,
    /// Enable the Dialogflow integration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_dialogflow: Option<bool>,
    /// Dialogflow configuration (see API docs for shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dialogflow_config: Option<serde_json::Value>,
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(StreamingStartParams);

/// Body for [`CallControl::streaming_stop`](super::CallControl::streaming_stop)
/// (`POST /calls/{call_control_id}/actions/streaming_stop`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct StreamingStopParams {
    /// Stop a specific stream (default: all).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_id: Option<String>,
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(StreamingStopParams);

/// Body for [`CallControl::transcription_start`](super::CallControl::transcription_start)
/// (`POST /calls/{call_control_id}/actions/transcription_start`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct TranscriptionStartParams {
    /// Engine: `Google`, `Telnyx`, `Deepgram`, … (see API docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription_engine: Option<String>,
    /// Engine-specific configuration (see API docs for shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription_engine_config: Option<serde_json::Value>,
    /// Which audio to transcribe: `inbound`, `outbound`, or `both`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription_tracks: Option<String>,
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(TranscriptionStartParams);

/// Body for [`CallControl::transcription_stop`](super::CallControl::transcription_stop)
/// (`POST /calls/{call_control_id}/actions/transcription_stop`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct TranscriptionStopParams {
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(TranscriptionStopParams);

/// Body for [`CallControl::transfer`](super::CallControl::transfer)
/// (`POST /calls/{call_control_id}/actions/transfer`) — dial a new leg and
/// connect it to this call.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct TransferParams {
    /// Destination: E.164 number or SIP URI. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Caller id for the new leg (defaults to the original caller).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Display name for `from`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_display_name: Option<String>,
    /// Ringback audio while the new leg is dialing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_url: Option<String>,
    /// Stored media name (alternative to `audio_url`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_name: Option<String>,
    /// Seconds to wait for an answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_secs: Option<i64>,
    /// Hard cap on the new leg's duration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_limit_secs: Option<i64>,
    /// Answering-machine detection mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answering_machine_detection: Option<String>,
    /// Answering-machine detection tuning (see API docs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answering_machine_detection_config: Option<serde_json::Value>,
    /// If `false`, early media is not passed to the originating leg
    /// (default `true`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub early_media: Option<bool>,
    /// Custom `X-` headers for the INVITE.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_headers: Option<Vec<CustomSipHeader>>,
    /// SIP headers to add.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_headers: Option<Vec<CustomSipHeader>>,
    /// SIP auth username.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_auth_username: Option<String>,
    /// SIP auth password.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_auth_password: Option<String>,
    /// `UDP`, `TCP`, or `TLS`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_transport_protocol: Option<String>,
    /// Region to originate SIP traffic from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_region: Option<String>,
    /// Media encryption for the new leg.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_encryption: Option<String>,
    /// Caller-id privacy: `id` or `none`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privacy: Option<String>,
    /// DTMF digits to send once answered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_digits_on_answer: Option<String>,
    /// Mute DTMF from one side.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mute_dtmf: Option<String>,
    /// Park instead of hanging up after an unbridge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub park_after_unbridge: Option<String>,
    /// Start recording when the transfer connects.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record: Option<String>,
    /// Recording channels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_channels: Option<RecordingChannels>,
    /// Recording format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_format: Option<AudioFormat>,
    /// Which audio to record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_track: Option<AudioTrack>,
    /// Max recording length in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_max_length: Option<i64>,
    /// Stop recording after this much silence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_timeout_secs: Option<i64>,
    /// Trim silence: `trim-silence`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_trim: Option<String>,
    /// Custom recording file name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_custom_file_name: Option<String>,
    /// Comma-separated codec preference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preferred_codecs: Option<String>,
    /// Sound modifications (see API docs for shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound_modifications: Option<serde_json::Value>,
    /// Webhook URL overriding the application's, for the new leg.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    /// `POST` or `GET`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url_method: Option<String>,
    /// `client_state` for the *target* (new) leg.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_leg_client_state: Option<String>,
    /// Your opaque state (base64) for this leg.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(TransferParams);

impl TransferParams {
    /// Transfer to a destination (E.164 or SIP URI).
    pub fn to(to: impl Into<String>) -> Self {
        Self {
            to: Some(to.into()),
            ..Default::default()
        }
    }
}
