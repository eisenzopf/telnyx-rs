//! `Room Sessions` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Room Sessions` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct RoomSessionsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> RoomSessionsApi<'a> {
    /// View a list of room sessions.
    ///
    /// `GET /room_sessions`
    pub fn list_room_sessions(
        &self,
        params: ListRoomSessionsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<RoomSession>> {
        self.client
            .op_body(http::Method::GET, "/room_sessions")
            .query(&params)
    }

    /// View a room session.
    ///
    /// `GET /room_sessions/{room_session_id}`
    pub fn view_room_session(
        &self,
        room_session_id: &str,
        params: ViewRoomSessionParams,
    ) -> crate::ApiRequest<'a, RoomSession> {
        self.client
            .op_data(
                http::Method::GET,
                format!("/room_sessions/{}", crate::transport::pct(room_session_id)),
            )
            .query(&params)
    }

    /// End a room session.
    ///
    /// `POST /room_sessions/{room_session_id}/actions/end`
    pub fn end_session(
        &self,
        room_session_id: &str,
    ) -> crate::ApiRequest<'a, EndSessionResponseData> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/room_sessions/{}/actions/end",
                crate::transport::pct(room_session_id)
            ),
        )
    }

    /// Kick participants from a room session.
    ///
    /// `POST /room_sessions/{room_session_id}/actions/kick`
    pub fn kick_participant_in_session(
        &self,
        room_session_id: &str,
        body: ActionsParticipantsRequest,
    ) -> crate::ApiRequest<'a, KickParticipantInSessionResponseData> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/room_sessions/{}/actions/kick",
                    crate::transport::pct(room_session_id)
                ),
            )
            .json(&body)
    }

    /// Mute participants in room session.
    ///
    /// `POST /room_sessions/{room_session_id}/actions/mute`
    pub fn mute_participant_in_session(
        &self,
        room_session_id: &str,
        body: ActionsParticipantsRequest,
    ) -> crate::ApiRequest<'a, MuteParticipantInSessionResponseData> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/room_sessions/{}/actions/mute",
                    crate::transport::pct(room_session_id)
                ),
            )
            .json(&body)
    }

    /// Unmute participants in room session.
    ///
    /// `POST /room_sessions/{room_session_id}/actions/unmute`
    pub fn unmute_participant_in_session(
        &self,
        room_session_id: &str,
        body: ActionsParticipantsRequest,
    ) -> crate::ApiRequest<'a, UnmuteParticipantInSessionResponseData> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/room_sessions/{}/actions/unmute",
                    crate::transport::pct(room_session_id)
                ),
            )
            .json(&body)
    }

    /// View a list of room participants.
    ///
    /// `GET /room_sessions/{room_session_id}/participants`
    pub fn retrieve_list_room_participants(
        &self,
        room_session_id: &str,
        params: RetrieveListRoomParticipantsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<RoomParticipant>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/room_sessions/{}/participants",
                    crate::transport::pct(room_session_id)
                ),
            )
            .query(&params)
    }
}

/// Generated from the OpenAPI schema for `ActionsParticipantsRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ActionsParticipantsRequest {
    /// List of participant id to exclude from the action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude: Option<Vec<String>>,
    /// Either a list of participant id to perform the action on, or the keyword "all" to perform the action on all participant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub participants: Option<serde_json::Value>,
}

/// Generated from the OpenAPI schema for `EndSessionResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EndSessionResponseData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

/// Generated from the OpenAPI schema for `KickParticipantInSessionResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct KickParticipantInSessionResponseData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomSessionsParams {
    /// To decide if room participants should be included in the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_participants: Option<bool>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[date_created_at\]\[eq\], filter\[date_created_at\]\[gte\], filter\[date_created_at\]\[lte\], filter\[date_updated_at\]\[eq\], filter\[date_updated_at\]\[gte\], filter\[date_updated_at\]\[lte\], filter\[date_ended_at\]\[eq\], filte…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListRoomSessionsParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListRoomSessionsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListRoomSessionsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomSessionsParamsFilter {
    /// Filter active or inactive room sessions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_created_at: Option<ListRoomSessionsParamsFilterDateCreatedAt>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_ended_at: Option<ListRoomSessionsParamsFilterDateEndedAt>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_updated_at: Option<ListRoomSessionsParamsFilterDateUpdatedAt>,
    /// Room_id for filtering room sessions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room_id: Option<String>,
}

