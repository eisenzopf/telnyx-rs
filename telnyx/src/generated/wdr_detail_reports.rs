//! `WDR Detail Reports` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `WDR Detail Reports` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct WdrDetailReportsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> WdrDetailReportsApi<'a> {
    /// Fetches all Wdr records
    ///
    /// `GET /reports/wdrs`
    pub fn get_paginated_wdrs(
        &self,
        params: GetPaginatedWdrsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<ExternalWdrDetailRecordDto>> {
        self.client
            .op_body(http::Method::GET, "/reports/wdrs")
            .query(&params)
    }
}

/// Generated from the OpenAPI schema for `DownlinkData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DownlinkData {
    /// Downlink data
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// Transmission unit
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<DownlinkDataUnit>,
}

crate::open_enum! {
    /// Transmission unit
    pub enum DownlinkDataUnit {
        /// `B`.
        B => "B",
        /// `KB`.
        Kb => "KB",
        /// `MB`.
        Mb => "MB",
    }
}

/// Generated from the OpenAPI schema for `ExternalWdrDetailRecordDto`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ExternalWdrDetailRecordDto {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<WirelessCost>,
    /// Record created time
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub downlink_data: Option<DownlinkData>,
    /// Session duration in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<f64>,
    /// WDR id
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// International mobile subscriber identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub imsi: Option<String>,
    /// Mobile country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcc: Option<String>,
    /// Mobile network code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mnc: Option<String>,
    /// Phone number
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate: Option<WirelessRate>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Sim card unique identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_card_id: Option<String>,
    /// Sim group unique identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_group_id: Option<String>,
    /// Defined sim group name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_group_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uplink_data: Option<UplinkData>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetPaginatedWdrsParams {
    /// Start date
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// End date
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// Filter results by identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Filter results by mcc.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcc: Option<String>,
    /// Filter results by mnc.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mnc: Option<String>,
    /// Filter results by imsi.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub imsi: Option<String>,
    /// Filter results by sim group name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_group_name: Option<String>,
    /// Filter results by sim group id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_group_id: Option<String>,
    /// Filter results by sim card id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_card_id: Option<String>,
    /// Filter results by phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Field and direction to sort the results by.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<Vec<String>>,
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<GetPaginatedWdrsParamsPage>,
}

/// Generated from the OpenAPI schema for `GetPaginatedWdrsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetPaginatedWdrsParamsPage {
    /// Page number
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// Size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `UplinkData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UplinkData {
    /// Uplink data
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// Transmission unit
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<UplinkDataUnit>,
}

crate::open_enum! {
    /// Transmission unit
    pub enum UplinkDataUnit {
        /// `B`.
        B => "B",
        /// `KB`.
        Kb => "KB",
        /// `MB`.
        Mb => "MB",
    }
}

/// Generated from the OpenAPI schema for `WirelessCost`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WirelessCost {
    /// Final cost. Cost is calculated as rate * unit
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    /// Currency of the rate and cost
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<WirelessCostCurrency>,
}

crate::open_enum! {
    /// Currency of the rate and cost
    pub enum WirelessCostCurrency {
        /// `AUD`.
        Aud => "AUD",
        /// `CAD`.
        Cad => "CAD",
        /// `EUR`.
        Eur => "EUR",
        /// `GBP`.
        Gbp => "GBP",
        /// `USD`.
        Usd => "USD",
    }
}

/// Generated from the OpenAPI schema for `WirelessRate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WirelessRate {
    /// Rate from which cost is calculated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    /// Currency of the rate and cost
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<WirelessRateCurrency>,
}

crate::open_enum! {
    /// Currency of the rate and cost
    pub enum WirelessRateCurrency {
        /// `AUD`.
        Aud => "AUD",
        /// `CAD`.
        Cad => "CAD",
        /// `EUR`.
        Eur => "EUR",
        /// `GBP`.
        Gbp => "GBP",
        /// `USD`.
        Usd => "USD",
    }
}
