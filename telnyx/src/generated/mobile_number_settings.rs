//! `Mobile Number Settings` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Mobile Number Settings` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct MobileNumberSettingsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> MobileNumberSettingsApi<'a> {
    /// List mobile phone numbers with messaging settings
    ///
    /// `GET /mobile_phone_numbers/messaging`
    pub fn list_mobile_phone_numbers_with_messaging_settings(
        &self,
        params: ListMobilePhoneNumbersWithMessagingSettingsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<MobilePhoneNumberWithMessagingSettings>> {
        self.client
            .op_body(http::Method::GET, "/mobile_phone_numbers/messaging")
            .query(&params)
    }

    /// Retrieve a mobile phone number with messaging settings
    ///
    /// `GET /mobile_phone_numbers/{id}/messaging`
    pub fn get_mobile_phone_number_messaging_settings(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, MobilePhoneNumberWithMessagingSettings> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/mobile_phone_numbers/{}/messaging",
                crate::transport::pct(id)
            ),
        )
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListMobilePhoneNumbersWithMessagingSettingsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListMobilePhoneNumbersWithMessagingSettingsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListMobilePhoneNumbersWithMessagingSettingsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListMobilePhoneNumbersWithMessagingSettingsParamsPage {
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

/// Generated from the OpenAPI schema for `MobilePhoneNumberWithMessagingSettings`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobilePhoneNumberWithMessagingSettings {
    /// ISO 3166-1 alpha-2 country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<MobilePhoneNumberWithMessagingSettingsFeatures>,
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
    pub record_type: Option<MobilePhoneNumberWithMessagingSettingsRecordType>,
    /// Tags associated with this phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// The messaging traffic or use case for which the number is currently configured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub traffic_type: Option<String>,
    /// The type of the phone number
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<MobilePhoneNumberWithMessagingSettingsType>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `MobilePhoneNumberWithMessagingSettingsFeatures`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobilePhoneNumberWithMessagingSettingsFeatures {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sms: Option<MessagingFeatureSet>,
}

crate::open_enum! {
    /// Identifies the type of the resource.
    pub enum MobilePhoneNumberWithMessagingSettingsRecordType {
        /// `messaging_phone_number`.
        MessagingPhoneNumber => "messaging_phone_number",
        /// `messaging_settings`.
        MessagingSettings => "messaging_settings",
    }
}

crate::open_enum! {
    /// The type of the phone number
    pub enum MobilePhoneNumberWithMessagingSettingsType {
        /// `longcode`.
        Longcode => "longcode",
    }
}
