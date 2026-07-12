//! `Debugging` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Debugging` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct DebuggingApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> DebuggingApi<'a> {
    /// List call events
    ///
    /// `GET /call_events`
    pub fn list_call_events(
        &self,
        params: ListCallEventsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<CallEvent>> {
        self.client
            .op_body(http::Method::GET, "/call_events")
            .query(&params)
    }
}

/// Generated from the OpenAPI schema for `CallEvent`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CallEvent {
    /// Uniquely identifies an individual call leg.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_leg_id: Option<String>,
    /// Uniquely identifies the call control session. A session may include multiple call leg events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_session_id: Option<String>,
    /// Event timestamp
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_timestamp: Option<String>,
    /// Event metadata, which includes raw event, and extra information based on event type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Event name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<CallEventRecordType>,
    /// Event type
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<CallEventType>,
}

crate::open_enum! {
    /// Values of `CallEventRecordType` (open enum).
    pub enum CallEventRecordType {
        /// `call_event`.
        CallEvent => "call_event",
    }
}

crate::open_enum! {
    /// Event type
    pub enum CallEventType {
        /// `command`.
        Command => "command",
        /// `webhook`.
        Webhook => "webhook",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCallEventsParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[application_name\]\[contains\], filter\[outbound.outbound_voice_profile_id\], filter\[leg_id\], filter\[application_session_id\], filter\[connection_id\], filter\[product\], filter\[failed\], filter\[from\], filter\[to\], filter\[…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListCallEventsParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[after\], page\[before\], page\[limit\], page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListCallEventsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListCallEventsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCallEventsParamsFilter {
    /// Application name filters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_name: Option<ListCallEventsParamsFilterApplicationName>,
    /// The unique identifier of the call session. A session may include multiple call leg events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_session_id: Option<String>,
    /// The unique identifier of the conection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// Delivery failed or not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed: Option<bool>,
    /// Filter by From number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The unique identifier of an individual call leg.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub leg_id: Option<String>,
    /// If present, conferences will be filtered to those with a matching `name` attribute. Matching is case-sensitive
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Event occurred_at filters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occurred_at: Option<ListCallEventsParamsFilterOccurredAt>,
    /// Identifies the associated outbound voice profile.
    #[serde(
        rename = "outbound.outbound_voice_profile_id",
        skip_serializing_if = "Option::is_none"
    )]
    pub outbound_outbound_voice_profile_id: Option<String>,
    /// Filter by product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<ListCallEventsParamsFilterProduct>,
    /// If present, conferences will be filtered by status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListCallEventsParamsFilterStatus>,
    /// Filter by To number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Event type
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<ListCallEventsParamsFilterType>,
}

/// Application name filters
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCallEventsParamsFilterApplicationName {
    /// If present, applications with \<code\>application_name\</code\> containing the given value will be returned. Matching is not case-sensitive. Requires at least three characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
}

/// Event occurred_at filters
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCallEventsParamsFilterOccurredAt {
    /// Event occurred_at: equal
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
    /// Event occurred_at: greater than
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gt: Option<String>,
    /// Event occurred_at: greater than or equal
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// Event occurred_at: lower than
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lt: Option<String>,
    /// Event occurred_at: lower than or equal
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

crate::open_enum! {
    /// Filter by product.
    pub enum ListCallEventsParamsFilterProduct {
        /// `call_control`.
        CallControl => "call_control",
        /// `fax`.
        Fax => "fax",
        /// `texml`.
        Texml => "texml",
    }
}

crate::open_enum! {
    /// If present, conferences will be filtered by status.
    pub enum ListCallEventsParamsFilterStatus {
        /// `init`.
        Init => "init",
        /// `in_progress`.
        InProgress => "in_progress",
        /// `completed`.
        Completed => "completed",
    }
}

crate::open_enum! {
    /// Event type
    pub enum ListCallEventsParamsFilterType {
        /// `command`.
        Command => "command",
        /// `webhook`.
        Webhook => "webhook",
    }
}

/// Generated from the OpenAPI schema for `ListCallEventsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCallEventsParamsPage {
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
