//! `Telco Data Usage Reports` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Telco Data Usage Reports` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct TelcoDataUsageReportsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> TelcoDataUsageReportsApi<'a> {
    /// List telco data usage reports
    ///
    /// `GET /legacy/reporting/usage_reports/number_lookup`
    pub fn get_telco_data_usage_reports(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<TelcoDataUsageReportResponse>> {
        self.client.op_body(
            http::Method::GET,
            "/legacy/reporting/usage_reports/number_lookup",
        )
    }

    /// Submit telco data usage report
    ///
    /// `POST /legacy/reporting/usage_reports/number_lookup`
    pub fn submit_telco_data_usage_report(
        &self,
    ) -> crate::ApiRequest<'a, TelcoDataUsageReportResponse> {
        self.client.op_data(
            http::Method::POST,
            "/legacy/reporting/usage_reports/number_lookup",
        )
    }

    /// Get telco data usage report by ID
    ///
    /// `GET /legacy/reporting/usage_reports/number_lookup/{id}`
    pub fn get_telco_data_usage_report(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, TelcoDataUsageReportResponse> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/legacy/reporting/usage_reports/number_lookup/{}",
                crate::transport::pct(id)
            ),
        )
    }

    /// Delete telco data usage report
    ///
    /// `DELETE /legacy/reporting/usage_reports/number_lookup/{id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_telco_data_usage_report(&self, id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/legacy/reporting/usage_reports/number_lookup/{}",
                crate::transport::pct(id)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `TelcoDataAggregation`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TelcoDataAggregation {
    /// Currency code
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Total cost for this aggregation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_cost: Option<f64>,
    /// Total number of lookups performed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_dips: Option<i64>,
    /// Type of telco data lookup
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
}

/// Generated from the OpenAPI schema for `TelcoDataUsageRecord`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TelcoDataUsageRecord {
    /// List of aggregations by lookup type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aggregations: Option<Vec<TelcoDataAggregation>>,
    /// Record type identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// User ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

/// Telco data usage report response
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TelcoDataUsageReportResponse {
    /// Type of aggregation used in the report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aggregation_type: Option<String>,
    /// Timestamp when the report was created
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// End date of the report period
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// Unique identifier for the report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// List of managed account IDs included in the report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_accounts: Option<Vec<String>>,
    /// Record type identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// URL to download the complete report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_url: Option<String>,
    /// Array of usage records
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Vec<TelcoDataUsageRecord>>,
    /// Start date of the report period
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// Current status of the report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Timestamp when the report was last updated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}
