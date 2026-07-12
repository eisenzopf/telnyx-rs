//! `Room Compositions` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Room Compositions` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct RoomCompositionsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> RoomCompositionsApi<'a> {
    /// View a list of room compositions.
    ///
    /// `GET /room_compositions`
    pub fn list_room_compositions(
        &self,
        params: ListRoomCompositionsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<RoomComposition>> {
        self.client
            .op_body(http::Method::GET, "/room_compositions")
            .query(&params)
    }

    /// Create a room composition.
    ///
    /// `POST /room_compositions`
    pub fn create_room_composition(
        &self,
        body: CreateRoomCompositionRequest,
    ) -> crate::ApiRequest<'a, RoomComposition> {
        self.client
            .op_data(http::Method::POST, "/room_compositions")
            .json(&body)
    }

    /// View a room composition.
    ///
    /// `GET /room_compositions/{room_composition_id}`
    pub fn view_room_composition(
        &self,
        room_composition_id: &str,
    ) -> crate::ApiRequest<'a, RoomComposition> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/room_compositions/{}",
                crate::transport::pct(room_composition_id)
            ),
        )
    }

    /// Delete a room composition.
    ///
    /// `DELETE /room_compositions/{room_composition_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_room_composition(&self, room_composition_id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/room_compositions/{}",
                crate::transport::pct(room_composition_id)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `CreateRoomCompositionRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateRoomCompositionRequest {
    /// The desired format of the room composition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    /// The desired resolution (width/height in pixels) of the resulting video of the room composition. Both width and height are required to be between 16 and 1280; and width * height should not exceed 1280 * 720
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<String>,
    /// id of the room session associated with the room composition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// Describes the video layout of the room composition in terms of regions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_layout: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// The failover URL where webhooks related to this room composition will be sent if sending to the primary URL fails. Must include a scheme, such as 'https'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_failover_url: Option<String>,
    /// The URL where webhooks related to this room composition will be sent. Must include a scheme, such as 'https'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_url: Option<String>,
    /// Specifies how many seconds to wait before timing out a webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_timeout_secs: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomCompositionsParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[date_created_at\]\[eq\], filter\[date_created_at\]\[gte\], filter\[date_created_at\]\[lte\], filter\[session_id\], filter\[status\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListRoomCompositionsParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListRoomCompositionsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListRoomCompositionsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomCompositionsParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_created_at: Option<ListRoomCompositionsParamsFilterDateCreatedAt>,
    /// The session_id for filtering room compositions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// The status for filtering room compositions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListRoomCompositionsParamsFilterStatus>,
}

/// Generated from the OpenAPI schema for `ListRoomCompositionsParamsFilterDateCreatedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomCompositionsParamsFilterDateCreatedAt {
    /// ISO 8601 date for filtering room compositions created on that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
    /// ISO 8601 date for filtering room compositions created on or after that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// ISO 8601 date for filtering room compositions created on or before that date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

crate::open_enum! {
    /// The status for filtering room compositions.
    pub enum ListRoomCompositionsParamsFilterStatus {
        /// `completed`.
        Completed => "completed",
        /// `processing`.
        Processing => "processing",
        /// `enqueued`.
        Enqueued => "enqueued",
    }
}

/// Generated from the OpenAPI schema for `ListRoomCompositionsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRoomCompositionsParamsPage {
    /// The page number to load.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `RoomComposition`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RoomComposition {
    /// ISO 8601 timestamp when the room composition has completed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
    /// ISO 8601 timestamp when the room composition was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Url to download the composition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub download_url: Option<String>,
    /// Shows the room composition duration in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_secs: Option<i64>,
    /// ISO 8601 timestamp when the room composition has ended.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<String>,
    /// Shows format of the room composition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<RoomCompositionFormat>,
    /// A unique identifier for the room composition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The resolution of the room composition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<String>,
    /// Identify the room associated with the room composition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room_id: Option<String>,
    /// Identify the room session associated with the room composition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// Shows the room composition size in MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_mb: Option<f64>,
    /// ISO 8601 timestamp when the room composition has stated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
    /// Shows the room composition status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<RoomCompositionStatus>,
    /// ISO 8601 timestamp when the room composition was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Identify the user associated with the room composition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// Describes the video layout of the room composition in terms of regions. Limited to 2 regions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_layout: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// The failover URL where webhooks related to this room composition will be sent if sending to the primary URL fails. Must include a scheme, such as 'https'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_failover_url: Option<String>,
    /// The URL where webhooks related to this room composition will be sent. Must include a scheme, such as 'https'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_url: Option<String>,
    /// Specifies how many seconds to wait before timing out a webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_timeout_secs: Option<i64>,
}

crate::open_enum! {
    /// Shows format of the room composition.
    pub enum RoomCompositionFormat {
        /// `mp4`.
        Mp4 => "mp4",
    }
}

crate::open_enum! {
    /// Shows the room composition status.
    pub enum RoomCompositionStatus {
        /// `completed`.
        Completed => "completed",
        /// `enqueued`.
        Enqueued => "enqueued",
        /// `processing`.
        Processing => "processing",
    }
}
