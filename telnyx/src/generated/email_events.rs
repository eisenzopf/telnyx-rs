//! `Email Events` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Email Events` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct EmailEventsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> EmailEventsApi<'a> {
    /// List account email events
    ///
    /// `GET /email_events`
    pub fn list_email_events(
        &self,
        params: ListEmailEventsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<AccountEmailEvent>> {
        self.client
            .op_body(http::Method::GET, "/email_events")
            .query(&params)
    }

    /// Get email event statistics
    ///
    /// `GET /email_events/stats`
    pub fn get_email_event_stats(
        &self,
        params: GetEmailEventStatsParams,
    ) -> crate::ApiRequest<'a, EmailEventStats> {
        self.client
            .op_data(http::Method::GET, "/email_events/stats")
            .query(&params)
    }
}

/// Generated from the OpenAPI schema for `AccountEmailEvent`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AccountEmailEvent {
    /// Summary of the associated email message. Present when the email_message preload is available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<EventEmailSummary>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occurred_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<AccountEmailEventRecordType>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<EmailEventType>,
}

crate::open_enum! {
    /// Values of `AccountEmailEventRecordType` (open enum).
    pub enum AccountEmailEventRecordType {
        /// `email_event`.
        EmailEvent => "email_event",
    }
}

/// Generated from the OpenAPI schema for `EmailAddress`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailAddress {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Event counts for the queried time range. Only the ten listed event types are counted; other valid event types (scheduled, cancelled, sandbox, sending, rejected) are not included in stats.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailEventCounts {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bounced: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clicked: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub complained: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deferred: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivered: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opened: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queued: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sent: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unsubscribed: Option<i64>,
}

/// Event rates as percentages (0-100+), rounded to 2 decimal places.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailEventRates {
    /// bounced / queued as a percentage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bounce_rate: Option<f64>,
    /// clicked / opened as a percentage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub click_rate: Option<f64>,
    /// complained / delivered as a percentage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub complaint_rate: Option<f64>,
    /// deferred / queued as a percentage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deferred_rate: Option<f64>,
    /// delivered / queued as a percentage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_rate: Option<f64>,
    /// opened / delivered as a percentage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_rate: Option<f64>,
}

/// Generated from the OpenAPI schema for `EmailEventStats`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailEventStats {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counts: Option<EmailEventCounts>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rates: Option<EmailEventRates>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<EmailEventStatsRecordType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_range: Option<TimeRange>,
}

crate::open_enum! {
    /// Values of `EmailEventStatsRecordType` (open enum).
    pub enum EmailEventStatsRecordType {
        /// `email_event_stats`.
        EmailEventStats => "email_event_stats",
    }
}

crate::open_enum! {
    /// Values of `EmailEventType` (open enum).
    pub enum EmailEventType {
        /// `queued`.
        Queued => "queued",
        /// `deferred`.
        Deferred => "deferred",
        /// `scheduled`.
        Scheduled => "scheduled",
        /// `cancelled`.
        Cancelled => "cancelled",
        /// `sandbox`.
        Sandbox => "sandbox",
        /// `sending`.
        Sending => "sending",
        /// `sent`.
        Sent => "sent",
        /// `failed`.
        Failed => "failed",
        /// `delivered`.
        Delivered => "delivered",
        /// `bounced`.
        Bounced => "bounced",
        /// `complained`.
        Complained => "complained",
        /// `rejected`.
        Rejected => "rejected",
        /// `opened`.
        Opened => "opened",
        /// `clicked`.
        Clicked => "clicked",
        /// `unsubscribed`.
        Unsubscribed => "unsubscribed",
    }
}

/// Generated from the OpenAPI schema for `EventEmailSummary`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EventEmailSummary {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cc: Option<Vec<EmailAddress>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<EmailAddress>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<Vec<EmailAddress>>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetEmailEventStatsParams {
    /// Inclusive ISO 8601 start timestamp. Defaults to 30 days ago when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<chrono::DateTime<chrono::Utc>>,
    /// Inclusive ISO 8601 end timestamp. When `from` is provided without `to`, defaults to `from + 30 days`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<chrono::DateTime<chrono::Utc>>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListEmailEventsParams {
    /// Number of results to return. Defaults to 25; maximum is 100. Invalid values are clamped to the valid range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Opaque URL-safe Base64 cursor returned by a previous list response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_cursor: Option<String>,
    /// Comma-separated list of event types to include. Also accepts repeated query parameters (e.g. event_type=delivered&event_type=bounced). Unknown values return no matches.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_type: Option<serde_json::Value>,
    /// Filter events for a specific email message UUID. Invalid UUID values are silently ignored (no filter applied).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_id: Option<String>,
    /// Inclusive ISO 8601 start timestamp. Defaults to 30 days ago when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<chrono::DateTime<chrono::Utc>>,
    /// Inclusive ISO 8601 end timestamp. When `from` is provided without `to`, defaults to `from + 30 days`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<chrono::DateTime<chrono::Utc>>,
}

/// Generated from the OpenAPI schema for `TimeRange`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TimeRange {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}
