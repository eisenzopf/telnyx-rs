//! `Messaging` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Messaging` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct MessagingApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> MessagingApi<'a> {
    /// List alphanumeric sender IDs
    ///
    /// `GET /alphanumeric_sender_ids`
    pub fn list_alphanumeric_sender_ids(
        &self,
        params: ListAlphanumericSenderIdsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<AlphanumericSenderId>> {
        self.client
            .op_body(http::Method::GET, "/alphanumeric_sender_ids")
            .query(&params)
    }

    /// Create an alphanumeric sender ID
    ///
    /// `POST /alphanumeric_sender_ids`
    pub fn create_alphanumeric_sender_id(
        &self,
        body: CreateAlphanumericSenderIdRequest,
    ) -> crate::ApiRequest<'a, AlphanumericSenderId> {
        self.client
            .op_data(http::Method::POST, "/alphanumeric_sender_ids")
            .json(&body)
    }

    /// Retrieve an alphanumeric sender ID
    ///
    /// `GET /alphanumeric_sender_ids/{id}`
    pub fn get_alphanumeric_sender_id(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, AlphanumericSenderId> {
        self.client.op_data(
            http::Method::GET,
            format!("/alphanumeric_sender_ids/{}", crate::transport::pct(id)),
        )
    }

    /// Delete an alphanumeric sender ID
    ///
    /// `DELETE /alphanumeric_sender_ids/{id}`
    pub fn delete_alphanumeric_sender_id(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, AlphanumericSenderId> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/alphanumeric_sender_ids/{}", crate::transport::pct(id)),
        )
    }

    /// List messaging hosted numbers
    ///
    /// `GET /messaging_hosted_numbers`
    pub fn list_messaging_hosted_numbers(
        &self,
        params: ListMessagingHostedNumbersParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PhoneNumberWithMessagingSettings>> {
        self.client
            .op_body(http::Method::GET, "/messaging_hosted_numbers")
            .query(&params)
    }

    /// Retrieve a messaging hosted number
    ///
    /// `GET /messaging_hosted_numbers/{id}`
    pub fn get_messaging_hosted_number(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, PhoneNumberWithMessagingSettings> {
        self.client.op_data(
            http::Method::GET,
            format!("/messaging_hosted_numbers/{}", crate::transport::pct(id)),
        )
    }

    /// Update a messaging hosted number
    ///
    /// `PATCH /messaging_hosted_numbers/{id}`
    pub fn update_messaging_hosted_number(
        &self,
        id: &str,
        body: UpdatePhoneNumberMessagingSettingsRequest,
    ) -> crate::ApiRequest<'a, PhoneNumberWithMessagingSettings> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/messaging_hosted_numbers/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// List high-level messaging profile metrics
    ///
    /// `GET /messaging_profile_metrics`
    pub fn get_profile_metrics(
        &self,
        params: GetProfileMetricsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<ProfileMetricsHighLevel>> {
        self.client
            .op_body(http::Method::GET, "/messaging_profile_metrics")
            .query(&params)
    }

    /// Regenerate messaging profile secret
    ///
    /// `POST /messaging_profiles/{id}/actions/regenerate_secret`
    pub fn regenerate_messaging_profile_secret(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, MessagingProfile> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/messaging_profiles/{}/actions/regenerate_secret",
                crate::transport::pct(id)
            ),
        )
    }

    /// List alphanumeric sender IDs for a messaging profile
    ///
    /// `GET /messaging_profiles/{id}/alphanumeric_sender_ids`
    pub fn list_profile_alphanumeric_sender_ids(
        &self,
        id: &str,
        params: ListProfileAlphanumericSenderIdsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<AlphanumericSenderId>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/messaging_profiles/{}/alphanumeric_sender_ids",
                    crate::transport::pct(id)
                ),
            )
            .query(&params)
    }

    /// Get detailed messaging profile metrics
    ///
    /// `GET /messaging_profiles/{id}/metrics`
    pub fn get_detailed_profile_metrics(
        &self,
        id: &str,
        params: GetDetailedProfileMetricsParams,
    ) -> crate::ApiRequest<'a, ProfileMetrics> {
        self.client
            .op_data(
                http::Method::GET,
                format!("/messaging_profiles/{}/metrics", crate::transport::pct(id)),
            )
            .query(&params)
    }
}

