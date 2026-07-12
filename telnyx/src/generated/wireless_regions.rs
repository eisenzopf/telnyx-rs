//! `Wireless Regions` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Wireless Regions` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct WirelessRegionsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> WirelessRegionsApi<'a> {
    /// Get all wireless regions
    ///
    /// `GET /wireless/regions`
    pub fn wireless_regions_get_all(
        &self,
        params: WirelessRegionsGetAllParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<WirelessRegion>> {
        self.client
            .op_body(http::Method::GET, "/wireless/regions")
            .query(&params)
    }
}

/// Generated from the OpenAPI schema for `WirelessRegion`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WirelessRegion {
    /// The unique code of the region.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Timestamp when the region was inserted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inserted_at: Option<String>,
    /// The name of the region.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Timestamp when the region was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct WirelessRegionsGetAllParams {
    /// The product for which to list regions (e.g., 'public_ips', 'private_wireless_gateways').
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
}
