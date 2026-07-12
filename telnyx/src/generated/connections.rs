//! `Connections` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Connections` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct ConnectionsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> ConnectionsApi<'a> {
    /// List connections
    ///
    /// `GET /connections`
    pub fn list_connections(
        &self,
        params: ListConnectionsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<Connection>> {
        self.client
            .op_body(http::Method::GET, "/connections")
            .query(&params)
    }

    /// Retrieve a connection
    ///
    /// `GET /connections/{id}`
    pub fn retrieve_connection(&self, id: &str) -> crate::ApiRequest<'a, Connection> {
        self.client.op_data(
            http::Method::GET,
            format!("/connections/{}", crate::transport::pct(id)),
        )
    }
}

crate::open_enum! {
    /// `Latency` directs Telnyx to route media through the site with the lowest round-trip time to the user's connection. Telnyx calculates this time using ICMP ping messages. This can be disabled by specifying a site to handle all media.
    pub enum AnchorsiteOverride {
        /// `Latency`.
        Latency => "Latency",
        /// `Chicago, IL`.
        ChicagoIl => "Chicago, IL",
        /// `Ashburn, VA`.
        AshburnVa => "Ashburn, VA",
        /// `San Jose, CA`.
        SanJoseCa => "San Jose, CA",
        /// `Sydney, Australia`.
        SydneyAustralia => "Sydney, Australia",
        /// `Amsterdam, Netherlands`.
        AmsterdamNetherlands => "Amsterdam, Netherlands",
        /// `London, UK`.
        LondonUk => "London, UK",
        /// `Toronto, Canada`.
        TorontoCanada => "Toronto, Canada",
        /// `Vancouver, Canada`.
        VancouverCanada => "Vancouver, Canada",
        /// `Frankfurt, Germany`.
        FrankfurtGermany => "Frankfurt, Germany",
    }
}

/// Generated from the OpenAPI schema for `Connection`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Connection {
    /// Defaults to true
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchorsite_override: Option<AnchorsiteOverride>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_name: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the specific resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_voice_profile_id: Option<ConnectionsOutboundVoiceProfileId>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Tags associated with the connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Determines which webhook format will be used, Telnyx API v1 or v2.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_api_version: Option<ConnectionWebhookApiVersion>,
    /// The failover URL where webhooks related to this connection will be sent if sending to the primary URL fails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_failover_url: Option<String>,
    /// The URL where webhooks related to this connection will be sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_url: Option<String>,
}

crate::open_enum! {
    /// Determines which webhook format will be used, Telnyx API v1 or v2.
    pub enum ConnectionWebhookApiVersion {
        /// `1`.
        N1 => "1",
        /// `2`.
        N2 => "2",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type ConnectionsOutboundVoiceProfileId = serde_json::Value;

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListConnectionsParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[connection_name\], filter\[fqdn\], filter\[outbound_voice_profile_id\], filter\[outbound.outbound_voice_profile_id\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListConnectionsParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListConnectionsParamsPage>,
    /// Specifies the sort order for results. By default sorting direction is ascending. To have the results sorted in descending order add the \<code\> -\</code\> prefix.\<br/\>\<br/\> That is: \<ul\> \<li\> \<code\>connection_name\</code\>: sorts the result by the \<code\>connection_name\</code\> field in…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListConnectionsParamsSort>,
}

/// Generated from the OpenAPI schema for `ListConnectionsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListConnectionsParamsFilter {
    /// Filter by connection_name using nested operations
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_name: Option<ListConnectionsParamsFilterConnectionName>,
    /// If present, connections with an `fqdn` that equals the given value will be returned. Matching is case-sensitive, and the full string must match.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fqdn: Option<String>,
    /// Identifies the associated outbound voice profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_voice_profile_id: Option<String>,
}

/// Filter by connection_name using nested operations
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListConnectionsParamsFilterConnectionName {
    /// If present, connections with \<code\>connection_name\</code\> containing the given value will be returned. Matching is not case-sensitive. Requires at least three characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
}

/// Generated from the OpenAPI schema for `ListConnectionsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListConnectionsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

crate::open_enum! {
    /// Values of `ListConnectionsParamsSort` (open enum).
    pub enum ListConnectionsParamsSort {
        /// `created_at`.
        CreatedAt => "created_at",
        /// `connection_name`.
        ConnectionName => "connection_name",
        /// `active`.
        Active => "active",
    }
}
