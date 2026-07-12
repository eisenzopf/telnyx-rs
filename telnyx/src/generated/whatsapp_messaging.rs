//! `Whatsapp messaging` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Whatsapp messaging` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct WhatsappMessagingApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> WhatsappMessagingApi<'a> {
    /// Send a Whatsapp message
    ///
    /// `POST /messages/whatsapp`
    pub fn send_whatsapp_message(
        &self,
        body: WhatsappMessage,
    ) -> crate::ApiRequest<'a, SendWhatsappMessageResponseData> {
        self.client
            .op_data(http::Method::POST, "/messages/whatsapp")
            .json(&body)
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type RcsTo = serde_json::Value;

/// Generated from the OpenAPI schema for `SendWhatsappMessageResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SendWhatsappMessageResponseData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<WhatsappMessageContent>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encoding: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<SendWhatsappMessageResponseDataFrom>,
    /// message ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub received_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<RcsTo>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    /// Seconds the message is queued due to rate limiting before being sent to the carrier. Represents the maximum wait across all applicable rate limits (account, carrier, campaign). 0.0 = no queuing delay.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wait_seconds: Option<f64>,
}

/// Generated from the OpenAPI schema for `SendWhatsappMessageResponseDataFrom`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SendWhatsappMessageResponseDataFrom {
    /// The carrier of the sender.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub carrier: Option<String>,
    /// The line-type of the sender.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_type: Option<SendWhatsappMessageResponseDataFromLineType>,
    /// Sending address (+E.164 formatted phone number, alphanumeric sender ID, or short code).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<SendWhatsappMessageResponseDataFromStatus>,
}

crate::open_enum! {
    /// The line-type of the sender.
    pub enum SendWhatsappMessageResponseDataFromLineType {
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
    /// Values of `SendWhatsappMessageResponseDataFromStatus` (open enum).
    pub enum SendWhatsappMessageResponseDataFromStatus {
        /// `received`.
        Received => "received",
        /// `delivered`.
        Delivered => "delivered",
    }
}

/// Generated from the OpenAPI schema for `WhatsappContact`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappContact {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addresses: Option<Vec<WhatsappContactAddressesItem>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub birthday: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emails: Option<Vec<WhatsappContactEmailsItem>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub org: Option<WhatsappContactOrg>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phones: Option<Vec<WhatsappContactPhonesItem>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub urls: Option<Vec<WhatsappContactUrlsItem>>,
}

/// Generated from the OpenAPI schema for `WhatsappContactAddressesItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappContactAddressesItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zip: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappContactEmailsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappContactEmailsItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappContactOrg`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappContactOrg {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub department: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappContactPhonesItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappContactPhonesItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wa_id: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappContactUrlsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappContactUrlsItem {
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappInteractive`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappInteractive {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<WhatsappInteractiveAction>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<WhatsappInteractiveBody>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer: Option<WhatsappInteractiveFooter>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header: Option<WhatsappInteractiveHeader>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<WhatsappInteractiveType>,
}

/// Generated from the OpenAPI schema for `WhatsappInteractiveAction`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappInteractiveAction {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub button: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buttons: Option<Vec<WhatsappInteractiveActionButtonsItem>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cards: Option<Vec<WhatsappInteractiveActionCardsItem>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub catalog_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<WhatsappInteractiveActionParameters>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_retailer_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sections: Option<Vec<WhatsappInteractiveActionSectionsItem>>,
}

/// Generated from the OpenAPI schema for `WhatsappInteractiveActionButtonsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappInteractiveActionButtonsItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply: Option<WhatsappInteractiveActionButtonsItemReply>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<WhatsappInteractiveActionButtonsItemType>,
}

/// Generated from the OpenAPI schema for `WhatsappInteractiveActionButtonsItemReply`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappInteractiveActionButtonsItemReply {
    /// unique identifier for each button, 256 character maximum
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// button label, 20 character maximum
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

crate::open_enum! {
    /// Values of `WhatsappInteractiveActionButtonsItemType` (open enum).
    pub enum WhatsappInteractiveActionButtonsItemType {
        /// `reply`.
        Reply => "reply",
    }
}

