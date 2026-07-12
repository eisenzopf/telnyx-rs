//! Programmable Fax: send faxes and track their delivery via webhooks.
//!
//! Entry point: [`Client::faxes`](crate::Client::faxes). Sending requires a
//! programmable-fax application (`connection_id`).
//!
//! ```no_run
//! # async fn demo() -> Result<(), telnyx::Error> {
//! use telnyx::fax::SendFaxParams;
//!
//! let client = telnyx::Client::from_env()?;
//! let fax = client
//!     .faxes()
//!     .send(SendFaxParams::new(
//!         "fax-app-connection-id",
//!         "+13125550102",
//!         "+13125550101",
//!         "https://example.com/contract.pdf",
//!     ))
//!     .await?;
//! println!("fax {} is {:?}", fax.id.as_deref().unwrap_or("?"), fax.status);
//! # Ok(())
//! # }
//! ```
//!
//! Progress arrives as webhooks: `fax.queued` → `fax.media.processed` →
//! `fax.sending.started` → `fax.delivered` / `fax.failed` (see
//! [`crate::webhooks`]).

use crate::open_enum;
use crate::pagination::{ListResponse, stream_pages};
use crate::transport::{ApiRequest, pct};
use crate::{Client, Error, impl_page_params};
use futures_util::Stream;
use std::future::IntoFuture;

open_enum! {
    /// Lifecycle state of a fax.
    pub enum FaxStatus {
        /// Accepted and waiting.
        Queued => "queued",
        /// Media downloaded/converted.
        MediaProcessed => "media.processed",
        /// Original media processed.
        Processing => "processing",
        /// The call is being placed.
        Initiated => "initiated",
        /// Transmission in progress.
        Sending => "sending",
        /// Successfully delivered.
        Delivered => "delivered",
        /// Transmission failed.
        Failed => "failed",
        /// Cancelled before delivery.
        Canceled => "canceled",
        /// Being received (inbound).
        Receiving => "receiving",
        /// Received (inbound).
        Received => "received",
    }
}

