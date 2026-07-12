//! `RCS` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `RCS` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct RcsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> RcsApi<'a> {
    /// Send an RCS message
    ///
    /// `POST /messages/rcs`
    pub fn send_rcs_message(
        &self,
        body: RcsMessage,
    ) -> crate::ApiRequest<'a, SendRcsMessageResponseData> {
        self.client
            .op_data(http::Method::POST, "/messages/rcs")
            .json(&body)
    }

    /// Generate RCS deeplink
    ///
    /// `GET /messages/rcs/deeplinks/{agent_id}`
    pub fn generate_rcs_deeplink(
        &self,
        agent_id: &str,
        params: GenerateRcsDeeplinkParams,
    ) -> crate::ApiRequest<'a, GenerateRcsDeeplinkResponseData> {
        self.client
            .op_data(
                http::Method::GET,
                format!(
                    "/messages/rcs/deeplinks/{}",
                    crate::transport::pct(agent_id)
                ),
            )
            .query(&params)
    }

    /// List all RCS agents
    ///
    /// `GET /messaging/rcs/agents`
    pub fn list_rcs_agents(
        &self,
        params: ListRcsAgentsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<RcsAgent>> {
        self.client
            .op_body(http::Method::GET, "/messaging/rcs/agents")
            .query(&params)
    }

    /// Retrieve an RCS agent
    ///
    /// `GET /messaging/rcs/agents/{id}`
    pub fn get_rcs_agent_by_id(&self, id: &str) -> crate::ApiRequest<'a, RcsAgent> {
        self.client.op_data(
            http::Method::GET,
            format!("/messaging/rcs/agents/{}", crate::transport::pct(id)),
        )
    }

    /// Modify an RCS agent
    ///
    /// `PATCH /messaging/rcs/agents/{id}`
    pub fn update_rcs_agent_by_id(
        &self,
        id: &str,
        body: RcsAgentUpdate,
    ) -> crate::ApiRequest<'a, RcsAgent> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/messaging/rcs/agents/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Check RCS capabilities (batch)
    ///
    /// `POST /messaging/rcs/bulk_capabilities`
    pub fn list_rcs_capabilities_of_a_phone_numbers_batch(
        &self,
        body: RcsCapabilityListRequest,
    ) -> crate::ApiRequest<'a, crate::ListResponse<RcsCapabilitiesInternal>> {
        self.client
            .op_body(http::Method::POST, "/messaging/rcs/bulk_capabilities")
            .json(&body)
    }

    /// Check RCS capabilities
    ///
    /// `GET /messaging/rcs/capabilities/{agent_id}/{phone_number}`
    pub fn list_rcs_capabilities_of_a_phone_number(
        &self,
        agent_id: &str,
        phone_number: &str,
    ) -> crate::ApiRequest<'a, RcsCapabilitiesInternal> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/messaging/rcs/capabilities/{}/{}",
                crate::transport::pct(agent_id),
                crate::transport::pct(phone_number)
            ),
        )
    }

    /// Add RCS test number
    ///
    /// `PUT /messaging/rcs/test_number_invite/{id}/{phone_number}`
    pub fn invite_a_test_number_to_rcs(
        &self,
        id: &str,
        phone_number: &str,
    ) -> crate::ApiRequest<'a, InviteATestNumberToRcsResponseData> {
        self.client.op_data(
            http::Method::PUT,
            format!(
                "/messaging/rcs/test_number_invite/{}/{}",
                crate::transport::pct(id),
                crate::transport::pct(phone_number)
            ),
        )
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GenerateRcsDeeplinkParams {
    /// Phone number in E164 format (URL encoded)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Pre-filled message body (URL encoded)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

/// Generated from the OpenAPI schema for `GenerateRcsDeeplinkResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GenerateRcsDeeplinkResponseData {
    /// The generated deeplink URL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Generated from the OpenAPI schema for `InviteATestNumberToRcsResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InviteATestNumberToRcsResponseData {
    /// RCS agent ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
    /// Phone number that was invited for testing
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Identifies the type of the resource
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<InviteATestNumberToRcsResponseDataRecordType>,
    /// Status of the test number invitation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

crate::open_enum! {
    /// Identifies the type of the resource
    pub enum InviteATestNumberToRcsResponseDataRecordType {
        /// `rcs.test_number_invite`.
        RcsTestNumberInvite => "rcs.test_number_invite",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRcsAgentsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListRcsAgentsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListRcsAgentsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRcsAgentsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `MmsFallback`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MmsFallback {
    /// Phone number in +E.164 format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// List of media URLs
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_urls: Option<Vec<String>>,
    /// Subject of the message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Text
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// When tapped, initiates the corresponding native action on the device.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsAction {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub create_calendar_event_action: Option<RcsCreateCalendarEventAction>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dial_action: Option<RcsDialAction>,
    /// Fallback URL to use if a client doesn't support a suggested action. Fallback URLs open in new browser windows. Maximum 2048 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_url_action: Option<RcsOpenUrlAction>,
    /// Payload (base64 encoded) that will be sent to the agent in the user event that results when the user taps the suggested action. Maximum 2048 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postback_data: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub share_location_action: Option<RcsShareLocationAction>,
    /// Text that is shown in the suggested action. Maximum 25 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_location_action: Option<RcsViewLocationAction>,
}

/// Generated from the OpenAPI schema for `RcsAgent`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsAgent {
    /// RCS Agent ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
    /// Human readable agent name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_name: Option<String>,
    /// Date and time when the resource was created
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Specifies whether the agent is enabled
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Messaging profile ID associated with the RCS Agent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<String>,
    /// Date and time when the resource was updated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// User ID associated with the RCS Agent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// Failover URL to receive RCS events
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_failover_url: Option<String>,
    /// URL to receive RCS events
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// Generated from the OpenAPI schema for `RcsAgentMessage`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsAgentMessage {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_message: Option<RcsContentMessage>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event: Option<RcsEvent>,
    /// Timestamp in UTC of when this message is considered expired
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_time: Option<String>,
    /// Duration in seconds ending with 's'
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttl: Option<String>,
}

/// Generated from the OpenAPI schema for `RcsAgentUpdate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsAgentUpdate {
    /// Messaging profile ID associated with the RCS Agent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<String>,
    /// Failover URL to receive RCS events
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_failover_url: Option<String>,
    /// URL to receive RCS events
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// Generated from the OpenAPI schema for `RcsCapabilitiesInternal`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsCapabilitiesInternal {
    /// RCS agent ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
    /// RCS agent name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_name: Option<String>,
    /// List of RCS capabilities
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<Vec<String>>,
    /// Phone number
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Identifies the type of the resource
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<RcsCapabilitiesInternalRecordType>,
}

crate::open_enum! {
    /// Identifies the type of the resource
    pub enum RcsCapabilitiesInternalRecordType {
        /// `rcs.capabilities`.
        RcsCapabilities => "rcs.capabilities",
    }
}

/// Generated from the OpenAPI schema for `RcsCapabilityListRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsCapabilityListRequest {
    /// RCS Agent ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
    /// List of phone numbers to check
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<String>>,
}