/// Generated from the OpenAPI schema for `AlphanumericSenderId`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AlphanumericSenderId {
    /// The alphanumeric sender ID string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alphanumeric_sender_id: Option<String>,
    /// Uniquely identifies the alphanumeric sender ID resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The messaging profile this sender ID belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// The organization that owns this sender ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<AlphanumericSenderIdRecordType>,
    /// A US long code number to use as fallback when sending to US destinations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub us_long_code_fallback: Option<String>,
}

crate::open_enum! {
    /// Values of `AlphanumericSenderIdRecordType` (open enum).
    pub enum AlphanumericSenderIdRecordType {
        /// `alphanumeric_sender_id`.
        AlphanumericSenderId => "alphanumeric_sender_id",
    }
}

/// Generated from the OpenAPI schema for `CreateAlphanumericSenderIdRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateAlphanumericSenderIdRequest {
    /// The alphanumeric sender ID string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alphanumeric_sender_id: Option<String>,
    /// The messaging profile to associate the sender ID with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// A US long code number to use as fallback when sending to US destinations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub us_long_code_fallback: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetDetailedProfileMetricsParams {
    /// The time frame for metrics.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_frame: Option<MessagingMetricsTimeFrame>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetProfileMetricsParams {
    /// The time frame for metrics.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_frame: Option<MessagingMetricsTimeFrame>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListAlphanumericSenderIdsParams {
    /// Filter by messaging profile ID.
    #[serde(
        rename = "filter[messaging_profile_id]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_messaging_profile_id: Option<String>,
    /// Page number.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Page size.
    /// Server default: 20, maximum: ?.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListMessagingHostedNumbersParams {
    /// Filter by messaging profile ID.
    #[serde(
        rename = "filter[messaging_profile_id]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_messaging_profile_id: Option<String>,
    /// Filter by exact phone number.
    #[serde(
        rename = "filter[phone_number]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_phone_number: Option<String>,
    /// Filter by phone number substring.
    #[serde(
        rename = "filter[phone_number][contains]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_phone_number_contains: Option<String>,
    /// Sort by phone number.
    #[serde(rename = "sort[phone_number]", skip_serializing_if = "Option::is_none")]
    pub sort_phone_number: Option<ListMessagingHostedNumbersParamsSortPhoneNumber>,
    /// Page number to retrieve (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Number of items to return per page.
    /// Server default: 20, maximum: ?.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

