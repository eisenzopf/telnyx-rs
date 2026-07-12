//! `TeXML REST Commands` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `TeXML REST Commands` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct TeXmlRestCommandsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> TeXmlRestCommandsApi<'a> {
    /// Fetch multiple call resources
    ///
    /// `GET /texml/Accounts/{account_sid}/Calls`
    pub fn get_texml_calls(
        &self,
        account_sid: &str,
        params: GetTexmlCallsParams,
    ) -> crate::ApiRequest<'a, CallResourceIndex> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/texml/Accounts/{}/Calls",
                    crate::transport::pct(account_sid)
                ),
            )
            .query(&params)
    }

    /// Initiate an outbound call
    ///
    /// `POST /texml/Accounts/{account_sid}/Calls`
    pub fn initiate_texml_call(
        &self,
        account_sid: &str,
        body: InitiateCallRequest,
    ) -> crate::ApiRequest<'a, InitiateCallResult> {
        self.client
            .op_body(
                http::Method::POST,
                format!(
                    "/texml/Accounts/{}/Calls",
                    crate::transport::pct(account_sid)
                ),
            )
            .json(&body)
    }

    /// Fetch a call
    ///
    /// `GET /texml/Accounts/{account_sid}/Calls/{call_sid}`
    pub fn get_texml_call(
        &self,
        account_sid: &str,
        call_sid: &str,
    ) -> crate::ApiRequest<'a, CallResource> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/texml/Accounts/{}/Calls/{}",
                crate::transport::pct(account_sid),
                crate::transport::pct(call_sid)
            ),
        )
    }

    /// Update call
    ///
    /// `POST /texml/Accounts/{account_sid}/Calls/{call_sid}`
    pub fn update_texml_call(
        &self,
        account_sid: &str,
        call_sid: &str,
    ) -> crate::ApiRequest<'a, CallResource> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/texml/Accounts/{}/Calls/{}",
                crate::transport::pct(account_sid),
                crate::transport::pct(call_sid)
            ),
        )
    }

    /// Fetch recordings for a call
    ///
    /// `GET /texml/Accounts/{account_sid}/Calls/{call_sid}/Recordings.json`
    pub fn fetch_te_xml_call_recordings(
        &self,
        account_sid: &str,
        call_sid: &str,
    ) -> crate::ApiRequest<'a, TexmlGetCallRecordingsResponseBody> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/texml/Accounts/{}/Calls/{}/Recordings.json",
                crate::transport::pct(account_sid),
                crate::transport::pct(call_sid)
            ),
        )
    }

    /// Request recording for a call
    ///
    /// `POST /texml/Accounts/{account_sid}/Calls/{call_sid}/Recordings.json`
    pub fn start_te_xml_call_recording(
        &self,
        account_sid: &str,
        call_sid: &str,
    ) -> crate::ApiRequest<'a, TexmlCreateCallRecordingResponseBody> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/texml/Accounts/{}/Calls/{}/Recordings.json",
                crate::transport::pct(account_sid),
                crate::transport::pct(call_sid)
            ),
        )
    }

    /// Update recording on a call
    ///
    /// `POST /texml/Accounts/{account_sid}/Calls/{call_sid}/Recordings/{recording_sid}.json`
    pub fn update_te_xml_call_recording(
        &self,
        account_sid: &str,
        call_sid: &str,
        recording_sid: &str,
    ) -> crate::ApiRequest<'a, TexmlCreateCallRecordingResponseBody> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/texml/Accounts/{}/Calls/{}/Recordings/{}.json",
                crate::transport::pct(account_sid),
                crate::transport::pct(call_sid),
                crate::transport::pct(recording_sid)
            ),
        )
    }

    /// Request siprec session for a call
    ///
    /// `POST /texml/Accounts/{account_sid}/Calls/{call_sid}/Siprec.json`
    pub fn start_te_xml_siprec_session(
        &self,
        account_sid: &str,
        call_sid: &str,
    ) -> crate::ApiRequest<'a, TexmlCreateSiprecSessionResponseBody> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/texml/Accounts/{}/Calls/{}/Siprec.json",
                crate::transport::pct(account_sid),
                crate::transport::pct(call_sid)
            ),
        )
    }

    /// Updates siprec session for a call
    ///
    /// `POST /texml/Accounts/{account_sid}/Calls/{call_sid}/Siprec/{siprec_sid}.json`
    pub fn update_te_xml_siprec_session(
        &self,
        account_sid: &str,
        call_sid: &str,
        siprec_sid: &str,
    ) -> crate::ApiRequest<'a, TexmlUpdateSiprecSessionResponseBody> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/texml/Accounts/{}/Calls/{}/Siprec/{}.json",
                crate::transport::pct(account_sid),
                crate::transport::pct(call_sid),
                crate::transport::pct(siprec_sid)
            ),
        )
    }

    /// Start streaming media from a call.
    ///
    /// `POST /texml/Accounts/{account_sid}/Calls/{call_sid}/Streams.json`
    pub fn start_te_xml_call_streaming(
        &self,
        account_sid: &str,
        call_sid: &str,
    ) -> crate::ApiRequest<'a, TexmlCreateCallStreamingResponseBody> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/texml/Accounts/{}/Calls/{}/Streams.json",
                crate::transport::pct(account_sid),
                crate::transport::pct(call_sid)
            ),
        )
    }

    /// Update streaming on a call
    ///
    /// `POST /texml/Accounts/{account_sid}/Calls/{call_sid}/Streams/{streaming_sid}.json`
    pub fn update_te_xml_call_streaming(
        &self,
        account_sid: &str,
        call_sid: &str,
        streaming_sid: &str,
    ) -> crate::ApiRequest<'a, TexmlUpdateCallStreamingResponseBody> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/texml/Accounts/{}/Calls/{}/Streams/{}.json",
                crate::transport::pct(account_sid),
                crate::transport::pct(call_sid),
                crate::transport::pct(streaming_sid)
            ),
        )
    }

    /// List conference resources
    ///
    /// `GET /texml/Accounts/{account_sid}/Conferences`
    pub fn get_texml_conferences(
        &self,
        account_sid: &str,
        params: GetTexmlConferencesParams,
    ) -> crate::ApiRequest<'a, ConferenceResourceIndex> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/texml/Accounts/{}/Conferences",
                    crate::transport::pct(account_sid)
                ),
            )
            .query(&params)
    }

    /// Fetch a conference resource
    ///
    /// `GET /texml/Accounts/{account_sid}/Conferences/{conference_sid}`
    pub fn get_texml_conference(
        &self,
        account_sid: &str,
        conference_sid: &str,
    ) -> crate::ApiRequest<'a, ConferenceResource> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/texml/Accounts/{}/Conferences/{}",
                crate::transport::pct(account_sid),
                crate::transport::pct(conference_sid)
            ),
        )
    }

    /// Update a conference resource
    ///
    /// `POST /texml/Accounts/{account_sid}/Conferences/{conference_sid}`
    pub fn update_texml_conference(
        &self,
        account_sid: &str,
        conference_sid: &str,
    ) -> crate::ApiRequest<'a, ConferenceResource> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/texml/Accounts/{}/Conferences/{}",
                crate::transport::pct(account_sid),
                crate::transport::pct(conference_sid)
            ),
        )
    }

    /// List conference participants
    ///
    /// `GET /texml/Accounts/{account_sid}/Conferences/{conference_sid}/Participants`
    pub fn get_texml_conference_participants(
        &self,
        account_sid: &str,
        conference_sid: &str,
    ) -> crate::ApiRequest<'a, ParticipantResourceIndex> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/texml/Accounts/{}/Conferences/{}/Participants",
                crate::transport::pct(account_sid),
                crate::transport::pct(conference_sid)
            ),
        )
    }

    /// Dial a new conference participant
    ///
    /// `POST /texml/Accounts/{account_sid}/Conferences/{conference_sid}/Participants`
    pub fn dial_texml_conference_participant(
        &self,
        account_sid: &str,
        conference_sid: &str,
    ) -> crate::ApiRequest<'a, NewParticipantResource> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/texml/Accounts/{}/Conferences/{}/Participants",
                crate::transport::pct(account_sid),
                crate::transport::pct(conference_sid)
            ),
        )
    }

    /// Get conference participant resource
    ///
    /// `GET /texml/Accounts/{account_sid}/Conferences/{conference_sid}/Participants/{call_sid_or_participant_label}`
    pub fn get_texml_conference_participant(
        &self,
        account_sid: &str,
        conference_sid: &str,
        call_sid_or_participant_label: &str,
    ) -> crate::ApiRequest<'a, ParticipantResource> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/texml/Accounts/{}/Conferences/{}/Participants/{}",
                crate::transport::pct(account_sid),
                crate::transport::pct(conference_sid),
                crate::transport::pct(call_sid_or_participant_label)
            ),
        )
    }

    /// Update a conference participant
    ///
    /// `POST /texml/Accounts/{account_sid}/Conferences/{conference_sid}/Participants/{call_sid_or_participant_label}`
    pub fn update_texml_conference_participant(
        &self,
        account_sid: &str,
        conference_sid: &str,
        call_sid_or_participant_label: &str,
    ) -> crate::ApiRequest<'a, ParticipantResource> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/texml/Accounts/{}/Conferences/{}/Participants/{}",
                crate::transport::pct(account_sid),
                crate::transport::pct(conference_sid),
                crate::transport::pct(call_sid_or_participant_label)
            ),
        )
    }

    /// Delete a conference participant
    ///
    /// `DELETE /texml/Accounts/{account_sid}/Conferences/{conference_sid}/Participants/{call_sid_or_participant_label}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_texml_conference_participant(
        &self,
        account_sid: &str,
        conference_sid: &str,
        call_sid_or_participant_label: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/texml/Accounts/{}/Conferences/{}/Participants/{}",
                crate::transport::pct(account_sid),
                crate::transport::pct(conference_sid),
                crate::transport::pct(call_sid_or_participant_label)
            ),
        )
    }

    /// List conference recordings
    ///
    /// `GET /texml/Accounts/{account_sid}/Conferences/{conference_sid}/Recordings`
    pub fn get_texml_conference_recordings(
        &self,
        account_sid: &str,
        conference_sid: &str,
    ) -> crate::ApiRequest<'a, ConferenceRecordingResourceIndex> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/texml/Accounts/{}/Conferences/{}/Recordings",
                crate::transport::pct(account_sid),
                crate::transport::pct(conference_sid)
            ),
        )
    }

    /// Fetch recordings for a conference
    ///
    /// `GET /texml/Accounts/{account_sid}/Conferences/{conference_sid}/Recordings.json`
    pub fn fetch_te_xml_conference_recordings(
        &self,
        account_sid: &str,
        conference_sid: &str,
    ) -> crate::ApiRequest<'a, TexmlGetCallRecordingsResponseBody> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/texml/Accounts/{}/Conferences/{}/Recordings.json",
                crate::transport::pct(account_sid),
                crate::transport::pct(conference_sid)
            ),
        )
    }

    /// List queue resources
    ///
    /// `GET /texml/Accounts/{account_sid}/Queues`
    pub fn get_texml_queues(
        &self,
        account_sid: &str,
        params: GetTexmlQueuesParams,
    ) -> crate::ApiRequest<'a, QueueResourceIndex> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/texml/Accounts/{}/Queues",
                    crate::transport::pct(account_sid)
                ),
            )
            .query(&params)
    }

    /// Create a new queue
    ///
    /// `POST /texml/Accounts/{account_sid}/Queues`
    pub fn create_texml_queue(&self, account_sid: &str) -> crate::ApiRequest<'a, QueueResource> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/texml/Accounts/{}/Queues",
                crate::transport::pct(account_sid)
            ),
        )
    }

    /// Fetch a queue resource
    ///
    /// `GET /texml/Accounts/{account_sid}/Queues/{queue_sid}`
    pub fn get_texml_queue(
        &self,
        account_sid: &str,
        queue_sid: &str,
    ) -> crate::ApiRequest<'a, QueueResource> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/texml/Accounts/{}/Queues/{}",
                crate::transport::pct(account_sid),
                crate::transport::pct(queue_sid)
            ),
        )
    }

    /// Update a queue resource
    ///
    /// `POST /texml/Accounts/{account_sid}/Queues/{queue_sid}`
    pub fn update_texml_queue(
        &self,
        account_sid: &str,
        queue_sid: &str,
    ) -> crate::ApiRequest<'a, QueueResource> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/texml/Accounts/{}/Queues/{}",
                crate::transport::pct(account_sid),
                crate::transport::pct(queue_sid)
            ),
        )
    }

    /// Delete a queue resource
    ///
    /// `DELETE /texml/Accounts/{account_sid}/Queues/{queue_sid}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_texml_queue(
        &self,
        account_sid: &str,
        queue_sid: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/texml/Accounts/{}/Queues/{}",
                crate::transport::pct(account_sid),
                crate::transport::pct(queue_sid)
            ),
        )
    }

    /// Fetch multiple recording resources
    ///
    /// `GET /texml/Accounts/{account_sid}/Recordings.json`
    pub fn get_te_xml_call_recordings(
        &self,
        account_sid: &str,
        params: GetTeXmlCallRecordingsParams,
    ) -> crate::ApiRequest<'a, TexmlGetCallRecordingsResponseBody> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/texml/Accounts/{}/Recordings.json",
                    crate::transport::pct(account_sid)
                ),
            )
            .query(&params)
    }

    /// Fetch recording resource
    ///
    /// `GET /texml/Accounts/{account_sid}/Recordings/{recording_sid}.json`
    pub fn get_te_xml_call_recording(
        &self,
        account_sid: &str,
        recording_sid: &str,
    ) -> crate::ApiRequest<'a, TexmlGetCallRecordingResponseBody> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/texml/Accounts/{}/Recordings/{}.json",
                crate::transport::pct(account_sid),
                crate::transport::pct(recording_sid)
            ),
        )
    }

    /// Delete recording resource
    ///
    /// `DELETE /texml/Accounts/{account_sid}/Recordings/{recording_sid}.json`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_te_xml_call_recording(
        &self,
        account_sid: &str,
        recording_sid: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/texml/Accounts/{}/Recordings/{}.json",
                crate::transport::pct(account_sid),
                crate::transport::pct(recording_sid)
            ),
        )
    }

    /// List recording transcriptions
    ///
    /// `GET /texml/Accounts/{account_sid}/Transcriptions.json`
    pub fn get_te_xml_recording_transcriptions(
        &self,
        account_sid: &str,
        params: GetTeXmlRecordingTranscriptionsParams,
    ) -> crate::ApiRequest<'a, GetTeXmlRecordingTranscriptionsResponse> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/texml/Accounts/{}/Transcriptions.json",
                    crate::transport::pct(account_sid)
                ),
            )
            .query(&params)
    }

    /// Fetch a recording transcription resource
    ///
    /// `GET /texml/Accounts/{account_sid}/Transcriptions/{recording_transcription_sid}.json`
    pub fn get_te_xml_recording_transcription(
        &self,
        account_sid: &str,
        recording_transcription_sid: &str,
    ) -> crate::ApiRequest<'a, TexmlRecordingTranscription> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/texml/Accounts/{}/Transcriptions/{}.json",
                crate::transport::pct(account_sid),
                crate::transport::pct(recording_transcription_sid)
            ),
        )
    }

    /// Delete a recording transcription
    ///
    /// `DELETE /texml/Accounts/{account_sid}/Transcriptions/{recording_transcription_sid}.json`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_te_xml_recording_transcription(
        &self,
        account_sid: &str,
        recording_transcription_sid: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/texml/Accounts/{}/Transcriptions/{}.json",
                crate::transport::pct(account_sid),
                crate::transport::pct(recording_transcription_sid)
            ),
        )
    }

    /// Initiate an outbound AI call
    ///
    /// `POST /texml/ai_calls/{connection_id}`
    pub fn initiate_texml_ai_call(
        &self,
        connection_id: &str,
        body: InitiateAiCallRequest,
    ) -> crate::ApiRequest<'a, InitiateAiCallResult> {
        self.client
            .op_body(
                http::Method::POST,
                format!("/texml/ai_calls/{}", crate::transport::pct(connection_id)),
            )
            .json(&body)
    }

    /// Create a TeXML secret
    ///
    /// `POST /texml/secrets`
    pub fn create_texml_secret(
        &self,
        body: CreateTeXmlSecretRequest,
    ) -> crate::ApiRequest<'a, CreateTeXmlSecretResult> {
        self.client
            .op_data(http::Method::POST, "/texml/secrets")
            .json(&body)
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type AccountSid = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type CallControlId = serde_json::Value;

