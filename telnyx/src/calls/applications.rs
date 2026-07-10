//! Call Control applications: the connection type that delivers call events
//! to your webhook and accepts commands.

use super::models::{ApplicationInbound, ApplicationOutbound, CallControlApplication};
use crate::pagination::{ListResponse, stream_pages};
use crate::transport::{ApiRequest, pct};
use crate::{Client, Error, impl_page_params};
use futures_util::Stream;
use std::future::IntoFuture;

/// Body for [`CallControlApplications::create`](CallControlApplications::create)
/// and [`update`](CallControlApplications::update). The API requires
/// `application_name` and `webhook_event_url` — see
/// [`CallControlApplicationParams::new`].
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CallControlApplicationParams {
    /// Display name. Required on create.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_name: Option<String>,
    /// Where call events are delivered. Required on create.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_url: Option<String>,
    /// Failover webhook URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_failover_url: Option<String>,
    /// `1` or `2` (default `1`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_api_version: Option<String>,
    /// Webhook delivery timeout in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_timeout_secs: Option<i64>,
    /// Whether the application can be used (default true).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Latency-optimized anchorsite selection (`"Latency"` or a site).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchorsite_override: Option<String>,
    /// `RFC 2833`, `Inband`, or `SIP INFO`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dtmf_type: Option<String>,
    /// Hang up if no command arrives within the window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_command_timeout: Option<bool>,
    /// The window for `first_command_timeout` (default 30).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_command_timeout_secs: Option<i64>,
    /// Include cost events in webhooks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_cost_in_webhooks: Option<bool>,
    /// Redact DTMF digits from debug logs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redact_dtmf_debug_logging: Option<bool>,
    /// Inbound call settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<ApplicationInbound>,
    /// Outbound call settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<ApplicationOutbound>,
    /// User tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

impl CallControlApplicationParams {
    /// The two fields the API requires on create.
    pub fn new(application_name: impl Into<String>, webhook_event_url: impl Into<String>) -> Self {
        Self {
            application_name: Some(application_name.into()),
            webhook_event_url: Some(webhook_event_url.into()),
            ..Default::default()
        }
    }
}

/// Query for [`CallControlApplications::list`](CallControlApplications::list)
/// (`GET /call_control_applications`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCallControlApplicationsParams {
    /// Page number (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<u32>,
    /// Page size.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// Substring filter on the name.
    #[serde(
        rename = "filter[application_name][contains]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_application_name_contains: Option<String>,
    /// Filter by outbound voice profile.
    #[serde(
        rename = "filter[outbound_voice_profile_id]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_outbound_voice_profile_id: Option<String>,
    /// Sort key (`created_at`, `application_name`, `active`; `-` prefix for
    /// descending).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
}
impl_page_params!(ListCallControlApplicationsParams);

/// Manage Call Control applications. Obtained from
/// [`Client::call_control_applications`](crate::Client::call_control_applications).
#[derive(Clone, Copy, Debug)]
pub struct CallControlApplications<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> CallControlApplications<'a> {
    /// List applications — one page.
    ///
    /// `GET /call_control_applications`
    pub fn list(
        &self,
        params: ListCallControlApplicationsParams,
    ) -> ApiRequest<'a, ListResponse<CallControlApplication>> {
        self.client
            .op_body(http::Method::GET, "/call_control_applications")
            .query(&params)
    }

    /// All applications across every page, as a stream.
    pub fn list_stream(
        &self,
        params: ListCallControlApplicationsParams,
    ) -> impl Stream<Item = Result<CallControlApplication, Error>> + 'a {
        let this = *self;
        stream_pages(params, move |p| this.list(p).into_future())
    }

    /// Create an application.
    ///
    /// `POST /call_control_applications`
    pub fn create(
        &self,
        params: CallControlApplicationParams,
    ) -> ApiRequest<'a, CallControlApplication> {
        self.client
            .op_data(http::Method::POST, "/call_control_applications")
            .json(&params)
    }

    /// Retrieve an application.
    ///
    /// `GET /call_control_applications/{id}`
    pub fn get(&self, id: &str) -> ApiRequest<'a, CallControlApplication> {
        self.client.op_data(
            http::Method::GET,
            format!("/call_control_applications/{}", pct(id)),
        )
    }

    /// Update an application.
    ///
    /// `PATCH /call_control_applications/{id}`
    pub fn update(
        &self,
        id: &str,
        params: CallControlApplicationParams,
    ) -> ApiRequest<'a, CallControlApplication> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/call_control_applications/{}", pct(id)),
            )
            .json(&params)
    }

    /// Delete an application; returns the deleted resource.
    ///
    /// `DELETE /call_control_applications/{id}`
    pub fn delete(&self, id: &str) -> ApiRequest<'a, CallControlApplication> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/call_control_applications/{}", pct(id)),
        )
    }
}
