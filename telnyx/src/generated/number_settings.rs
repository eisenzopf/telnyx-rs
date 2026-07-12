//! `Number Settings` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Number Settings` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct NumberSettingsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> NumberSettingsApi<'a> {
    /// Bulk update phone number profiles
    ///
    /// `POST /messaging_numbers_bulk_updates`
    pub fn bulk_update_messaging_settings_on_phone_numbers(
        &self,
        body: BulkMessagingSettingsUpdatePhoneNumbersRequest,
    ) -> crate::ApiRequest<'a, BulkMessagingSettingsUpdatePhoneNumbers> {
        self.client
            .op_data(http::Method::POST, "/messaging_numbers_bulk_updates")
            .json(&body)
    }

    /// Retrieve bulk update status
    ///
    /// `GET /messaging_numbers_bulk_updates/{order_id}`
    pub fn get_bulk_update_messaging_settings_on_phone_numbers_status(
        &self,
        order_id: &str,
    ) -> crate::ApiRequest<'a, BulkMessagingSettingsUpdatePhoneNumbers> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/messaging_numbers_bulk_updates/{}",
                crate::transport::pct(order_id)
            ),
        )
    }

    /// List phone numbers with messaging settings
    ///
    /// `GET /phone_numbers/messaging`
    pub fn list_phone_numbers_with_messaging_settings(
        &self,
        params: ListPhoneNumbersWithMessagingSettingsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PhoneNumberWithMessagingSettings>> {
        self.client
            .op_body(http::Method::GET, "/phone_numbers/messaging")
            .query(&params)
    }
}

/// Generated from the OpenAPI schema for `BulkMessagingSettingsUpdatePhoneNumbers`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BulkMessagingSettingsUpdatePhoneNumbers {
    /// Phone numbers that failed to update.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed: Option<Vec<String>>,
    /// Order ID to verify bulk update status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_id: Option<String>,
    /// Phone numbers pending to be updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending: Option<Vec<String>>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<BulkMessagingSettingsUpdatePhoneNumbersRecordType>,
    /// Phoned numbers updated successfully.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success: Option<Vec<String>>,
}

crate::open_enum! {
    /// Identifies the type of the resource.
    pub enum BulkMessagingSettingsUpdatePhoneNumbersRecordType {
        /// `messaging_numbers_bulk_update`.
        MessagingNumbersBulkUpdate => "messaging_numbers_bulk_update",
    }
}

/// Generated from the OpenAPI schema for `BulkMessagingSettingsUpdatePhoneNumbersRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BulkMessagingSettingsUpdatePhoneNumbersRequest {
    /// If true, only assign numbers to the profile without changing other settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assign_only: Option<bool>,
    /// Configure the messaging profile these phone numbers are assigned to: * Set this field to `""` to unassign each number from their respective messaging profile * Set this field to a quoted UUID of a messaging profile to assign these numbers to that messaging profile
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// The list of phone numbers to update.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub numbers: Option<Vec<String>>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPhoneNumbersWithMessagingSettingsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListPhoneNumbersWithMessagingSettingsParamsPage>,
    /// Filter by messaging profile ID.
    #[serde(
        rename = "filter[messaging_profile_id]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_messaging_profile_id: Option<String>,
    /// Filter by exact phone number (supports comma-separated list).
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
    /// Filter by phone number type.
    #[serde(rename = "filter[type]", skip_serializing_if = "Option::is_none")]
    pub filter_type: Option<ListPhoneNumbersWithMessagingSettingsParamsFilterType>,
    /// Sort by phone number.
    #[serde(rename = "sort[phone_number]", skip_serializing_if = "Option::is_none")]
    pub sort_phone_number: Option<ListPhoneNumbersWithMessagingSettingsParamsSortPhoneNumber>,
}

crate::open_enum! {
    /// Values of `ListPhoneNumbersWithMessagingSettingsParamsFilterType` (open enum).
    pub enum ListPhoneNumbersWithMessagingSettingsParamsFilterType {
        /// `tollfree`.
        Tollfree => "tollfree",
        /// `longcode`.
        Longcode => "longcode",
        /// `shortcode`.
        Shortcode => "shortcode",
    }
}

/// Generated from the OpenAPI schema for `ListPhoneNumbersWithMessagingSettingsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPhoneNumbersWithMessagingSettingsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

crate::open_enum! {
    /// Values of `ListPhoneNumbersWithMessagingSettingsParamsSortPhoneNumber` (open enum).
    pub enum ListPhoneNumbersWithMessagingSettingsParamsSortPhoneNumber {
        /// `asc`.
        Asc => "asc",
        /// `desc`.
        Desc => "desc",
    }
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
