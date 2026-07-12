//! `Call Information` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Call Information` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct CallInformationApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> CallInformationApi<'a> {
    /// List all active calls for given connection
    ///
    /// `GET /connections/{connection_id}/active_calls`
    pub fn list_connection_active_calls(
        &self,
        connection_id: &str,
        params: ListConnectionActiveCallsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<ActiveCall>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/connections/{}/active_calls",
                    crate::transport::pct(connection_id)
                ),
            )
            .query(&params)
    }
}

/// Generated from the OpenAPI schema for `ActiveCall`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ActiveCall {
    /// Unique identifier and token for controlling the call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_control_id: Option<String>,
    /// Indicates the duration of the call in seconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_duration: Option<i64>,
    /// ID that is unique to the call and can be used to correlate webhook events
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_leg_id: Option<String>,
    /// ID that is unique to the call session and can be used to correlate webhook events. Call session is a group of related call legs that logically belong to the same phone call, e.g. an inbound and outbound leg of a transferred call
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_session_id: Option<String>,
    /// State received from a command.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<ActiveCallRecordType>,
}

crate::open_enum! {
    /// Values of `ActiveCallRecordType` (open enum).
    pub enum ActiveCallRecordType {
        /// `call`.
        Call => "call",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListConnectionActiveCallsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[after\], page\[before\], page\[limit\], page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListConnectionActiveCallsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListConnectionActiveCallsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListConnectionActiveCallsParamsPage {
    /// Opaque identifier of next page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// Opaque identifier of previous page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// Limit of records per single page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}
