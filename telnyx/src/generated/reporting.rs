//! `Reporting` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Reporting` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct ReportingApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> ReportingApi<'a> {
    /// Get all Wireless Detail Records (WDRs) Reports
    ///
    /// `GET /wireless/detail_records_reports`
    pub fn get_wdr_reports(
        &self,
        params: GetWdrReportsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<WdrReport>> {
        self.client
            .op_body(http::Method::GET, "/wireless/detail_records_reports")
            .query(&params)
    }

    /// Create a Wireless Detail Records (WDRs) Report
    ///
    /// `POST /wireless/detail_records_reports`
    pub fn create_wdr_report(&self, body: WdrReportRequest) -> crate::ApiRequest<'a, WdrReport> {
        self.client
            .op_data(http::Method::POST, "/wireless/detail_records_reports")
            .json(&body)
    }

    /// Get a Wireless Detail Record (WDR) Report
    ///
    /// `GET /wireless/detail_records_reports/{id}`
    pub fn get_wdr_report(&self, id: &str) -> crate::ApiRequest<'a, WdrReport> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/wireless/detail_records_reports/{}",
                crate::transport::pct(id)
            ),
        )
    }

    /// Delete a Wireless Detail Record (WDR) Report
    ///
    /// `DELETE /wireless/detail_records_reports/{id}`
    pub fn delete_wdr_report(&self, id: &str) -> crate::ApiRequest<'a, WdrReport> {
        self.client.op_data(
            http::Method::DELETE,
            format!(
                "/wireless/detail_records_reports/{}",
                crate::transport::pct(id)
            ),
        )
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetWdrReportsParams {
    /// The page number to load.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// The size of the page.
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

/// Generated from the OpenAPI schema for `WdrReport`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WdrReport {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// ISO 8601 formatted date-time indicating the end time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The URL where the report content, when generated, will be published to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_url: Option<String>,
    /// ISO 8601 formatted date-time indicating the start time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// Indicates the status of the report, which is updated asynchronously.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<WdrReportStatus>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `WdrReportRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WdrReportRequest {
    /// ISO 8601 formatted date-time indicating the end time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
    /// ISO 8601 formatted date-time indicating the start time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
}

crate::open_enum! {
    /// Indicates the status of the report, which is updated asynchronously.
    pub enum WdrReportStatus {
        /// `pending`.
        Pending => "pending",
        /// `complete`.
        Complete => "complete",
        /// `failed`.
        Failed => "failed",
        /// `deleted`.
        Deleted => "deleted",
    }
}
