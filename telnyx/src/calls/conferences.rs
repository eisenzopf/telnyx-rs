//! Conferences: create from an active leg, join/leave/mute/hold participants,
//! and conference-wide speak/play/record.

use super::CallCommandParams;
use super::models::{
    AudioFormat, CommandResult, Conference, ConferenceParticipant, RecordingChannels,
};
use crate::pagination::{ListResponse, stream_pages};
use crate::transport::{ApiRequest, pct};
use crate::{Client, Error, impl_call_command, impl_page_params};
use futures_util::Stream;
use std::future::IntoFuture;

/// Body for [`Conferences::create`](Conferences::create)
/// (`POST /conferences`). Requires `call_control_id` (an answered leg that
/// becomes the first participant) and `name` — see
/// [`CreateConferenceParams::new`].
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CreateConferenceParams {
    /// The leg that creates (and joins) the conference. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_control_id: Option<String>,
    /// Conference name. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Play a beep on join/leave: `always`, `never`, `on_enter`, `on_exit`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beep_enabled: Option<String>,
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Generate comfort noise (default true).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comfort_noise: Option<bool>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
    /// Auto-end after this many minutes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_minutes: Option<i64>,
    /// Hold music URL while the conference hasn't started.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hold_audio_url: Option<String>,
    /// Stored media name for hold music.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hold_media_name: Option<String>,
    /// Cap on participants (default 250).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_participants: Option<i64>,
    /// Region to host the conference in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// Start immediately instead of waiting for `start_conference_on_enter`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_conference_on_create: Option<bool>,
}
impl_call_command!(CreateConferenceParams);

impl CreateConferenceParams {
    /// The two fields the API requires.
    pub fn new(call_control_id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            call_control_id: Some(call_control_id.into()),
            name: Some(name.into()),
            ..Default::default()
        }
    }
}

/// Query for [`Conferences::list`](Conferences::list) (`GET /conferences`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListConferencesParams {
    /// Page number (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<u32>,
    /// Page size.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// Filter by conference name.
    #[serde(rename = "filter[name]", skip_serializing_if = "Option::is_none")]
    pub filter_name: Option<String>,
    /// Filter by status (`init`, `in_progress`, `completed`).
    #[serde(rename = "filter[status]", skip_serializing_if = "Option::is_none")]
    pub filter_status: Option<String>,
}
impl_page_params!(ListConferencesParams);

/// Query for [`Conferences::participants`](Conferences::participants)
/// (`GET /conferences/{id}/participants`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListParticipantsParams {
    /// Page number (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<u32>,
    /// Page size.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// Only muted participants.
    #[serde(rename = "filter[muted]", skip_serializing_if = "Option::is_none")]
    pub filter_muted: Option<bool>,
    /// Only participants on hold.
    #[serde(rename = "filter[on_hold]", skip_serializing_if = "Option::is_none")]
    pub filter_on_hold: Option<bool>,
    /// Only whispering participants.
    #[serde(rename = "filter[whispering]", skip_serializing_if = "Option::is_none")]
    pub filter_whispering: Option<bool>,
}
impl_page_params!(ListParticipantsParams);

/// Body for [`Conferences::join`](Conferences::join)
/// (`POST /conferences/{id}/actions/join`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct JoinConferenceParams {
    /// The leg to join. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_control_id: Option<String>,
    /// Play a beep on join/leave: `always`, `never`, `on_enter`, `on_exit`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beep_enabled: Option<String>,
    /// Your opaque state (base64).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
    /// End the conference when this participant leaves.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_conference_on_exit: Option<bool>,
    /// End for everyone except supervisors when this participant leaves.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub soft_end_conference_on_exit: Option<bool>,
    /// Join on hold.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hold: Option<bool>,
    /// Hold music URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hold_audio_url: Option<String>,
    /// Stored media name for hold music.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hold_media_name: Option<String>,
    /// Join muted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mute: Option<bool>,
    /// Start the conference when this participant enters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_conference_on_enter: Option<bool>,
    /// Join as a supervisor: `barge`, `whisper`, `monitor`, or `none`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supervisor_role: Option<String>,
    /// Legs a whispering supervisor talks to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whisper_call_control_ids: Option<Vec<String>>,
    /// Region of the conference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
}
impl_call_command!(JoinConferenceParams);

impl JoinConferenceParams {
    /// Join the given leg with defaults.
    pub fn leg(call_control_id: impl Into<String>) -> Self {
        Self {
            call_control_id: Some(call_control_id.into()),
            ..Default::default()
        }
    }
}

