//! `Messages` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Messages` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct MessagesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> MessagesApi<'a> {
    /// Send a message using an alphanumeric sender ID
    ///
    /// `POST /messages/alphanumeric_sender_id`
    pub fn send_alphanumeric_sender_id_message(
        &self,
        body: SendAlphanumericSenderIdMessageBody,
    ) -> crate::ApiRequest<'a, OutboundMessagePayload> {
        self.client
            .op_data(http::Method::POST, "/messages/alphanumeric_sender_id")
            .json(&body)
    }

    /// Retrieve group MMS messages
    ///
    /// `GET /messages/group/{message_id}`
    pub fn get_group_mms_messages(
        &self,
        message_id: &str,
    ) -> crate::ApiRequest<'a, crate::ListResponse<OutboundMessagePayload>> {
        self.client.op_body(
            http::Method::GET,
            format!("/messages/group/{}", crate::transport::pct(message_id)),
        )
    }
}

/// Generated from the OpenAPI schema for `MessagingError`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MessagingError {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<MessagingErrorSource>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Generated from the OpenAPI schema for `MessagingErrorSource`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MessagingErrorSource {
    /// Indicates which query parameter caused the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameter: Option<String>,
    /// JSON pointer (RFC6901) to the offending entity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pointer: Option<String>,
}

/// Generated from the OpenAPI schema for `OutboundMessagePayload`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OutboundMessagePayload {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cc: Option<Vec<OutboundMessagePayloadCcItem>>,
    /// ISO 8601 formatted date indicating when the message was finalized.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<OutboundMessagePayloadCost>,
    /// Detailed breakdown of the message cost components.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_breakdown: Option<OutboundMessagePayloadCostBreakdown>,
    /// The direction of the message. Inbound messages are sent to you whereas outbound messages are sent from you.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<OutboundMessagePayloadDirection>,
    /// Encoding scheme used for the message body.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encoding: Option<String>,
    /// These errors may point at addressees when referring to unsuccessful/unconfirmed delivery statuses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<MessagingError>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<OutboundMessagePayloadFrom>,
    /// Identifies the type of resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media: Option<Vec<OutboundMessagePayloadMediaItem>>,
    /// Unique identifier for a messaging profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// The number of characters in the message text
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_chars: Option<i64>,
    /// The id of the organization the messaging profile belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_id: Option<String>,
    /// Number of parts into which the message's body must be split.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parts: Option<i64>,
    /// ISO 8601 formatted date indicating when the message request was received.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub received_at: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<OutboundMessagePayloadRecordType>,
    /// ISO 8601 formatted date indicating when the message was sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sent_at: Option<String>,
    /// Indicates whether smart encoding was applied to this message. When `true`, one or more Unicode characters were automatically replaced with GSM-7 equivalents to reduce segment count and cost. The original message text is preserved in webhooks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smart_encoding_applied: Option<bool>,
    /// Subject of multimedia message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Tags associated with the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Indicates whether the TCR campaign is billable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tcr_campaign_billable: Option<bool>,
    /// The Campaign Registry (TCR) campaign ID associated with the message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tcr_campaign_id: Option<String>,
    /// The registration status of the TCR campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tcr_campaign_registered: Option<String>,
    /// Message body (i.e., content) as a non-empty string. **Required for SMS**
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<Vec<OutboundMessagePayloadToItem>>,
    /// The type of message.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<OutboundMessagePayloadType>,
    /// Message must be out of the queue by this time or else it will be discarded and marked as 'sending_failed'. Once the message moves out of the queue, this field will be nulled
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_until: Option<String>,
    /// Seconds the message is queued due to rate limiting before being sent to the carrier. Represents the maximum wait across all applicable rate limits (account, carrier, campaign). 0.0 = no queuing delay.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wait_seconds: Option<f64>,
    /// The failover URL where webhooks related to this message will be sent if sending to the primary URL fails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_failover_url: Option<String>,
    /// The URL where webhooks related to this message will be sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// Generated from the OpenAPI schema for `OutboundMessagePayloadCcItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OutboundMessagePayloadCcItem {
    /// The carrier of the receiver.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub carrier: Option<String>,
    /// The line-type of the receiver.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_type: Option<OutboundMessagePayloadCcItemLineType>,
    /// Receiving address (+E.164 formatted phone number or short code).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<OutboundMessagePayloadCcItemStatus>,
}

crate::open_enum! {
    /// The line-type of the receiver.
    pub enum OutboundMessagePayloadCcItemLineType {
        /// `Wireline`.
        Wireline => "Wireline",
        /// `Wireless`.
        Wireless => "Wireless",
        /// `VoWiFi`.
        VoWiFi => "VoWiFi",
        /// `VoIP`.
        VoIp => "VoIP",
        /// `Pre-Paid Wireless`.
        PrePaidWireless => "Pre-Paid Wireless",
        /// ``.
        Unnamed => "",
    }
}

crate::open_enum! {
    /// Values of `OutboundMessagePayloadCcItemStatus` (open enum).
    pub enum OutboundMessagePayloadCcItemStatus {
        /// `queued`.
        Queued => "queued",
        /// `sending`.
        Sending => "sending",
        /// `sent`.
        Sent => "sent",
        /// `delivered`.
        Delivered => "delivered",
        /// `sending_failed`.
        SendingFailed => "sending_failed",
        /// `delivery_failed`.
        DeliveryFailed => "delivery_failed",
        /// `delivery_unconfirmed`.
        DeliveryUnconfirmed => "delivery_unconfirmed",
    }
}