/// Generated from the OpenAPI schema for `CallResource`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CallResource {
    /// The id of the account the resource belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_sid: Option<String>,
    /// The value of the answering machine detection result, if this feature was enabled for the call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answered_by: Option<CallResourceAnsweredBy>,
    /// Caller ID, if present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caller_name: Option<String>,
    /// The timestamp of when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_created: Option<String>,
    /// The timestamp of when the resource was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_updated: Option<String>,
    /// The direction of this call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<CallResourceDirection>,
    /// The duration of this call, given in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<String>,
    /// The end time of this call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
    /// The phone number or SIP address that made this call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The from number formatted for display.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_formatted: Option<String>,
    /// The price of this call, the currency is specified in the price_unit field. Only populated when the call cost feature is enabled for the account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<String>,
    /// The unit in which the price is given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_unit: Option<String>,
    /// The identifier of this call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sid: Option<String>,
    /// The start time of this call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// The status of this call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<CallResourceStatus>,
    /// The phone number or SIP address that received this call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// The to number formatted for display.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_formatted: Option<String>,
    /// The relative URI for this call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

crate::open_enum! {
    /// The value of the answering machine detection result, if this feature was enabled for the call.
    pub enum CallResourceAnsweredBy {
        /// `human`.
        Human => "human",
        /// `machine`.
        Machine => "machine",
        /// `not_sure`.
        NotSure => "not_sure",
    }
}

crate::open_enum! {
    /// The direction of this call.
    pub enum CallResourceDirection {
        /// `inbound`.
        Inbound => "inbound",
        /// `outbound`.
        Outbound => "outbound",
    }
}

/// Generated from the OpenAPI schema for `CallResourceIndex`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CallResourceIndex {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calls: Option<Vec<CallResource>>,
    /// The number of the last element on the page, zero-indexed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<i64>,
    /// /v2/texml/Accounts/61bf923e-5e4d-4595-a110-56190ea18a1b/Calls.json?Page=0&PageSize=1
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_page_uri: Option<String>,
    /// /v2/texml/Accounts/61bf923e-5e4d-4595-a110-56190ea18a1b/Calls.json?Page=1&PageSize=1&PageToken=MTY4AjgyNDkwNzIxMQ
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page_uri: Option<String>,
    /// Current page number, zero-indexed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// The number of items on the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// The number of the first element on the page, zero-indexed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<i64>,
    /// The URI of the current page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