/// Body for [`Conferences::leave`](Conferences::leave)
/// (`POST /conferences/{id}/actions/leave`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct LeaveConferenceParams {
    /// The leg to remove. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_control_id: Option<String>,
    /// Beep behavior on exit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beep_enabled: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
    /// Region of the conference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
}
impl_call_command!(LeaveConferenceParams);

/// Participant targeting for mute/unmute/hold/unhold.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ParticipantsParams {
    /// The legs to affect (all participants when omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_control_ids: Option<Vec<String>>,
    /// Hold music URL (hold only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_url: Option<String>,
    /// Stored media name for hold music (hold only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_name: Option<String>,
}

impl ParticipantsParams {
    /// Target specific legs.
    pub fn legs<S: Into<String>>(ids: impl IntoIterator<Item = S>) -> Self {
        Self {
            call_control_ids: Some(ids.into_iter().map(Into::into).collect()),
            ..Default::default()
        }
    }
}

/// Body for [`Conferences::speak`](Conferences::speak)
/// (`POST /conferences/{id}/actions/speak`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ConferenceSpeakParams {
    /// The text/SSML to speak. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<String>,
    /// `text` (default) or `ssml`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload_type: Option<String>,
    /// The voice (see [`SpeakParams::voice`](super::SpeakParams::voice)).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    /// Language when using a basic voice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Only these legs hear it (everyone when omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_control_ids: Option<Vec<String>>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(ConferenceSpeakParams);

/// Body for [`Conferences::play`](Conferences::play)
/// (`POST /conferences/{id}/actions/play`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ConferencePlayParams {
    /// Audio URL to play.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_url: Option<String>,
    /// Stored media name (alternative to `audio_url`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_name: Option<String>,
    /// Times to loop: a number, or `"infinity"`.
    #[serde(rename = "loop", skip_serializing_if = "Option::is_none")]
    pub loop_: Option<serde_json::Value>,
    /// Only these legs hear it (everyone when omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_control_ids: Option<Vec<String>>,
}

/// Body for [`Conferences::record_start`](Conferences::record_start)
/// (`POST /conferences/{id}/actions/record_start`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ConferenceRecordStartParams {
    /// Recording format. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<AudioFormat>,
    /// Channel layout.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<RecordingChannels>,
    /// Play a beep when recording starts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub play_beep: Option<bool>,
    /// Trim silence: `trim-silence`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trim: Option<String>,
    /// Custom recording file name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_file_name: Option<String>,
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(ConferenceRecordStartParams);

/// Body for record-stop / end (`command_id` only).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ConferenceCommandParams {
    /// Dedupe key; auto-filled with a UUID unless disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}
impl_call_command!(ConferenceCommandParams);

