//! `CDR Usage Reports` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `CDR Usage Reports` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct CdrUsageReportsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> CdrUsageReportsApi<'a> {
    /// List CDR usage reports
    ///
    /// `GET /legacy/reporting/usage_reports/voice`
    pub fn get_cdr_usage_reports(
        &self,
        params: GetCdrUsageReportsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<CdrUsageReportResponseLegacy>> {
        self.client
            .op_body(http::Method::GET, "/legacy/reporting/usage_reports/voice")
            .query(&params)
    }

    /// Create a new legacy usage V2 CDR report request
    ///
    /// `POST /legacy/reporting/usage_reports/voice`
    pub fn submit_cdr_usage_report(&self) -> crate::ApiRequest<'a, CdrUsageReportResponseLegacy> {
        self.client
            .op_data(http::Method::POST, "/legacy/reporting/usage_reports/voice")
    }

    /// Get a CDR usage report
    ///
    /// `GET /legacy/reporting/usage_reports/voice/{id}`
    pub fn get_cdr_usage_report(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, CdrUsageReportResponseLegacy> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/legacy/reporting/usage_reports/voice/{}",
                crate::transport::pct(id)
            ),
        )
    }

    /// Delete a V2 legacy usage CDR report request
    ///
    /// `DELETE /legacy/reporting/usage_reports/voice/{id}`
    pub fn delete_cdr_usage_report(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, CdrUsageReportResponseLegacy> {
        self.client.op_data(
            http::Method::DELETE,
            format!(
                "/legacy/reporting/usage_reports/voice/{}",
                crate::transport::pct(id)
            ),
        )
    }

    /// Generates and fetches CDR Usage Reports
    ///
    /// `GET /reports/cdr_usage_reports/sync`
    pub fn get_cdr_usage_report_sync(
        &self,
        params: GetCdrUsageReportSyncParams,
    ) -> crate::ApiRequest<'a, CdrUsageReportResponse> {
        self.client
            .op_data(http::Method::GET, "/reports/cdr_usage_reports/sync")
            .query(&params)
    }
}

/// Generated from the OpenAPI schema for `CdrUsageReportResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CdrUsageReportResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aggregation_type: Option<CdrUsageReportResponseAggregationType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connections: Option<Vec<i64>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
    /// Identifies the resource
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_breakdown: Option<CdrUsageReportResponseProductBreakdown>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<CdrUsageReportResponseStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Values of `CdrUsageReportResponseAggregationType` (open enum).
    pub enum CdrUsageReportResponseAggregationType {
        /// `NO_AGGREGATION`.
        NoAggregation => "NO_AGGREGATION",
        /// `CONNECTION`.
        Connection => "CONNECTION",
        /// `TAG`.
        Tag => "TAG",
        /// `BILLING_GROUP`.
        BillingGroup => "BILLING_GROUP",
    }
}

/// Legacy V2 CDR usage report response
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CdrUsageReportResponseLegacy {
    /// Aggregation type: All = 0, By Connections = 1, By Tags = 2, By Billing Group = 3
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aggregation_type: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connections: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
    /// Identifies the resource
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Product breakdown type: No breakdown = 0, DID vs Toll-free = 1, Country = 2, DID vs Toll-free per Country = 3
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_breakdown: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// Status of the report: Pending = 1, Complete = 2, Failed = 3, Expired = 4
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Values of `CdrUsageReportResponseProductBreakdown` (open enum).
    pub enum CdrUsageReportResponseProductBreakdown {
        /// `NO_BREAKDOWN`.
        NoBreakdown => "NO_BREAKDOWN",
        /// `DID_VS_TOLL_FREE`.
        DidVsTollFree => "DID_VS_TOLL_FREE",
        /// `COUNTRY`.
        Country => "COUNTRY",
        /// `DID_VS_TOLL_FREE_PER_COUNTRY`.
        DidVsTollFreePerCountry => "DID_VS_TOLL_FREE_PER_COUNTRY",
    }
}

crate::open_enum! {
    /// Values of `CdrUsageReportResponseStatus` (open enum).
    pub enum CdrUsageReportResponseStatus {
        /// `PENDING`.
        Pending => "PENDING",
        /// `COMPLETE`.
        Complete => "COMPLETE",
        /// `FAILED`.
        Failed => "FAILED",
        /// `EXPIRED`.
        Expired => "EXPIRED",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetCdrUsageReportSyncParams {
    /// Start of the date range filter (inclusive, ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<chrono::DateTime<chrono::Utc>>,
    /// End of the date range filter (inclusive, ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<chrono::DateTime<chrono::Utc>>,
    /// Type of aggregation to apply to the results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aggregation_type: Option<GetCdrUsageReportSyncParamsAggregationType>,
    /// Filter results by product breakdown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_breakdown: Option<GetCdrUsageReportSyncParamsProductBreakdown>,
    /// Filter results by connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connections: Option<Vec<f64>>,
}

crate::open_enum! {
    /// Values of `GetCdrUsageReportSyncParamsAggregationType` (open enum).
    pub enum GetCdrUsageReportSyncParamsAggregationType {
        /// `NO_AGGREGATION`.
        NoAggregation => "NO_AGGREGATION",
        /// `CONNECTION`.
        Connection => "CONNECTION",
        /// `TAG`.
        Tag => "TAG",
        /// `BILLING_GROUP`.
        BillingGroup => "BILLING_GROUP",
    }
}

crate::open_enum! {
    /// Values of `GetCdrUsageReportSyncParamsProductBreakdown` (open enum).
    pub enum GetCdrUsageReportSyncParamsProductBreakdown {
        /// `NO_BREAKDOWN`.
        NoBreakdown => "NO_BREAKDOWN",
        /// `DID_VS_TOLL_FREE`.
        DidVsTollFree => "DID_VS_TOLL_FREE",
        /// `COUNTRY`.
        Country => "COUNTRY",
        /// `DID_VS_TOLL_FREE_PER_COUNTRY`.
        DidVsTollFreePerCountry => "DID_VS_TOLL_FREE_PER_COUNTRY",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetCdrUsageReportsParams {
    /// Page number
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// Size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_page: Option<i64>,
}
