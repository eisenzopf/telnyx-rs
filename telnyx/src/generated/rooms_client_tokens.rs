//! `Rooms Client Tokens` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Rooms Client Tokens` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct RoomsClientTokensApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> RoomsClientTokensApi<'a> {
    /// Create Client Token to join a room.
    ///
    /// `POST /rooms/{room_id}/actions/generate_join_client_token`
    pub fn create_room_client_token(
        &self,
        room_id: &str,
        body: CreateRoomClientTokenRequest,
    ) -> crate::ApiRequest<'a, CreateRoomClientTokenResponseData> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/rooms/{}/actions/generate_join_client_token",
                    crate::transport::pct(room_id)
                ),
            )
            .json(&body)
    }

    /// Refresh Client Token to join a room.
    ///
    /// `POST /rooms/{room_id}/actions/refresh_client_token`
    pub fn refresh_room_client_token(
        &self,
        room_id: &str,
        body: RefreshRoomClientTokenRequest,
    ) -> crate::ApiRequest<'a, RefreshRoomClientTokenResponseData> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/rooms/{}/actions/refresh_client_token",
                    crate::transport::pct(room_id)
                ),
            )
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `CreateRoomClientTokenRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateRoomClientTokenRequest {
    /// The time to live in seconds of the Refresh Token, after that time the Refresh Token is invalid and can't be used to refresh Client Token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_token_ttl_secs: Option<i64>,
    /// The time to live in seconds of the Client Token, after that time the Client Token is invalid and can't be used to join a Room.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_ttl_secs: Option<i64>,
}

/// Generated from the OpenAPI schema for `CreateRoomClientTokenResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateRoomClientTokenResponseData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
    /// ISO 8601 timestamp when the refresh token expires.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_token_expires_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// ISO 8601 timestamp when the token expires.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_expires_at: Option<String>,
}

/// Generated from the OpenAPI schema for `RefreshRoomClientTokenRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RefreshRoomClientTokenRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
    /// The time to live in seconds of the Client Token, after that time the Client Token is invalid and can't be used to join a Room.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_ttl_secs: Option<i64>,
}

/// Generated from the OpenAPI schema for `RefreshRoomClientTokenResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RefreshRoomClientTokenResponseData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// ISO 8601 timestamp when the token expires.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_expires_at: Option<String>,
}