/// Manage conferences. Obtained from
/// [`Client::conferences`](crate::Client::conferences).
#[derive(Clone, Copy, Debug)]
pub struct Conferences<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> Conferences<'a> {
    /// List conferences — one page.
    ///
    /// `GET /conferences`
    pub fn list(&self, params: ListConferencesParams) -> ApiRequest<'a, ListResponse<Conference>> {
        self.client
            .op_body(http::Method::GET, "/conferences")
            .query(&params)
    }

    /// All conferences across every page, as a stream.
    pub fn list_stream(
        &self,
        params: ListConferencesParams,
    ) -> impl Stream<Item = Result<Conference, Error>> + 'a {
        let this = *self;
        stream_pages(params, move |p| this.list(p).into_future())
    }

    /// Create a conference from an answered leg.
    ///
    /// `POST /conferences` → `conference.created`
    pub fn create(&self, params: CreateConferenceParams) -> ApiRequest<'a, Conference> {
        let mut params = params;
        if self.client.config().auto_command_id && params.command_id.is_none() {
            params.command_id = Some(uuid::Uuid::new_v4().to_string());
        }
        self.client
            .op_data(http::Method::POST, "/conferences")
            .json(&params)
    }

    /// Retrieve a conference.
    ///
    /// `GET /conferences/{id}`
    pub fn get(&self, id: &str) -> ApiRequest<'a, Conference> {
        self.client
            .op_data(http::Method::GET, format!("/conferences/{}", pct(id)))
    }

    /// List a conference's participants — one page.
    ///
    /// `GET /conferences/{conference_id}/participants`
    pub fn participants(
        &self,
        conference_id: &str,
        params: ListParticipantsParams,
    ) -> ApiRequest<'a, ListResponse<ConferenceParticipant>> {
        self.client
            .op_body(
                http::Method::GET,
                format!("/conferences/{}/participants", pct(conference_id)),
            )
            .query(&params)
    }

    fn action<P>(&self, id: &str, name: &str, mut params: P) -> ApiRequest<'a, CommandResult>
    where
        P: CallCommandParams + serde::Serialize,
    {
        if self.client.config().auto_command_id && params.command_id().is_none() {
            params.set_command_id(uuid::Uuid::new_v4().to_string());
        }
        self.client
            .op_data(
                http::Method::POST,
                format!("/conferences/{}/actions/{name}", pct(id)),
            )
            .json(&params)
    }

    /// Join a leg into the conference.
    ///
    /// `POST /conferences/{id}/actions/join` → `conference.participant.joined`
    pub fn join(&self, id: &str, params: JoinConferenceParams) -> ApiRequest<'a, CommandResult> {
        self.action(id, "join", params)
    }

    /// Remove a leg from the conference.
    ///
    /// `POST /conferences/{id}/actions/leave` → `conference.participant.left`
    pub fn leave(&self, id: &str, params: LeaveConferenceParams) -> ApiRequest<'a, CommandResult> {
        self.action(id, "leave", params)
    }

    /// Mute participants.
    ///
    /// `POST /conferences/{id}/actions/mute`
    pub fn mute(&self, id: &str, params: ParticipantsParams) -> ApiRequest<'a, CommandResult> {
        self.client
            .op_data(
                http::Method::POST,
                format!("/conferences/{}/actions/mute", pct(id)),
            )
            .json(&params)
    }

    /// Unmute participants.
    ///
    /// `POST /conferences/{id}/actions/unmute`
    pub fn unmute(&self, id: &str, params: ParticipantsParams) -> ApiRequest<'a, CommandResult> {
        self.client
            .op_data(
                http::Method::POST,
                format!("/conferences/{}/actions/unmute", pct(id)),
            )
            .json(&params)
    }

    /// Put participants on hold.
    ///
    /// `POST /conferences/{id}/actions/hold`
    pub fn hold(&self, id: &str, params: ParticipantsParams) -> ApiRequest<'a, CommandResult> {
        self.client
            .op_data(
                http::Method::POST,
                format!("/conferences/{}/actions/hold", pct(id)),
            )
            .json(&params)
    }

    /// Take participants off hold.
    ///
    /// `POST /conferences/{id}/actions/unhold`
    pub fn unhold(&self, id: &str, params: ParticipantsParams) -> ApiRequest<'a, CommandResult> {
        self.client
            .op_data(
                http::Method::POST,
                format!("/conferences/{}/actions/unhold", pct(id)),
            )
            .json(&params)
    }

    /// Speak text into the conference.
    ///
    /// `POST /conferences/{id}/actions/speak` → `conference.speak.*`
    pub fn speak(&self, id: &str, params: ConferenceSpeakParams) -> ApiRequest<'a, CommandResult> {
        self.action(id, "speak", params)
    }

    /// Play audio into the conference.
    ///
    /// `POST /conferences/{id}/actions/play` → `conference.playback.*`
    pub fn play(&self, id: &str, params: ConferencePlayParams) -> ApiRequest<'a, CommandResult> {
        self.client
            .op_data(
                http::Method::POST,
                format!("/conferences/{}/actions/play", pct(id)),
            )
            .json(&params)
    }

    /// Start recording the conference.
    ///
    /// `POST /conferences/{id}/actions/record_start`
    pub fn record_start(
        &self,
        id: &str,
        params: ConferenceRecordStartParams,
    ) -> ApiRequest<'a, CommandResult> {
        self.action(id, "record_start", params)
    }

    /// Stop recording the conference.
    ///
    /// `POST /conferences/{id}/actions/record_stop` → `conference.recording.saved`
    pub fn record_stop(
        &self,
        id: &str,
        params: ConferenceCommandParams,
    ) -> ApiRequest<'a, CommandResult> {
        self.action(id, "record_stop", params)
    }

    /// End the conference for everyone.
    ///
    /// `POST /conferences/{id}/actions/end` → `conference.ended`
    pub fn end(&self, id: &str, params: ConferenceCommandParams) -> ApiRequest<'a, CommandResult> {
        self.action(id, "end", params)
    }
}
