//! `Voice SDK Stats` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Voice SDK Stats` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct VoiceSdkStatsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> VoiceSdkStatsApi<'a> {
    /// List Voice SDK call reports
    ///
    /// `GET /voice_sdk_call_reports`
    pub fn list_voice_sdk_call_reports(
        &self,
        params: ListVoiceSdkCallReportsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<VoiceSdkCallReport>> {
        self.client
            .op_body(http::Method::GET, "/voice_sdk_call_reports")
            .query(&params)
    }

    /// Retrieve Voice SDK call reports by call ID
    ///
    /// `GET /voice_sdk_call_reports/{call_id}`
    pub fn get_voice_sdk_call_report(
        &self,
        call_id: &str,
    ) -> crate::ApiRequest<'a, VoiceSdkCallReportsResponse> {
        self.client.op_body(
            http::Method::GET,
            format!("/voice_sdk_call_reports/{}", crate::transport::pct(call_id)),
        )
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListVoiceSdkCallReportsParams {
    /// Consolidated page parameter (deepObject style).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListVoiceSdkCallReportsParamsPage>,
    /// Set the order of the results by creation date. `asc` and `created_at` sort oldest reports first; `desc` and `-created_at` sort newest reports first. If not given, results are sorted by creation date in descending order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListVoiceSdkCallReportsParamsSort>,
}

/// Generated from the OpenAPI schema for `ListVoiceSdkCallReportsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListVoiceSdkCallReportsParamsPage {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// Number of reports per page. Maximum 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

crate::open_enum! {
    /// Values of `ListVoiceSdkCallReportsParamsSort` (open enum).
    pub enum ListVoiceSdkCallReportsParamsSort {
        /// `asc`.
        Asc => "asc",
        /// `desc`.
        Desc => "desc",
        /// `created_at`.
        CreatedAt => "created_at",
    }
}

/// A raw call report stats JSON payload. The schema is intentionally permissive because Voice SDK clients can add fields over time.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VoiceSdkCallReport {
    /// Unique call identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_id: Option<String>,
    /// User-scoped storage grouping identifier derived from the authenticated user. This is not a unique per-call report identifier and may be shared by multiple calls for the same user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_report_id: Option<String>,
    /// Creation timestamp when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Reason the SDK flushed this stats report segment, for example an intermediate socket-close flush.
    #[serde(rename = "flushReason", skip_serializing_if = "Option::is_none")]
    pub flush_reason: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logs: Option<VoiceSdkCallReportLogs>,
    /// Organization associated with the stored call report when provided by the Voice SDK reporting path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_id: Option<String>,
    /// Zero-based stats segment index when the SDK sends segmented or intermediate reports.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stats: Option<VoiceSdkCallReportStats>,
    /// Time when the call report was stored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stored_at: Option<String>,
    /// High-level call metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Telnyx call leg identifier for correlating the report with call-control, SIP, and media troubleshooting data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telnyx_leg_id: Option<String>,
    /// Telnyx RTC session identifier for correlating the report with Voice SDK signaling and media-session logs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telnyx_session_id: Option<String>,
    /// Voice SDK user agent string reported by the client. This is the preferred SDK/platform/version dimension when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
    /// Authenticated user that owns the call report.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// Legacy SDK version value when the client reports one separately from the user agent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Voice SDK instance identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_sdk_id: Option<String>,
    /// Decoded Voice SDK identifier metadata emitted by voice-sdk-proxy when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_sdk_id_decoded: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Voice SDK session correlation identifier used to group stats segments for the same SDK session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_sdk_session_id: Option<String>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type VoiceSdkCallReportLogs = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type VoiceSdkCallReportStats = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type VoiceSdkCallReportsResponse = serde_json::Value;
