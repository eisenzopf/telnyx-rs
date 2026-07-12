//! Messaging response models. Curated from the `Messages` / `Profiles`
//! sections of the OpenAPI spec (see `spec/SPEC_SHA` for the pinned commit).

use crate::error::ApiError;
use crate::open_enum;

open_enum! {
    /// The protocol used for a message.
    pub enum MessageType {
        /// Short Message Service.
        Sms => "SMS",
        /// Multimedia Messaging Service.
        Mms => "MMS",
    }
}

open_enum! {
    /// The direction of a message relative to your account.
    pub enum MessageDirection {
        /// Sent to you.
        Inbound => "inbound",
        /// Sent by you.
        Outbound => "outbound",
    }
}

open_enum! {
    /// Delivery status of a message for one recipient.
    pub enum MessageStatus {
        /// Accepted and waiting to be sent.
        Queued => "queued",
        /// Being sent to the carrier.
        Sending => "sending",
        /// Accepted by the carrier.
        Sent => "sent",
        /// Confirmed delivered to the handset.
        Delivered => "delivered",
        /// Could not be sent.
        SendingFailed => "sending_failed",
        /// The carrier reported a delivery failure.
        DeliveryFailed => "delivery_failed",
        /// Sent, but the carrier gives no delivery confirmation.
        DeliveryUnconfirmed => "delivery_unconfirmed",
        /// Expired before delivery.
        Expired => "expired",
        /// A scheduled message that was cancelled.
        Cancelled => "cancelled",
        /// (Inbound) delivered to your webhook.
        WebhookDelivered => "webhook_delivered",
    }
}

/// An SMS or MMS message (inbound or outbound). The `GET /messages/{id}`
/// response and all `message.*` webhook payloads share this shape.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct Message {
    /// Identifies the message.
    pub id: Option<String>,
    /// Always `"message"`.
    pub record_type: Option<String>,
    /// Inbound or outbound.
    pub direction: Option<MessageDirection>,
    /// SMS or MMS.
    #[serde(rename = "type")]
    pub message_type: Option<MessageType>,
    /// The sender.
    pub from: Option<MessageEndpoint>,
    /// Per-recipient delivery state.
    pub to: Option<Vec<MessageRecipient>>,
    /// Carbon-copy recipients (group MMS).
    pub cc: Option<Vec<MessageRecipient>>,
    /// The message body.
    pub text: Option<String>,
    /// MMS subject line.
    pub subject: Option<String>,
    /// MMS media attachments.
    pub media: Option<Vec<MessageMedia>>,
    /// The messaging profile the message was sent (or received) through.
    pub messaging_profile_id: Option<String>,
    /// Your organization id.
    pub organization_id: Option<String>,
    /// Text encoding, e.g. `GSM-7` or `UCS-2`.
    pub encoding: Option<String>,
    /// Number of characters in the body.
    pub num_chars: Option<i64>,
    /// Number of message parts on the wire.
    pub parts: Option<i64>,
    /// Cost charged for the message, when finalized.
    pub cost: Option<MessageCost>,
    /// Detailed breakdown of the message cost components.
    pub cost_breakdown: Option<MessageCostBreakdown>,
    /// Delivery errors, possibly pointing at individual recipients.
    pub errors: Option<Vec<ApiError>>,
    /// User tags attached to the message.
    pub tags: Option<Vec<String>>,
    /// Whether the message is billable under a TCR campaign.
    pub tcr_campaign_billable: Option<bool>,
    /// The TCR campaign id, when registered.
    pub tcr_campaign_id: Option<String>,
    /// TCR campaign registration state.
    pub tcr_campaign_registered: Option<String>,
    /// When the message was received by Telnyx (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub received_at: Option<chrono::DateTime<chrono::Utc>>,
    /// When the message was sent to the carrier (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub sent_at: Option<chrono::DateTime<chrono::Utc>>,
    /// When the message reached a final state (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Give-up time for delivery attempts (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub valid_until: Option<chrono::DateTime<chrono::Utc>>,
    /// Webhook URL delivery updates are sent to.
    pub webhook_url: Option<String>,
    /// Failover webhook URL.
    pub webhook_failover_url: Option<String>,
}

/// The `from` side of a message.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct MessageEndpoint {
    /// E.164 phone number (or alphanumeric sender id).
    pub phone_number: Option<String>,
    /// Carrier of the number.
    pub carrier: Option<String>,
    /// Line type, e.g. `Wireless`, `VoIP`.
    pub line_type: Option<String>,
    /// Delivery status (present on webhook payloads).
    pub status: Option<MessageStatus>,
}

