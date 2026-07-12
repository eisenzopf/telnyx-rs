//! `CDR Reports` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `CDR Reports` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct CdrReportsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> CdrReportsApi<'a> {
    /// Get all CDR report requests
    ///
    /// `GET /legacy/reporting/batch_detail_records/voice`
    pub fn get_cdr_requests(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<CdrDetailedReqResponse>> {
        self.client.op_body(
            http::Method::GET,
            "/legacy/reporting/batch_detail_records/voice",
        )
    }

    /// Create a new CDR report request
    ///
    /// `POST /legacy/reporting/batch_detail_records/voice`
    pub fn submit_cdr_request(
        &self,
        body: CdrDetailedRequest,
    ) -> crate::ApiRequest<'a, CdrDetailedReqResponse> {
        self.client
            .op_data(
                http::Method::POST,
                "/legacy/reporting/batch_detail_records/voice",
            )
            .json(&body)
    }

    /// Get available CDR report fields
    ///
    /// `GET /legacy/reporting/batch_detail_records/voice/fields`
    pub fn get_cdrs_available_fields(&self) -> crate::ApiRequest<'a, CdrAvailableFieldsResponse> {
        self.client.op_body(
            http::Method::GET,
            "/legacy/reporting/batch_detail_records/voice/fields",
        )
    }

    /// Get a specific CDR report request
    ///
    /// `GET /legacy/reporting/batch_detail_records/voice/{id}`
    pub fn get_cdr_request(&self, id: &str) -> crate::ApiRequest<'a, CdrDetailedReqResponse> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/legacy/reporting/batch_detail_records/voice/{}",
                crate::transport::pct(id)
            ),
        )
    }

    /// Delete a CDR report request
    ///
    /// `DELETE /legacy/reporting/batch_detail_records/voice/{id}`
    pub fn delete_cdr_request(&self, id: &str) -> crate::ApiRequest<'a, CdrDetailedReqResponse> {
        self.client.op_data(
            http::Method::DELETE,
            format!(
                "/legacy/reporting/batch_detail_records/voice/{}",
                crate::transport::pct(id)
            ),
        )
    }
}

/// Available CDR report fields grouped by category
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CdrAvailableFieldsResponse {
    /// Cost and billing related information
    #[serde(rename = "Billing", skip_serializing_if = "Option::is_none")]
    pub billing: Option<Vec<String>>,
    /// Fields related to call interaction and basic call information
    #[serde(rename = "Interaction Data", skip_serializing_if = "Option::is_none")]
    pub interaction_data: Option<Vec<String>>,
    /// Geographic and routing information for phone numbers
    #[serde(rename = "Number Information", skip_serializing_if = "Option::is_none")]
    pub number_information: Option<Vec<String>>,
    /// Technical telephony and call control information
    #[serde(rename = "Telephony Data", skip_serializing_if = "Option::is_none")]
    pub telephony_data: Option<Vec<String>>,
}

/// Response object for CDR detailed report
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CdrDetailedReqResponse {
    /// List of call types (Inbound = 1, Outbound = 2)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_types: Option<Vec<i64>>,
    /// List of connections
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connections: Option<Vec<i64>>,
    /// Creation date of the report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// End time in ISO format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
    /// List of filters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<Vec<Filter>>,
    /// Unique identifier for the report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// List of managed accounts
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_accounts: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// List of record types (Complete = 1, Incomplete = 2, Errors = 3)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_types: Option<Vec<i64>>,
    /// Name of the report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_name: Option<String>,
    /// URL to download the report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_url: Option<String>,
    /// Number of retries
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry: Option<i64>,
    /// Source of the report. Valid values: calls (default), call-control, fax-api, webrtc
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Start time in ISO format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// Status of the report (Pending = 1, Complete = 2, Failed = 3, Expired = 4)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<i64>,
    /// Timezone for the report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// Last update date of the report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Request object for CDR detailed report
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CdrDetailedRequest {
    /// List of call types to filter by (Inbound = 1, Outbound = 2)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_types: Option<Vec<i64>>,
    /// List of connections to filter by
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connections: Option<Vec<i64>>,
    /// End time in ISO format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
    /// Set of fields to include in the report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<String>>,
    /// List of filters to apply
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<Vec<Filter>>,
    /// Whether to include all metadata
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_all_metadata: Option<bool>,
    /// List of managed accounts to include
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_accounts: Option<Vec<String>>,
    /// List of record types to filter by (Complete = 1, Incomplete = 2, Errors = 3)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_types: Option<Vec<i64>>,
    /// Name of the report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_name: Option<String>,
    /// Whether to select all managed accounts
    #[serde(skip_serializing_if = "Option::is_none")]
    pub select_all_managed_accounts: Option<bool>,
    /// Source of the report. Valid values: calls (default), call-control, fax-api, webrtc
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Start time in ISO format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// Timezone for the report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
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