/// Generated from the OpenAPI schema for `OutboundMessagePayloadCost`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OutboundMessagePayloadCost {
    /// The amount deducted from your account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    /// The ISO 4217 currency identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
}

/// Detailed breakdown of the message cost components.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OutboundMessagePayloadCostBreakdown {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub carrier_fee: Option<OutboundMessagePayloadCostBreakdownCarrierFee>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate: Option<OutboundMessagePayloadCostBreakdownRate>,
}

/// Generated from the OpenAPI schema for `OutboundMessagePayloadCostBreakdownCarrierFee`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OutboundMessagePayloadCostBreakdownCarrierFee {
    /// The carrier fee amount.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    /// The ISO 4217 currency identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
}

/// Generated from the OpenAPI schema for `OutboundMessagePayloadCostBreakdownRate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OutboundMessagePayloadCostBreakdownRate {
    /// The rate amount applied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    /// The ISO 4217 currency identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
}

crate::open_enum! {
    /// The direction of the message. Inbound messages are sent to you whereas outbound messages are sent from you.
    pub enum OutboundMessagePayloadDirection {
        /// `outbound`.
        Outbound => "outbound",
    }
}

/// Generated from the OpenAPI schema for `OutboundMessagePayloadFrom`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OutboundMessagePayloadFrom {
    /// The carrier of the receiver.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub carrier: Option<String>,
    /// The line-type of the receiver.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_type: Option<OutboundMessagePayloadFromLineType>,
    /// Sending address (+E.164 formatted phone number, alphanumeric sender ID, or short code).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
}

crate::open_enum! {
    /// The line-type of the receiver.
    pub enum OutboundMessagePayloadFromLineType {
        /// `Wireline`.
        Wireline => "Wireline",
        /// `Wireless`.
        Wireless => "Wireless",
        /// `VoWiFi`.
        VoWiFi => "VoWiFi",
        /// `VoIP`.
        VoIp => "VoIP",
        /// `Pre-Paid Wireless`.
        PrePaidWireless => "Pre-Paid Wireless",
        /// ``.
        Unnamed => "",
    }
}

/// Generated from the OpenAPI schema for `OutboundMessagePayloadMediaItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OutboundMessagePayloadMediaItem {
    /// The MIME type of the requested media.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    /// The SHA256 hash of the requested media.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// The size of the requested media.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
    /// The url of the media requested to be sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

crate::open_enum! {
    /// Identifies the type of the resource.
    pub enum OutboundMessagePayloadRecordType {
        /// `message`.
        Message => "message",
    }
}

/// Generated from the OpenAPI schema for `OutboundMessagePayloadToItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OutboundMessagePayloadToItem {
    /// The carrier of the receiver.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub carrier: Option<String>,
    /// The line-type of the receiver.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_type: Option<OutboundMessagePayloadToItemLineType>,
    /// Receiving address (+E.164 formatted phone number or short code).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// The delivery status of the message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<OutboundMessagePayloadToItemStatus>,
}

crate::open_enum! {
    /// The line-type of the receiver.
    pub enum OutboundMessagePayloadToItemLineType {
        /// `Wireline`.
        Wireline => "Wireline",
        /// `Wireless`.
        Wireless => "Wireless",
        /// `VoWiFi`.
        VoWiFi => "VoWiFi",
        /// `VoIP`.
        VoIp => "VoIP",
        /// `Pre-Paid Wireless`.
        PrePaidWireless => "Pre-Paid Wireless",
        /// ``.
        Unnamed => "",
    }
}

crate::open_enum! {
    /// The delivery status of the message.
    pub enum OutboundMessagePayloadToItemStatus {
        /// `queued`.
        Queued => "queued",
        /// `sending`.
        Sending => "sending",
        /// `sent`.
        Sent => "sent",
        /// `expired`.
        Expired => "expired",
        /// `sending_failed`.
        SendingFailed => "sending_failed",
        /// `delivery_unconfirmed`.
        DeliveryUnconfirmed => "delivery_unconfirmed",
        /// `delivered`.
        Delivered => "delivered",
        /// `delivery_failed`.
        DeliveryFailed => "delivery_failed",
    }
}

crate::open_enum! {
    /// The type of message.
    pub enum OutboundMessagePayloadType {
        /// `SMS`.
        Sms => "SMS",
        /// `MMS`.
        Mms => "MMS",
    }
}

/// Generated from the OpenAPI schema for `SendAlphanumericSenderIdMessageBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SendAlphanumericSenderIdMessageBody {
    /// A valid alphanumeric sender ID on the user's account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The messaging profile ID to use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// The message body.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Receiving address (+E.164 formatted phone number).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<ToNumber>,
    /// If true, use the messaging profile's webhook settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_profile_webhooks: Option<bool>,
    /// Failover callback URL for delivery status updates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_failover_url: Option<String>,
    /// Callback URL for delivery status updates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type ToNumber = serde_json::Value;
