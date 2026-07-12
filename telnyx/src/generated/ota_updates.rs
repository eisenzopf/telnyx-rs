//! `OTA updates` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `OTA updates` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct OtaUpdatesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> OtaUpdatesApi<'a> {
    /// List OTA updates
    ///
    /// `GET /ota_updates`
    pub fn list_ota_updates(
        &self,
        params: ListOtaUpdatesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<SimplifiedOtaUpdate>> {
        self.client
            .op_body(http::Method::GET, "/ota_updates")
            .query(&params)
    }

    /// Get OTA update
    ///
    /// `GET /ota_updates/{id}`
    pub fn get_ota_update(&self, id: &str) -> crate::ApiRequest<'a, CompleteOtaUpdate> {
        self.client.op_data(
            http::Method::GET,
            format!("/ota_updates/{}", crate::transport::pct(id)),
        )
    }
}

/// This object represents an Over the Air (OTA) update request. It allows tracking the current status of a operation that apply settings in a particular SIM card. \<br/\>\<br/\>
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CompleteOtaUpdate {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// A JSON object representation of the operation. The information present here will relate directly to the source of the OTA request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<CompleteOtaUpdateSettings>,
    /// The identification UUID of the related SIM card resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_card_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<CompleteOtaUpdateStatus>,
    /// Represents the type of the operation requested. This will relate directly to the source of the request.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<CompleteOtaUpdateType>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// A JSON object representation of the operation. The information present here will relate directly to the source of the OTA request.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CompleteOtaUpdateSettings {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mobile_network_operators_preferences: Option<MobileNetworkOperatorsPreferencesResponse>,
}

crate::open_enum! {
    /// Values of `CompleteOtaUpdateStatus` (open enum).
    pub enum CompleteOtaUpdateStatus {
        /// `in-progress`.
        InProgress => "in-progress",
        /// `completed`.
        Completed => "completed",
        /// `failed`.
        Failed => "failed",
    }
}

crate::open_enum! {
    /// Represents the type of the operation requested. This will relate directly to the source of the request.
    pub enum CompleteOtaUpdateType {
        /// `sim_card_network_preferences`.
        SimCardNetworkPreferences => "sim_card_network_preferences",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListOtaUpdatesParams {
    /// Consolidated filter parameter for OTA updates (deepObject style). Originally: filter\[status\], filter\[sim_card_id\], filter\[type\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListOtaUpdatesParamsFilter>,
    /// Consolidated pagination parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListOtaUpdatesParamsPage>,
}

/// Generated from the OpenAPI schema for `ListOtaUpdatesParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListOtaUpdatesParamsFilter {
    /// The SIM card identification UUID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_card_id: Option<String>,
    /// Filter by a specific status of the resource's lifecycle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListOtaUpdatesParamsFilterStatus>,
    /// Filter by type.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<ListOtaUpdatesParamsFilterType>,
}

crate::open_enum! {
    /// Filter by a specific status of the resource's lifecycle.
    pub enum ListOtaUpdatesParamsFilterStatus {
        /// `in-progress`.
        InProgress => "in-progress",
        /// `completed`.
        Completed => "completed",
        /// `failed`.
        Failed => "failed",
    }
}

crate::open_enum! {
    /// Filter by type.
    pub enum ListOtaUpdatesParamsFilterType {
        /// `sim_card_network_preferences`.
        SimCardNetworkPreferences => "sim_card_network_preferences",
    }
}

/// Generated from the OpenAPI schema for `ListOtaUpdatesParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListOtaUpdatesParamsPage {
    /// The page number to load.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type MobileNetworkOperatorsPreferencesResponse = serde_json::Value;

/// This object represents an Over the Air (OTA) update request. It allows tracking the current status of a operation that apply settings in a particular SIM card. \<br/\>\<br/\>
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimplifiedOtaUpdate {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The identification UUID of the related SIM card resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_card_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<SimplifiedOtaUpdateStatus>,
    /// Represents the type of the operation requested. This will relate directly to the source of the request.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<SimplifiedOtaUpdateType>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Values of `SimplifiedOtaUpdateStatus` (open enum).
    pub enum SimplifiedOtaUpdateStatus {
        /// `in-progress`.
        InProgress => "in-progress",
        /// `completed`.
        Completed => "completed",
        /// `failed`.
        Failed => "failed",
    }
}

crate::open_enum! {
    /// Represents the type of the operation requested. This will relate directly to the source of the request.
    pub enum SimplifiedOtaUpdateType {
        /// `sim_card_network_preferences`.
        SimCardNetworkPreferences => "sim_card_network_preferences",
    }
}
