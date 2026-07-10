//! Messaging: send and track SMS/MMS, and manage messaging profiles.
//!
//! Entry points: [`Client::messages`](crate::Client::messages) and
//! [`Client::messaging_profiles`](crate::Client::messaging_profiles).
//!
//! ```no_run
//! # async fn demo() -> Result<(), telnyx::Error> {
//! use telnyx::messaging::SendMessageParams;
//!
//! let client = telnyx::Client::from_env()?;
//! let msg = client
//!     .messages()
//!     .send(SendMessageParams::sms(
//!         "+13125550101",
//!         "+13125550102",
//!         "hello from telnyx-rs",
//!     ))
//!     .await?;
//! println!("queued {}", msg.id.as_deref().unwrap_or("?"));
//! # Ok(())
//! # }
//! ```
//!
//! Inbound messages and delivery updates arrive as webhooks
//! (`message.received`, `message.sent`, `message.finalized`) — see
//! [`crate::webhooks`].

mod hosted;
mod models;
mod params;
mod tendlc;

pub use hosted::{
    CreateHostedNumberOrderParams, HostedNumberOrder, HostedPhoneNumber,
    ListHostedNumberOrdersParams, MessagingHostedNumberOrders,
};
pub use tendlc::{
    CreateTendlcCampaignParams, PhoneNumberCampaign, PhoneNumberCampaignParams,
    PhoneNumberCampaigns, TendlcBrand, TendlcBrandParams, TendlcBrands, TendlcCampaign,
    TendlcCampaigns, TendlcPage,
};

pub use models::{
    Message, MessageCost, MessageCostBreakdown, MessageDirection, MessageEndpoint, MessageMedia,
    MessageRecipient, MessageStatus, MessageType, MessagingProfile, NumberPoolSettings,
    UrlShortenerSettings, WebhookApiVersion,
};
pub use params::{
    CreateMessagingProfileParams, ListMessagingProfilesParams, SendGroupMmsParams,
    SendMessageParams, UpdateMessagingProfileParams,
};

use crate::pagination::{ListResponse, stream_pages};
use crate::transport::{ApiRequest, pct};
use crate::{Client, Error};
use futures_util::Stream;
use std::future::IntoFuture;

/// Send and retrieve messages. Obtained from
/// [`Client::messages`](crate::Client::messages).
#[derive(Clone, Copy, Debug)]
pub struct Messages<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> Messages<'a> {
    /// Send an SMS or MMS.
    ///
    /// `POST /messages` —
    /// <https://developers.telnyx.com/docs/messaging/messages/send-message>
    ///
    /// Note: message sends have no server-side idempotency mechanism, so a
    /// retried request after a network failure can duplicate a send. This
    /// matches the official SDKs; chain `.max_retries(0)` to opt out
    /// per request.
    pub fn send(&self, params: SendMessageParams) -> ApiRequest<'a, Message> {
        self.client
            .op_data(http::Method::POST, "/messages")
            .json(&params)
    }

    /// Send explicitly from a long-code number.
    ///
    /// `POST /messages/long_code`
    pub fn send_long_code(&self, params: SendMessageParams) -> ApiRequest<'a, Message> {
        self.client
            .op_data(http::Method::POST, "/messages/long_code")
            .json(&params)
    }

    /// Send explicitly from a short code.
    ///
    /// `POST /messages/short_code`
    pub fn send_short_code(&self, params: SendMessageParams) -> ApiRequest<'a, Message> {
        self.client
            .op_data(http::Method::POST, "/messages/short_code")
            .json(&params)
    }

    /// Send from a messaging profile's number pool (set
    /// `messaging_profile_id` instead of `from`).
    ///
    /// `POST /messages/number_pool`
    pub fn send_number_pool(&self, params: SendMessageParams) -> ApiRequest<'a, Message> {
        self.client
            .op_data(http::Method::POST, "/messages/number_pool")
            .json(&params)
    }

    /// Send a group MMS (up to 8 recipients).
    ///
    /// `POST /messages/group_mms`
    pub fn send_group_mms(&self, params: SendGroupMmsParams) -> ApiRequest<'a, Message> {
        self.client
            .op_data(http::Method::POST, "/messages/group_mms")
            .json(&params)
    }

    /// Schedule a message for later delivery (set
    /// [`send_at`](SendMessageParams::send_at)); cancel with
    /// [`cancel_scheduled`](Self::cancel_scheduled).
    ///
    /// `POST /messages/schedule`
    pub fn schedule(&self, params: SendMessageParams) -> ApiRequest<'a, Message> {
        self.client
            .op_data(http::Method::POST, "/messages/schedule")
            .json(&params)
    }

    /// Retrieve a message by id (available for ~30 days).
    ///
    /// `GET /messages/{id}`
    pub fn get(&self, id: &str) -> ApiRequest<'a, Message> {
        self.client
            .op_data(http::Method::GET, format!("/messages/{}", pct(id)))
    }

    /// Cancel a scheduled message that hasn't been sent yet; returns the
    /// cancelled message.
    ///
    /// `DELETE /messages/{id}`
    pub fn cancel_scheduled(&self, id: &str) -> ApiRequest<'a, Message> {
        self.client
            .op_data(http::Method::DELETE, format!("/messages/{}", pct(id)))
    }
}

/// Manage messaging profiles. Obtained from
/// [`Client::messaging_profiles`](crate::Client::messaging_profiles).
#[derive(Clone, Copy, Debug)]
pub struct MessagingProfiles<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> MessagingProfiles<'a> {
    /// List messaging profiles — one page.
    ///
    /// `GET /messaging_profiles`
    pub fn list(
        &self,
        params: ListMessagingProfilesParams,
    ) -> ApiRequest<'a, ListResponse<MessagingProfile>> {
        self.client
            .op_body(http::Method::GET, "/messaging_profiles")
            .query(&params)
    }

    /// All messaging profiles across every page, as a stream.
    pub fn list_stream(
        &self,
        params: ListMessagingProfilesParams,
    ) -> impl Stream<Item = Result<MessagingProfile, Error>> + 'a {
        let this = *self;
        stream_pages(params, move |p| this.list(p).into_future())
    }

    /// Create a messaging profile.
    ///
    /// `POST /messaging_profiles`
    pub fn create(&self, params: CreateMessagingProfileParams) -> ApiRequest<'a, MessagingProfile> {
        self.client
            .op_data(http::Method::POST, "/messaging_profiles")
            .json(&params)
    }

    /// Retrieve a messaging profile.
    ///
    /// `GET /messaging_profiles/{id}`
    pub fn get(&self, id: &str) -> ApiRequest<'a, MessagingProfile> {
        self.client.op_data(
            http::Method::GET,
            format!("/messaging_profiles/{}", pct(id)),
        )
    }

    /// Update a messaging profile (only set fields are sent).
    ///
    /// `PATCH /messaging_profiles/{id}`
    pub fn update(
        &self,
        id: &str,
        params: UpdateMessagingProfileParams,
    ) -> ApiRequest<'a, MessagingProfile> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/messaging_profiles/{}", pct(id)),
            )
            .json(&params)
    }

    /// Delete a messaging profile; returns the deleted profile.
    ///
    /// `DELETE /messaging_profiles/{id}`
    pub fn delete(&self, id: &str) -> ApiRequest<'a, MessagingProfile> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/messaging_profiles/{}", pct(id)),
        )
    }
}