crate::open_enum! {
    /// The status of this call.
    pub enum CallResourceStatus {
        /// `ringing`.
        Ringing => "ringing",
        /// `in-progress`.
        InProgress => "in-progress",
        /// `canceled`.
        Canceled => "canceled",
        /// `completed`.
        Completed => "completed",
        /// `failed`.
        Failed => "failed",
        /// `busy`.
        Busy => "busy",
        /// `no-answer`.
        NoAnswer => "no-answer",
    }
}

/// Generated from the OpenAPI schema for `ConferenceRecordingResource`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConferenceRecordingResource {
    /// The id of the account the resource belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_sid: Option<String>,
    /// The identifier of the related participant's call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_sid: Option<String>,
    /// The number of channels in the recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<i64>,
    /// The identifier of the related conference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conference_sid: Option<String>,
    /// The timestamp of when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_created: Option<String>,
    /// The timestamp of when the resource was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_updated: Option<String>,
    /// Duratin of the recording in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    /// The recording error, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    /// The URL to use to download the recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_url: Option<String>,
    /// The unique identifier of the recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sid: Option<String>,
    /// How the recording was started.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<ConferenceRecordingResourceSource>,
    /// The timestamp of when the recording was started.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// The status of the recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ConferenceRecordingResourceStatus>,
    /// A list of related resources identified by their relative URIs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subresource_uris: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// The relative URI for this recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

/// Generated from the OpenAPI schema for `ConferenceRecordingResourceIndex`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConferenceRecordingResourceIndex {
    /// The number of the last element on the page, zero-indexed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<i64>,
    /// /v2/texml/Accounts/61bf923e-5e4d-4595-a110-56190ea18a1b/Conferences/6dc6cc1a-1ba1-4351-86b8-4c22c95cd98f/Recordings.json?page=0&pagesize=20
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_page_uri: Option<String>,
    /// /v2/texml/Accounts/61bf923e-5e4d-4595-a110-56190ea18a1b/Conferences/6dc6cc1a-1ba1-4351-86b8-4c22c95cd98f/Recordings.json?Page=1&PageSize=1&PageToken=MTY4AjgyNDkwNzIxMQ
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page_uri: Option<String>,
    /// Current page number, zero-indexed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// The number of items on the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// List of participant resources.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub participants: Option<Vec<std::collections::HashMap<String, serde_json::Value>>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recordings: Option<Vec<ConferenceRecordingResource>>,
    /// The number of the first element on the page, zero-indexed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<i64>,
    /// The URI of the current page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

crate::open_enum! {
    /// How the recording was started.
    pub enum ConferenceRecordingResourceSource {
        /// `DialVerb`.
        DialVerb => "DialVerb",
        /// `Conference`.
        Conference => "Conference",
        /// `OutboundAPI`.
        OutboundApi => "OutboundAPI",
        /// `Trunking`.
        Trunking => "Trunking",
        /// `RecordVerb`.
        RecordVerb => "RecordVerb",
        /// `StartCallRecordingAPI`.
        StartCallRecordingApi => "StartCallRecordingAPI",
        /// `StartConferenceRecordingAPI`.
        StartConferenceRecordingApi => "StartConferenceRecordingAPI",
    }
}

crate::open_enum! {
    /// The status of the recording.
    pub enum ConferenceRecordingResourceStatus {
        /// `processing`.
        Processing => "processing",
        /// `absent`.
        Absent => "absent",
        /// `completed`.
        Completed => "completed",
        /// `deleted`.
        Deleted => "deleted",
    }
}

/// Generated from the OpenAPI schema for `ConferenceResource`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConferenceResource {
    /// The id of the account the resource belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_sid: Option<String>,
    /// The version of the API that was used to make the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_version: Option<String>,
    /// Caller ID, if present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_sid_ending_conference: Option<String>,
    /// The timestamp of when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_created: Option<String>,
    /// The timestamp of when the resource was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_updated: Option<String>,
    /// A string that you assigned to describe this conference room.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub friendly_name: Option<String>,
    /// The reason why a conference ended. When a conference is in progress, will be null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason_conference_ended: Option<ConferenceResourceReasonConferenceEnded>,
    /// A string representing the region where the conference is hosted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// The unique identifier of the conference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sid: Option<String>,
    /// The status of this conference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ConferenceResourceStatus>,
    /// A list of related resources identified by their relative URIs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subresource_uris: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// The relative URI for this conference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

/// Generated from the OpenAPI schema for `ConferenceResourceIndex`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConferenceResourceIndex {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conferences: Option<Vec<ConferenceResource>>,
    /// The number of the last element on the page, zero-indexed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<i64>,
    /// /v2/texml/Accounts/61bf923e-5e4d-4595-a110-56190ea18a1b/Conferences.json?Page=0&PageSize=1
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_page_uri: Option<String>,
    /// /v2/texml/Accounts/61bf923e-5e4d-4595-a110-56190ea18a1b/Conferences.json?Page=1&PageSize=1&PageToken=MTY4AjgyNDkwNzIxMQ
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page_uri: Option<String>,
    /// Current page number, zero-indexed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// The number of items on the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// The number of the first element on the page, zero-indexed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<i64>,
    /// The URI of the current page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

crate::open_enum! {
    /// The reason why a conference ended. When a conference is in progress, will be null.
    pub enum ConferenceResourceReasonConferenceEnded {
        /// `participant-with-end-conference-on-exit-left`.
        ParticipantWithEndConferenceOnExitLeft => "participant-with-end-conference-on-exit-left",
        /// `last-participant-left`.
        LastParticipantLeft => "last-participant-left",
        /// `conference-ended-via-api`.
        ConferenceEndedViaApi => "conference-ended-via-api",
        /// `time-exceeded`.
        TimeExceeded => "time-exceeded",
    }
}

