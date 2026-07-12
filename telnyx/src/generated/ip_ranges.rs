//! `IP Ranges` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `IP Ranges` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct IpRangesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> IpRangesApi<'a> {
    /// List all Access IP Ranges
    ///
    /// `GET /access_ip_ranges`
    pub fn list_access_ip_ranges(
        &self,
        params: ListAccessIpRangesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<AccessIpRangeResponseSchema>> {
        self.client
            .op_body(http::Method::GET, "/access_ip_ranges")
            .query(&params)
    }

    /// Create new Access IP Range
    ///
    /// `POST /access_ip_ranges`
    pub fn create_access_ip_range(
        &self,
        body: AccessIpRangePost,
    ) -> crate::ApiRequest<'a, AccessIpRangeResponseSchema> {
        self.client
            .op_body(http::Method::POST, "/access_ip_ranges")
            .json(&body)
    }

    /// Delete access IP ranges
    ///
    /// `DELETE /access_ip_ranges/{access_ip_range_id}`
    pub fn delete_access_ip_range(
        &self,
        access_ip_range_id: &str,
    ) -> crate::ApiRequest<'a, AccessIpRangeResponseSchema> {
        self.client.op_body(
            http::Method::DELETE,
            format!(
                "/access_ip_ranges/{}",
                crate::transport::pct(access_ip_range_id)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `AccessIpRangePost`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AccessIpRangePost {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cidr_block: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Generated from the OpenAPI schema for `AccessIpRangeResponseSchema`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AccessIpRangeResponseSchema {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cidr_block: Option<String>,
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
pub struct ListAccessIpRangesParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[cidr_block\], filter\[cidr_block\]\[startswith\], filter\[cidr_block\]\[endswith\], filter\[cidr_block\]\[contains\], filter\[created_at\]. Supports complex bracket operations for dynamic filtering.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListAccessIpRangesParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListAccessIpRangesParamsPage>,
}

/// Generated from the OpenAPI schema for `ListAccessIpRangesParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListAccessIpRangesParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cidr_block: Option<serde_json::Value>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<serde_json::Value>,
}

/// Generated from the OpenAPI schema for `ListAccessIpRangesParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListAccessIpRangesParamsPage {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}
