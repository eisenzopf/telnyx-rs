//! Call Control response models.

use crate::open_enum;

/// A call leg created by [`Calls::dial`](super::Calls::dial) or retrieved via
/// [`Calls::get`](super::Calls::get).
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct Call {
    /// Handle for issuing commands against this leg
    /// ([`Calls::control`](super::Calls::control)).
    pub call_control_id: Option<String>,
    /// Identifies this leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session (shared by bridged legs).
    pub call_session_id: Option<String>,
    /// Always `"call"`.
    pub record_type: Option<String>,
    /// Whether the call is currently up.
    pub is_alive: Option<bool>,
    /// Your opaque state, echoed back on events (base64 — see
    /// [`client_state`](super::client_state)).
    pub client_state: Option<String>,
    /// Duration in seconds (completed calls).
    pub call_duration: Option<i64>,
    /// When the call started (RFC 3339).
    pub start_time: Option<chrono::DateTime<chrono::Utc>>,
    /// When the call ended (RFC 3339).
    pub end_time: Option<chrono::DateTime<chrono::Utc>>,
    /// Recording id, when dialed with `record`.
    pub recording_id: Option<String>,
}

/// The acknowledgement returned by every call/conference command:
/// `{"result": "ok"}`. The actual outcome arrives as a webhook event.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CommandResult {
    /// `"ok"` when the command was accepted.
    pub result: Option<String>,
}

/// A custom SIP header attached to a call (`name`/`value`).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CustomSipHeader {
    /// Header name (e.g. `X-My-Header`).
    pub name: String,
    /// Header value.
    pub value: String,
}

impl CustomSipHeader {
    /// Build a header.
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
        }
    }
}

open_enum! {
    /// Who/what to record or stream on a call.
    pub enum AudioTrack {
        /// The inbound audio.
        Inbound => "inbound",
        /// The outbound audio.
        Outbound => "outbound",
        /// Both directions.
        Both => "both",
    }
}

open_enum! {
    /// Audio container format.
    pub enum AudioFormat {
        /// WAV.
        Wav => "wav",
        /// MP3.
        Mp3 => "mp3",
    }
}

open_enum! {
    /// Channel layout of a recording.
    pub enum RecordingChannels {
        /// Mixed into one channel.
        Single => "single",
        /// One channel per direction.
        Dual => "dual",
    }
}

/// A conference.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct Conference {
    /// Identifies the conference.
    pub id: Option<String>,
    /// Always `"conference"`.
    pub record_type: Option<String>,
    /// The conference name.
    pub name: Option<String>,
    /// `init`, `in_progress`, or `completed`.
    pub status: Option<String>,
    /// Connection of the creating leg.
    pub connection_id: Option<String>,
    /// Why the conference ended.
    pub end_reason: Option<String>,
    /// What ended the conference.
    pub ended_by: Option<serde_json::Value>,
    /// Region the conference is hosted in.
    pub region: Option<String>,
    /// When the conference expires (RFC 3339).
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Creation time (RFC 3339).
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// A leg participating in a conference.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct ConferenceParticipant {
    /// Identifies the participant record.
    pub id: Option<String>,
    /// Always `"participant"`.
    pub record_type: Option<String>,
    /// The leg's command handle.
    pub call_control_id: Option<String>,
    /// The leg id.
    pub call_leg_id: Option<String>,
    /// The conference this participant belongs to.
    pub conference: Option<serde_json::Value>,
    /// `joining`, `joined`, or `left`.
    pub status: Option<String>,
    /// Whether the participant is muted.
    pub muted: Option<bool>,
    /// Whether the participant is on hold.
    pub on_hold: Option<bool>,
    /// End the conference when this participant leaves.
    pub end_conference_on_exit: Option<bool>,
    /// End for everyone except supervisors when this participant leaves.
    pub soft_end_conference_on_exit: Option<bool>,
    /// Legs this supervisor whispers to.
    pub whisper_call_control_ids: Option<Vec<String>>,
    /// Creation time (RFC 3339).
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// A Call Control application (the connection type that delivers call events
/// to your webhook and lets you command calls).
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CallControlApplication {
    /// Identifies the application.
    pub id: Option<String>,
    /// Always `"call_control_application"`.
    pub record_type: Option<String>,
    /// Display name.
    pub application_name: Option<String>,
    /// Whether the application can be used.
    pub active: Option<bool>,
    /// Where call events are delivered.
    pub webhook_event_url: Option<String>,
    /// Failover webhook URL.
    pub webhook_event_failover_url: Option<String>,
    /// `1` or `2`.
    pub webhook_api_version: Option<String>,
    /// Webhook delivery timeout in seconds.
    pub webhook_timeout_secs: Option<i64>,
    /// `RFC 2833`, `Inband`, or `SIP INFO`.
    pub dtmf_type: Option<String>,
    /// Hang up if no command arrives within this window.
    pub first_command_timeout: Option<bool>,
    /// The window for `first_command_timeout`.
    pub first_command_timeout_secs: Option<i64>,
    /// Latency-optimized anchorsite selection.
    pub anchorsite_override: Option<String>,
    /// Include cost events in webhooks.
    pub call_cost_in_webhooks: Option<bool>,
    /// Redact DTMF digits from debug logs.
    pub redact_dtmf_debug_logging: Option<bool>,
    /// Inbound call settings.
    pub inbound: Option<ApplicationInbound>,
    /// Outbound call settings.
    pub outbound: Option<ApplicationOutbound>,
    /// User tags.
    pub tags: Option<Vec<String>>,
    /// Creation time (RFC 3339).
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Inbound settings of a [`CallControlApplication`].
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ApplicationInbound {
    /// Concurrent inbound call limit (`null` = unlimited).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Subdomain receiving inbound SIP (`<subdomain>.sip.telnyx.com`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_subdomain: Option<String>,
    /// Who may call the subdomain: `only_my_connections` or
    /// `from_anyone`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_subdomain_receive_settings: Option<String>,
    /// Codecs to offer inbound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codecs: Option<Vec<String>>,
    /// Destination-number format delivered in webhooks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_number_format: Option<String>,
}

/// Outbound settings of a [`CallControlApplication`].
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ApplicationOutbound {
    /// Concurrent outbound call limit (`null` = unlimited).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Outbound voice profile used for dialing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_voice_profile_id: Option<String>,
}