crate::open_enum! {
    /// The status of this conference.
    pub enum ConferenceResourceStatus {
        /// `init`.
        Init => "init",
        /// `in-progress`.
        InProgress => "in-progress",
        /// `completed`.
        Completed => "completed",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type ConferenceSid = serde_json::Value;

/// Generated from the OpenAPI schema for `CreateTeXmlSecretRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateTeXmlSecretRequest {
    /// Name used as a reference for the secret, if the name already exists within the account its value will be replaced
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Secret value which will be used when rendering the TeXML template
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

/// Generated from the OpenAPI schema for `CreateTeXmlSecretResult`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateTeXmlSecretResult {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<CreateTeXmlSecretResultValue>,
}

crate::open_enum! {
    /// Values of `CreateTeXmlSecretResultValue` (open enum).
    pub enum CreateTeXmlSecretResultValue {
        /// `REDACTED`.
        Redacted => "REDACTED",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type DateTimeRfc2822 = serde_json::Value;

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetTeXmlCallRecordingsParams {
    /// The number of the page to be displayed, zero-indexed, should be used in conjuction with PageToken.
    #[serde(rename = "Page", skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// The number of records to be displayed on a page
    #[serde(rename = "PageSize", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Filters recording by the creation date. Expected format is ISO8601 date or date-time, ie. {YYYY}-{MM}-{DD} or {YYYY}-{MM}-{DD}T{hh}:{mm}:{ss}Z. Also accepts inequality operators, e.g. DateCreated\>=2023-05-22.
    #[serde(rename = "DateCreated", skip_serializing_if = "Option::is_none")]
    pub date_created: Option<chrono::DateTime<chrono::Utc>>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetTeXmlRecordingTranscriptionsParams {
    /// Used to request the next page of results.
    #[serde(rename = "PageToken", skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
    /// The number of records to be displayed on a page
    #[serde(rename = "PageSize", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

/// Generated from the OpenAPI schema for `GetTeXmlRecordingTranscriptionsResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GetTeXmlRecordingTranscriptionsResponse {
    /// The number of the last element on the page, zero-indexed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<i64>,
    /// Relative uri to the first page of the query results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_page_uri: Option<String>,
    /// Relative uri to the next page of the query results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page_uri: Option<String>,
    /// Current page number, zero-indexed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// The number of items on the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Relative uri to the previous page of the query results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_page_uri: Option<String>,
    /// The number of the first element on the page, zero-indexed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcriptions: Option<Vec<TexmlRecordingTranscription>>,
    /// The URI of the current page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetTexmlCallsParams {
    /// The number of the page to be displayed, zero-indexed, should be used in conjuction with PageToken.
    #[serde(rename = "Page", skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// The number of records to be displayed on a page
    #[serde(rename = "PageSize", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Used to request the next page of results.
    #[serde(rename = "PageToken", skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
    /// Filters calls by the to number.
    #[serde(rename = "To", skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Filters calls by the from number.
    #[serde(rename = "From", skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Filters calls by status.
    #[serde(rename = "Status", skip_serializing_if = "Option::is_none")]
    pub status: Option<GetTexmlCallsParamsStatus>,
    /// Filters calls by their start date. Expected format is YYYY-MM-DD.
    #[serde(rename = "StartTime", skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// Filters calls by their start date (after). Expected format is YYYY-MM-DD
    #[serde(rename = "StartTime_gt", skip_serializing_if = "Option::is_none")]
    pub start_time_gt: Option<String>,
    /// Filters calls by their start date (before). Expected format is YYYY-MM-DD
    #[serde(rename = "StartTime_lt", skip_serializing_if = "Option::is_none")]
    pub start_time_lt: Option<String>,
    /// Filters calls by their end date. Expected format is YYYY-MM-DD
    #[serde(rename = "EndTime", skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
    /// Filters calls by their end date (after). Expected format is YYYY-MM-DD
    #[serde(rename = "EndTime_gt", skip_serializing_if = "Option::is_none")]
    pub end_time_gt: Option<String>,
    /// Filters calls by their end date (before). Expected format is YYYY-MM-DD
    #[serde(rename = "EndTime_lt", skip_serializing_if = "Option::is_none")]
    pub end_time_lt: Option<String>,
}

crate::open_enum! {
    /// Values of `GetTexmlCallsParamsStatus` (open enum).
    pub enum GetTexmlCallsParamsStatus {
        /// `canceled`.
        Canceled => "canceled",
        /// `completed`.
        Completed => "completed",
        /// `failed`.
        Failed => "failed",
        /// `busy`.
        Busy => "busy",
        /// `no-answer`.
        NoAnswer => "no-answer",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetTexmlConferencesParams {
    /// The number of the page to be displayed, zero-indexed, should be used in conjuction with PageToken.
    #[serde(rename = "Page", skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// The number of records to be displayed on a page
    #[serde(rename = "PageSize", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Used to request the next page of results.
    #[serde(rename = "PageToken", skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
    /// Filters conferences by their friendly name.
    #[serde(rename = "FriendlyName", skip_serializing_if = "Option::is_none")]
    pub friendly_name: Option<String>,
    /// Filters conferences by status.
    #[serde(rename = "Status", skip_serializing_if = "Option::is_none")]
    pub status: Option<GetTexmlConferencesParamsStatus>,
    /// Filters conferences by the creation date. Expected format is YYYY-MM-DD. Also accepts inequality operators, e.g. DateCreated\>=2023-05-22.
    #[serde(rename = "DateCreated", skip_serializing_if = "Option::is_none")]
    pub date_created: Option<String>,
    /// Filters conferences by the time they were last updated. Expected format is YYYY-MM-DD. Also accepts inequality operators, e.g. DateUpdated\>=2023-05-22.
    #[serde(rename = "DateUpdated", skip_serializing_if = "Option::is_none")]
    pub date_updated: Option<String>,
}

crate::open_enum! {
    /// Values of `GetTexmlConferencesParamsStatus` (open enum).
    pub enum GetTexmlConferencesParamsStatus {
        /// `init`.
        Init => "init",
        /// `in-progress`.
        InProgress => "in-progress",
        /// `completed`.
        Completed => "completed",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetTexmlQueuesParams {
    /// The number of the page to be displayed, zero-indexed, should be used in conjuction with PageToken.
    #[serde(rename = "Page", skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// The number of records to be displayed on a page
    #[serde(rename = "PageSize", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Used to request the next page of results.
    #[serde(rename = "PageToken", skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
    /// Filters conferences by the creation date. Expected format is YYYY-MM-DD. Also accepts inequality operators, e.g. DateCreated\>=2023-05-22.
    #[serde(rename = "DateCreated", skip_serializing_if = "Option::is_none")]
    pub date_created: Option<String>,
    /// Filters conferences by the time they were last updated. Expected format is YYYY-MM-DD. Also accepts inequality operators, e.g. DateUpdated\>=2023-05-22.
    #[serde(rename = "DateUpdated", skip_serializing_if = "Option::is_none")]
    pub date_updated: Option<String>,
}

/// Generated from the OpenAPI schema for `InitiateAiCallRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InitiateAiCallRequest {
    /// Key-value map of dynamic variables to pass to the AI assistant.
    #[serde(
        rename = "AIAssistantDynamicVariables",
        skip_serializing_if = "Option::is_none"
    )]
    pub ai_assistant_dynamic_variables:
        Option<std::collections::HashMap<String, serde_json::Value>>,
    /// The ID of the AI assistant to use for the call.
    #[serde(rename = "AIAssistantId", skip_serializing_if = "Option::is_none")]
    pub ai_assistant_id: Option<String>,
    /// The version of the AI assistant to use.
    #[serde(rename = "AIAssistantVersion", skip_serializing_if = "Option::is_none")]
    pub ai_assistant_version: Option<String>,
    /// Select whether to perform answering machine detection in the background. By default execution is blocked until Answering Machine Detection is completed.
    #[serde(rename = "AsyncAmd", skip_serializing_if = "Option::is_none")]
    pub async_amd: Option<bool>,
    /// URL destination for Telnyx to send AMD callback events to for the call.
    #[serde(
        rename = "AsyncAmdStatusCallback",
        skip_serializing_if = "Option::is_none"
    )]
    pub async_amd_status_callback: Option<String>,
    /// HTTP request type used for `AsyncAmdStatusCallback`.
    #[serde(
        rename = "AsyncAmdStatusCallbackMethod",
        skip_serializing_if = "Option::is_none"
    )]
    pub async_amd_status_callback_method: Option<InitiateAiCallRequestAsyncAmdStatusCallbackMethod>,
    /// To be used as the caller id name (SIP From Display Name) presented to the destination (`To` number). The string should have a maximum of 128 characters, containing only letters, numbers, spaces, and `-_~!.+` special characters. If omitted, the display name will be the same as the number in the `From`…
    #[serde(rename = "CallerId", skip_serializing_if = "Option::is_none")]
    pub caller_id: Option<String>,
    /// URL destination for Telnyx to send AI conversation callback events for this call. Events include `conversation_created` and `conversation_ended`.
    #[serde(
        rename = "ConversationCallback",
        skip_serializing_if = "Option::is_none"
    )]
    pub conversation_callback: Option<String>,
    /// HTTP request type used for `ConversationCallback` and `ConversationCallbacks`.
    #[serde(
        rename = "ConversationCallbackMethod",
        skip_serializing_if = "Option::is_none"
    )]
    pub conversation_callback_method: Option<InitiateAiCallRequestConversationCallbackMethod>,
    /// Array of URL destinations for AI conversation callback events for this call. Events include `conversation_created` and `conversation_ended`.
    #[serde(
        rename = "ConversationCallbacks",
        skip_serializing_if = "Option::is_none"
    )]
    pub conversation_callbacks: Option<Vec<String>>,
    /// Custom HTTP headers to be sent with the call. Each header should be an object with 'name' and 'value' properties.
    #[serde(rename = "CustomHeaders", skip_serializing_if = "Option::is_none")]
    pub custom_headers: Option<Vec<InitiateAiCallRequestCustomHeadersItem>>,
    /// Allows you to choose between Regular, Premium, and PremiumCallScreening detections. See `https://developers.telnyx.com/docs/voice/programmable-voice/answering-machine-detection`
    #[serde(rename = "DetectionMode", skip_serializing_if = "Option::is_none")]
    pub detection_mode: Option<InitiateAiCallRequestDetectionMode>,
    /// The phone number of the party initiating the call. Phone numbers are formatted with a `+` and country code.
    #[serde(rename = "From", skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Enables Answering Machine Detection.
    #[serde(rename = "MachineDetection", skip_serializing_if = "Option::is_none")]
    pub machine_detection: Option<InitiateAiCallRequestMachineDetection>,
    /// Silence duration threshold after a call screening prompt before ending prompt detection, in milliseconds. Used when `DetectionMode` is `PremiumCallScreening`.
    #[serde(
        rename = "MachineDetectionPromptEndTimeout",
        skip_serializing_if = "Option::is_none"
    )]
    pub machine_detection_prompt_end_timeout: Option<i64>,
    /// If initial silence duration is greater than this value, consider it a machine. Ignored when `premium` detection is used.
    #[serde(
        rename = "MachineDetectionSilenceTimeout",
        skip_serializing_if = "Option::is_none"
    )]
    pub machine_detection_silence_timeout: Option<i64>,
    /// Silence duration threshold after a greeting message or voice for it be considered human. Ignored when `premium` detection is used.
    #[serde(
        rename = "MachineDetectionSpeechEndThreshold",
        skip_serializing_if = "Option::is_none"
    )]
    pub machine_detection_speech_end_threshold: Option<i64>,
    /// Maximum threshold of a human greeting. If greeting longer than this value, considered machine. Ignored when `premium` detection is used.
    #[serde(
        rename = "MachineDetectionSpeechThreshold",
        skip_serializing_if = "Option::is_none"
    )]
    pub machine_detection_speech_threshold: Option<i64>,
    /// Maximum timeout threshold in milliseconds for overall detection.
    #[serde(
        rename = "MachineDetectionTimeout",
        skip_serializing_if = "Option::is_none"
    )]
    pub machine_detection_timeout: Option<i64>,
    /// A string of passport identifiers to associate with the call.
    #[serde(rename = "Passports", skip_serializing_if = "Option::is_none")]
    pub passports: Option<String>,
    /// The list of comma-separated codecs to be offered on a call.
    #[serde(rename = "PreferredCodecs", skip_serializing_if = "Option::is_none")]
    pub preferred_codecs: Option<String>,
    /// Whether to record the entire participant's call leg. Defaults to `false`.
    #[serde(rename = "Record", skip_serializing_if = "Option::is_none")]
    pub record: Option<bool>,
    /// The number of channels in the final recording. Defaults to `mono`.
    #[serde(rename = "RecordingChannels", skip_serializing_if = "Option::is_none")]
    pub recording_channels: Option<InitiateAiCallRequestRecordingChannels>,
    /// The URL the recording callbacks will be sent to.
    #[serde(
        rename = "RecordingStatusCallback",
        skip_serializing_if = "Option::is_none"
    )]
    pub recording_status_callback: Option<String>,
    /// The changes to the recording's state that should generate a call to `RecordingStatusCallback`. Can be: `in-progress`, `completed` and `absent`. Separate multiple values with a space. Defaults to `completed`.
    #[serde(
        rename = "RecordingStatusCallbackEvent",
        skip_serializing_if = "Option::is_none"
    )]
    pub recording_status_callback_event: Option<String>,
    /// HTTP request type used for `RecordingStatusCallback`. Defaults to `POST`.
    #[serde(
        rename = "RecordingStatusCallbackMethod",
        skip_serializing_if = "Option::is_none"
    )]
    pub recording_status_callback_method:
        Option<InitiateAiCallRequestRecordingStatusCallbackMethod>,
    /// The number of seconds that Telnyx will wait for the recording to be stopped if silence is detected. The timer only starts when the speech is detected. The minimum value is 0. The default value is 0 (infinite).
    #[serde(rename = "RecordingTimeout", skip_serializing_if = "Option::is_none")]
    pub recording_timeout: Option<i64>,
    /// The audio track to record for the call. The default is `both`.
    #[serde(rename = "RecordingTrack", skip_serializing_if = "Option::is_none")]
    pub recording_track: Option<InitiateAiCallRequestRecordingTrack>,
    /// Undocumented by the spec.
    #[serde(rename = "SendRecordingUrl", skip_serializing_if = "Option::is_none")]
    pub send_recording_url: Option<SendRecordingUrl>,
    /// The password to use for SIP authentication.
    #[serde(rename = "SipAuthPassword", skip_serializing_if = "Option::is_none")]
    pub sip_auth_password: Option<String>,
    /// The username to use for SIP authentication.
    #[serde(rename = "SipAuthUsername", skip_serializing_if = "Option::is_none")]
    pub sip_auth_username: Option<String>,
    /// Defines the SIP region to be used for the call.
    #[serde(rename = "SipRegion", skip_serializing_if = "Option::is_none")]
    pub sip_region: Option<InitiateAiCallRequestSipRegion>,
    /// URL destination for Telnyx to send status callback events for this AI call. When provided, this per-call value overrides the status callback URL configured on the TeXML application/connection.
    #[serde(rename = "StatusCallback", skip_serializing_if = "Option::is_none")]
    pub status_callback: Option<String>,
    /// The status callback events for which Telnyx should send a webhook for this AI call. Multiple events can be defined when separated by a space. Valid values: initiated, ringing, answered, completed, no-answer, busy, canceled, failed, analyzed. When provided, this per-call value overrides the status ca…
    #[serde(
        rename = "StatusCallbackEvent",
        skip_serializing_if = "Option::is_none"
    )]
    pub status_callback_event: Option<String>,
    /// HTTP request type used for `StatusCallback` and `StatusCallbacks` for this AI call. When provided, this per-call value overrides the status callback method configured on the TeXML application/connection.
    #[serde(
        rename = "StatusCallbackMethod",
        skip_serializing_if = "Option::is_none"
    )]
    pub status_callback_method: Option<InitiateAiCallRequestStatusCallbackMethod>,
    /// Array of URL destinations for Telnyx to send status callback events for this AI call. When provided, these per-call values override the status callback URL configured on the TeXML application/connection.
    #[serde(rename = "StatusCallbacks", skip_serializing_if = "Option::is_none")]
    pub status_callbacks: Option<Vec<String>>,
    /// The maximum duration of the call in seconds. The minimum value is 30 and the maximum value is 14400 (4 hours). Default is 14400 seconds.
    #[serde(rename = "TimeLimit", skip_serializing_if = "Option::is_none")]
    pub time_limit: Option<i64>,
    /// The number of seconds to wait for the called party to answer the call before the call is canceled. The minimum value is 5 and the maximum value is 120. Default is 30 seconds.
    #[serde(rename = "Timeout", skip_serializing_if = "Option::is_none")]
    pub timeout: Option<i64>,
    /// The phone number of the called party. Phone numbers are formatted with a `+` and country code.
    #[serde(rename = "To", skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Whether to trim any leading and trailing silence from the recording. Defaults to `trim-silence`.
    #[serde(rename = "Trim", skip_serializing_if = "Option::is_none")]
    pub trim: Option<InitiateAiCallRequestTrim>,
}

