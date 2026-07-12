//! `Coverage` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Coverage` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct CoverageApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> CoverageApi<'a> {
    /// List network coverage locations
    ///
    /// `GET /network_coverage`
    pub fn list_network_coverage(
        &self,
        params: ListNetworkCoverageParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<NetworkCoverage>> {
        self.client
            .op_body(http::Method::GET, "/network_coverage")
            .query(&params)
    }
}

crate::open_enum! {
    /// Values of `AvailableService` (open enum).
    pub enum AvailableService {
        /// `cloud_vpn`.
        CloudVpn => "cloud_vpn",
        /// `private_wireless_gateway`.
        PrivateWirelessGateway => "private_wireless_gateway",
        /// `virtual_cross_connect`.
        VirtualCrossConnect => "virtual_cross_connect",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNetworkCoverageParams {
    /// Consolidated filters parameter (deepObject style). Originally: filters\[available_services\]\[contains\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<ListNetworkCoverageParamsFilters>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[location.region\], filter\[location.site\], filter\[location.pop\], filter\[location.code\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListNetworkCoverageParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListNetworkCoverageParamsPage>,
}

/// Generated from the OpenAPI schema for `ListNetworkCoverageParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNetworkCoverageParamsFilter {
    /// The code of associated location to filter on.
    #[serde(rename = "location.code", skip_serializing_if = "Option::is_none")]
    pub location_code: Option<String>,
    /// The POP of associated location to filter on.
    #[serde(rename = "location.pop", skip_serializing_if = "Option::is_none")]
    pub location_pop: Option<String>,
    /// The region of associated location to filter on.
    #[serde(rename = "location.region", skip_serializing_if = "Option::is_none")]
    pub location_region: Option<String>,
    /// The site of associated location to filter on.
    #[serde(rename = "location.site", skip_serializing_if = "Option::is_none")]
    pub location_site: Option<String>,
}

/// Generated from the OpenAPI schema for `ListNetworkCoverageParamsFilters`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNetworkCoverageParamsFilters {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_services: Option<serde_json::Value>,
}

/// Generated from the OpenAPI schema for `ListNetworkCoverageParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNetworkCoverageParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `NetappsLocation`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NetappsLocation {
    /// Location code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Human readable name of location.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Point of presence of location.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pop: Option<String>,
    /// Identifies the geographical region of location.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// Site of location.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site: Option<String>,
}

/// Generated from the OpenAPI schema for `NetworkCoverage`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NetworkCoverage {
    /// List of interface types supported in this region.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_services: Option<Vec<AvailableService>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<NetappsLocation>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}
