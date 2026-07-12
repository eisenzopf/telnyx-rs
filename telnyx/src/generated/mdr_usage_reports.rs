//! `MDR Usage Reports` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `MDR Usage Reports` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct MdrUsageReportsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> MdrUsageReportsApi<'a> {
    /// List MDR usage reports
    ///
    /// `GET /legacy/reporting/usage_reports/messaging`
    pub fn get_mdr_usage_reports(
        &self,
        params: GetMdrUsageReportsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<MdrUsageReportResponseLegacy>> {
        self.client
            .op_body(
                http::Method::GET,
                "/legacy/reporting/usage_reports/messaging",
            )
            .query(&params)
    }

    /// Create a new legacy usage V2 MDR report request
    ///
    /// `POST /legacy/reporting/usage_reports/messaging`
    pub fn submit_mdr_usage_report(&self) -> crate::ApiRequest<'a, MdrUsageReportResponseLegacy> {
        self.client.op_data(
            http::Method::POST,
            "/legacy/reporting/usage_reports/messaging",
        )
    }

    /// Get an MDR usage report
    ///
    /// `GET /legacy/reporting/usage_reports/messaging/{id}`
    pub fn get_mdr_usage_report(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, MdrUsageReportResponseLegacy> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/legacy/reporting/usage_reports/messaging/{}",
                crate::transport::pct(id)
            ),
        )
    }

    /// Delete a V2 legacy usage MDR report request
    ///
    /// `DELETE /legacy/reporting/usage_reports/messaging/{id}`
    pub fn delete_mdr_usage_report(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, MdrUsageReportResponseLegacy> {
        self.client.op_data(
            http::Method::DELETE,
            format!(
                "/legacy/reporting/usage_reports/messaging/{}",
                crate::transport::pct(id)
            ),
        )
    }

    /// Fetch all Messaging usage reports
    ///
    /// `GET /reports/mdr_usage_reports`
    pub fn get_mdr_usage_reports_(
        &self,
        params: GetMdrUsageReportsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<MdrUsageReportResponse>> {
        self.client
            .op_body(http::Method::GET, "/reports/mdr_usage_reports")
            .query(&params)
    }

    /// Create MDR Usage Report
    ///
    /// `POST /reports/mdr_usage_reports`
    pub fn submit_usage_report(&self) -> crate::ApiRequest<'a, MdrUsageReportResponse> {
        self.client
            .op_data(http::Method::POST, "/reports/mdr_usage_reports")
    }

    /// Generate and fetch MDR Usage Report
    ///
    /// `GET /reports/mdr_usage_reports/sync`
    pub fn get_mdr_usage_report_sync(
        &self,
        params: GetMdrUsageReportSyncParams,
    ) -> crate::ApiRequest<'a, MdrUsageReportResponse> {
        self.client
            .op_data(http::Method::GET, "/reports/mdr_usage_reports/sync")
            .query(&params)
    }

    /// Retrieve messaging report
    ///
    /// `GET /reports/mdr_usage_reports/{id}`
    pub fn get_usage_report(&self, id: &str) -> crate::ApiRequest<'a, MdrUsageReportResponse> {
        self.client.op_data(
            http::Method::GET,
            format!("/reports/mdr_usage_reports/{}", crate::transport::pct(id)),
        )
    }

    /// Delete MDR Usage Report
    ///
    /// `DELETE /reports/mdr_usage_reports/{id}`
    pub fn delete_usage_report(&self, id: &str) -> crate::ApiRequest<'a, MdrUsageReportResponse> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/reports/mdr_usage_reports/{}", crate::transport::pct(id)),
        )
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetMdrUsageReportSyncParams {
    /// Start of the date range filter (inclusive, ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<chrono::DateTime<chrono::Utc>>,
    /// End of the date range filter (inclusive, ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<chrono::DateTime<chrono::Utc>>,
    /// Type of aggregation to apply to the results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aggregation_type: Option<GetMdrUsageReportSyncParamsAggregationType>,
    /// Filter results by profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profiles: Option<Vec<String>>,
}

crate::open_enum! {
    /// Values of `GetMdrUsageReportSyncParamsAggregationType` (open enum).
    pub enum GetMdrUsageReportSyncParamsAggregationType {
        /// `NO_AGGREGATION`.
        NoAggregation => "NO_AGGREGATION",
        /// `PROFILE`.
        Profile => "PROFILE",
        /// `TAGS`.
        Tags => "TAGS",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetMdrUsageReportsParams {
    /// Page number
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// Size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_page: Option<i64>,
}

/// Generated from the OpenAPI schema for `MdrUsageRecord`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MdrUsageRecord {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub carrier_passthrough_fee: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivered: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parts: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub received: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sent: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tn_type: Option<String>,
}

/// Generated from the OpenAPI schema for `MdrUsageReportResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MdrUsageReportResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aggregation_type: Option<MdrUsageReportResponseAggregationType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connections: Option<Vec<i64>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// Identifies the resource
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profiles: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Vec<MdrUsageRecord>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<MdrUsageReportResponseStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Values of `MdrUsageReportResponseAggregationType` (open enum).
    pub enum MdrUsageReportResponseAggregationType {
        /// `NO_AGGREGATION`.
        NoAggregation => "NO_AGGREGATION",
        /// `PROFILE`.
        Profile => "PROFILE",
        /// `TAGS`.
        Tags => "TAGS",
    }
}

/// Legacy V2 MDR usage report response
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MdrUsageReportResponseLegacy {
    /// Aggregation type: No aggregation = 0, By Messaging Profile = 1, By Tags = 2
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
    /// List of messaging profile IDs
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profiles: Option<Vec<String>>,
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
    /// Status of the report (Pending = 1, Complete = 2, Failed = 3, Expired = 4)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Values of `MdrUsageReportResponseStatus` (open enum).
    pub enum MdrUsageReportResponseStatus {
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