crate::open_enum! {
    /// HTTP request type used for `AsyncAmdStatusCallback`.
    pub enum InitiateAiCallRequestAsyncAmdStatusCallbackMethod {
        /// `GET`.
        Get => "GET",
        /// `POST`.
        Post => "POST",
    }
}

crate::open_enum! {
    /// HTTP request type used for `ConversationCallback` and `ConversationCallbacks`.
    pub enum InitiateAiCallRequestConversationCallbackMethod {
        /// `GET`.
        Get => "GET",
        /// `POST`.
        Post => "POST",
    }
}

/// Generated from the OpenAPI schema for `InitiateAiCallRequestCustomHeadersItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InitiateAiCallRequestCustomHeadersItem {
    /// The name of the custom header
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The value of the custom header
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

crate::open_enum! {
    /// Allows you to choose between Regular, Premium, and PremiumCallScreening detections. See `https://developers.telnyx.com/docs/voice/programmable-voice/answering-machine-detection`
    pub enum InitiateAiCallRequestDetectionMode {
        /// `Premium`.
        Premium => "Premium",
        /// `Regular`.
        Regular => "Regular",
        /// `PremiumCallScreening`.
        PremiumCallScreening => "PremiumCallScreening",
    }
}

crate::open_enum! {
    /// Enables Answering Machine Detection.
    pub enum InitiateAiCallRequestMachineDetection {
        /// `Enable`.
        Enable => "Enable",
        /// `Disable`.
        Disable => "Disable",
        /// `DetectMessageEnd`.
        DetectMessageEnd => "DetectMessageEnd",
    }
}

crate::open_enum! {
    /// The number of channels in the final recording. Defaults to `mono`.
    pub enum InitiateAiCallRequestRecordingChannels {
        /// `mono`.
        Mono => "mono",
        /// `dual`.
        Dual => "dual",
    }
}

crate::open_enum! {
    /// HTTP request type used for `RecordingStatusCallback`. Defaults to `POST`.
    pub enum InitiateAiCallRequestRecordingStatusCallbackMethod {
        /// `GET`.
        Get => "GET",
        /// `POST`.
        Post => "POST",
    }
}

crate::open_enum! {
    /// The audio track to record for the call. The default is `both`.
    pub enum InitiateAiCallRequestRecordingTrack {
        /// `inbound`.
        Inbound => "inbound",
        /// `outbound`.
        Outbound => "outbound",
        /// `both`.
        Both => "both",
    }
}

crate::open_enum! {
    /// Defines the SIP region to be used for the call.
    pub enum InitiateAiCallRequestSipRegion {
        /// `US`.
        Us => "US",
        /// `Europe`.
        Europe => "Europe",
        /// `Canada`.
        Canada => "Canada",
        /// `Australia`.
        Australia => "Australia",
        /// `Middle East`.
        MiddleEast => "Middle East",
    }
}

crate::open_enum! {
    /// HTTP request type used for `StatusCallback` and `StatusCallbacks` for this AI call. When provided, this per-call value overrides the status callback method configured on the TeXML application/connection.
    pub enum InitiateAiCallRequestStatusCallbackMethod {
        /// `GET`.
        Get => "GET",
        /// `POST`.
        Post => "POST",
    }
}

crate::open_enum! {
    /// Whether to trim any leading and trailing silence from the recording. Defaults to `trim-silence`.
    pub enum InitiateAiCallRequestTrim {
        /// `trim-silence`.
        TrimSilence => "trim-silence",
        /// `do-not-trim`.
        DoNotTrim => "do-not-trim",
    }
}

/// Generated from the OpenAPI schema for `InitiateAiCallResult`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InitiateAiCallResult {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_sid: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

