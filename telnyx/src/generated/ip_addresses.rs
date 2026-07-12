//! `IP Addresses` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `IP Addresses` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct IpAddressesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> IpAddressesApi<'a> {
    /// List all Access IP Addresses
    ///
    /// `GET /access_ip_address`
    pub fn list_access_ip_addresses(
        &self,
        params: ListAccessIpAddressesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<AccessIpAddressResponseSchema>> {
        self.client
            .op_body(http::Method::GET, "/access_ip_address")
            .query(&params)
    }

    /// Create new Access IP Address
    ///
    /// `POST /access_ip_address`
    pub fn create_access_ip_address(
        &self,
        body: AccessIpAddressPost,
    ) -> crate::ApiRequest<'a, AccessIpAddressResponseSchema> {
        self.client
            .op_body(http::Method::POST, "/access_ip_address")
            .json(&body)
    }

    /// Retrieve an access IP address
    ///
    /// `GET /access_ip_address/{access_ip_address_id}`
    pub fn get_access_ip_address(
        &self,
        access_ip_address_id: &str,
    ) -> crate::ApiRequest<'a, AccessIpAddressResponseSchema> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/access_ip_address/{}",
                crate::transport::pct(access_ip_address_id)
            ),
        )
    }

    /// Delete access IP address
    ///
    /// `DELETE /access_ip_address/{access_ip_address_id}`
    pub fn delete_access_ip_address(
        &self,
        access_ip_address_id: &str,
    ) -> crate::ApiRequest<'a, AccessIpAddressResponseSchema> {
        self.client.op_body(
            http::Method::DELETE,
            format!(
                "/access_ip_address/{}",
                crate::transport::pct(access_ip_address_id)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `AccessIpAddressPost`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AccessIpAddressPost {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
}

/// Generated from the OpenAPI schema for `AccessIpAddressResponseSchema`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AccessIpAddressResponseSchema {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<CloudflareSyncStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

crate::open_enum! {
    /// An enumeration.
    pub enum CloudflareSyncStatus {
        /// `pending`.
        Pending => "pending",
        /// `added`.
        Added => "added",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListAccessIpAddressesParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[ip_source\], filter\[ip_address\], filter\[created_at\]. Supports complex bracket operations for dynamic filtering.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListAccessIpAddressesParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListAccessIpAddressesParamsPage>,
}

/// Generated from the OpenAPI schema for `ListAccessIpAddressesParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListAccessIpAddressesParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<serde_json::Value>,
    /// Filter by IP address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    /// Filter by IP source
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_source: Option<String>,
}

/// Generated from the OpenAPI schema for `ListAccessIpAddressesParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListAccessIpAddressesParamsPage {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}
