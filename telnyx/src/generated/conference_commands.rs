//! `Conference Commands` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Conference Commands` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct ConferenceCommandsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> ConferenceCommandsApi<'a> {
    /// Gather DTMF using audio prompt in a conference
    ///
    /// `POST /conferences/{id}/actions/gather_using_audio`
    pub fn conference_gather_using_audio(
        &self,
        id: &str,
        body: ConferenceGatherUsingAudioRequest,
    ) -> crate::ApiRequest<'a, ConferenceCommandResult> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/conferences/{}/actions/gather_using_audio",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }

    /// Conference recording pause
    ///
    /// `POST /conferences/{id}/actions/record_pause`
    pub fn pause_conference_recording(
        &self,
        id: &str,
        body: PauseConferenceRecordingRequest,
    ) -> crate::ApiRequest<'a, ConferenceCommandResult> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/conferences/{}/actions/record_pause",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }

    /// Conference recording resume
    ///
    /// `POST /conferences/{id}/actions/record_resume`
    pub fn resume_conference_recording(
        &self,
        id: &str,
        body: ResumeConferenceRecordingRequest,
    ) -> crate::ApiRequest<'a, ConferenceCommandResult> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/conferences/{}/actions/record_resume",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }

    /// Send DTMF to conference participants
    ///
    /// `POST /conferences/{id}/actions/send_dtmf`
    pub fn conference_send_dtmf(
        &self,
        id: &str,
        body: ConferenceSendDtmfRequest,
    ) -> crate::ApiRequest<'a, ConferenceCommandResult> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/conferences/{}/actions/send_dtmf",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }

    /// Stop audio being played on the conference
    ///
    /// `POST /conferences/{id}/actions/stop`
    pub fn stop_conference_audio(
        &self,
        id: &str,
        body: ConferenceStopRequest,
    ) -> crate::ApiRequest<'a, ConferenceCommandResult> {
        self.client
            .op_data(
                http::Method::POST,
                format!("/conferences/{}/actions/stop", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Update conference participant
    ///
    /// `POST /conferences/{id}/actions/update`
    pub fn update_conference(
        &self,
        id: &str,
        body: UpdateConferenceRequest,
    ) -> crate::ApiRequest<'a, ConferenceCommandResult> {
        self.client
            .op_data(
                http::Method::POST,
                format!("/conferences/{}/actions/update", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Retrieve a conference participant
    ///
    /// `GET /conferences/{id}/participants/{participant_id}`
    pub fn retrieve_conference_participant(
        &self,
        id: &str,
        participant_id: &str,
    ) -> crate::ApiRequest<'a, ConferenceParticipant> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/conferences/{}/participants/{}",
                crate::transport::pct(id),
                crate::transport::pct(participant_id)
            ),
        )
    }

    /// Update a conference participant
    ///
    /// `PATCH /conferences/{id}/participants/{participant_id}`
    pub fn update_conference_participant(
        &self,
        id: &str,
        participant_id: &str,
        body: UpdateConferenceParticipantRequest,
    ) -> crate::ApiRequest<'a, ConferenceParticipant> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!(
                    "/conferences/{}/participants/{}",
                    crate::transport::pct(id),
                    crate::transport::pct(participant_id)
                ),
            )
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `ConferenceCommandResult`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConferenceCommandResult {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

/// Generated from the OpenAPI schema for `ConferenceGatherUsingAudioRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConferenceGatherUsingAudioRequest {
    /// The URL of the audio file to play as the gather prompt. Must be WAV or MP3 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_url: Option<String>,
    /// Unique identifier and token for controlling the call leg that will receive the gather prompt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_control_id: Option<String>,
    /// Use this field to add state to every subsequent webhook. Must be a valid Base-64 encoded string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Identifier for this gather command. Will be included in the gather ended webhook. Maximum 100 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gather_id: Option<String>,
    /// Duration in milliseconds to wait for the first digit before timing out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_timeout_millis: Option<i64>,
    /// Duration in milliseconds to wait between digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inter_digit_timeout_millis: Option<i64>,
    /// URL of audio file to play when invalid input is received.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invalid_audio_url: Option<String>,
    /// Name of media file to play when invalid input is received.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invalid_media_name: Option<String>,
    /// Maximum number of digits to gather.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum_digits: Option<i64>,
    /// Maximum number of times to play the prompt if no input is received.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum_tries: Option<i64>,
    /// The name of the media file uploaded to the Media Storage API to play as the gather prompt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_name: Option<String>,
    /// Minimum number of digits to gather.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_digits: Option<i64>,
    /// Whether to stop the audio playback when a DTMF digit is received.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_playback_on_dtmf: Option<bool>,
    /// Digit that terminates gathering.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terminating_digit: Option<String>,
    /// Duration in milliseconds to wait for input before timing out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_millis: Option<i64>,
    /// Digits that are valid for gathering. All other digits will be ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_digits: Option<String>,
}

