//! `IPs` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `IPs` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct IPsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> IPsApi<'a> {
    /// List Ips
    ///
    /// `GET /ips`
    pub fn list_ips(
        &self,
        params: ListIpsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<Ip>> {
        self.client
            .op_body(http::Method::GET, "/ips")
            .query(&params)
    }

    /// Create an Ip
    ///
    /// `POST /ips`
    pub fn create_ip(&self, body: CreateIpRequest) -> crate::ApiRequest<'a, Ip> {
        self.client.op_data(http::Method::POST, "/ips").json(&body)
    }

    /// Retrieve an Ip
    ///
    /// `GET /ips/{id}`
    pub fn retrieve_ip(&self, id: &str) -> crate::ApiRequest<'a, Ip> {
        self.client.op_data(
            http::Method::GET,
            format!("/ips/{}", crate::transport::pct(id)),
        )
    }

    /// Update an Ip
    ///
    /// `PATCH /ips/{id}`
    pub fn update_ip(&self, id: &str, body: UpdateIpRequest) -> crate::ApiRequest<'a, Ip> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/ips/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete an Ip
    ///
    /// `DELETE /ips/{id}`
    pub fn delete_ip(&self, id: &str) -> crate::ApiRequest<'a, Ip> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/ips/{}", crate::transport::pct(id)),
        )
    }
}

/// Generated from the OpenAPI schema for `CreateIpRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateIpRequest {
    /// ID of the IP Connection to which this IP should be attached.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// IP adddress represented by this resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    /// Port to use when connecting to this IP.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<i64>,
}

/// Generated from the OpenAPI schema for `Ip`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Ip {
    /// ID of the IP Connection to which this IP should be attached.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the type of resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// IP adddress represented by this resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    /// Port to use when connecting to this IP.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<i64>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListIpsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListIpsParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[connection_id\], filter\[ip_address\], filter\[port\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListIpsParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListIpsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListIpsParamsFilter {
    /// ID of the IP Connection to which this IP should be attached.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// IP adddress represented by this resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    /// Port to use when connecting to this IP.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<i64>,
}

/// Generated from the OpenAPI schema for `ListIpsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListIpsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `UpdateIpRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateIpRequest {
    /// ID of the IP Connection to which this IP should be attached.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// IP adddress represented by this resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    /// Port to use when connecting to this IP.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<i64>,
}
