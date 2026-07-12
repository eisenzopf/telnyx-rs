//! `Call Recordings` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Call Recordings` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct CallRecordingsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> CallRecordingsApi<'a> {
    /// Retrieve a stored credential
    ///
    /// `GET /custom_storage_credentials/{connection_id}`
    pub fn get_custom_storage_credentials(
        &self,
        connection_id: &str,
    ) -> crate::ApiRequest<'a, CustomStorageConfiguration> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/custom_storage_credentials/{}",
                crate::transport::pct(connection_id)
            ),
        )
    }

    /// Create a custom storage credential
    ///
    /// `POST /custom_storage_credentials/{connection_id}`
    pub fn create_custom_storage_credentials(
        &self,
        connection_id: &str,
    ) -> crate::ApiRequest<'a, CustomStorageConfiguration> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/custom_storage_credentials/{}",
                crate::transport::pct(connection_id)
            ),
        )
    }

    /// Update a stored credential
    ///
    /// `PUT /custom_storage_credentials/{connection_id}`
    pub fn update_custom_storage_credentials(
        &self,
        connection_id: &str,
    ) -> crate::ApiRequest<'a, CustomStorageConfiguration> {
        self.client.op_data(
            http::Method::PUT,
            format!(
                "/custom_storage_credentials/{}",
                crate::transport::pct(connection_id)
            ),
        )
    }

    /// Delete a stored credential
    ///
    /// `DELETE /custom_storage_credentials/{connection_id}`
    pub fn delete_custom_storage_credentials(
        &self,
        connection_id: &str,
    ) -> crate::ApiRequest<'a, CallRecordingsErrors> {
        self.client.op_body(
            http::Method::DELETE,
            format!(
                "/custom_storage_credentials/{}",
                crate::transport::pct(connection_id)
            ),
        )
    }

    /// List all recording transcriptions
    ///
    /// `GET /recording_transcriptions`
    pub fn get_recording_transcriptions(
        &self,
        params: GetRecordingTranscriptionsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<RecordingTranscription>> {
        self.client
            .op_body(http::Method::GET, "/recording_transcriptions")
            .query(&params)
    }

    /// Retrieve a recording transcription
    ///
    /// `GET /recording_transcriptions/{recording_transcription_id}`
    pub fn get_recording_transcription(
        &self,
        recording_transcription_id: &str,
    ) -> crate::ApiRequest<'a, RecordingTranscription> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/recording_transcriptions/{}",
                crate::transport::pct(recording_transcription_id)
            ),
        )
    }

    /// Delete a recording transcription
    ///
    /// `DELETE /recording_transcriptions/{recording_transcription_id}`
    pub fn delete_recording_transcription(
        &self,
        recording_transcription_id: &str,
    ) -> crate::ApiRequest<'a, RecordingTranscription> {
        self.client.op_data(
            http::Method::DELETE,
            format!(
                "/recording_transcriptions/{}",
                crate::transport::pct(recording_transcription_id)
            ),
        )
    }

    /// List all call recordings
    ///
    /// `GET /recordings`
    pub fn get_recordings(
        &self,
        params: GetRecordingsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<RecordingResponseData>> {
        self.client
            .op_body(http::Method::GET, "/recordings")
            .query(&params)
    }

    /// Delete a list of call recordings
    ///
    /// `POST /recordings/actions/delete`
    pub fn delete_recordings(&self) -> crate::ApiRequest<'a, DeleteRecordingsResponse> {
        self.client
            .op_body(http::Method::POST, "/recordings/actions/delete")
    }

    /// Retrieve a call recording
    ///
    /// `GET /recordings/{recording_id}`
    pub fn get_recording(
        &self,
        recording_id: &str,
    ) -> crate::ApiRequest<'a, RecordingResponseData> {
        self.client.op_data(
            http::Method::GET,
            format!("/recordings/{}", crate::transport::pct(recording_id)),
        )
    }

    /// Delete a call recording
    ///
    /// `DELETE /recordings/{recording_id}`
    pub fn delete_recording(
        &self,
        recording_id: &str,
    ) -> crate::ApiRequest<'a, RecordingResponseData> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/recordings/{}", crate::transport::pct(recording_id)),
        )
    }
}