/// Generated from the OpenAPI schema for `ConferenceParticipant`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConferenceParticipant {
    /// Unique identifier and token for controlling the participant's call leg.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_control_id: Option<String>,
    /// Unique identifier for the call leg.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_leg_id: Option<String>,
    /// Unique identifier for the conference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conference_id: Option<String>,
    /// Timestamp when the participant joined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Whether the conference ends when this participant exits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_conference_on_exit: Option<bool>,
    /// Uniquely identifies the participant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Label assigned to the participant when joining.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Whether the participant is muted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muted: Option<bool>,
    /// Whether the participant is on hold.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_hold: Option<bool>,
    /// Whether the conference soft-ends when this participant exits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub soft_end_conference_on_exit: Option<bool>,
    /// Status of the participant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ConferenceParticipantStatus>,
    /// Timestamp when the participant was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// List of call control IDs this participant is whispering to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whisper_call_control_ids: Option<Vec<String>>,
}

crate::open_enum! {
    /// Status of the participant.
    pub enum ConferenceParticipantStatus {
        /// `joining`.
        Joining => "joining",
        /// `joined`.
        Joined => "joined",
        /// `left`.
        Left => "left",
    }
}

crate::open_enum! {
    /// Region where the conference data is located. Defaults to the region defined in user's data locality settings (Europe or US).
    pub enum ConferenceRegion {
        /// `Australia`.
        Australia => "Australia",
        /// `Europe`.
        Europe => "Europe",
        /// `Middle East`.
        MiddleEast => "Middle East",
        /// `US`.
        Us => "US",
    }
}

/// Generated from the OpenAPI schema for `ConferenceSendDtmfRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConferenceSendDtmfRequest {
    /// Array of participant call control IDs to send DTMF to. When empty, DTMF will be sent to all participants.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_control_ids: Option<Vec<String>>,
    /// Use this field to add state to every subsequent webhook. Must be a valid Base-64 encoded string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// DTMF digits to send. Valid characters: 0-9, A-D, *, #, w (0.5s pause), W (1s pause).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub digits: Option<String>,
    /// Duration of each DTMF digit in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_millis: Option<i64>,
}

/// Generated from the OpenAPI schema for `ConferenceStopRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConferenceStopRequest {
    /// List of call control ids identifying participants the audio file should stop be played to. If not given, the audio will be stoped to the entire conference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_control_ids: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<ConferenceRegion>,
}

/// Generated from the OpenAPI schema for `PauseConferenceRecordingRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PauseConferenceRecordingRequest {
    /// Use this field to avoid duplicate commands. Telnyx will ignore any command with the same `command_id` for the same `call_control_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
    /// Use this field to pause specific recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recording_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<ConferenceRegion>,
}

/// Generated from the OpenAPI schema for `ResumeConferenceRecordingRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ResumeConferenceRecordingRequest {
    /// Use this field to avoid duplicate commands. Telnyx will ignore any command with the same `command_id` for the same `call_control_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
    /// Use this field to resume specific recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recording_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<ConferenceRegion>,
}

/// Generated from the OpenAPI schema for `UpdateConferenceParticipantRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateConferenceParticipantRequest {
    /// Whether entry/exit beeps are enabled for this participant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beep_enabled: Option<UpdateConferenceParticipantRequestBeepEnabled>,
    /// Whether the conference should end when this participant exits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_conference_on_exit: Option<bool>,
    /// Whether the conference should soft-end when this participant exits. A soft end will stop new participants from joining but allow existing participants to remain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub soft_end_conference_on_exit: Option<bool>,
}

crate::open_enum! {
    /// Whether entry/exit beeps are enabled for this participant.
    pub enum UpdateConferenceParticipantRequestBeepEnabled {
        /// `always`.
        Always => "always",
        /// `never`.
        Never => "never",
        /// `on_enter`.
        OnEnter => "on_enter",
        /// `on_exit`.
        OnExit => "on_exit",
    }
}

/// Generated from the OpenAPI schema for `UpdateConferenceRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateConferenceRequest {
    /// Unique identifier and token for controlling the call
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_control_id: Option<String>,
    /// Use this field to avoid execution of duplicate commands. Telnyx will ignore subsequent commands with the same `command_id` as one that has already been executed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<ConferenceRegion>,
    /// Sets the participant as a supervisor for the conference. A conference can have multiple supervisors. "barge" means the supervisor enters the conference as a normal participant. This is the same as "none". "monitor" means the supervisor is muted but can hear all participants. "whisper" means that onl…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supervisor_role: Option<UpdateConferenceRequestSupervisorRole>,
    /// Array of unique call_control_ids the supervisor can whisper to. If none provided, the supervisor will join the conference as a monitoring participant only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whisper_call_control_ids: Option<Vec<String>>,
}

crate::open_enum! {
    /// Sets the participant as a supervisor for the conference. A conference can have multiple supervisors. "barge" means the supervisor enters the conference as a normal participant. This is the same as "none". "monitor" means the supervisor is muted but can hear all participants. "whisper" means that onl…
    pub enum UpdateConferenceRequestSupervisorRole {
        /// `barge`.
        Barge => "barge",
        /// `monitor`.
        Monitor => "monitor",
        /// `none`.
        None => "none",
        /// `whisper`.
        Whisper => "whisper",
    }
}