/// Generated from the OpenAPI schema for `WhatsappInteractiveActionCardsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappInteractiveActionCardsItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<WhatsappInteractiveActionCardsItemAction>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<WhatsappInteractiveActionCardsItemBody>,
    /// unique index for each card (0-9)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_index: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header: Option<WhatsappInteractiveActionCardsItemHeader>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<WhatsappInteractiveActionCardsItemType>,
}

/// Generated from the OpenAPI schema for `WhatsappInteractiveActionCardsItemAction`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappInteractiveActionCardsItemAction {
    /// the unique ID of the catalog
    #[serde(skip_serializing_if = "Option::is_none")]
    pub catalog_id: Option<String>,
    /// the unique retailer ID of the product
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_retailer_id: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappInteractiveActionCardsItemBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappInteractiveActionCardsItemBody {
    /// 160 character maximum, up to 2 line breaks
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappInteractiveActionCardsItemHeader`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappInteractiveActionCardsItemHeader {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<WhatsappMedia>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<WhatsappInteractiveActionCardsItemHeaderType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video: Option<WhatsappMedia>,
}

crate::open_enum! {
    /// Values of `WhatsappInteractiveActionCardsItemHeaderType` (open enum).
    pub enum WhatsappInteractiveActionCardsItemHeaderType {
        /// `image`.
        Image => "image",
        /// `video`.
        Video => "video",
    }
}

crate::open_enum! {
    /// Values of `WhatsappInteractiveActionCardsItemType` (open enum).
    pub enum WhatsappInteractiveActionCardsItemType {
        /// `cta_url`.
        CtaUrl => "cta_url",
    }
}

/// Generated from the OpenAPI schema for `WhatsappInteractiveActionParameters`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappInteractiveActionParameters {
    /// button label text, 20 character maximum
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_text: Option<String>,
    /// button URL to load when tapped by the user
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappInteractiveActionSectionsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappInteractiveActionSectionsItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_items: Option<Vec<WhatsappInteractiveActionSectionsItemProductItemsItem>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rows: Option<Vec<WhatsappInteractiveActionSectionsItemRowsItem>>,
    /// section title, 24 character maximum
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappInteractiveActionSectionsItemProductItemsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappInteractiveActionSectionsItemProductItemsItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_retailer_id: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappInteractiveActionSectionsItemRowsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappInteractiveActionSectionsItemRowsItem {
    /// row description, 72 character maximum
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// arbitrary string identifying the row, 200 character maximum
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// row title, 24 character maximum
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappInteractiveBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappInteractiveBody {
    /// body text, 1024 character maximum
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappInteractiveFooter`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappInteractiveFooter {
    /// footer text, 60 character maximum
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappInteractiveHeader`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappInteractiveHeader {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document: Option<WhatsappMedia>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<WhatsappMedia>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_text: Option<String>,
    /// header text, 60 character maximum
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video: Option<WhatsappMedia>,
}

crate::open_enum! {
    /// Values of `WhatsappInteractiveType` (open enum).
    pub enum WhatsappInteractiveType {
        /// `cta_url`.
        CtaUrl => "cta_url",
        /// `list`.
        List => "list",
        /// `carousel`.
        Carousel => "carousel",
        /// `button`.
        Button => "button",
        /// `location_request_message`.
        LocationRequestMessage => "location_request_message",
    }
}

/// Generated from the OpenAPI schema for `WhatsappLocation`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappLocation {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latitude: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub longitude: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappMedia`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappMedia {
    /// media caption
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// file name with extension
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    /// media URL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// true if voice message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<bool>,
}

/// Generated from the OpenAPI schema for `WhatsappMessage`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappMessage {
    /// Phone number in +E.164 format associated with Whatsapp account
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Messaging profile ID - required if the 'from' number is not SMS-enabled
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// Phone number in +E.164 format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Message type - must be set to "WHATSAPP"
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<WhatsappMessageType>,
    /// The URL where webhooks related to this message will be sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whatsapp_message: Option<WhatsappMessageContent>,
}

/// Generated from the OpenAPI schema for `WhatsappMessageContent`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappMessageContent {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<WhatsappMedia>,
    /// custom data to return with status update
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biz_opaque_callback_data: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contacts: Option<Vec<WhatsappContact>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document: Option<WhatsappMedia>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<WhatsappMedia>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interactive: Option<WhatsappInteractive>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<WhatsappLocation>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reaction: Option<WhatsappReaction>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sticker: Option<WhatsappMedia>,
    /// Template message object. Provide either template_id or name + language to identify the template.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template: Option<WhatsappMessageContentTemplate>,
    /// Text message content. Can only be sent within a 24-hour customer service window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<WhatsappMessageContentText>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<WhatsappMessageContentType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video: Option<WhatsappMedia>,
}