/// Generated from the OpenAPI schema for `RcsCardContent`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsCardContent {
    /// Description of the card (at most 2000 characters)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media: Option<RcsMedia>,
    /// List of suggestions to include in the card. Maximum 10 suggestions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggestions: Option<Vec<RcsSuggestion>>,
    /// Title of the card (at most 200 characters)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Carousel of cards.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsCarouselCard {
    /// The list of contents for each card in the carousel. A carousel can have a minimum of 2 cards and a maximum 10 cards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_contents: Option<Vec<RcsCardContent>>,
    /// The width of the cards in the carousel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_width: Option<RcsCarouselCardCardWidth>,
}

crate::open_enum! {
    /// The width of the cards in the carousel.
    pub enum RcsCarouselCardCardWidth {
        /// `CARD_WIDTH_UNSPECIFIED`.
        CardWidthUnspecified => "CARD_WIDTH_UNSPECIFIED",
        /// `SMALL`.
        Small => "SMALL",
        /// `MEDIUM`.
        Medium => "MEDIUM",
    }
}

/// Generated from the OpenAPI schema for `RcsContentInfo`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsContentInfo {
    /// Publicly reachable URL of the file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_url: Option<String>,
    /// If set the URL content will not be cached.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force_refresh: Option<bool>,
    /// Publicly reachable URL of the thumbnail. Maximum size of 100 kB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
}

/// Generated from the OpenAPI schema for `RcsContentMessage`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsContentMessage {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_info: Option<RcsContentInfo>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rich_card: Option<RcsRichCard>,
    /// List of suggested actions and replies
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggestions: Option<Vec<RcsSuggestion>>,
    /// Text (maximum 3072 characters)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Opens the user's default calendar app and starts the new calendar event flow with the agent-specified event data pre-filled.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsCreateCalendarEventAction {
    /// Event description. Maximum 500 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// Event title. Maximum 100 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Opens the user's default dialer app with the agent-specified phone number filled in.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsDialAction {
    /// Phone number in +E.164 format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
}

/// RCS Event to send to the recipient
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsEvent {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_type: Option<RcsEventEventType>,
}

crate::open_enum! {
    /// Values of `RcsEventEventType` (open enum).
    pub enum RcsEventEventType {
        /// `TYPE_UNSPECIFIED`.
        TypeUnspecified => "TYPE_UNSPECIFIED",
        /// `IS_TYPING`.
        IsTyping => "IS_TYPING",
        /// `READ`.
        Read => "READ",
    }
}

/// Generated from the OpenAPI schema for `RcsFrom`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsFrom {
    /// agent ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub carrier: Option<String>,
}

/// Generated from the OpenAPI schema for `RcsLatLng`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsLatLng {
    /// The latitude in degrees. It must be in the range \[-90.0, +90.0\].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    /// The longitude in degrees. It must be in the range \[-180.0, +180.0\].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
}

/// A media file within a rich card.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsMedia {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_info: Option<RcsContentInfo>,
    /// The height of the media within a rich card with a vertical layout. For a standalone card with horizontal layout, height is not customizable, and this field is ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<RcsMediaHeight>,
}

