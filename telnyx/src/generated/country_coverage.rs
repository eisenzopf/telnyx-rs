//! `Country Coverage` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Country Coverage` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct CountryCoverageApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> CountryCoverageApi<'a> {
    /// Get country coverage
    ///
    /// `GET /country_coverage`
    pub fn retreive_country_coverage(
        &self,
    ) -> crate::ApiRequest<'a, std::collections::HashMap<String, serde_json::Value>> {
        self.client.op_data(http::Method::GET, "/country_coverage")
    }

    /// Get coverage for a specific country
    ///
    /// `GET /country_coverage/countries/{country_code}`
    pub fn retreive_specific_country_coverage(
        &self,
        country_code: &str,
    ) -> crate::ApiRequest<'a, CountryCoverage> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/country_coverage/countries/{}",
                crate::transport::pct(country_code)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `CountryCoverage`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CountryCoverage {
    /// Country ISO code
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Set of features supported
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub international_sms: Option<bool>,
    /// Indicates whether country can be queried with inventory coverage endpoint
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inventory_coverage: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local: Option<CountryCoverageLocal>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mobile: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub national: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub numbers: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p2p: Option<bool>,
    /// Phone number type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<Vec<String>>,
    /// Supports quickship
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quickship: Option<bool>,
    /// Geographic region (e.g., AMER, EMEA, APAC)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// Supports reservable
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reservable: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shared_cost: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toll_free: Option<CountryCoverageTollFree>,
}

/// Generated from the OpenAPI schema for `CountryCoverageLocal`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CountryCoverageLocal {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_pstn_replacement: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub international_sms: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p2p: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quickship: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reservable: Option<bool>,
}

/// Generated from the OpenAPI schema for `CountryCoverageTollFree`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CountryCoverageTollFree {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_pstn_replacement: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub international_sms: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p2p: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quickship: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reservable: Option<bool>,
}
