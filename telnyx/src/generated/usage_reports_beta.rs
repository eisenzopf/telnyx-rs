//! `Usage Reports (BETA)` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Usage Reports (BETA)` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct UsageReportsBetaApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> UsageReportsBetaApi<'a> {
    /// Get Telnyx product usage data (BETA)
    ///
    /// `GET /usage_reports`
    pub fn get_usage_reports(
        &self,
        params: GetUsageReportsParams,
    ) -> crate::ApiRequest<
        'a,
        crate::ListResponse<std::collections::HashMap<String, serde_json::Value>>,
    > {
        self.client
            .op_body(http::Method::GET, "/usage_reports")
            .query(&params)
    }

    /// Get Usage Reports query options (BETA)
    ///
    /// `GET /usage_reports/options`
    pub fn list_usage_reports_options(
        &self,
        params: ListUsageReportsOptionsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<UsageReportsOptionsRecord>> {
        self.client
            .op_body(http::Method::GET, "/usage_reports/options")
            .query(&params)
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetUsageReportsParams {
    /// Telnyx product
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Breakout by specified product dimensions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimensions: Option<Vec<String>>,
    /// Specified product usage values
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metrics: Option<Vec<String>>,
    /// The start date for the time range you are interested in. The maximum time range is 31 days. Format: YYYY-MM-DDTHH:mm:ssZ
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// The end date for the time range you are interested in. The maximum time range is 31 days. Format: YYYY-MM-DDTHH:mm:ssZ
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// A more user-friendly way to specify the timespan you want to filter by. More options can be found in the Telnyx API Reference docs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_range: Option<String>,
    /// Filter records on dimensions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    /// Return the aggregations for all Managed Accounts under the user making the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_accounts: Option<bool>,
    /// Specifies the sort order for results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<Vec<String>>,
    /// Specify the response format (csv or json). JSON is returned by default, even if not specified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<GetUsageReportsParamsFormat>,
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<GetUsageReportsParamsPage>,
}

crate::open_enum! {
    /// Values of `GetUsageReportsParamsFormat` (open enum).
    pub enum GetUsageReportsParamsFormat {
        /// `csv`.
        Csv => "csv",
        /// `json`.
        Json => "json",
    }
}

/// Generated from the OpenAPI schema for `GetUsageReportsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetUsageReportsParamsPage {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListUsageReportsOptionsParams {
    /// Options (dimensions and metrics) for a given product. If none specified, all products will be returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
}

/// An object following one of the schemas published in `https://developers.telnyx.com/docs/api/v2/detail-records`
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UsageReportsOptionsRecord {
    /// Telnyx Product
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Telnyx Product Dimensions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_dimensions: Option<Vec<String>>,
    /// Telnyx Product Metrics
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_metrics: Option<Vec<String>>,
    /// Subproducts if applicable
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_types: Option<Vec<UsageReportsRecordType>>,
}

/// An object following one of the schemas published in `https://developers.telnyx.com/docs/api/v2/detail-records`
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UsageReportsRecordType {
    /// Telnyx Product Dimensions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_dimensions: Option<Vec<String>>,
    /// Telnyx Product Metrics
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_metrics: Option<Vec<String>>,
    /// Telnyx Product type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}
