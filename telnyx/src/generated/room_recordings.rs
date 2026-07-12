//! `Room Recordings` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Room Recordings` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct RoomRecordingsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> RoomRecordingsApi<'a> {
    /// View a list of room recordings.
    ///
    /// `GET /room_recordings`
    pub fn list_room_recordings(
        &self,
        params: ListRoomRecordingsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<RoomRecording>> {
        self.client
            .op_body(http::Method::GET, "/room_recordings")
            .query(&params)
    }

    /// Delete several room recordings in a bulk.
    ///
    /// `DELETE /room_recordings`
    pub fn delete_room_recordings(
        &self,
        params: DeleteRoomRecordingsParams,
    ) -> crate::ApiRequest<'a, DeleteRoomRecordingsResponseData> {
        self.client
            .op_data(http::Method::DELETE, "/room_recordings")
            .query(&params)
    }

    /// View a room recording.
    ///
    /// `GET /room_recordings/{room_recording_id}`
    pub fn view_room_recording(
        &self,
        room_recording_id: &str,
    ) -> crate::ApiRequest<'a, RoomRecording> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/room_recordings/{}",
                crate::transport::pct(room_recording_id)
            ),
        )
    }

    /// Delete a room recording.
    ///
    /// `DELETE /room_recordings/{room_recording_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_room_recording(&self, room_recording_id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/room_recordings/{}",
                crate::transport::pct(room_recording_id)
            ),
        )
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct DeleteRoomRecordingsParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[date_ended_at\]\[eq\], filter\[date_ended_at\]\[gte\], filter\[date_ended_at\]\[lte\], filter\[date_started_at\]\[eq\], filter\[date_started_at\]\[gte\], filter\[date_started_at\]\[lte\], filter\[room_id\], filter\[participant_id\…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<DeleteRoomRecordingsParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<DeleteRoomRecordingsParamsPage>,
}

/// Generated from the OpenAPI schema for `DeleteRoomRecordingsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct DeleteRoomRecordingsParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_ended_at: Option<DeleteRoomRecordingsParamsFilterDateEndedAt>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_started_at: Option<DeleteRoomRecordingsParamsFilterDateStartedAt>,
    /// duration_secs greater or equal for filtering room recordings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_secs: Option<i64>,
    /// participant_id for filtering room recordings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub participant_id: Option<String>,
    /// room_id for filtering room recordings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room_id: Option<String>,
    /// session_id for filtering room recordings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// status for filtering room recordings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// type for filtering room recordings.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
}

/// Generated from the OpenAPI schema for `DeleteRoomRecordingsParamsFilterDateEndedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct DeleteRoomRecordingsParamsFilterDateEndedAt {
    /// ISO 8601 date for filtering room recordings ended on that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
    /// ISO 8601 date for filtering room recordings ended on or after that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// ISO 8601 date for filtering room recordings ended on or before that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

/// Generated from the OpenAPI schema for `DeleteRoomRecordingsParamsFilterDateStartedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct DeleteRoomRecordingsParamsFilterDateStartedAt {
    /// ISO 8601 date for filtering room recordings started on that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
    /// ISO 8601 date for filtering room recordings started on or after that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// ISO 8601 date for filtering room recordings started on or before that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

/// Generated from the OpenAPI schema for `DeleteRoomRecordingsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct DeleteRoomRecordingsParamsPage {
    /// The page number to load.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `DeleteRoomRecordingsResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DeleteRoomRecordingsResponseData {
    /// Amount of room recordings affected
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room_recordings: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomRecordingsParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[date_ended_at\]\[eq\], filter\[date_ended_at\]\[gte\], filter\[date_ended_at\]\[lte\], filter\[date_started_at\]\[eq\], filter\[date_started_at\]\[gte\], filter\[date_started_at\]\[lte\], filter\[room_id\], filter\[participant_id\…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListRoomRecordingsParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListRoomRecordingsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListRoomRecordingsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomRecordingsParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_ended_at: Option<ListRoomRecordingsParamsFilterDateEndedAt>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_started_at: Option<ListRoomRecordingsParamsFilterDateStartedAt>,
    /// duration_secs greater or equal for filtering room recordings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_secs: Option<i64>,
    /// participant_id for filtering room recordings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub participant_id: Option<String>,
    /// room_id for filtering room recordings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room_id: Option<String>,
    /// session_id for filtering room recordings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// status for filtering room recordings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// type for filtering room recordings.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
}

/// Generated from the OpenAPI schema for `ListRoomRecordingsParamsFilterDateEndedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomRecordingsParamsFilterDateEndedAt {
    /// ISO 8601 date for filtering room recordings ended on that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
    /// ISO 8601 date for filtering room recordings ended on or after that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// ISO 8601 date for filtering room recordings ended on or before that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

/// Generated from the OpenAPI schema for `ListRoomRecordingsParamsFilterDateStartedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomRecordingsParamsFilterDateStartedAt {
    /// ISO 8601 date for filtering room recordings started on that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
    /// ISO 8601 date for filtering room recordings started on or after that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// ISO 8601 date for filtering room recordings started on or before that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

/// Generated from the OpenAPI schema for `ListRoomRecordingsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomRecordingsParamsPage {
    /// The page number to load.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `RoomRecording`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RoomRecording {
    /// Shows the codec used for the room recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codec: Option<String>,
    /// ISO 8601 timestamp when the room recording has completed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
    /// ISO 8601 timestamp when the room recording was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Url to download the recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub download_url: Option<String>,
    /// Shows the room recording duration in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_secs: Option<i64>,
    /// ISO 8601 timestamp when the room recording has ended.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<String>,
    /// A unique identifier for the room recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Identify the room participant associated with the room recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub participant_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Identify the room associated with the room recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room_id: Option<String>,
    /// Identify the room session associated with the room recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// Shows the room recording size in MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_mb: Option<f64>,
    /// ISO 8601 timestamp when the room recording has stated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
    /// Shows the room recording status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<RoomRecordingStatus>,
    /// Shows the room recording type.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<RoomRecordingType>,
    /// ISO 8601 timestamp when the room recording was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Shows the room recording status.
    pub enum RoomRecordingStatus {
        /// `completed`.
        Completed => "completed",
        /// `processing`.
        Processing => "processing",
    }
}

crate::open_enum! {
    /// Shows the room recording type.
    pub enum RoomRecordingType {
        /// `audio`.
        Audio => "audio",
        /// `video`.
        Video => "video",
    }
}
