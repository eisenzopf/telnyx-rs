//! TeXML applications: Twilio-compatible XML call handling. When a call hits
//! a TeXML application, Telnyx fetches your `voice_url` and executes the
//! returned TeXML document.
//!
//! Entry point: [`Client::texml_applications`](crate::Client::texml_applications).
//! (The TeXML REST command surface overlaps Call Control and stays on the
//! escape hatch for now.)

use crate::pagination::{ListResponse, stream_pages};
use crate::transport::{ApiRequest, pct};
use crate::types::{ApplicationInbound, ApplicationOutbound};
use crate::{Client, Error, impl_page_params};
use futures_util::Stream;
use std::future::IntoFuture;

/// A TeXML application.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct TexmlApplication {
    /// Identifies the application.
    pub id: Option<String>,
    /// Always `"texml_application"`.
    pub record_type: Option<String>,
    /// Display name.
    pub friendly_name: Option<String>,
    /// Whether the application can be used.
    pub active: Option<bool>,
    /// URL Telnyx fetches TeXML from when a call arrives.
    pub voice_url: Option<String>,
    /// Fallback URL when `voice_url` fails.
    pub voice_fallback_url: Option<String>,
    /// `get` or `post` (how `voice_url` is requested).
    pub voice_method: Option<String>,
    /// URL receiving call status callbacks.
    pub status_callback: Option<String>,
    /// `get` or `post` for status callbacks.
    pub status_callback_method: Option<String>,
    /// `RFC 2833`, `Inband`, or `SIP INFO`.
    pub dtmf_type: Option<String>,
    /// Latency-optimized anchorsite selection.
    pub anchorsite_override: Option<String>,
    /// Hang up if the first TeXML fetch doesn't finish in the window.
    pub first_command_timeout: Option<bool>,
    /// The window for `first_command_timeout`.
    pub first_command_timeout_secs: Option<i64>,
    /// Include cost data in callbacks.
    pub call_cost_in_webhooks: Option<bool>,
    /// Inbound call settings.
    pub inbound: Option<ApplicationInbound>,
    /// Outbound call settings.
    pub outbound: Option<ApplicationOutbound>,
    /// User tags.
    pub tags: Option<Vec<String>>,
    /// Creation time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Body for TeXML-application create/update (`POST /texml_applications`,
/// `PATCH /texml_applications/{id}`). Create requires `friendly_name` and
/// `voice_url` — see [`TexmlApplicationParams::new`].
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct TexmlApplicationParams {
    /// Display name. Required on create.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub friendly_name: Option<String>,
    /// URL Telnyx fetches TeXML from. Required on create.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_url: Option<String>,
    /// Fallback URL when `voice_url` fails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_fallback_url: Option<String>,
    /// `get` or `post` (default `post`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_method: Option<String>,
    /// URL receiving call status callbacks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_callback: Option<String>,
    /// `get` or `post` for status callbacks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_callback_method: Option<String>,
    /// Whether the application can be used (default true).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// `RFC 2833`, `Inband`, or `SIP INFO`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dtmf_type: Option<String>,
    /// Latency-optimized anchorsite selection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchorsite_override: Option<String>,
    /// Hang up if the first TeXML fetch doesn't finish in the window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_command_timeout: Option<bool>,
    /// The window for `first_command_timeout`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_command_timeout_secs: Option<i64>,
    /// Include cost data in callbacks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_cost_in_webhooks: Option<bool>,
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

impl TexmlApplicationParams {
    /// The two fields the API requires on create.
    pub fn new(friendly_name: impl Into<String>, voice_url: impl Into<String>) -> Self {
        Self {
            friendly_name: Some(friendly_name.into()),
            voice_url: Some(voice_url.into()),
            ..Default::default()
        }
    }
}

/// Query for [`TexmlApplications::list`](TexmlApplications::list)
/// (`GET /texml_applications`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListTexmlApplicationsParams {
    /// Page number (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<u32>,
    /// Page size.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// Substring filter on the name.
    #[serde(
        rename = "filter[friendly_name][contains]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_friendly_name_contains: Option<String>,
    /// Filter by attached outbound voice profile.
    #[serde(
        rename = "filter[outbound_voice_profile_id]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_outbound_voice_profile_id: Option<String>,
    /// Sort key (`created_at`, `friendly_name`, `active`; `-` prefix for
    /// descending).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
}
impl_page_params!(ListTexmlApplicationsParams);

/// Manage TeXML applications. Obtained from
/// [`Client::texml_applications`](crate::Client::texml_applications).
#[derive(Clone, Copy, Debug)]
pub struct TexmlApplications<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> TexmlApplications<'a> {
    /// List applications — one page.
    ///
    /// `GET /texml_applications`
    pub fn list(
        &self,
        params: ListTexmlApplicationsParams,
    ) -> ApiRequest<'a, ListResponse<TexmlApplication>> {
        self.client
            .op_body(http::Method::GET, "/texml_applications")
            .query(&params)
    }

    /// All applications across every page, as a stream.
    pub fn list_stream(
        &self,
        params: ListTexmlApplicationsParams,
    ) -> impl Stream<Item = Result<TexmlApplication, Error>> + 'a {
        let this = *self;
        stream_pages(params, move |p| this.list(p).into_future())
    }

    /// Create an application.
    ///
    /// `POST /texml_applications`
    pub fn create(&self, params: TexmlApplicationParams) -> ApiRequest<'a, TexmlApplication> {
        self.client
            .op_data(http::Method::POST, "/texml_applications")
            .json(&params)
    }

    /// Retrieve an application.
    ///
    /// `GET /texml_applications/{id}`
    pub fn get(&self, id: &str) -> ApiRequest<'a, TexmlApplication> {
        self.client.op_data(
            http::Method::GET,
            format!("/texml_applications/{}", pct(id)),
        )
    }

    /// Update an application.
    ///
    /// `PATCH /texml_applications/{id}`
    pub fn update(
        &self,
        id: &str,
        params: TexmlApplicationParams,
    ) -> ApiRequest<'a, TexmlApplication> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/texml_applications/{}", pct(id)),
            )
            .json(&params)
    }

    /// Delete an application; returns the deleted resource.
    ///
    /// `DELETE /texml_applications/{id}`
    pub fn delete(&self, id: &str) -> ApiRequest<'a, TexmlApplication> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/texml_applications/{}", pct(id)),
        )
    }
}
