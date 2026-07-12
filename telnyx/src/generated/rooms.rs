//! `Rooms` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Rooms` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct RoomsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> RoomsApi<'a> {
    /// View a list of rooms.
    ///
    /// `GET /rooms`
    pub fn list_rooms(
        &self,
        params: ListRoomsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<Room>> {
        self.client
            .op_body(http::Method::GET, "/rooms")
            .query(&params)
    }

    /// Create a room.
    ///
    /// `POST /rooms`
    pub fn create_room(&self, body: CreateRoomRequest) -> crate::ApiRequest<'a, Room> {
        self.client
            .op_data(http::Method::POST, "/rooms")
            .json(&body)
    }

    /// View a room.
    ///
    /// `GET /rooms/{room_id}`
    pub fn view_room(&self, room_id: &str, params: ViewRoomParams) -> crate::ApiRequest<'a, Room> {
        self.client
            .op_data(
                http::Method::GET,
                format!("/rooms/{}", crate::transport::pct(room_id)),
            )
            .query(&params)
    }

    /// Update a room.
    ///
    /// `PATCH /rooms/{room_id}`
    pub fn update_room(
        &self,
        room_id: &str,
        body: PatchRoomRequest,
    ) -> crate::ApiRequest<'a, Room> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/rooms/{}", crate::transport::pct(room_id)),
            )
            .json(&body)
    }

    /// Delete a room.
    ///
    /// `DELETE /rooms/{room_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_room(&self, room_id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!("/rooms/{}", crate::transport::pct(room_id)),
        )
    }

    /// View a list of room sessions.
    ///
    /// `GET /rooms/{room_id}/sessions`
    pub fn retrieve_list_room_sessions(
        &self,
        room_id: &str,
        params: RetrieveListRoomSessionsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<RoomSession>> {
        self.client
            .op_body(
                http::Method::GET,
                format!("/rooms/{}/sessions", crate::transport::pct(room_id)),
            )
            .query(&params)
    }
}

/// Generated from the OpenAPI schema for `CreateRoomRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateRoomRequest {
    /// Enable or disable recording for that room.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_recording: Option<bool>,
    /// The maximum amount of participants allowed in a room. If new participants try to join after that limit is reached, their request will be rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_participants: Option<i64>,
    /// The unique (within the Telnyx account scope) name of the room.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unique_name: Option<String>,
    /// The failover URL where webhooks related to this room will be sent if sending to the primary URL fails. Must include a scheme, such as 'https'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_failover_url: Option<String>,
    /// The URL where webhooks related to this room will be sent. Must include a scheme, such as 'https'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_url: Option<String>,
    /// Specifies how many seconds to wait before timing out a webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_timeout_secs: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomsParams {
    /// To decide if room sessions should be included in the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_sessions: Option<bool>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[date_created_at\]\[eq\], filter\[date_created_at\]\[gte\], filter\[date_created_at\]\[lte\], filter\[date_updated_at\]\[eq\], filter\[date_updated_at\]\[gte\], filter\[date_updated_at\]\[lte\], filter\[unique_name\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListRoomsParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListRoomsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListRoomsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomsParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_created_at: Option<ListRoomsParamsFilterDateCreatedAt>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_updated_at: Option<ListRoomsParamsFilterDateUpdatedAt>,
    /// Unique_name for filtering rooms.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unique_name: Option<String>,
}

/// Generated from the OpenAPI schema for `ListRoomsParamsFilterDateCreatedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomsParamsFilterDateCreatedAt {
    /// ISO 8601 date for filtering rooms created on that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
    /// ISO 8601 date for filtering rooms created on or after that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// ISO 8601 date for filtering rooms created on or before that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

/// Generated from the OpenAPI schema for `ListRoomsParamsFilterDateUpdatedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomsParamsFilterDateUpdatedAt {
    /// ISO 8601 date for filtering rooms updated on that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
    /// ISO 8601 date for filtering rooms updated on or after that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// ISO 8601 date for filtering rooms updated on or before that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

/// Generated from the OpenAPI schema for `ListRoomsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomsParamsPage {
    /// The page number to load.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `PatchRoomRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PatchRoomRequest {
    /// Enable or disable recording for that room.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_recording: Option<bool>,
    /// The maximum amount of participants allowed in a room. If new participants try to join after that limit is reached, their request will be rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_participants: Option<i64>,
    /// The unique (within the Telnyx account scope) name of the room.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unique_name: Option<String>,
    /// The failover URL where webhooks related to this room will be sent if sending to the primary URL fails. Must include a scheme, such as 'https'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_failover_url: Option<String>,
    /// The URL where webhooks related to this room will be sent. Must include a scheme, such as 'https'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_url: Option<String>,
    /// Specifies how many seconds to wait before timing out a webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_timeout_secs: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct RetrieveListRoomSessionsParams {
    /// To decide if room participants should be included in the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_participants: Option<bool>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[date_created_at\]\[eq\], filter\[date_created_at\]\[gte\], filter\[date_created_at\]\[lte\], filter\[date_updated_at\]\[eq\], filter\[date_updated_at\]\[gte\], filter\[date_updated_at\]\[lte\], filter\[date_ended_at\]\[eq\], filte…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<RetrieveListRoomSessionsParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<RetrieveListRoomSessionsParamsPage>,
}

/// Generated from the OpenAPI schema for `RetrieveListRoomSessionsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct RetrieveListRoomSessionsParamsFilter {
    /// Filter active or inactive room sessions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_created_at: Option<RetrieveListRoomSessionsParamsFilterDateCreatedAt>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_ended_at: Option<RetrieveListRoomSessionsParamsFilterDateEndedAt>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_updated_at: Option<RetrieveListRoomSessionsParamsFilterDateUpdatedAt>,
}

/// Generated from the OpenAPI schema for `RetrieveListRoomSessionsParamsFilterDateCreatedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct RetrieveListRoomSessionsParamsFilterDateCreatedAt {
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

/// Generated from the OpenAPI schema for `RetrieveListRoomSessionsParamsFilterDateEndedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct RetrieveListRoomSessionsParamsFilterDateEndedAt {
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

/// Generated from the OpenAPI schema for `RetrieveListRoomSessionsParamsFilterDateUpdatedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct RetrieveListRoomSessionsParamsFilterDateUpdatedAt {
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

/// Generated from the OpenAPI schema for `RetrieveListRoomSessionsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct RetrieveListRoomSessionsParamsPage {
    /// The page number to load.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `Room`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Room {
    /// The identifier of the active room session if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_session_id: Option<String>,
    /// ISO 8601 timestamp when the room was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Enable or disable recording for that room.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_recording: Option<bool>,
    /// A unique identifier for the room.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Maximum participants allowed in the room.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_participants: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sessions: Option<Vec<RoomSession>>,
    /// The unique (within the Telnyx account scope) name of the room.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unique_name: Option<String>,
    /// ISO 8601 timestamp when the room was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// The failover URL where webhooks related to this room will be sent if sending to the primary URL fails. Must include a scheme, such as 'https'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_failover_url: Option<String>,
    /// The URL where webhooks related to this room will be sent. Must include a scheme, such as 'https'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_url: Option<String>,
    /// Specifies how many seconds to wait before timing out a webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_timeout_secs: Option<i64>,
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

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ViewRoomParams {
    /// To decide if room sessions should be included in the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_sessions: Option<bool>,
}