/// Generated from the OpenAPI schema for `InitiateCallRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InitiateCallRequest {
    /// The ID of the TeXML Application.
    #[serde(rename = "ApplicationSid", skip_serializing_if = "Option::is_none")]
    pub application_sid: Option<String>,
    /// Select whether to perform answering machine detection in the background. By default execution is blocked until Answering Machine Detection is completed.
    #[serde(rename = "AsyncAmd", skip_serializing_if = "Option::is_none")]
    pub async_amd: Option<bool>,
    /// URL destination for Telnyx to send AMD callback events to for the call.
    #[serde(
        rename = "AsyncAmdStatusCallback",
        skip_serializing_if = "Option::is_none"
    )]
    pub async_amd_status_callback: Option<String>,
    /// HTTP request type used for `AsyncAmdStatusCallback`. The default value is inherited from TeXML Application setting.
    #[serde(
        rename = "AsyncAmdStatusCallbackMethod",
        skip_serializing_if = "Option::is_none"
    )]
    pub async_amd_status_callback_method: Option<InitiateCallRequestAsyncAmdStatusCallbackMethod>,
    /// To be used as the caller id name (SIP From Display Name) presented to the destination (`To` number). The string should have a maximum of 128 characters, containing only letters, numbers, spaces, and `-_~!.+` special characters. If ommited, the display name will be the same as the number in the `From`…
    #[serde(rename = "CallerId", skip_serializing_if = "Option::is_none")]
    pub caller_id: Option<String>,
    /// Whether to cancel ongoing playback on `greeting ended` detection. Defaults to `true`.
    #[serde(
        rename = "CancelPlaybackOnDetectMessageEnd",
        skip_serializing_if = "Option::is_none"
    )]
    pub cancel_playback_on_detect_message_end: Option<bool>,
    /// Whether to cancel ongoing playback on `machine` detection. Defaults to `true`.
    #[serde(
        rename = "CancelPlaybackOnMachineDetection",
        skip_serializing_if = "Option::is_none"
    )]
    pub cancel_playback_on_machine_detection: Option<bool>,
    /// Custom HTTP headers to be sent with the call. Each header should be an object with 'name' and 'value' properties.
    #[serde(rename = "CustomHeaders", skip_serializing_if = "Option::is_none")]
    pub custom_headers: Option<Vec<InitiateCallRequestCustomHeadersItem>>,
    /// Enables Deepfake Detection on the dialed call. When enabled, audio from the remote party is analyzed to determine whether the voice is AI-generated. Results are delivered asynchronously via a callback.
    #[serde(rename = "DeepfakeDetection", skip_serializing_if = "Option::is_none")]
    pub deepfake_detection: Option<InitiateCallRequestDeepfakeDetection>,
    /// HTTP request type used for `DeepfakeDetectionCallbackUrl`.
    #[serde(
        rename = "DeepfakeDetectionCallbackMethod",
        skip_serializing_if = "Option::is_none"
    )]
    pub deepfake_detection_callback_method:
        Option<InitiateCallRequestDeepfakeDetectionCallbackMethod>,
    /// URL destination for Telnyx to send deepfake detection callback events to for the call.
    #[serde(
        rename = "DeepfakeDetectionCallbackUrl",
        skip_serializing_if = "Option::is_none"
    )]
    pub deepfake_detection_callback_url: Option<String>,
    /// Allows you to choose between Regular, Premium, and PremiumCallScreening detections. See `https://developers.telnyx.com/docs/voice/programmable-voice/answering-machine-detection`
    #[serde(rename = "DetectionMode", skip_serializing_if = "Option::is_none")]
    pub detection_mode: Option<InitiateCallRequestDetectionMode>,
    /// A failover URL for which Telnyx will retrieve the TeXML call instructions if the `Url` is not responding.
    #[serde(rename = "FallbackUrl", skip_serializing_if = "Option::is_none")]
    pub fallback_url: Option<String>,
    /// The phone number of the party that initiated the call. Phone numbers are formatted with a `+` and country code.
    #[serde(rename = "From", skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Enables Answering Machine Detection.
    #[serde(rename = "MachineDetection", skip_serializing_if = "Option::is_none")]
    pub machine_detection: Option<InitiateCallRequestMachineDetection>,
    /// Silence duration threshold after a call screening prompt before ending prompt detection, in milliseconds. Used when `DetectionMode` is `PremiumCallScreening`.
    #[serde(
        rename = "MachineDetectionPromptEndTimeout",
        skip_serializing_if = "Option::is_none"
    )]
    pub machine_detection_prompt_end_timeout: Option<i64>,
    /// If initial silence duration is greater than this value, consider it a machine. Ignored when `premium` detection is used.
    #[serde(
        rename = "MachineDetectionSilenceTimeout",
        skip_serializing_if = "Option::is_none"
    )]
    pub machine_detection_silence_timeout: Option<i64>,
    /// Silence duration threshold after a greeting message or voice for it be considered human. Ignored when `premium` detection is used.
    #[serde(
        rename = "MachineDetectionSpeechEndThreshold",
        skip_serializing_if = "Option::is_none"
    )]
    pub machine_detection_speech_end_threshold: Option<i64>,
    /// Maximum threshold of a human greeting. If greeting longer than this value, considered machine. Ignored when `premium` detection is used.
    #[serde(
        rename = "MachineDetectionSpeechThreshold",
        skip_serializing_if = "Option::is_none"
    )]
    pub machine_detection_speech_threshold: Option<i64>,
    /// Maximum timeout threshold in milliseconds for overall detection.
    #[serde(
        rename = "MachineDetectionTimeout",
        skip_serializing_if = "Option::is_none"
    )]
    pub machine_detection_timeout: Option<i64>,
    /// Defines whether media should be encrypted on the call. When set to `SRTP`, the call will use Secure Real-time Transport Protocol for media encryption. When set to `DTLS`, the call will use DTLS for media encryption. Only supported for SIP destinations.
    #[serde(rename = "MediaEncryption", skip_serializing_if = "Option::is_none")]
    pub media_encryption: Option<InitiateCallRequestMediaEncryption>,
    /// The list of comma-separated codecs to be offered on a call.
    #[serde(rename = "PreferredCodecs", skip_serializing_if = "Option::is_none")]
    pub preferred_codecs: Option<String>,
    /// Whether to record the entire participant's call leg. Defaults to `false`.
    #[serde(rename = "Record", skip_serializing_if = "Option::is_none")]
    pub record: Option<bool>,
    /// The number of channels in the final recording. Defaults to `mono`.
    #[serde(rename = "RecordingChannels", skip_serializing_if = "Option::is_none")]
    pub recording_channels: Option<InitiateCallRequestRecordingChannels>,
    /// The URL the recording callbacks will be sent to.
    #[serde(
        rename = "RecordingStatusCallback",
        skip_serializing_if = "Option::is_none"
    )]
    pub recording_status_callback: Option<String>,
    /// The changes to the recording's state that should generate a call to `RecoridngStatusCallback`. Can be: `in-progress`, `completed` and `absent`. Separate multiple values with a space. Defaults to `completed`.
    #[serde(
        rename = "RecordingStatusCallbackEvent",
        skip_serializing_if = "Option::is_none"
    )]
    pub recording_status_callback_event: Option<String>,
    /// HTTP request type used for `RecordingStatusCallback`. Defaults to `POST`.
    #[serde(
        rename = "RecordingStatusCallbackMethod",
        skip_serializing_if = "Option::is_none"
    )]
    pub recording_status_callback_method: Option<InitiateCallRequestRecordingStatusCallbackMethod>,
    /// The number of seconds that Telnyx will wait for the recording to be stopped if silence is detected. The timer only starts when the speech is detected. Please note that the transcription is used to detect silence and the related charge will be applied. The minimum value is 0. The default value is 0 (…
    #[serde(rename = "RecordingTimeout", skip_serializing_if = "Option::is_none")]
    pub recording_timeout: Option<i64>,
    /// The audio track to record for the call. The default is `both`.
    #[serde(rename = "RecordingTrack", skip_serializing_if = "Option::is_none")]
    pub recording_track: Option<InitiateCallRequestRecordingTrack>,
    /// Undocumented by the spec.
    #[serde(rename = "SendRecordingUrl", skip_serializing_if = "Option::is_none")]
    pub send_recording_url: Option<SendRecordingUrl>,
    /// The password to use for SIP authentication.
    #[serde(rename = "SipAuthPassword", skip_serializing_if = "Option::is_none")]
    pub sip_auth_password: Option<String>,
    /// The username to use for SIP authentication.
    #[serde(rename = "SipAuthUsername", skip_serializing_if = "Option::is_none")]
    pub sip_auth_username: Option<String>,
    /// Defines the SIP region to be used for the call.
    #[serde(rename = "SipRegion", skip_serializing_if = "Option::is_none")]
    pub sip_region: Option<InitiateCallRequestSipRegion>,
    /// URL destination for Telnyx to send status callback events to for the call.
    #[serde(rename = "StatusCallback", skip_serializing_if = "Option::is_none")]
    pub status_callback: Option<String>,
    /// The call events for which Telnyx should send a webhook. Multiple events can be defined when separated by a space.
    #[serde(
        rename = "StatusCallbackEvent",
        skip_serializing_if = "Option::is_none"
    )]
    pub status_callback_event: Option<String>,
    /// HTTP request type used for `StatusCallback`.
    #[serde(
        rename = "StatusCallbackMethod",
        skip_serializing_if = "Option::is_none"
    )]
    pub status_callback_method: Option<InitiateCallRequestStatusCallbackMethod>,
    /// The call control ID of the existing call to supervise. When provided, the created leg will be added to the specified call in supervising mode. Status callbacks and action callbacks will NOT be sent for the supervising leg.
    #[serde(rename = "SuperviseCallSid", skip_serializing_if = "Option::is_none")]
    pub supervise_call_sid: Option<String>,
    /// The supervising role for the new leg. Determines the audio behavior: barge (hear both sides), whisper (only hear supervisor), monitor (hear both sides but supervisor muted). Default: barge
    #[serde(rename = "SupervisingRole", skip_serializing_if = "Option::is_none")]
    pub supervising_role: Option<InitiateCallRequestSupervisingRole>,
    /// TeXML to be used as instructions for the call. If provided, the call will execute these instructions instead of fetching from the Url.
    #[serde(rename = "Texml", skip_serializing_if = "Option::is_none")]
    pub texml: Option<String>,
    /// The maximum duration of the call in seconds. The minimum value is 30 and the maximum value is 14400 (4 hours). Default is 14400 seconds.
    #[serde(rename = "TimeLimit", skip_serializing_if = "Option::is_none")]
    pub time_limit: Option<i64>,
    /// The number of seconds to wait for the called party to answer the call before the call is canceled. The minimum value is 5 and the maximum value is 120. Default is 30 seconds.
    #[serde(rename = "Timeout", skip_serializing_if = "Option::is_none")]
    pub timeout: Option<i64>,
    /// The phone number of the called party. Phone numbers are formatted with a `+` and country code.
    #[serde(rename = "To", skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Whether to trim any leading and trailing silence from the recording. Defaults to `trim-silence`.
    #[serde(rename = "Trim", skip_serializing_if = "Option::is_none")]
    pub trim: Option<InitiateCallRequestTrim>,
    /// The URL from which Telnyx will retrieve the TeXML call instructions.
    #[serde(rename = "Url", skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// HTTP request type used for `Url`. The default value is inherited from TeXML Application setting.
    #[serde(rename = "UrlMethod", skip_serializing_if = "Option::is_none")]
    pub url_method: Option<InitiateCallRequestUrlMethod>,
}