crate::open_enum! {
    /// The height of the media within a rich card with a vertical layout. For a standalone card with horizontal layout, height is not customizable, and this field is ignored.
    pub enum RcsMediaHeight {
        /// `HEIGHT_UNSPECIFIED`.
        HeightUnspecified => "HEIGHT_UNSPECIFIED",
        /// `SHORT`.
        Short => "SHORT",
        /// `MEDIUM`.
        Medium => "MEDIUM",
        /// `TALL`.
        Tall => "TALL",
    }
}

/// Generated from the OpenAPI schema for `RcsMessage`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsMessage {
    /// RCS Agent ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_message: Option<RcsAgentMessage>,
    /// A valid messaging profile ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mms_fallback: Option<MmsFallback>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sms_fallback: Option<SmsFallback>,
    /// Phone number in +E.164 format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Message type - must be set to "RCS"
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<RcsMessageType>,
    /// The URL where webhooks related to this message will be sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

crate::open_enum! {
    /// Message type - must be set to "RCS"
    pub enum RcsMessageType {
        /// `RCS`.
        Rcs => "RCS",
    }
}

/// Opens the user's default web browser app to the specified URL.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsOpenUrlAction {
    /// URL open application, browser or webview.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application: Option<RcsOpenUrlActionApplication>,
    /// Accessbility description for webview.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webview_view_mode: Option<RcsOpenUrlActionWebviewViewMode>,
}

crate::open_enum! {
    /// URL open application, browser or webview.
    pub enum RcsOpenUrlActionApplication {
        /// `OPEN_URL_APPLICATION_UNSPECIFIED`.
        OpenUrlApplicationUnspecified => "OPEN_URL_APPLICATION_UNSPECIFIED",
        /// `BROWSER`.
        Browser => "BROWSER",
        /// `WEBVIEW`.
        Webview => "WEBVIEW",
    }
}

crate::open_enum! {
    /// Values of `RcsOpenUrlActionWebviewViewMode` (open enum).
    pub enum RcsOpenUrlActionWebviewViewMode {
        /// `WEBVIEW_VIEW_MODE_UNSPECIFIED`.
        WebviewViewModeUnspecified => "WEBVIEW_VIEW_MODE_UNSPECIFIED",
        /// `FULL`.
        Full => "FULL",
        /// `HALF`.
        Half => "HALF",
        /// `TALL`.
        Tall => "TALL",
    }
}

/// Generated from the OpenAPI schema for `RcsReply`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsReply {
    /// Payload (base64 encoded) that will be sent to the agent in the user event that results when the user taps the suggested action. Maximum 2048 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postback_data: Option<String>,
    /// Text that is shown in the suggested reply (maximum 25 characters)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Generated from the OpenAPI schema for `RcsRichCard`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsRichCard {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub carousel_card: Option<RcsCarouselCard>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub standalone_card: Option<RcsStandaloneCard>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type RcsShareLocationAction = serde_json::Value;

/// Standalone card
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsStandaloneCard {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_content: Option<RcsCardContent>,
    /// Orientation of the card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_orientation: Option<RcsStandaloneCardCardOrientation>,
    /// Image preview alignment for standalone cards with horizontal layout.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail_image_alignment: Option<RcsStandaloneCardThumbnailImageAlignment>,
}

crate::open_enum! {
    /// Orientation of the card.
    pub enum RcsStandaloneCardCardOrientation {
        /// `CARD_ORIENTATION_UNSPECIFIED`.
        CardOrientationUnspecified => "CARD_ORIENTATION_UNSPECIFIED",
        /// `HORIZONTAL`.
        Horizontal => "HORIZONTAL",
        /// `VERTICAL`.
        Vertical => "VERTICAL",
    }
}

crate::open_enum! {
    /// Image preview alignment for standalone cards with horizontal layout.
    pub enum RcsStandaloneCardThumbnailImageAlignment {
        /// `THUMBNAIL_IMAGE_ALIGNMENT_UNSPECIFIED`.
        ThumbnailImageAlignmentUnspecified => "THUMBNAIL_IMAGE_ALIGNMENT_UNSPECIFIED",
        /// `LEFT`.
        Left => "LEFT",
        /// `RIGHT`.
        Right => "RIGHT",
    }
}

/// Generated from the OpenAPI schema for `RcsSuggestion`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsSuggestion {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<RcsAction>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply: Option<RcsReply>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type RcsTo = serde_json::Value;

/// Opens the user's default map app and selects the agent-specified location.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RcsViewLocationAction {
    /// The label of the pin dropped
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lat_long: Option<RcsLatLng>,
    /// query string (Android only)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
}

/// Generated from the OpenAPI schema for `SendRcsMessageResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SendRcsMessageResponseData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<RcsAgentMessage>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encoding: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<RcsFrom>,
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

/// Generated from the OpenAPI schema for `SmsFallback`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SmsFallback {
    /// Phone number in +E.164 format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Text (maximum 3072 characters)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}
