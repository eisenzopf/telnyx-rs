//! `Room Participants` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Room Participants` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct RoomParticipantsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> RoomParticipantsApi<'a> {
    /// View a list of room participants.
    ///
    /// `GET /room_participants`
    pub fn list_room_participants(
        &self,
        params: ListRoomParticipantsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<RoomParticipant>> {
        self.client
            .op_body(http::Method::GET, "/room_participants")
            .query(&params)
    }

    /// View a room participant.
    ///
    /// `GET /room_participants/{room_participant_id}`
    pub fn view_room_participant(
        &self,
        room_participant_id: &str,
    ) -> crate::ApiRequest<'a, RoomParticipant> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/room_participants/{}",
                crate::transport::pct(room_participant_id)
            ),
        )
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomParticipantsParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[date_joined_at\]\[eq\], filter\[date_joined_at\]\[gte\], filter\[date_joined_at\]\[lte\], filter\[date_updated_at\]\[eq\], filter\[date_updated_at\]\[gte\], filter\[date_updated_at\]\[lte\], filter\[date_left_at\]\[eq\], filter\[d…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListRoomParticipantsParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListRoomParticipantsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListRoomParticipantsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomParticipantsParamsFilter {
    /// Filter room participants based on the context.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_joined_at: Option<ListRoomParticipantsParamsFilterDateJoinedAt>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_left_at: Option<ListRoomParticipantsParamsFilterDateLeftAt>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_updated_at: Option<ListRoomParticipantsParamsFilterDateUpdatedAt>,
    /// Session_id for filtering room participants.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}

/// Generated from the OpenAPI schema for `ListRoomParticipantsParamsFilterDateJoinedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomParticipantsParamsFilterDateJoinedAt {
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

/// Generated from the OpenAPI schema for `ListRoomParticipantsParamsFilterDateLeftAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomParticipantsParamsFilterDateLeftAt {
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

/// Generated from the OpenAPI schema for `ListRoomParticipantsParamsFilterDateUpdatedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomParticipantsParamsFilterDateUpdatedAt {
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

/// Generated from the OpenAPI schema for `ListRoomParticipantsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomParticipantsParamsPage {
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
