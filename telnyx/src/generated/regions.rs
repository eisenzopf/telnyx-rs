//! `Regions` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Regions` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct RegionsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> RegionsApi<'a> {
    /// List all Regions
    ///
    /// `GET /regions`
    pub fn list_regions(&self) -> crate::ApiRequest<'a, crate::ListResponse<NetappsRegion>> {
        self.client.op_body(http::Method::GET, "/regions")
    }
}

/// Generated from the OpenAPI schema for `NetappsRegion`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NetappsRegion {
    /// A code for the region.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// A name for the region.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// List of interface types supported in this region.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supported_interfaces: Option<Vec<String>>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}
