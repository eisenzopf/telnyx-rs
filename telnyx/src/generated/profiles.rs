//! `Profiles` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Profiles` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct ProfilesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> ProfilesApi<'a> {
    /// List phone numbers associated with a messaging profile
    ///
    /// `GET /messaging_profiles/{id}/phone_numbers`
    pub fn list_profile_phone_numbers(
        &self,
        id: &str,
        params: ListProfilePhoneNumbersParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PhoneNumberWithMessagingSettings>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/messaging_profiles/{}/phone_numbers",
                    crate::transport::pct(id)
                ),
            )
            .query(&params)
    }

    /// List short codes associated with a messaging profile
    ///
    /// `GET /messaging_profiles/{id}/short_codes`
    pub fn list_profile_short_codes(
        &self,
        id: &str,
        params: ListProfileShortCodesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<ShortCode>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/messaging_profiles/{}/short_codes",
                    crate::transport::pct(id)
                ),
            )
            .query(&params)
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListProfilePhoneNumbersParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListProfilePhoneNumbersParamsPage>,
}

/// Generated from the OpenAPI schema for `ListProfilePhoneNumbersParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListProfilePhoneNumbersParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListProfileShortCodesParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListProfileShortCodesParamsPage>,
}

/// Generated from the OpenAPI schema for `ListProfileShortCodesParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListProfileShortCodesParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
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

/// Generated from the OpenAPI schema for `ShortCode`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ShortCode {
    /// ISO 3166-1 alpha-2 country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the type of resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Unique identifier for a messaging profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<ShortCodeRecordType>,
    /// Short digit sequence used to address messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Identifies the type of the resource.
    pub enum ShortCodeRecordType {
        /// `short_code`.
        ShortCode => "short_code",
    }
}