/// One recipient of a message with its delivery state.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct MessageRecipient {
    /// E.164 phone number.
    pub phone_number: Option<String>,
    /// Delivery status for this recipient.
    pub status: Option<MessageStatus>,
    /// Carrier of the number.
    pub carrier: Option<String>,
    /// Line type.
    pub line_type: Option<String>,
}

/// An MMS media attachment.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct MessageMedia {
    /// Where the media can be fetched.
    pub url: Option<String>,
    /// MIME type.
    pub content_type: Option<String>,
    /// SHA-256 of the content.
    pub sha256: Option<String>,
    /// Size in bytes.
    pub size: Option<i64>,
}

/// A monetary amount. Kept as decimal strings — lossless.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct MessageCost {
    /// Decimal amount, e.g. `"0.0040"`.
    pub amount: Option<String>,
    /// ISO 4217 currency, e.g. `"USD"`.
    pub currency: Option<String>,
}

/// Cost components of a message.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct MessageCostBreakdown {
    /// Carrier pass-through fee.
    pub carrier_fee: Option<MessageCost>,
    /// The Telnyx rate.
    pub rate: Option<MessageCost>,
}

open_enum! {
    /// Webhook payload format version for a messaging profile.
    pub enum WebhookApiVersion {
        /// Telnyx v1 payloads.
        V1 => "1",
        /// Telnyx v2 payloads (default).
        V2 => "2",
        /// Twilio-compatible payloads.
        V2010 => "2010-04-01",
    }
}

/// A messaging profile: shared configuration for a pool of sending numbers.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct MessagingProfile {
    /// Identifies the profile.
    pub id: Option<String>,
    /// Always `"messaging_profile"`.
    pub record_type: Option<String>,
    /// Display name.
    pub name: Option<String>,
    /// Whether the profile can send/receive.
    pub enabled: Option<bool>,
    /// Webhook URL for events on this profile.
    pub webhook_url: Option<String>,
    /// Failover webhook URL.
    pub webhook_failover_url: Option<String>,
    /// Webhook payload format.
    pub webhook_api_version: Option<WebhookApiVersion>,
    /// Destination country allow-list (ISO 3166-1 alpha-2, or `["*"]`).
    pub whitelisted_destinations: Option<Vec<String>>,
    /// Number-pool sending configuration, when enabled.
    pub number_pool_settings: Option<NumberPoolSettings>,
    /// Link-shortener configuration, when enabled.
    pub url_shortener_settings: Option<UrlShortenerSettings>,
    /// Alphanumeric sender id (where supported).
    pub alpha_sender: Option<String>,
    /// Daily spend cap (decimal string).
    pub daily_spend_limit: Option<String>,
    /// Whether the daily spend cap is enforced.
    pub daily_spend_limit_enabled: Option<bool>,
    /// Send MMS as SMS-with-link when the destination doesn't support MMS.
    pub mms_fall_back_to_sms: Option<bool>,
    /// Transcode media for maximum compatibility.
    pub mms_transcoding: Option<bool>,
    /// Block sends to landlines.
    pub mobile_only: Option<bool>,
    /// Replace unicode look-alikes to keep GSM-7 encoding.
    pub smart_encoding: Option<bool>,
    /// AI assistant attached to this profile.
    pub ai_assistant_id: Option<String>,
    /// Health-events webhook URL.
    pub health_webhook_url: Option<String>,
    /// Resource group id.
    pub resource_group_id: Option<String>,
    /// Your organization id.
    pub organization_id: Option<String>,
    /// Redaction feature flag.
    pub redaction_enabled: Option<serde_json::Value>,
    /// Redaction level, when enabled.
    pub redaction_level: Option<serde_json::Value>,
    /// Secret for v1 webhook signing (legacy).
    pub v1_secret: Option<String>,
    /// Creation time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Weighted number-pool sending configuration.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NumberPoolSettings {
    /// Relative weight of toll-free numbers in the pool.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toll_free_weight: Option<f64>,
    /// Relative weight of long-code numbers in the pool.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub long_code_weight: Option<f64>,
    /// Skip numbers currently marked unhealthy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_unhealthy: Option<bool>,
    /// Prefer the same sending number per recipient.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sticky_sender: Option<bool>,
    /// Prefer numbers with the same area code as the recipient.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub geomatch: Option<bool>,
}

/// Link-shortener configuration for a messaging profile.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UrlShortenerSettings {
    /// The shortener domain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    /// Optional path prefix.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// Only shorten links on the deny-list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replace_blacklist_only: Option<bool>,
    /// Emit webhooks on link clicks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_webhooks: Option<bool>,
}