/// Template message object. Provide either template_id or name + language to identify the template.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappMessageContentTemplate {
    /// Template parameter values for header, body, and button components.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<WhatsappMessageContentTemplateComponentsItem>>,
    /// Template language. Required unless template_id is provided.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<WhatsappMessageContentTemplateLanguage>,
    /// Template name as registered with Meta. Required unless template_id is provided.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Telnyx template ID (the id field from template list/get responses). When provided, name and language are resolved automatically.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappMessageContentTemplateComponentsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappMessageContentTemplateComponentsItem {
    /// Button index (required for button components)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<Vec<WhatsappMessageContentTemplateComponentsItemParametersItem>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_type: Option<WhatsappMessageContentTemplateComponentsItemSubType>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<WhatsappMessageContentTemplateComponentsItemType>,
}

/// Generated from the OpenAPI schema for `WhatsappMessageContentTemplateComponentsItemParametersItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappMessageContentTemplateComponentsItemParametersItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<WhatsappMessageContentTemplateComponentsItemParametersItemType>,
}

crate::open_enum! {
    /// Values of `WhatsappMessageContentTemplateComponentsItemParametersItemType` (open enum).
    pub enum WhatsappMessageContentTemplateComponentsItemParametersItemType {
        /// `text`.
        Text => "text",
        /// `image`.
        Image => "image",
        /// `video`.
        Video => "video",
        /// `document`.
        Document => "document",
        /// `currency`.
        Currency => "currency",
        /// `date_time`.
        DateTime => "date_time",
    }
}

crate::open_enum! {
    /// Values of `WhatsappMessageContentTemplateComponentsItemSubType` (open enum).
    pub enum WhatsappMessageContentTemplateComponentsItemSubType {
        /// `quick_reply`.
        QuickReply => "quick_reply",
        /// `url`.
        Url => "url",
    }
}

crate::open_enum! {
    /// Values of `WhatsappMessageContentTemplateComponentsItemType` (open enum).
    pub enum WhatsappMessageContentTemplateComponentsItemType {
        /// `header`.
        Header => "header",
        /// `body`.
        Body => "body",
        /// `button`.
        Button => "button",
    }
}

/// Template language. Required unless template_id is provided.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappMessageContentTemplateLanguage {
    /// Language code (e.g. en_US)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy: Option<String>,
}

/// Text message content. Can only be sent within a 24-hour customer service window.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappMessageContentText {
    /// The text message body.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// Whether to show a URL preview in the message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_url: Option<bool>,
}

crate::open_enum! {
    /// Values of `WhatsappMessageContentType` (open enum).
    pub enum WhatsappMessageContentType {
        /// `audio`.
        Audio => "audio",
        /// `document`.
        Document => "document",
        /// `image`.
        Image => "image",
        /// `sticker`.
        Sticker => "sticker",
        /// `video`.
        Video => "video",
        /// `interactive`.
        Interactive => "interactive",
        /// `location`.
        Location => "location",
        /// `template`.
        Template => "template",
        /// `reaction`.
        Reaction => "reaction",
        /// `contacts`.
        Contacts => "contacts",
        /// `text`.
        Text => "text",
    }
}

crate::open_enum! {
    /// Message type - must be set to "WHATSAPP"
    pub enum WhatsappMessageType {
        /// `WHATSAPP`.
        Whatsapp => "WHATSAPP",
    }
}

/// Generated from the OpenAPI schema for `WhatsappReaction`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappReaction {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<String>,
}
