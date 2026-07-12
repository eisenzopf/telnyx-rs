//! `Mobile Voice Connections` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Mobile Voice Connections` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct MobileVoiceConnectionsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> MobileVoiceConnectionsApi<'a> {
    /// List Mobile Voice Connections
    ///
    /// `GET /v2/mobile_voice_connections`
    pub fn list_mobile_voice_connections(
        &self,
        params: ListMobileVoiceConnectionsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<MobileVoiceConnection>> {
        self.client
            .op_body(http::Method::GET, "/v2/mobile_voice_connections")
            .query(&params)
    }

    /// Create a Mobile Voice Connection
    ///
    /// `POST /v2/mobile_voice_connections`
    pub fn create_mobile_voice_connection(
        &self,
        body: MobileVoiceConnectionCreate,
    ) -> crate::ApiRequest<'a, MobileVoiceConnection> {
        self.client
            .op_data(http::Method::POST, "/v2/mobile_voice_connections")
            .json(&body)
    }

    /// Retrieve a Mobile Voice Connection
    ///
    /// `GET /v2/mobile_voice_connections/{id}`
    pub fn retrieve_mobile_voice_connection(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, MobileVoiceConnection> {
        self.client.op_data(
            http::Method::GET,
            format!("/v2/mobile_voice_connections/{}", crate::transport::pct(id)),
        )
    }

    /// Update a Mobile Voice Connection
    ///
    /// `PATCH /v2/mobile_voice_connections/{id}`
    pub fn update_mobile_voice_connection(
        &self,
        id: &str,
        body: MobileVoiceConnectionUpdate,
    ) -> crate::ApiRequest<'a, MobileVoiceConnection> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/v2/mobile_voice_connections/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete a Mobile Voice Connection
    ///
    /// `DELETE /v2/mobile_voice_connections/{id}`
    pub fn delete_mobile_voice_connection(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, MobileVoiceConnection> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/v2/mobile_voice_connections/{}", crate::transport::pct(id)),
        )
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListMobileVoiceConnectionsParams {
    /// The page number to load
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// The size of the page
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Filter by connection name containing the given string
    #[serde(
        rename = "filter[connection_name][contains]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_connection_name_contains: Option<String>,
    /// Sort by field (e.g., created_at, connection_name, active). Prefix with - for descending order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
}

/// Generated from the OpenAPI schema for `MobileVoiceConnection`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobileVoiceConnection {
    /// Indicates if the connection is active.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// The name of the connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<MobileVoiceConnectionInbound>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<MobileVoiceConnectionOutbound>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<MobileVoiceConnectionRecordType>,
    /// A list of tags associated with the connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// The API version for webhooks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_api_version: Option<MobileVoiceConnectionWebhookApiVersion>,
    /// The failover URL where webhooks are sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_failover_url: Option<String>,
    /// The URL where webhooks are sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_url: Option<String>,
    /// The timeout for webhooks in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_timeout_secs: Option<i64>,
}

/// Generated from the OpenAPI schema for `MobileVoiceConnectionCreate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobileVoiceConnectionCreate {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<MobileVoiceConnectionCreateInbound>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<MobileVoiceConnectionCreateOutbound>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_api_version: Option<MobileVoiceConnectionCreateWebhookApiVersion>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_failover_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_timeout_secs: Option<i64>,
}

/// Generated from the OpenAPI schema for `MobileVoiceConnectionCreateInbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobileVoiceConnectionCreateInbound {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
}

/// Generated from the OpenAPI schema for `MobileVoiceConnectionCreateOutbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobileVoiceConnectionCreateOutbound {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_voice_profile_id: Option<String>,
}

crate::open_enum! {
    /// Values of `MobileVoiceConnectionCreateWebhookApiVersion` (open enum).
    pub enum MobileVoiceConnectionCreateWebhookApiVersion {
        /// `1`.
        N1 => "1",
        /// `2`.
        N2 => "2",
    }
}

/// Generated from the OpenAPI schema for `MobileVoiceConnectionInbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobileVoiceConnectionInbound {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
}

/// Generated from the OpenAPI schema for `MobileVoiceConnectionOutbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobileVoiceConnectionOutbound {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_voice_profile_id: Option<String>,
}

crate::open_enum! {
    /// Identifies the type of the resource.
    pub enum MobileVoiceConnectionRecordType {
        /// `mobile_voice_connection`.
        MobileVoiceConnection => "mobile_voice_connection",
    }
}

/// Generated from the OpenAPI schema for `MobileVoiceConnectionUpdate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobileVoiceConnectionUpdate {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<MobileVoiceConnectionUpdateInbound>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<MobileVoiceConnectionUpdateOutbound>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_api_version: Option<MobileVoiceConnectionUpdateWebhookApiVersion>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_failover_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_timeout_secs: Option<i64>,
}

/// Generated from the OpenAPI schema for `MobileVoiceConnectionUpdateInbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobileVoiceConnectionUpdateInbound {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
}

/// Generated from the OpenAPI schema for `MobileVoiceConnectionUpdateOutbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobileVoiceConnectionUpdateOutbound {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_voice_profile_id: Option<String>,
}

crate::open_enum! {
    /// Values of `MobileVoiceConnectionUpdateWebhookApiVersion` (open enum).
    pub enum MobileVoiceConnectionUpdateWebhookApiVersion {
        /// `1`.
        N1 => "1",
        /// `2`.
        N2 => "2",
    }
}

crate::open_enum! {
    /// The API version for webhooks.
    pub enum MobileVoiceConnectionWebhookApiVersion {
        /// `1`.
        N1 => "1",
        /// `2`.
        N2 => "2",
    }
}