/// Generated from the OpenAPI schema for `CallRecordingsError`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CallRecordingsError {
    /// Error code identifier (string or numeric string).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<CallRecordingsErrorSource>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Generated from the OpenAPI schema for `CallRecordingsErrorSource`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CallRecordingsErrorSource {
    /// Indicates which query parameter caused the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameter: Option<String>,
    /// JSON pointer (RFC6901) to the offending entity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pointer: Option<String>,
}

/// Generated from the OpenAPI schema for `CallRecordingsErrors`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CallRecordingsErrors {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<CallRecordingsError>>,
}

/// Generated from the OpenAPI schema for `CustomStorageConfiguration`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CustomStorageConfiguration {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backend: Option<CustomStorageConfigurationBackend>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub configuration: Option<serde_json::Value>,
}

crate::open_enum! {
    /// Values of `CustomStorageConfigurationBackend` (open enum).
    pub enum CustomStorageConfigurationBackend {
        /// `gcs`.
        Gcs => "gcs",
        /// `s3`.
        S3 => "s3",
        /// `azure`.
        Azure => "azure",
    }
}

/// Generated from the OpenAPI schema for `DeleteRecordingsResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DeleteRecordingsResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<DeleteRecordingsResponseStatus>,
}

crate::open_enum! {
    /// Values of `DeleteRecordingsResponseStatus` (open enum).
    pub enum DeleteRecordingsResponseStatus {
        /// `ok`.
        Ok => "ok",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetRecordingTranscriptionsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<GetRecordingTranscriptionsParamsPage>,
    /// Filter recording transcriptions by various attributes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<GetRecordingTranscriptionsParamsFilter>,
}

/// Generated from the OpenAPI schema for `GetRecordingTranscriptionsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetRecordingTranscriptionsParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<GetRecordingTranscriptionsParamsFilterCreatedAt>,
    /// If present, transcriptions will be filtered to those associated with the given recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recording_id: Option<String>,
}

/// Generated from the OpenAPI schema for `GetRecordingTranscriptionsParamsFilterCreatedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetRecordingTranscriptionsParamsFilterCreatedAt {
    /// Returns only transcriptions created later than or at given ISO 8601 datetime.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// Returns only transcriptions created earlier than or at given ISO 8601 datetime.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

/// Generated from the OpenAPI schema for `GetRecordingTranscriptionsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetRecordingTranscriptionsParamsPage {
    /// The page number to load.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetRecordingsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<GetRecordingsParamsPage>,
    /// Filter recordings by various attributes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<GetRecordingsParamsFilter>,
}

/// Generated from the OpenAPI schema for `GetRecordingsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetRecordingsParamsFilter {
    /// If present, recordings will be filtered to those with a matching `call_control_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_control_id: Option<String>,
    /// If present, recordings will be filtered to those with a matching call_leg_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_leg_id: Option<String>,
    /// If present, recordings will be filtered to those with a matching call_session_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_session_id: Option<String>,
    /// Returns only recordings associated with a given conference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conference_id: Option<String>,
    /// If present, recordings will be filtered to those with a matching `conference_region`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conference_region: Option<String>,
    /// If present, recordings will be filtered to those with a matching `connection_id` attribute (case-sensitive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<GetRecordingsParamsFilterCreatedAt>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<GetRecordingsParamsFilterEndTime>,
    /// If present, recordings will be filtered to those with a matching `from` attribute (case-sensitive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// If present, recordings will be filtered to those with a matching `sip_call_id` attribute. Matching is case-sensitive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_call_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<GetRecordingsParamsFilterStartTime>,
    /// If present, recordings will be filtered to those with a matching `to` attribute (case-sensitive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

/// Generated from the OpenAPI schema for `GetRecordingsParamsFilterCreatedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetRecordingsParamsFilterCreatedAt {
    /// Returns only recordings created later than or at given ISO 8601 datetime.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// Returns only recordings created earlier than or at given ISO 8601 datetime.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

/// Generated from the OpenAPI schema for `GetRecordingsParamsFilterEndTime`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetRecordingsParamsFilterEndTime {
    /// Returns only recordings with an end time later than or equal to the given ISO 8601 datetime.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// Returns only recordings with an end time earlier than or equal to the given ISO 8601 datetime.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