/// Generated from the OpenAPI schema for `ListRoomSessionsParamsFilterDateCreatedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomSessionsParamsFilterDateCreatedAt {
    /// ISO 8601 date for filtering room sessions created on that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
    /// ISO 8601 date for filtering room sessions created on or after that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// ISO 8601 date for filtering room sessions created on or before that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

/// Generated from the OpenAPI schema for `ListRoomSessionsParamsFilterDateEndedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomSessionsParamsFilterDateEndedAt {
    /// ISO 8601 date for filtering room sessions ended on that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
    /// ISO 8601 date for filtering room sessions ended on or after that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// ISO 8601 date for filtering room sessions ended on or before that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

/// Generated from the OpenAPI schema for `ListRoomSessionsParamsFilterDateUpdatedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomSessionsParamsFilterDateUpdatedAt {
    /// ISO 8601 date for filtering room sessions updated on that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
    /// ISO 8601 date for filtering room sessions updated on or after that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// ISO 8601 date for filtering room sessions updated on or before that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

/// Generated from the OpenAPI schema for `ListRoomSessionsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomSessionsParamsPage {
    /// The page number to load.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `MuteParticipantInSessionResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MuteParticipantInSessionResponseData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct RetrieveListRoomParticipantsParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[date_joined_at\]\[eq\], filter\[date_joined_at\]\[gte\], filter\[date_joined_at\]\[lte\], filter\[date_updated_at\]\[eq\], filter\[date_updated_at\]\[gte\], filter\[date_updated_at\]\[lte\], filter\[date_left_at\]\[eq\], filter\[d…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<RetrieveListRoomParticipantsParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<RetrieveListRoomParticipantsParamsPage>,
}

/// Generated from the OpenAPI schema for `RetrieveListRoomParticipantsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct RetrieveListRoomParticipantsParamsFilter {
    /// Filter room participants based on the context.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_joined_at: Option<RetrieveListRoomParticipantsParamsFilterDateJoinedAt>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_left_at: Option<RetrieveListRoomParticipantsParamsFilterDateLeftAt>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_updated_at: Option<RetrieveListRoomParticipantsParamsFilterDateUpdatedAt>,
}

/// Generated from the OpenAPI schema for `RetrieveListRoomParticipantsParamsFilterDateJoinedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct RetrieveListRoomParticipantsParamsFilterDateJoinedAt {
    /// ISO 8601 date for filtering room participants that joined on that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
    /// ISO 8601 date for filtering room participants that joined on or after that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// ISO 8601 date for filtering room participants that joined on or before that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

/// Generated from the OpenAPI schema for `RetrieveListRoomParticipantsParamsFilterDateLeftAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct RetrieveListRoomParticipantsParamsFilterDateLeftAt {
    /// ISO 8601 date for filtering room participants that left on that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
    /// ISO 8601 date for filtering room participants that left on or after that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// ISO 8601 date for filtering room participants that left on or before that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

/// Generated from the OpenAPI schema for `RetrieveListRoomParticipantsParamsFilterDateUpdatedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct RetrieveListRoomParticipantsParamsFilterDateUpdatedAt {
    /// ISO 8601 date for filtering room participants updated on that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
    /// ISO 8601 date for filtering room participants updated on or after that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// ISO 8601 date for filtering room participants updated on or before that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

/// Generated from the OpenAPI schema for `RetrieveListRoomParticipantsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct RetrieveListRoomParticipantsParamsPage {
    /// The page number to load.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `RoomParticipant`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RoomParticipant {
    /// Context provided to the given participant through the client SDK
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    /// A unique identifier for the room participant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// ISO 8601 timestamp when the participant joined the session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joined_at: Option<String>,
    /// ISO 8601 timestamp when the participant left the session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Identify the room session that participant is part of.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// ISO 8601 timestamp when the participant was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `RoomSession`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RoomSession {
    /// Shows if the room session is active or not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// ISO 8601 timestamp when the room session was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// ISO 8601 timestamp when the room session has ended.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<String>,
    /// A unique identifier for the room session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub participants: Option<Vec<RoomParticipant>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Identify the room hosting that room session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room_id: Option<String>,
    /// ISO 8601 timestamp when the room session was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `UnmuteParticipantInSessionResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UnmuteParticipantInSessionResponseData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ViewRoomSessionParams {
    /// To decide if room participants should be included in the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_participants: Option<bool>,
}
