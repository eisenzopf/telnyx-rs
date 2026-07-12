//! `Mobile Network Operators` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Mobile Network Operators` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct MobileNetworkOperatorsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> MobileNetworkOperatorsApi<'a> {
    /// List mobile network operators
    ///
    /// `GET /mobile_network_operators`
    pub fn get_mobile_network_operators(
        &self,
        params: GetMobileNetworkOperatorsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<MobileNetworkOperator>> {
        self.client
            .op_body(http::Method::GET, "/mobile_network_operators")
            .query(&params)
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetMobileNetworkOperatorsParams {
    /// Consolidated filter parameter for mobile network operators (deepObject style). Originally: filter\[name\]\[starts_with\], filter\[name\]\[contains\], filter\[name\]\[ends_with\], filter\[country_code\], filter\[mcc\], filter\[mnc\], filter\[tadig\], filter\[network_preferences_enabled\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<GetMobileNetworkOperatorsParamsFilter>,
    /// Consolidated pagination parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<GetMobileNetworkOperatorsParamsPage>,
}

/// Generated from the OpenAPI schema for `GetMobileNetworkOperatorsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetMobileNetworkOperatorsParamsFilter {
    /// Filter by exact country_code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Filter by exact MCC.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcc: Option<String>,
    /// Filter by exact MNC.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mnc: Option<String>,
    /// Advanced name filtering operations
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<GetMobileNetworkOperatorsParamsFilterName>,
    /// Filter by network_preferences_enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_preferences_enabled: Option<bool>,
    /// Filter by exact TADIG.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tadig: Option<String>,
}

/// Advanced name filtering operations
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetMobileNetworkOperatorsParamsFilterName {
    /// Filter by name containing match.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
    /// Filter by name ending with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_with: Option<String>,
    /// Filter by name starting with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starts_with: Option<String>,
}

/// Generated from the OpenAPI schema for `GetMobileNetworkOperatorsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetMobileNetworkOperatorsParamsPage {
    /// The page number to load.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `MobileNetworkOperator`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobileNetworkOperator {
    /// The mobile operator two-character (ISO 3166-1 alpha-2) origin country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// MCC stands for Mobile Country Code. It's a three decimal digit that identifies a country.\<br/\>\<br/\> This code is commonly seen joined with a Mobile Network Code (MNC) in a tuple that allows identifying a carrier known as PLMN (Public Land Mobile Network) code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcc: Option<String>,
    /// MNC stands for Mobile Network Code. It's a two to three decimal digits that identify a network.\<br/\>\<br/\> This code is commonly seen joined with a Mobile Country Code (MCC) in a tuple that allows identifying a carrier known as PLMN (Public Land Mobile Network) code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mnc: Option<String>,
    /// The network operator name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Indicate whether the mobile network operator can be set as preferred in the Network Preferences API.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_preferences_enabled: Option<bool>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// TADIG stands for Transferred Account Data Interchange Group. The TADIG code is a unique identifier for network operators in GSM mobile networks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tadig: Option<String>,
}
