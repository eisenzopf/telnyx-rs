//! `MDR Detailed Reports` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `MDR Detailed Reports` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct MdrDetailedReportsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> MdrDetailedReportsApi<'a> {
    /// Get all MDR detailed report requests
    ///
    /// `GET /legacy/reporting/batch_detail_records/messaging`
    pub fn get_mdr_requests(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<MdrDetailReportResponse>> {
        self.client.op_body(
            http::Method::GET,
            "/legacy/reporting/batch_detail_records/messaging",
        )
    }

    /// Create a new MDR detailed report request
    ///
    /// `POST /legacy/reporting/batch_detail_records/messaging`
    pub fn submit_mdr_request(
        &self,
        body: MdrDetailedRequest,
    ) -> crate::ApiRequest<'a, MdrDetailReportResponse> {
        self.client
            .op_data(
                http::Method::POST,
                "/legacy/reporting/batch_detail_records/messaging",
            )
            .json(&body)
    }

    /// Get a specific MDR detailed report request
    ///
    /// `GET /legacy/reporting/batch_detail_records/messaging/{id}`
    pub fn get_mdr_request(&self, id: &str) -> crate::ApiRequest<'a, MdrDetailReportResponse> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/legacy/reporting/batch_detail_records/messaging/{}",
                crate::transport::pct(id)
            ),
        )
    }

    /// Delete a MDR detailed report request
    ///
    /// `DELETE /legacy/reporting/batch_detail_records/messaging/{id}`
    pub fn delete_mdr_request(&self, id: &str) -> crate::ApiRequest<'a, MdrDetailReportResponse> {
        self.client.op_data(
            http::Method::DELETE,
            format!(
                "/legacy/reporting/batch_detail_records/messaging/{}",
                crate::transport::pct(id)
            ),
        )
    }
}

/// Query filter criteria. Note: The first filter object must specify filter_type as 'and'. You cannot follow an 'or' with another 'and'.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Filter {
    /// Billing group UUID to filter by
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_group: Option<String>,
    /// Called line identification (destination number)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cld: Option<String>,
    /// Filter type for CLD matching
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cld_filter: Option<FilterCldFilter>,
    /// Calling line identification (caller ID)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cli: Option<String>,
    /// Filter type for CLI matching
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cli_filter: Option<FilterCliFilter>,
    /// Logical operator for combining filters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter_type: Option<FilterFilterType>,
    /// Tag name to filter by
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags_list: Option<String>,
}

crate::open_enum! {
    /// Filter type for CLD matching
    pub enum FilterCldFilter {
        /// `contains`.
        Contains => "contains",
        /// `starts_with`.
        StartsWith => "starts_with",
        /// `ends_with`.
        EndsWith => "ends_with",
    }
}

crate::open_enum! {
    /// Filter type for CLI matching
    pub enum FilterCliFilter {
        /// `contains`.
        Contains => "contains",
        /// `starts_with`.
        StartsWith => "starts_with",
        /// `ends_with`.
        EndsWith => "ends_with",
    }
}

crate::open_enum! {
    /// Logical operator for combining filters
    pub enum FilterFilterType {
        /// `and`.
        And => "and",
        /// `or`.
        Or => "or",
    }
}

/// Generated from the OpenAPI schema for `MdrDetailReportResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MdrDetailReportResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connections: Option<Vec<i64>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub directions: Option<Vec<MdrDetailReportResponseDirectionsItem>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<Vec<Filter>>,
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
    pub record_types: Option<Vec<MdrDetailReportResponseRecordTypesItem>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<MdrDetailReportResponseStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Values of `MdrDetailReportResponseDirectionsItem` (open enum).
    pub enum MdrDetailReportResponseDirectionsItem {
        /// `INBOUND`.
        Inbound => "INBOUND",
        /// `OUTBOUND`.
        Outbound => "OUTBOUND",
    }
}

crate::open_enum! {
    /// Values of `MdrDetailReportResponseRecordTypesItem` (open enum).
    pub enum MdrDetailReportResponseRecordTypesItem {
        /// `INCOMPLETE`.
        Incomplete => "INCOMPLETE",
        /// `COMPLETED`.
        Completed => "COMPLETED",
        /// `ERRORS`.
        Errors => "ERRORS",
    }
}

crate::open_enum! {
    /// Values of `MdrDetailReportResponseStatus` (open enum).
    pub enum MdrDetailReportResponseStatus {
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

/// Request object for MDR detailed report
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MdrDetailedRequest {
    /// List of connections to filter by
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connections: Option<Vec<i64>>,
    /// List of directions to filter by (Inbound = 1, Outbound = 2)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub directions: Option<Vec<i64>>,
    /// End time in ISO format. Note: If end time includes the last 4 hours, some MDRs might not appear in this report, due to wait time for downstream message delivery confirmation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
    /// List of filters to apply
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<Vec<Filter>>,
    /// Whether to include message body in the report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_message_body: Option<bool>,
    /// List of managed accounts to include
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_accounts: Option<Vec<String>>,
    /// List of messaging profile IDs to filter by
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profiles: Option<Vec<String>>,
    /// List of record types to filter by (Complete = 1, Incomplete = 2, Errors = 3)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_types: Option<Vec<i64>>,
    /// Name of the report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_name: Option<String>,
    /// Whether to select all managed accounts
    #[serde(skip_serializing_if = "Option::is_none")]
    pub select_all_managed_accounts: Option<bool>,
    /// Start time in ISO format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// Timezone for the report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
}