crate::open_enum! {
    /// HTTP request type used for `AsyncAmdStatusCallback`. The default value is inherited from TeXML Application setting.
    pub enum InitiateCallRequestAsyncAmdStatusCallbackMethod {
        /// `GET`.
        Get => "GET",
        /// `POST`.
        Post => "POST",
    }
}

/// Generated from the OpenAPI schema for `InitiateCallRequestCustomHeadersItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InitiateCallRequestCustomHeadersItem {
    /// The name of the custom header
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The value of the custom header
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

crate::open_enum! {
    /// Enables Deepfake Detection on the dialed call. When enabled, audio from the remote party is analyzed to determine whether the voice is AI-generated. Results are delivered asynchronously via a callback.
    pub enum InitiateCallRequestDeepfakeDetection {
        /// `Enable`.
        Enable => "Enable",
    }
}

crate::open_enum! {
    /// HTTP request type used for `DeepfakeDetectionCallbackUrl`.
    pub enum InitiateCallRequestDeepfakeDetectionCallbackMethod {
        /// `GET`.
        Get => "GET",
        /// `POST`.
        Post => "POST",
    }
}

crate::open_enum! {
    /// Allows you to choose between Regular, Premium, and PremiumCallScreening detections. See `https://developers.telnyx.com/docs/voice/programmable-voice/answering-machine-detection`
    pub enum InitiateCallRequestDetectionMode {
        /// `Premium`.
        Premium => "Premium",
        /// `Regular`.
        Regular => "Regular",
        /// `PremiumCallScreening`.
        PremiumCallScreening => "PremiumCallScreening",
    }
}

crate::open_enum! {
    /// Enables Answering Machine Detection.
    pub enum InitiateCallRequestMachineDetection {
        /// `Enable`.
        Enable => "Enable",
        /// `Disable`.
        Disable => "Disable",
        /// `DetectMessageEnd`.
        DetectMessageEnd => "DetectMessageEnd",
    }
}

crate::open_enum! {
    /// Defines whether media should be encrypted on the call. When set to `SRTP`, the call will use Secure Real-time Transport Protocol for media encryption. When set to `DTLS`, the call will use DTLS for media encryption. Only supported for SIP destinations.
    pub enum InitiateCallRequestMediaEncryption {
        /// `disabled`.
        Disabled => "disabled",
        /// `SRTP`.
        Srtp => "SRTP",
        /// `DTLS`.
        Dtls => "DTLS",
    }
}

crate::open_enum! {
    /// The number of channels in the final recording. Defaults to `mono`.
    pub enum InitiateCallRequestRecordingChannels {
        /// `mono`.
        Mono => "mono",
        /// `dual`.
        Dual => "dual",
    }
}

crate::open_enum! {
    /// HTTP request type used for `RecordingStatusCallback`. Defaults to `POST`.
    pub enum InitiateCallRequestRecordingStatusCallbackMethod {
        /// `GET`.
        Get => "GET",
        /// `POST`.
        Post => "POST",
    }
}

crate::open_enum! {
    /// The audio track to record for the call. The default is `both`.
    pub enum InitiateCallRequestRecordingTrack {
        /// `inbound`.
        Inbound => "inbound",
        /// `outbound`.
        Outbound => "outbound",
        /// `both`.
        Both => "both",
    }
}

crate::open_enum! {
    /// Defines the SIP region to be used for the call.
    pub enum InitiateCallRequestSipRegion {
        /// `US`.
        Us => "US",
        /// `Europe`.
        Europe => "Europe",
        /// `Canada`.
        Canada => "Canada",
        /// `Australia`.
        Australia => "Australia",
        /// `Middle East`.
        MiddleEast => "Middle East",
    }
}

crate::open_enum! {
    /// HTTP request type used for `StatusCallback`.
    pub enum InitiateCallRequestStatusCallbackMethod {
        /// `GET`.
        Get => "GET",
        /// `POST`.
        Post => "POST",
    }
}

crate::open_enum! {
    /// The supervising role for the new leg. Determines the audio behavior: barge (hear both sides), whisper (only hear supervisor), monitor (hear both sides but supervisor muted). Default: barge
    pub enum InitiateCallRequestSupervisingRole {
        /// `barge`.
        Barge => "barge",
        /// `whisper`.
        Whisper => "whisper",
        /// `monitor`.
        Monitor => "monitor",
    }
}

crate::open_enum! {
    /// Whether to trim any leading and trailing silence from the recording. Defaults to `trim-silence`.
    pub enum InitiateCallRequestTrim {
        /// `trim-silence`.
        TrimSilence => "trim-silence",
        /// `do-not-trim`.
        DoNotTrim => "do-not-trim",
    }
}

crate::open_enum! {
    /// HTTP request type used for `Url`. The default value is inherited from TeXML Application setting.
    pub enum InitiateCallRequestUrlMethod {
        /// `GET`.
        Get => "GET",
        /// `POST`.
        Post => "POST",
    }
}

/// Generated from the OpenAPI schema for `InitiateCallResult`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InitiateCallResult {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

/// Generated from the OpenAPI schema for `NewParticipantResource`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NewParticipantResource {
    /// The id of the account the resource belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_sid: Option<String>,
    /// The identifier of this participant's call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_sid: Option<String>,
    /// Whether the participant is coaching another call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coaching: Option<bool>,
    /// The identifier of the coached participant's call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coaching_call_sid: Option<String>,
    /// The unique identifier for the conference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conference_sid: Option<String>,
    /// Whether the conference ends when the participant leaves.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_conference_on_exit: Option<bool>,
    /// Whether the participant is on hold.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hold: Option<bool>,
    /// Whether the participant is muted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muted: Option<bool>,
    /// The status of the participant's call in the conference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<NewParticipantResourceStatus>,
    /// The relative URI for this participant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

crate::open_enum! {
    /// The status of the participant's call in the conference.
    pub enum NewParticipantResourceStatus {
        /// `connecting`.
        Connecting => "connecting",
        /// `connected`.
        Connected => "connected",
        /// `completed`.
        Completed => "completed",
    }
}

/// Generated from the OpenAPI schema for `ParticipantResource`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ParticipantResource {
    /// The id of the account the resource belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_sid: Option<String>,
    /// The version of the API that was used to make the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_version: Option<String>,
    /// The identifier of this participant's call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_sid: Option<String>,
    /// The identifier of this participant's call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_sid_legacy: Option<String>,
    /// Whether the participant is coaching another call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coaching: Option<bool>,
    /// The identifier of the coached participant's call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coaching_call_sid: Option<String>,
    /// The identifier of the coached participant's call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coaching_call_sid_legacy: Option<String>,
    /// The unique identifier for the conference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conference_sid: Option<String>,
    /// The timestamp of when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_created: Option<String>,
    /// The timestamp of when the resource was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_updated: Option<String>,
    /// Whether the conference ends when the participant leaves.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_conference_on_exit: Option<bool>,
    /// Whether the participant is on hold.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hold: Option<bool>,
    /// Whether the participant is muted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muted: Option<bool>,
    /// The status of the participant's call in the conference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ParticipantResourceStatus>,
    /// The relative URI for this participant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

/// Generated from the OpenAPI schema for `ParticipantResourceIndex`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ParticipantResourceIndex {
    /// The number of the last element on the page, zero-indexed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<i64>,
    /// /v2/texml/Accounts/61bf923e-5e4d-4595-a110-56190ea18a1b/Conferences/6dc6cc1a-1ba1-4351-86b8-4c22c95cd98f/Participants.json?page=0&pagesize=20
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_page_uri: Option<String>,
    /// /v2/texml/Accounts/61bf923e-5e4d-4595-a110-56190ea18a1b/Conferences/6dc6cc1a-1ba1-4351-86b8-4c22c95cd98f/Participants.json?Page=1&PageSize=1&PageToken=MTY4AjgyNDkwNzIxMQ
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page_uri: Option<String>,
    /// Current page number, zero-indexed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// The number of items on the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub participants: Option<Vec<ParticipantResource>>,
    /// The number of the first element on the page, zero-indexed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<i64>,
    /// The URI of the current page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

crate::open_enum! {
    /// The status of the participant's call in the conference.
    pub enum ParticipantResourceStatus {
        /// `connecting`.
        Connecting => "connecting",
        /// `connected`.
        Connected => "connected",
        /// `completed`.
        Completed => "completed",
    }
}