/// Generated from the OpenAPI schema for `GetRecordingsParamsFilterStartTime`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetRecordingsParamsFilterStartTime {
    /// Returns only recordings with a start time later than or equal to the given ISO 8601 datetime.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// Returns only recordings with a start time earlier than or equal to the given ISO 8601 datetime.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

/// Generated from the OpenAPI schema for `GetRecordingsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetRecordingsParamsPage {
    /// The page number to load.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `RecordingResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RecordingResponseData {
    /// Unique identifier and token for controlling the call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_control_id: Option<String>,
    /// ID unique to the call leg (used to correlate webhook events).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_leg_id: Option<String>,
    /// ID that is unique to the call session and can be used to correlate webhook events. Call session is a group of related call legs that logically belong to the same phone call, e.g. an inbound and outbound leg of a transferred call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_session_id: Option<String>,
    /// When `dual`, the final audio file has the first leg on channel A, and the rest on channel B.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<RecordingResponseDataChannels>,
    /// Uniquely identifies the conference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conference_id: Option<String>,
    /// Identifies the Telnyx application (Call Control, TeXML) or SIP connection resource associated with this recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Links to download the recording files.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub download_urls: Option<RecordingResponseDataDownloadUrls>,
    /// The duration of the recording in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_millis: Option<i64>,
    /// The `from` (caller) number for the call that generated this recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Uniquely identifies the recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Indicates what triggered the recording. Possible values include `DialVerb`, `Conference`, `OutboundAPI`, `Trunking`, `RecordVerb`, `StartCallRecordingAPI`, `StartConferenceRecordingAPI`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initiated_by: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<RecordingResponseDataRecordType>,
    /// ISO 8601 formatted date of when the recording ended.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recording_ended_at: Option<String>,
    /// ISO 8601 formatted date of when the recording started.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recording_started_at: Option<String>,
    /// The kind of event that led to this recording being created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<RecordingResponseDataSource>,
    /// The status of the recording. Only `completed` recordings are currently supported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<RecordingResponseDataStatus>,
    /// The `to` (callee) number for the call that generated this recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// When `dual`, the final audio file has the first leg on channel A, and the rest on channel B.
    pub enum RecordingResponseDataChannels {
        /// `single`.
        Single => "single",
        /// `dual`.
        Dual => "dual",
    }
}

/// Links to download the recording files.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RecordingResponseDataDownloadUrls {
    /// Link to download the recording in mp3 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mp3: Option<String>,
    /// Link to download the recording in wav format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wav: Option<String>,
}

crate::open_enum! {
    /// Values of `RecordingResponseDataRecordType` (open enum).
    pub enum RecordingResponseDataRecordType {
        /// `recording`.
        Recording => "recording",
    }
}

crate::open_enum! {
    /// The kind of event that led to this recording being created.
    pub enum RecordingResponseDataSource {
        /// `conference`.
        Conference => "conference",
        /// `call`.
        Call => "call",
    }
}

crate::open_enum! {
    /// The status of the recording. Only `completed` recordings are currently supported.
    pub enum RecordingResponseDataStatus {
        /// `completed`.
        Completed => "completed",
    }
}

/// Generated from the OpenAPI schema for `RecordingTranscription`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RecordingTranscription {
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// The duration of the recording transcription in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_millis: Option<i64>,
    /// Uniquely identifies the recording transcription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<RecordingTranscriptionRecordType>,
    /// Uniquely identifies the recording associated with this transcription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recording_id: Option<String>,
    /// The status of the recording transcription. Only `completed` has transcription text available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<RecordingTranscriptionStatus>,
    /// The recording's transcribed text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription_text: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Values of `RecordingTranscriptionRecordType` (open enum).
    pub enum RecordingTranscriptionRecordType {
        /// `recording_transcription`.
        RecordingTranscription => "recording_transcription",
    }
}

crate::open_enum! {
    /// The status of the recording transcription. Only `completed` has transcription text available.
    pub enum RecordingTranscriptionStatus {
        /// `in-progress`.
        InProgress => "in-progress",
        /// `completed`.
        Completed => "completed",
    }
}
