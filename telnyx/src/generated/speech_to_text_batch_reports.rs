//! `Speech to Text Batch Reports` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Speech to Text Batch Reports` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct SpeechToTextBatchReportsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> SpeechToTextBatchReportsApi<'a> {
    /// Get all Speech to Text batch report requests
    ///
    /// `GET /legacy/reporting/batch_detail_records/speech_to_text`
    pub fn get_stt_requests(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<SttDetailReportResponse>> {
        self.client.op_body(
            http::Method::GET,
            "/legacy/reporting/batch_detail_records/speech_to_text",
        )
    }

    /// Create a new Speech to Text batch report request
    ///
    /// `POST /legacy/reporting/batch_detail_records/speech_to_text`
    pub fn submit_stt_request(
        &self,
        body: SttDetailedRequest,
    ) -> crate::ApiRequest<'a, SttDetailReportResponse> {
        self.client
            .op_data(
                http::Method::POST,
                "/legacy/reporting/batch_detail_records/speech_to_text",
            )
            .json(&body)
    }

    /// Get a specific Speech to Text batch report request
    ///
    /// `GET /legacy/reporting/batch_detail_records/speech_to_text/{id}`
    pub fn get_stt_request(&self, id: &str) -> crate::ApiRequest<'a, SttDetailReportResponse> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/legacy/reporting/batch_detail_records/speech_to_text/{}",
                crate::transport::pct(id)
            ),
        )
    }

    /// Delete a Speech to Text batch report request
    ///
    /// `DELETE /legacy/reporting/batch_detail_records/speech_to_text/{id}`
    pub fn delete_stt_request(&self, id: &str) -> crate::ApiRequest<'a, SttDetailReportResponse> {
        self.client.op_data(
            http::Method::DELETE,
            format!(
                "/legacy/reporting/batch_detail_records/speech_to_text/{}",
                crate::transport::pct(id)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `SttDetailReportResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SttDetailReportResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// URL to download the report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub download_link: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// Identifies the resource
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<SttDetailReportResponseStatus>,
}

crate::open_enum! {
    /// Values of `SttDetailReportResponseStatus` (open enum).
    pub enum SttDetailReportResponseStatus {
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

/// Request object for Speech to Text detailed report
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SttDetailedRequest {
    /// End date in ISO format with timezone (date range must be up to one month)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// Start date in ISO format with timezone
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
}