/// Generated from the OpenAPI schema for `QueueResource`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct QueueResource {
    /// The id of the account the resource belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_sid: Option<String>,
    /// The average wait time in seconds for members in the queue.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub average_wait_time: Option<i64>,
    /// The current number of members in the queue.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_size: Option<i64>,
    /// The timestamp of when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_created: Option<String>,
    /// The timestamp of when the resource was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_updated: Option<String>,
    /// The maximum size of the queue.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_size: Option<i64>,
    /// The unique identifier of the queue.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sid: Option<String>,
    /// A list of related resources identified by their relative URIs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subresource_uris: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// The relative URI for this queue.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

/// Generated from the OpenAPI schema for `QueueResourceIndex`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct QueueResourceIndex {
    /// The number of the last element on the page, zero-indexed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<i64>,
    /// /v2/texml/Accounts/61bf923e-5e4d-4595-a110-56190ea18a1b/Queues.json?Page=0&PageSize=1
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_page_uri: Option<String>,
    /// /v2/texml/Accounts/61bf923e-5e4d-4595-a110-56190ea18a1b/Queues.json?Page=1&PageSize=1&PageToken=MTY4AjgyNDkwNzIxMQ
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page_uri: Option<String>,
    /// Current page number, zero-indexed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// The number of items on the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queues: Option<Vec<QueueResource>>,
    /// The number of the first element on the page, zero-indexed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<i64>,
    /// The URI of the current page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

crate::open_enum! {
    /// Defines how the recording was created.
    pub enum RecordingSource {
        /// `StartCallRecordingAPI`.
        StartCallRecordingApi => "StartCallRecordingAPI",
        /// `StartConferenceRecordingAPI`.
        StartConferenceRecordingApi => "StartConferenceRecordingAPI",
        /// `OutboundAPI`.
        OutboundApi => "OutboundAPI",
        /// `DialVerb`.
        DialVerb => "DialVerb",
        /// `Conference`.
        Conference => "Conference",
        /// `RecordVerb`.
        RecordVerb => "RecordVerb",
        /// `Trunking`.
        Trunking => "Trunking",
    }
}

crate::open_enum! {
    /// The audio track to record for the call. The default is `both`.
    pub enum RecordingTrack {
        /// `inbound`.
        Inbound => "inbound",
        /// `outbound`.
        Outbound => "outbound",
        /// `both`.
        Both => "both",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type SendRecordingUrl = serde_json::Value;

/// Generated from the OpenAPI schema for `TexmlCreateCallRecordingResponseBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TexmlCreateCallRecordingResponseBody {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_sid: Option<AccountSid>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_sid: Option<CallControlId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<TwimlRecordingChannels>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conference_sid: Option<ConferenceSid>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_created: Option<DateTimeRfc2822>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_updated: Option<DateTimeRfc2822>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<TexmlRecordingDuration>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<TexmlErrorCode>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<TexmlRecordingPrice>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_unit: Option<TexmlPriceUnit>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sid: Option<TexmlSid>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<RecordingSource>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<DateTimeRfc2822>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub track: Option<RecordingTrack>,
    /// The relative URI for this recording resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

/// Generated from the OpenAPI schema for `TexmlCreateCallStreamingResponseBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TexmlCreateCallStreamingResponseBody {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_sid: Option<AccountSid>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_sid: Option<CallControlId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_updated: Option<DateTimeRfc2822>,
    /// The user specified name of Stream.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sid: Option<TexmlSid>,
    /// The status of the streaming.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<TexmlCreateCallStreamingResponseBodyStatus>,
    /// The relative URI for this streaming resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

crate::open_enum! {
    /// The status of the streaming.
    pub enum TexmlCreateCallStreamingResponseBodyStatus {
        /// `in-progress`.
        InProgress => "in-progress",
    }
}

/// Generated from the OpenAPI schema for `TexmlCreateSiprecSessionResponseBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TexmlCreateSiprecSessionResponseBody {
    /// The id of the account the resource belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_sid: Option<String>,
    /// The id of the call the resource belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_sid: Option<String>,
    /// The date and time the siprec session was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_created: Option<String>,
    /// The date and time the siprec session was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_updated: Option<String>,
    /// The error code of the siprec session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    /// The SID of the siprec session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sid: Option<String>,
    /// The date and time the siprec session was started.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// The status of the siprec session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<TexmlCreateSiprecSessionResponseBodyStatus>,
    /// The track used for the siprec session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub track: Option<TexmlCreateSiprecSessionResponseBodyTrack>,
    /// The URI of the siprec session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

crate::open_enum! {
    /// The status of the siprec session.
    pub enum TexmlCreateSiprecSessionResponseBodyStatus {
        /// `in-progress`.
        InProgress => "in-progress",
        /// `stopped`.
        Stopped => "stopped",
    }
}

crate::open_enum! {
    /// The track used for the siprec session.
    pub enum TexmlCreateSiprecSessionResponseBodyTrack {
        /// `both_tracks`.
        BothTracks => "both_tracks",
        /// `inbound_track`.
        InboundTrack => "inbound_track",
        /// `outbound_track`.
        OutboundTrack => "outbound_track",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type TexmlErrorCode = serde_json::Value;

/// Generated from the OpenAPI schema for `TexmlGetCallRecordingResponseBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TexmlGetCallRecordingResponseBody {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_sid: Option<AccountSid>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_sid: Option<CallControlId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<TwimlRecordingChannels>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conference_sid: Option<ConferenceSid>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_created: Option<DateTimeRfc2822>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_updated: Option<DateTimeRfc2822>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<TexmlRecordingDuration>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<TexmlErrorCode>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_url: Option<TexmlRecordingMediaUrl>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sid: Option<TexmlSid>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<RecordingSource>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<DateTimeRfc2822>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<TexmlRecordingStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subresources_uris: Option<TexmlRecordingSubresourcesUris>,
    /// The relative URI for this recording resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

/// Generated from the OpenAPI schema for `TexmlGetCallRecordingsResponseBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TexmlGetCallRecordingsResponseBody {
    /// The number of the last element on the page, zero-indexed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<i64>,
    /// Relative uri to the first page of the query results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_page_uri: Option<String>,
    /// Relative uri to the next page of the query results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page_uri: Option<String>,
    /// Current page number, zero-indexed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// The number of items on the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Relative uri to the previous page of the query results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_page_uri: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recordings: Option<Vec<TexmlGetCallRecordingResponseBody>>,
    /// The number of the first element on the page, zero-indexed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<i64>,
    /// The URI of the current page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type TexmlPriceUnit = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type TexmlRecordingDuration = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type TexmlRecordingMediaUrl = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type TexmlRecordingPrice = serde_json::Value;

crate::open_enum! {
    /// Values of `TexmlRecordingStatus` (open enum).
    pub enum TexmlRecordingStatus {
        /// `in-progress`.
        InProgress => "in-progress",
        /// `completed`.
        Completed => "completed",
        /// `paused`.
        Paused => "paused",
        /// `stopped`.
        Stopped => "stopped",
    }
}

/// Subresources details for a recording if available.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TexmlRecordingSubresourcesUris {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcriptions: Option<String>,
}

/// Generated from the OpenAPI schema for `TexmlRecordingTranscription`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TexmlRecordingTranscription {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_sid: Option<AccountSid>,
    /// The version of the API that was used to make the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_version: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_sid: Option<CallControlId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_created: Option<DateTimeRfc2822>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_updated: Option<DateTimeRfc2822>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<TexmlRecordingDuration>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recording_sid: Option<TexmlSid>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sid: Option<TexmlSid>,
    /// The status of the recording transcriptions. The transcription text will be available only when the status is completed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<TexmlRecordingTranscriptionStatus>,
    /// The recording's transcribed text
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription_text: Option<String>,
    /// The relative URI for the recording transcription resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

crate::open_enum! {
    /// The status of the recording transcriptions. The transcription text will be available only when the status is completed.
    pub enum TexmlRecordingTranscriptionStatus {
        /// `in-progress`.
        InProgress => "in-progress",
        /// `completed`.
        Completed => "completed",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type TexmlSid = serde_json::Value;

/// Generated from the OpenAPI schema for `TexmlUpdateCallStreamingResponseBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TexmlUpdateCallStreamingResponseBody {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_sid: Option<AccountSid>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_sid: Option<CallControlId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_updated: Option<DateTimeRfc2822>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sid: Option<TexmlSid>,
    /// The status of the streaming.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<TexmlUpdateCallStreamingResponseBodyStatus>,
    /// The relative URI for this streaming resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

crate::open_enum! {
    /// The status of the streaming.
    pub enum TexmlUpdateCallStreamingResponseBodyStatus {
        /// `stopped`.
        Stopped => "stopped",
    }
}

/// Generated from the OpenAPI schema for `TexmlUpdateSiprecSessionResponseBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TexmlUpdateSiprecSessionResponseBody {
    /// The id of the account the resource belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_sid: Option<String>,
    /// The id of the call the resource belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_sid: Option<String>,
    /// The date and time the siprec session was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_updated: Option<String>,
    /// The error code of the siprec session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    /// The SID of the siprec session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sid: Option<String>,
    /// The status of the siprec session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<TexmlUpdateSiprecSessionResponseBodyStatus>,
    /// The URI of the siprec session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

crate::open_enum! {
    /// The status of the siprec session.
    pub enum TexmlUpdateSiprecSessionResponseBodyStatus {
        /// `in-progress`.
        InProgress => "in-progress",
        /// `stopped`.
        Stopped => "stopped",
    }
}

/// Enum with non-string values in the spec; kept as raw JSON.
pub type TwimlRecordingChannels = serde_json::Value;