crate::open_enum! {
    /// Values of `ListMessagingHostedNumbersParamsSortPhoneNumber` (open enum).
    pub enum ListMessagingHostedNumbersParamsSortPhoneNumber {
        /// `asc`.
        Asc => "asc",
        /// `desc`.
        Desc => "desc",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListProfileAlphanumericSenderIdsParams {
    /// Page number to retrieve (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Number of items to return per page.
    /// Server default: 20, maximum: ?.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

/// The set of features available for a specific messaging use case (SMS or MMS). Features can vary depending on the characteristics the phone number, as well as its current product configuration.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MessagingFeatureSet {
    /// Send messages to and receive messages from numbers in the same country.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domestic_two_way: Option<bool>,
    /// Receive messages from numbers in other countries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub international_inbound: Option<bool>,
    /// Send messages to numbers in other countries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub international_outbound: Option<bool>,
}

crate::open_enum! {
    /// The time frame for metrics aggregation.
    pub enum MessagingMetricsTimeFrame {
        /// `1h`.
        N1h => "1h",
        /// `3h`.
        N3h => "3h",
        /// `24h`.
        N24h => "24h",
        /// `3d`.
        N3d => "3d",
        /// `7d`.
        N7d => "7d",
        /// `30d`.
        N30d => "30d",
    }
}

/// Generated from the OpenAPI schema for `MessagingProfile`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MessagingProfile {
    /// The AI assistant ID associated with this messaging profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai_assistant_id: Option<String>,
    /// The alphanumeric sender ID to use when sending to destinations that require an alphanumeric sender ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alpha_sender: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// The maximum amount of money (in USD) that can be spent by this profile before midnight UTC.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub daily_spend_limit: Option<String>,
    /// Whether to enforce the value configured by `daily_spend_limit`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub daily_spend_limit_enabled: Option<bool>,
    /// Specifies whether the messaging profile is enabled or not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// DEPRECATED: health check url service checking
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health_webhook_url: Option<String>,
    /// Identifies the type of resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// enables SMS fallback for MMS messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mms_fall_back_to_sms: Option<bool>,
    /// enables automated resizing of MMS media.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mms_transcoding: Option<bool>,
    /// Send messages only to mobile phone numbers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mobile_only: Option<bool>,
    /// A user friendly name for the messaging profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_pool_settings: Option<NumberPoolSettings>,
    /// The organization that owns this messaging profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<MessagingProfileRecordType>,
    /// Indicates whether message content redaction is enabled for this profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redaction_enabled: Option<bool>,
    /// Determines how much information is redacted in messages for privacy or compliance purposes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redaction_level: Option<i64>,
    /// The resource group ID associated with this messaging profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_group_id: Option<String>,
    /// Enables automatic character encoding optimization for SMS messages. When enabled, the system automatically selects the most efficient encoding (GSM-7 or UCS-2) based on message content to maximize character limits and minimize costs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smart_encoding: Option<bool>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_shortener_settings: Option<UrlShortenerSettings>,
    /// Secret used to authenticate with v1 endpoints.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub v1_secret: Option<String>,
    /// Determines which webhook format will be used, Telnyx API v1, v2, or a legacy 2010-04-01 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_api_version: Option<MessagingProfileWebhookApiVersion>,
    /// The failover URL where webhooks related to this messaging profile will be sent if sending to the primary URL fails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_failover_url: Option<String>,
    /// The URL where webhooks related to this messaging profile will be sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    /// Destinations to which the messaging profile is allowed to send. The elements in the list must be valid ISO 3166-1 alpha-2 country codes. If set to `["*"]`, all destinations will be allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whitelisted_destinations: Option<Vec<String>>,
}

crate::open_enum! {
    /// Identifies the type of the resource.
    pub enum MessagingProfileRecordType {
        /// `messaging_profile`.
        MessagingProfile => "messaging_profile",
    }
}

crate::open_enum! {
    /// Determines which webhook format will be used, Telnyx API v1, v2, or a legacy 2010-04-01 format.
    pub enum MessagingProfileWebhookApiVersion {
        /// `1`.
        N1 => "1",
        /// `2`.
        N2 => "2",
        /// `2010-04-01`.
        N20100401 => "2010-04-01",
    }
}

/// High level health metrics about the number and it's messaging sending patterns.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NumberHealthMetrics {
    /// The ratio of messages received to the number of messages sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_outbound_ratio: Option<f64>,
    /// The number of messages analyzed for the health metrics.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_count: Option<i64>,
    /// The ratio of messages blocked for spam to the number of messages attempted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spam_ratio: Option<f64>,
    /// The ratio of messages sucessfully delivered to the number of messages attempted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success_ratio: Option<f64>,
}