/// A fax (inbound or outbound).
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct Fax {
    /// Identifies the fax.
    pub id: Option<String>,
    /// Always `"fax"`.
    pub record_type: Option<String>,
    /// The programmable-fax application used.
    pub connection_id: Option<String>,
    /// `inbound` or `outbound`.
    pub direction: Option<String>,
    /// Sender, E.164.
    pub from: Option<String>,
    /// Custom sender display name.
    pub from_display_name: Option<String>,
    /// Recipient, E.164.
    pub to: Option<String>,
    /// Current state.
    pub status: Option<FaxStatus>,
    /// The document URL being faxed.
    pub media_url: Option<String>,
    /// Stored media name, when sent from storage.
    pub media_name: Option<String>,
    /// `normal`, `high`, `very_high`, or `ultra_light`.
    pub quality: Option<String>,
    /// Whether the delivered document is stored by Telnyx.
    pub store_media: Option<bool>,
    /// Download URL for the stored document (temporary).
    pub stored_media_url: Option<String>,
    /// Preview image URL, when requested.
    pub preview_url: Option<String>,
    /// Your opaque state (base64), echoed on fax webhooks.
    pub client_state: Option<String>,
    /// Webhook URL for this fax's events.
    pub webhook_url: Option<String>,
    /// Failover webhook URL.
    pub webhook_failover_url: Option<String>,
    /// Creation time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Payload of the `fax.*` webhook events (`fax.queued`,
/// `fax.media.processed`, `fax.sending.started`, `fax.delivered`,
/// `fax.failed`).
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct FaxEvent {
    /// Identifies the fax.
    pub fax_id: Option<String>,
    /// The programmable-fax application used.
    pub connection_id: Option<String>,
    /// `inbound` or `outbound`.
    pub direction: Option<String>,
    /// Sender, E.164.
    pub from: Option<String>,
    /// Recipient, E.164.
    pub to: Option<String>,
    /// Current state.
    pub status: Option<FaxStatus>,
    /// The original document URL.
    pub original_media_url: Option<String>,
    /// Stored media name, when sent from storage.
    pub media_name: Option<String>,
    /// Your opaque state (base64).
    pub client_state: Option<String>,
    /// The user that owns the fax.
    pub user_id: Option<String>,
    /// Pages transmitted (`fax.delivered`).
    pub page_count: Option<i64>,
    /// Seconds the fax call lasted (`fax.delivered`).
    pub call_duration_secs: Option<i64>,
    /// Why the fax failed (`fax.failed`).
    pub failure_reason: Option<String>,
}

/// Body for [`Faxes::send`](Faxes::send) (`POST /faxes`). The API requires
/// `connection_id`, `from`, `to`, and a document (`media_url` or
/// `media_name`) — see [`SendFaxParams::new`].
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct SendFaxParams {
    /// The programmable-fax application to send through. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// Sender, E.164 (a number on the fax application). Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Recipient, E.164. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// URL of the PDF/TIFF to fax (mutually exclusive with `media_name`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_url: Option<String>,
    /// Stored media name to fax.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_name: Option<String>,
    /// Custom sender display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_display_name: Option<String>,
    /// `normal`, `high` (default), `very_high`, or `ultra_light`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality: Option<String>,
    /// Enable T.38 (default true).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub t38_enabled: Option<bool>,
    /// Render in black & white.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub monochrome: Option<bool>,
    /// Threshold for black/white conversion (0.0–1.0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub black_threshold: Option<f64>,
    /// Store the delivered document with Telnyx.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store_media: Option<bool>,
    /// Also store a preview image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store_preview: Option<bool>,
    /// Preview image format (`pdf`, `tiff`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_format: Option<String>,
    /// Your opaque state (base64), echoed on fax webhooks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Webhook URL overriding the application's, for this fax.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

impl SendFaxParams {
    /// The fields the API requires, faxing a document by URL.
    pub fn new(
        connection_id: impl Into<String>,
        from: impl Into<String>,
        to: impl Into<String>,
        media_url: impl Into<String>,
    ) -> Self {
        Self {
            connection_id: Some(connection_id.into()),
            from: Some(from.into()),
            to: Some(to.into()),
            media_url: Some(media_url.into()),
            ..Default::default()
        }
    }
}

/// Query for [`Faxes::list`](Faxes::list) (`GET /faxes`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListFaxesParams {
    /// Page number (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<u32>,
    /// Page size.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// Filter by direction (`inbound`/`outbound`).
    #[serde(rename = "filter[direction]", skip_serializing_if = "Option::is_none")]
    pub filter_direction: Option<String>,
    /// Filter by sender.
    #[serde(rename = "filter[from]", skip_serializing_if = "Option::is_none")]
    pub filter_from: Option<String>,
    /// Filter by recipient.
    #[serde(rename = "filter[to]", skip_serializing_if = "Option::is_none")]
    pub filter_to: Option<String>,
    /// Created after (RFC 3339).
    #[serde(
        rename = "filter[created_at][gte]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_created_after: Option<String>,
    /// Created before (RFC 3339).
    #[serde(
        rename = "filter[created_at][lte]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_created_before: Option<String>,
}
impl_page_params!(ListFaxesParams);

/// Send and track faxes. Obtained from [`Client::faxes`](crate::Client::faxes).
#[derive(Clone, Copy, Debug)]
pub struct Faxes<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> Faxes<'a> {
    /// Send a fax.
    ///
    /// `POST /faxes`
    pub fn send(&self, params: SendFaxParams) -> ApiRequest<'a, Fax> {
        self.client
            .op_data(http::Method::POST, "/faxes")
            .json(&params)
    }

    /// List faxes — one page.
    ///
    /// `GET /faxes`
    pub fn list(&self, params: ListFaxesParams) -> ApiRequest<'a, ListResponse<Fax>> {
        self.client
            .op_body(http::Method::GET, "/faxes")
            .query(&params)
    }

    /// All faxes across every page, as a stream.
    pub fn list_stream(
        &self,
        params: ListFaxesParams,
    ) -> impl Stream<Item = Result<Fax, Error>> + 'a {
        let this = *self;
        stream_pages(params, move |p| this.list(p).into_future())
    }

    /// Retrieve a fax.
    ///
    /// `GET /faxes/{id}`
    pub fn get(&self, id: &str) -> ApiRequest<'a, Fax> {
        self.client
            .op_data(http::Method::GET, format!("/faxes/{}", pct(id)))
    }

    /// Delete a fax record (and stored media).
    ///
    /// `DELETE /faxes/{id}`
    pub fn delete(&self, id: &str) -> ApiRequest<'a, ()> {
        self.client
            .op_empty(http::Method::DELETE, format!("/faxes/{}", pct(id)))
    }

    /// Cancel an outbound fax that hasn't been delivered yet.
    ///
    /// `POST /faxes/{id}/actions/cancel`
    pub fn cancel(&self, id: &str) -> ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::POST,
            format!("/faxes/{}/actions/cancel", pct(id)),
        )
    }

    /// Refresh the temporary download URLs on a stored fax.
    ///
    /// `POST /faxes/{id}/actions/refresh`
    pub fn refresh(&self, id: &str) -> ApiRequest<'a, Fax> {
        self.client.op_data(
            http::Method::POST,
            format!("/faxes/{}/actions/refresh", pct(id)),
        )
    }
}
