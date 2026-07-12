//! Messaging request parameters.
//!
//! All params structs derive `Default` and are meant to be constructed with
//! struct-update syntax — set what you need, spread the rest:
//!
//! ```
//! use telnyx::messaging::SendMessageParams;
//!
//! let params = SendMessageParams {
//!     webhook_url: Some("https://example.com/hooks/telnyx".into()),
//!     ..SendMessageParams::sms("+13125550101", "+13125550102", "hello")
//! };
//! # let _ = params;
//! ```

use super::models::MessageType;
use crate::impl_page_params;

/// Body for [`Messages::send`](super::Messages::send) and its long-code /
/// short-code / number-pool / schedule variants (`POST /messages{,/…}`).
///
/// The API requires `to`, plus either `from` (a Telnyx number or alphanumeric
/// sender id) or `messaging_profile_id` (number-pool sends). New optional
/// fields may be added in minor releases — always construct with
/// `..Default::default()` (or [`SendMessageParams::sms`]).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct SendMessageParams {
    /// Destination number, E.164 (e.g. `+13125550101`). Required by the API.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Sending number (E.164) or alphanumeric sender id. Required unless
    /// `messaging_profile_id` is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Send from the profile's number pool instead of a fixed `from`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// Message body (UTF-8, up to 1600 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Subject line (MMS).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Media attachment URLs (MMS).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_urls: Option<Vec<String>>,
    /// Webhook URL for delivery updates on this message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    /// Failover webhook URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_failover_url: Option<String>,
    /// Also deliver events to the profile's webhooks (default true).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_profile_webhooks: Option<bool>,
    /// Force SMS or MMS (auto-detected when unset).
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub message_type: Option<MessageType>,
    /// Automatically detect the best encoding.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_detect: Option<bool>,
    /// ISO 8601 time to send a scheduled message
    /// ([`Messages::schedule`](super::Messages::schedule)).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub send_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl SendMessageParams {
    /// Convenience constructor for the 90% case: a plain SMS.
    pub fn sms(to: impl Into<String>, from: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            to: Some(to.into()),
            from: Some(from.into()),
            text: Some(text.into()),
            ..Default::default()
        }
    }
}

/// Body for [`Messages::send_group_mms`](super::Messages::send_group_mms)
/// (`POST /messages/group_mms`) — like [`SendMessageParams`] but `to` is a
/// list of recipients.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct SendGroupMmsParams {
    /// Recipient numbers, E.164 (max 8).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<Vec<String>>,
    /// Sending number, E.164. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Message body.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Subject line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Media attachment URLs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_urls: Option<Vec<String>>,
    /// Webhook URL for delivery updates on this message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    /// Failover webhook URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_failover_url: Option<String>,
    /// Also deliver events to the profile's webhooks (default true).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_profile_webhooks: Option<bool>,
}

/// Query for [`MessagingProfiles::list`](super::MessagingProfiles::list)
/// (`GET /messaging_profiles`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListMessagingProfilesParams {
    /// Page number (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<u32>,
    /// Page size. Server default 20, maximum 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// Exact-match filter on the profile name.
    #[serde(rename = "filter[name][eq]", skip_serializing_if = "Option::is_none")]
    pub filter_name_eq: Option<String>,
    /// Substring filter on the profile name.
    #[serde(
        rename = "filter[name][contains]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_name_contains: Option<String>,
}
impl_page_params!(ListMessagingProfilesParams);

/// Body for [`MessagingProfiles::create`](super::MessagingProfiles::create)
/// (`POST /messaging_profiles`). The API requires `name` and
/// `whitelisted_destinations` — see [`CreateMessagingProfileParams::new`].
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CreateMessagingProfileParams {
    /// Display name. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Destination country allow-list (ISO 3166-1 alpha-2), or `["*"]` for
    /// all. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whitelisted_destinations: Option<Vec<String>>,
    /// Whether the profile can send/receive (default true).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Webhook URL for events on this profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    /// Failover webhook URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_failover_url: Option<String>,
    /// Webhook payload format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_api_version: Option<super::models::WebhookApiVersion>,
    /// Number-pool sending configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_pool_settings: Option<super::models::NumberPoolSettings>,
    /// Link-shortener configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_shortener_settings: Option<super::models::UrlShortenerSettings>,
    /// Alphanumeric sender id (where supported).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alpha_sender: Option<String>,
    /// Daily spend cap (decimal string, e.g. `"100.00"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub daily_spend_limit: Option<String>,
    /// Enforce the daily spend cap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub daily_spend_limit_enabled: Option<bool>,
    /// Send MMS as SMS-with-link when the destination doesn't support MMS.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mms_fall_back_to_sms: Option<bool>,
    /// Transcode media for maximum compatibility.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mms_transcoding: Option<bool>,
    /// Block sends to landlines.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mobile_only: Option<bool>,
    /// Replace unicode look-alikes to keep GSM-7 encoding.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smart_encoding: Option<bool>,
}

impl CreateMessagingProfileParams {
    /// A profile with the API-required fields set. `["*"]` whitelists all
    /// destinations.
    pub fn new(name: impl Into<String>, whitelisted_destinations: Vec<String>) -> Self {
        Self {
            name: Some(name.into()),
            whitelisted_destinations: Some(whitelisted_destinations),
            ..Default::default()
        }
    }
}

/// Body for [`MessagingProfiles::update`](super::MessagingProfiles::update)
/// (`PATCH /messaging_profiles/{id}`). Only set fields are sent.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct UpdateMessagingProfileParams {
    /// New display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// New destination allow-list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whitelisted_destinations: Option<Vec<String>>,
    /// Enable/disable the profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// New webhook URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    /// New failover webhook URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_failover_url: Option<String>,
    /// New webhook payload format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_api_version: Option<super::models::WebhookApiVersion>,
    /// New number-pool configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_pool_settings: Option<super::models::NumberPoolSettings>,
    /// New link-shortener configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_shortener_settings: Option<super::models::UrlShortenerSettings>,
    /// New alphanumeric sender id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alpha_sender: Option<String>,
    /// New daily spend cap (decimal string).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub daily_spend_limit: Option<String>,
    /// Enforce the daily spend cap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub daily_spend_limit_enabled: Option<bool>,
    /// Send MMS as SMS-with-link when the destination doesn't support MMS.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mms_fall_back_to_sms: Option<bool>,
    /// Transcode media for maximum compatibility.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mms_transcoding: Option<bool>,
    /// Block sends to landlines.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mobile_only: Option<bool>,
    /// Replace unicode look-alikes to keep GSM-7 encoding.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smart_encoding: Option<bool>,
}