/// Number Pool allows you to send messages from a pool of numbers of different types, assigning weights to each type. The pool consists of all the long code and toll free numbers assigned to the messaging profile. To disable this feature, set the object field to `null`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NumberPoolSettings {
    /// If set to true, Number Pool will try to choose a sending number with the same area code as the destination number. If there are no such numbers available, a nunber with a different area code will be chosen. Currently only NANP numbers are supported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub geomatch: Option<bool>,
    /// Defines the probability weight for a Long Code number to be selected when sending a message. The higher the weight the higher the probability. The sum of the weights for all number types does not necessarily need to add to 100. Weight must be a non-negative number, and when equal to zero it will rem…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub long_code_weight: Option<f64>,
    /// If set to true all unhealthy numbers will be automatically excluded from the pool. Health metrics per number are calculated on a regular basis, taking into account the deliverability rate and the amount of messages marked as spam by upstream carriers. Numbers with a deliverability rate below 25% or …
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_unhealthy: Option<bool>,
    /// If set to true, Number Pool will try to choose the same sending number for all messages to a particular recipient. If the sending number becomes unhealthy and `skip_unhealthy` is set to true, a new number will be chosen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sticky_sender: Option<bool>,
    /// Defines the probability weight for a Toll Free number to be selected when sending a message. The higher the weight the higher the probability. The sum of the weights for all number types does not necessarily need to add to 100. Weight must be a non-negative number, and when equal to zero it will rem…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toll_free_weight: Option<f64>,
}

/// Generated from the OpenAPI schema for `PhoneNumberWithMessagingSettings`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumberWithMessagingSettings {
    /// ISO 3166-1 alpha-2 country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// The messaging products that this number can be registered to use
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eligible_messaging_products: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<PhoneNumberWithMessagingSettingsFeatures>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health: Option<NumberHealthMetrics>,
    /// Identifies the type of resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The messaging product that the number is registered to use
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_product: Option<String>,
    /// Unique identifier for a messaging profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// The organization that owns this phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_id: Option<String>,
    /// +E.164 formatted phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<PhoneNumberWithMessagingSettingsRecordType>,
    /// Tags associated with this phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// The messaging traffic or use case for which the number is currently configured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub traffic_type: Option<String>,
    /// The type of the phone number
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<PhoneNumberWithMessagingSettingsType>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `PhoneNumberWithMessagingSettingsFeatures`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumberWithMessagingSettingsFeatures {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mms: Option<MessagingFeatureSet>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sms: Option<MessagingFeatureSet>,
}

crate::open_enum! {
    /// Identifies the type of the resource.
    pub enum PhoneNumberWithMessagingSettingsRecordType {
        /// `messaging_phone_number`.
        MessagingPhoneNumber => "messaging_phone_number",
        /// `messaging_settings`.
        MessagingSettings => "messaging_settings",
    }
}

crate::open_enum! {
    /// The type of the phone number
    pub enum PhoneNumberWithMessagingSettingsType {
        /// `long-code`.
        LongCode => "long-code",
        /// `toll-free`.
        TollFree => "toll-free",
        /// `short-code`.
        ShortCode => "short-code",
        /// `longcode`.
        Longcode => "longcode",
        /// `tollfree`.
        Tollfree => "tollfree",
        /// `shortcode`.
        Shortcode => "shortcode",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type ProfileMetrics = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type ProfileMetricsHighLevel = serde_json::Value;

/// Generated from the OpenAPI schema for `UpdatePhoneNumberMessagingSettingsRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdatePhoneNumberMessagingSettingsRequest {
    /// Configure the messaging product for this number: * Omit this field or set its value to `null` to keep the current value. * Set this field to a quoted product ID to set this phone number to that product
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_product: Option<String>,
    /// Configure the messaging profile this phone number is assigned to: * Omit this field or set its value to `null` to keep the current value. * Set this field to `""` to unassign the number from its messaging profile * Set this field to a quoted UUID of a messaging profile to assign this number to that …
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// Tags to set on this phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

/// The URL shortener feature allows automatic replacement of URLs that were generated using a public URL shortener service. Some examples include bit.do, bit.ly, goo.gl, ht.ly, is.gd, ow.ly, rebrand.ly, t.co, tiny.cc, and tinyurl.com. Such URLs are replaced with with links generated by Telnyx. The use …
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UrlShortenerSettings {
    /// One of the domains provided by the Telnyx URL shortener service.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    /// Optional prefix that can be used to identify your brand, and will appear in the Telnyx generated URLs after the domain name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// Use the link replacement tool only for links that are specifically blacklisted by Telnyx.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replace_blacklist_only: Option<bool>,
    /// Receive webhooks for when your replaced links are clicked. Webhooks are sent to the webhooks on the messaging profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_webhooks: Option<bool>,
}
