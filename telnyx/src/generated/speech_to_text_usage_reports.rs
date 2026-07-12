//! `Speech to text Usage Reports` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Speech to text Usage Reports` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct SpeechToTextUsageReportsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> SpeechToTextUsageReportsApi<'a> {
    /// Get speech to text usage report
    ///
    /// `GET /legacy/reporting/usage_reports/speech_to_text`
    pub fn get_stt_usage_report_sync(
        &self,
        params: GetSttUsageReportSyncParams,
    ) -> crate::ApiRequest<'a, std::collections::HashMap<String, serde_json::Value>> {
        self.client
            .op_data(
                http::Method::GET,
                "/legacy/reporting/usage_reports/speech_to_text",
            )
            .query(&params)
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetSttUsageReportSyncParams {
    /// Start of the date range filter (inclusive, ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<chrono::DateTime<chrono::Utc>>,
    /// End of the date range filter (inclusive, ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<chrono::DateTime<chrono::Utc>>,
}
