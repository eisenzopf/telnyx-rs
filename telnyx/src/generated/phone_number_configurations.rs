//! `Phone Number Configurations` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Phone Number Configurations` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct PhoneNumberConfigurationsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> PhoneNumberConfigurationsApi<'a> {
    /// Verify ownership of phone numbers
    ///
    /// `POST /phone_numbers/actions/verify_ownership`
    pub fn verify_phone_number_ownership(
        &self,
        body: PhoneNumberVerifyOwnershipRequest,
    ) -> crate::ApiRequest<'a, PhoneNumberVerifyOwnershipResponse> {
        self.client
            .op_data(
                http::Method::POST,
                "/phone_numbers/actions/verify_ownership",
            )
            .json(&body)
    }

    /// Slim List phone numbers
    ///
    /// `GET /phone_numbers/slim`
    pub fn slim_list_phone_numbers(
        &self,
        params: SlimListPhoneNumbersParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<SlimPhoneNumberDetailed>> {
        self.client
            .op_body(http::Method::GET, "/phone_numbers/slim")
            .query(&params)
    }

    /// List phone numbers with voice settings
    ///
    /// `GET /phone_numbers/voice`
    pub fn list_phone_numbers_with_voice_settings(
        &self,
        params: ListPhoneNumbersWithVoiceSettingsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PhoneNumberWithVoiceSettings>> {
        self.client
            .op_body(http::Method::GET, "/phone_numbers/voice")
            .query(&params)
    }

    /// Change the bundle status for a phone number (set to being in a bundle or remove from a bundle)
    ///
    /// `PATCH /phone_numbers/{id}/actions/bundle_status_change`
    pub fn phone_number_bundle_status_change(
        &self,
        id: &str,
        body: PhoneNumberBundleStatusChangeRequest,
    ) -> crate::ApiRequest<'a, PhoneNumberWithVoiceSettings> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!(
                    "/phone_numbers/{}/actions/bundle_status_change",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }

    /// Enable emergency for a phone number
    ///
    /// `POST /phone_numbers/{id}/actions/enable_emergency`
    pub fn enable_phone_number_emergency(
        &self,
        id: &str,
        body: PhoneNumberEnableEmergencyRequest,
    ) -> crate::ApiRequest<'a, PhoneNumberWithVoiceSettings> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/phone_numbers/{}/actions/enable_emergency",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }
}

/// The call forwarding settings for a phone number.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CallForwarding {
    /// Indicates if call forwarding will be enabled for this number if forwards_to and forwarding_type are filled in. Defaults to true for backwards compatibility with APIV1 use of numbers endpoints.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_forwarding_enabled: Option<bool>,
    /// Call forwarding type. 'forwards_to' must be set for this to have an effect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forwarding_type: Option<CallForwardingForwardingType>,
    /// The phone number to which inbound calls to this number are forwarded. Inbound calls will not be forwarded if this field is left blank. If set, must be a +E.164-formatted phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forwards_to: Option<String>,
}

crate::open_enum! {
    /// Call forwarding type. 'forwards_to' must be set for this to have an effect.
    pub enum CallForwardingForwardingType {
        /// `always`.
        Always => "always",
        /// `on-failure`.
        OnFailure => "on-failure",
    }
}

/// The call recording settings for a phone number.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CallRecording {
    /// When using 'dual' channels, final audio file will be stereo recorded with the first leg on channel A, and the rest on channel B.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_call_recording_channels: Option<CallRecordingInboundCallRecordingChannels>,
    /// When enabled, any inbound call to this number will be recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_call_recording_enabled: Option<bool>,
    /// The audio file format for calls being recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_call_recording_format: Option<CallRecordingInboundCallRecordingFormat>,
}

crate::open_enum! {
    /// When using 'dual' channels, final audio file will be stereo recorded with the first leg on channel A, and the rest on channel B.
    pub enum CallRecordingInboundCallRecordingChannels {
        /// `single`.
        Single => "single",
        /// `dual`.
        Dual => "dual",
    }
}

crate::open_enum! {
    /// The audio file format for calls being recorded.
    pub enum CallRecordingInboundCallRecordingFormat {
        /// `wav`.
        Wav => "wav",
        /// `mp3`.
        Mp3 => "mp3",
    }
}

/// The CNAM listing settings for a phone number.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CnamListing {
    /// The CNAM listing details for this number. Must be alphanumeric characters or spaces with a maximum length of 15. Requires cnam_listing_enabled to also be set to true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cnam_listing_details: Option<String>,
    /// Enables CNAM listings for this number. Requires cnam_listing_details to also be set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cnam_listing_enabled: Option<bool>,
}

/// The emergency services settings for a phone number.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmergencySettings {
    /// Identifies the address to be used with emergency services.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emergency_address_id: Option<String>,
    /// Allows you to enable or disable emergency services on the phone number. In order to enable emergency services, you must also set an emergency_address_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emergency_enabled: Option<bool>,
    /// Represents the state of the number regarding emergency activation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emergency_status: Option<EmergencySettingsEmergencyStatus>,
}

crate::open_enum! {
    /// Represents the state of the number regarding emergency activation.
    pub enum EmergencySettingsEmergencyStatus {
        /// `disabled`.
        Disabled => "disabled",
        /// `active`.
        Active => "active",
        /// `provisioning`.
        Provisioning => "provisioning",
        /// `deprovisioning`.
        Deprovisioning => "deprovisioning",
        /// `provisioning-failed`.
        ProvisioningFailed => "provisioning-failed",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPhoneNumbersWithVoiceSettingsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListPhoneNumbersWithVoiceSettingsParamsPage>,
    /// Specifies the sort order for results. If not given, results are sorted by created_at in descending order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListPhoneNumbersWithVoiceSettingsParamsSort>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[phone_number\], filter\[connection_name\], filter\[customer_reference\], filter\[voice.usage_payment_method\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListPhoneNumbersWithVoiceSettingsParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListPhoneNumbersWithVoiceSettingsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPhoneNumbersWithVoiceSettingsParamsFilter {
    /// Filter by connection name pattern matching.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_name: Option<ListPhoneNumbersWithVoiceSettingsParamsFilterConnectionName>,
    /// Filter numbers via the customer_reference set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Filter by phone number. Requires at least three digits. Non-numerical characters will result in no values being returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Filter by usage_payment_method.
    #[serde(
        rename = "voice.usage_payment_method",
        skip_serializing_if = "Option::is_none"
    )]
    pub voice_usage_payment_method:
        Option<ListPhoneNumbersWithVoiceSettingsParamsFilterVoiceUsagePaymentMethod>,
}

/// Filter by connection name pattern matching.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPhoneNumbersWithVoiceSettingsParamsFilterConnectionName {
    /// Filter contains connection name. Requires at least three characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
}

crate::open_enum! {
    /// Filter by usage_payment_method.
    pub enum ListPhoneNumbersWithVoiceSettingsParamsFilterVoiceUsagePaymentMethod {
        /// `pay-per-minute`.
        PayPerMinute => "pay-per-minute",
        /// `channel`.
        Channel => "channel",
    }
}

/// Generated from the OpenAPI schema for `ListPhoneNumbersWithVoiceSettingsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPhoneNumbersWithVoiceSettingsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

crate::open_enum! {
    /// Values of `ListPhoneNumbersWithVoiceSettingsParamsSort` (open enum).
    pub enum ListPhoneNumbersWithVoiceSettingsParamsSort {
        /// `purchased_at`.
        PurchasedAt => "purchased_at",
        /// `phone_number`.
        PhoneNumber => "phone_number",
        /// `connection_name`.
        ConnectionName => "connection_name",
        /// `usage_payment_method`.
        UsagePaymentMethod => "usage_payment_method",
    }
}

/// The media features settings for a phone number.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MediaFeatures {
    /// When enabled, Telnyx will accept RTP packets from any customer-side IP address and port, not just those to which Telnyx is sending RTP.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accept_any_rtp_packets_enabled: Option<bool>,
    /// When RTP Auto-Adjust is enabled, the destination RTP address port will be automatically changed to match the source of the incoming RTP packets.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtp_auto_adjust_enabled: Option<bool>,
    /// Controls whether Telnyx will accept a T.38 re-INVITE for this phone number. Note that Telnyx will not send a T.38 re-INVITE; this option only controls whether one will be accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub t38_fax_gateway_enabled: Option<bool>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type NumbersIntId = serde_json::Value;

/// Generated from the OpenAPI schema for `PhoneNumberBundleStatusChangeRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumberBundleStatusChangeRequest {
    /// The new bundle_id setting for the number. If you are assigning the number to a bundle, this is the unique ID of the bundle you wish to use. If you are removing the number from a bundle, this must be null. You cannot assign a number from one bundle to another directly. You must first remove it from a…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bundle_id: Option<String>,
}

/// Generated from the OpenAPI schema for `PhoneNumberEnableEmergencyRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumberEnableEmergencyRequest {
    /// Identifies the address to be used with emergency services.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emergency_address_id: Option<String>,
    /// Indicates whether to enable emergency services on this number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emergency_enabled: Option<bool>,
}

/// Generated from the OpenAPI schema for `PhoneNumberVerifyOwnershipRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumberVerifyOwnershipRequest {
    /// Array of phone numbers to verify ownership for
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<String>>,
}

/// Generated from the OpenAPI schema for `PhoneNumberVerifyOwnershipResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumberVerifyOwnershipResponse {
    /// The list of phone numbers which you own and are in an editable state
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found: Option<Vec<PhoneNumberVerifyOwnershipResponseFoundItem>>,
    /// Phone numbers that are not found in the account
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_found: Option<Vec<String>>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}

/// Generated from the OpenAPI schema for `PhoneNumberVerifyOwnershipResponseFoundItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumberVerifyOwnershipResponseFoundItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<NumbersIntId>,
    /// The phone number in E.164 format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_val_e164: Option<String>,
}

/// Generated from the OpenAPI schema for `PhoneNumberWithVoiceSettings`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumberWithVoiceSettings {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_forwarding: Option<CallForwarding>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_recording: Option<CallRecording>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cnam_listing: Option<CnamListing>,
    /// Identifies the connection associated with this phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// A customer reference string for customer look ups.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emergency: Option<EmergencySettings>,
    /// Identifies the type of resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The inbound_call_screening setting is a phone number configuration option variable that allows users to configure their settings to block or flag fraudulent calls. It can be set to disabled, reject_calls, or flag_calls. This feature has an additional per-number monthly cost associated with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_call_screening: Option<PhoneNumberWithVoiceSettingsInboundCallScreening>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_features: Option<MediaFeatures>,
    /// The phone number in +E164 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Controls whether a tech prefix is enabled for this phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tech_prefix_enabled: Option<bool>,
    /// This field allows you to rewrite the destination number of an inbound call before the call is routed to you. The value of this field may be any alphanumeric value, and the value will replace the number originally dialed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub translated_number: Option<String>,
    /// Controls whether a number is billed per minute or uses your concurrent channels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_payment_method: Option<PhoneNumberWithVoiceSettingsUsagePaymentMethod>,
}

crate::open_enum! {
    /// The inbound_call_screening setting is a phone number configuration option variable that allows users to configure their settings to block or flag fraudulent calls. It can be set to disabled, reject_calls, or flag_calls. This feature has an additional per-number monthly cost associated with it.
    pub enum PhoneNumberWithVoiceSettingsInboundCallScreening {
        /// `disabled`.
        Disabled => "disabled",
        /// `reject_calls`.
        RejectCalls => "reject_calls",
        /// `flag_calls`.
        FlagCalls => "flag_calls",
    }
}

crate::open_enum! {
    /// Controls whether a number is billed per minute or uses your concurrent channels.
    pub enum PhoneNumberWithVoiceSettingsUsagePaymentMethod {
        /// `pay-per-minute`.
        PayPerMinute => "pay-per-minute",
        /// `channel`.
        Channel => "channel",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct SlimListPhoneNumbersParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<SlimListPhoneNumbersParamsPage>,
    /// Include the connection associated with the phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_connection: Option<bool>,
    /// Include the tags associated with the phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_tags: Option<bool>,
    /// Specifies the sort order for results. If not given, results are sorted by created_at in descending order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<SlimListPhoneNumbersParamsSort>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[tag\], filter\[phone_number\], filter\[status\], filter\[country_iso_alpha2\], filter\[connection_id\], filter\[voice.connection_name\], filter\[voice.usage_payment_method\], filter\[billing_group_id\], filter\[emergency_address_i…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<SlimListPhoneNumbersParamsFilter>,
}

/// Generated from the OpenAPI schema for `SlimListPhoneNumbersParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct SlimListPhoneNumbersParamsFilter {
    /// Filter by the billing_group_id associated with phone numbers. To filter to only phone numbers that have no billing group associated them, set the value of this filter to the string 'null'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_group_id: Option<String>,
    /// Filter by connection_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// Filter by phone number country ISO alpha-2 code. Can be a single value or an array of values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_iso_alpha2: Option<serde_json::Value>,
    /// Filter numbers via the customer_reference set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Filter by the emergency_address_id associated with phone numbers. To filter only phone numbers that have no emergency address associated with them, set the value of this filter to the string 'null'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emergency_address_id: Option<String>,
    /// Filter phone numbers by phone number type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_type: Option<SlimListPhoneNumbersParamsFilterNumberType>,
    /// Filter by phone number. Requires at least three digits. Non-numerical characters will result in no values being returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Filter phone numbers by their source. Use 'ported' for numbers ported from other carriers, or 'purchased' for numbers bought directly from Telnyx.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<SlimListPhoneNumbersParamsFilterSource>,
    /// Filter by phone number status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<SlimListPhoneNumbersParamsFilterStatus>,
    /// Filter by phone number tags. (This requires the include_tags param)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Filter by voice connection name pattern matching (requires include_connection param).
    #[serde(
        rename = "voice.connection_name",
        skip_serializing_if = "Option::is_none"
    )]
    pub voice_connection_name: Option<SlimListPhoneNumbersParamsFilterVoiceConnectionName>,
    /// Filter by usage_payment_method.
    #[serde(
        rename = "voice.usage_payment_method",
        skip_serializing_if = "Option::is_none"
    )]
    pub voice_usage_payment_method: Option<SlimListPhoneNumbersParamsFilterVoiceUsagePaymentMethod>,
}

/// Filter phone numbers by phone number type.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct SlimListPhoneNumbersParamsFilterNumberType {
    /// Filter phone numbers by phone number type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<SlimListPhoneNumbersParamsFilterNumberTypeEq>,
}

crate::open_enum! {
    /// Filter phone numbers by phone number type.
    pub enum SlimListPhoneNumbersParamsFilterNumberTypeEq {
        /// `local`.
        Local => "local",
        /// `national`.
        National => "national",
        /// `toll_free`.
        TollFree => "toll_free",
        /// `mobile`.
        Mobile => "mobile",
        /// `shared_cost`.
        SharedCost => "shared_cost",
    }
}

crate::open_enum! {
    /// Filter phone numbers by their source. Use 'ported' for numbers ported from other carriers, or 'purchased' for numbers bought directly from Telnyx.
    pub enum SlimListPhoneNumbersParamsFilterSource {
        /// `ported`.
        Ported => "ported",
        /// `purchased`.
        Purchased => "purchased",
    }
}

crate::open_enum! {
    /// Filter by phone number status.
    pub enum SlimListPhoneNumbersParamsFilterStatus {
        /// `purchase-pending`.
        PurchasePending => "purchase-pending",
        /// `purchase-failed`.
        PurchaseFailed => "purchase-failed",
        /// `port_pending`.
        PortPending => "port_pending",
        /// `active`.
        Active => "active",
        /// `deleted`.
        Deleted => "deleted",
        /// `port-failed`.
        PortFailed => "port-failed",
        /// `emergency-only`.
        EmergencyOnly => "emergency-only",
        /// `ported-out`.
        PortedOut => "ported-out",
        /// `port-out-pending`.
        PortOutPending => "port-out-pending",
    }
}

/// Filter by voice connection name pattern matching (requires include_connection param).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct SlimListPhoneNumbersParamsFilterVoiceConnectionName {
    /// Filter contains connection name. Requires at least three characters and the include_connection param.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
    /// Filter ends with connection name. Requires at least three characters and the include_connection param.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_with: Option<String>,
    /// Filter by connection name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
    /// Filter starts with connection name. Requires at least three characters and the include_connection param.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starts_with: Option<String>,
}

crate::open_enum! {
    /// Filter by usage_payment_method.
    pub enum SlimListPhoneNumbersParamsFilterVoiceUsagePaymentMethod {
        /// `pay-per-minute`.
        PayPerMinute => "pay-per-minute",
        /// `channel`.
        Channel => "channel",
    }
}

/// Generated from the OpenAPI schema for `SlimListPhoneNumbersParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct SlimListPhoneNumbersParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

crate::open_enum! {
    /// Values of `SlimListPhoneNumbersParamsSort` (open enum).
    pub enum SlimListPhoneNumbersParamsSort {
        /// `purchased_at`.
        PurchasedAt => "purchased_at",
        /// `phone_number`.
        PhoneNumber => "phone_number",
        /// `connection_name`.
        ConnectionName => "connection_name",
        /// `usage_payment_method`.
        UsagePaymentMethod => "usage_payment_method",
    }
}

/// Generated from the OpenAPI schema for `SlimPhoneNumberDetailed`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SlimPhoneNumberDetailed {
    /// ISO 8601 formatted date indicating when the phone number was first activated (transitioned from purchase-pending or port-pending to active). Will be null for numbers that have not yet been activated, or for legacy numbers activated before this field was tracked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activated_at: Option<String>,
    /// Identifies the billing group associated with the phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_group_id: Option<String>,
    /// Indicates if call forwarding will be enabled for this number if forwards_to and forwarding_type are filled in. Defaults to true for backwards compatibility with APIV1 use of numbers endpoints.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_forwarding_enabled: Option<bool>,
    /// Indicates whether call recording is enabled for this number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_recording_enabled: Option<bool>,
    /// Indicates whether caller ID is enabled for this number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caller_id_name_enabled: Option<bool>,
    /// Indicates whether a CNAM listing is enabled for this number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cnam_listing_enabled: Option<bool>,
    /// Identifies the connection associated with the phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// The ISO 3166-1 alpha-2 country code of the phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_iso_alpha2: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// A customer reference string for customer look ups.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Identifies the emergency address associated with the phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emergency_address_id: Option<String>,
    /// Indicates whether emergency services are enabled for this number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emergency_enabled: Option<bool>,
    /// Indicates the status of the provisioning of emergency services for the phone number. This field contains information about activity that may be ongoing for a number where it either is being provisioned or deprovisioned but is not yet enabled/disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emergency_status: Option<SlimPhoneNumberDetailedEmergencyStatus>,
    /// If someone attempts to port your phone number away from Telnyx and your phone number has an external PIN set, Telnyx will attempt to verify that you provided the correct external PIN to the winning carrier. Note that not all carriers cooperate with this security mechanism.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_pin: Option<String>,
    /// Indicates whether HD voice is enabled for this number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hd_voice_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<NumbersIntId>,
    /// The inbound_call_screening setting is a phone number configuration option variable that allows users to configure their settings to block or flag fraudulent calls. It can be set to disabled, reject_calls, or flag_calls. This feature has an additional per-number monthly cost associated with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_call_screening: Option<SlimPhoneNumberDetailedInboundCallScreening>,
    /// The +E.164-formatted phone number associated with this record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// The phone number's type. Note: For numbers purchased prior to July 2023 or when fetching a number's details immediately after a purchase completes, the legacy values `tollfree`, `shortcode` or `longcode` may be returned instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<SlimPhoneNumberDetailedPhoneNumberType>,
    /// ISO 8601 formatted date indicating when the resource was purchased.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchased_at: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The phone number's current status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<SlimPhoneNumberDetailedStatus>,
    /// Indicates whether T38 Fax Gateway for inbound calls to this number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub t38_fax_gateway_enabled: Option<bool>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Indicates the status of the provisioning of emergency services for the phone number. This field contains information about activity that may be ongoing for a number where it either is being provisioned or deprovisioned but is not yet enabled/disabled.
    pub enum SlimPhoneNumberDetailedEmergencyStatus {
        /// `active`.
        Active => "active",
        /// `deprovisioning`.
        Deprovisioning => "deprovisioning",
        /// `disabled`.
        Disabled => "disabled",
        /// `provisioning`.
        Provisioning => "provisioning",
        /// `provisioning-failed`.
        ProvisioningFailed => "provisioning-failed",
    }
}

crate::open_enum! {
    /// The inbound_call_screening setting is a phone number configuration option variable that allows users to configure their settings to block or flag fraudulent calls. It can be set to disabled, reject_calls, or flag_calls. This feature has an additional per-number monthly cost associated with it.
    pub enum SlimPhoneNumberDetailedInboundCallScreening {
        /// `disabled`.
        Disabled => "disabled",
        /// `reject_calls`.
        RejectCalls => "reject_calls",
        /// `flag_calls`.
        FlagCalls => "flag_calls",
    }
}

crate::open_enum! {
    /// The phone number's type. Note: For numbers purchased prior to July 2023 or when fetching a number's details immediately after a purchase completes, the legacy values `tollfree`, `shortcode` or `longcode` may be returned instead.
    pub enum SlimPhoneNumberDetailedPhoneNumberType {
        /// `local`.
        Local => "local",
        /// `toll_free`.
        TollFree => "toll_free",
        /// `mobile`.
        Mobile => "mobile",
        /// `national`.
        National => "national",
        /// `shared_cost`.
        SharedCost => "shared_cost",
        /// `landline`.
        Landline => "landline",
        /// `tollfree`.
        Tollfree => "tollfree",
        /// `shortcode`.
        Shortcode => "shortcode",
        /// `longcode`.
        Longcode => "longcode",
    }
}

crate::open_enum! {
    /// The phone number's current status.
    pub enum SlimPhoneNumberDetailedStatus {
        /// `purchase-pending`.
        PurchasePending => "purchase-pending",
        /// `purchase-failed`.
        PurchaseFailed => "purchase-failed",
        /// `port-pending`.
        PortPending => "port-pending",
        /// `port-failed`.
        PortFailed => "port-failed",
        /// `active`.
        Active => "active",
        /// `deleted`.
        Deleted => "deleted",
        /// `emergency-only`.
        EmergencyOnly => "emergency-only",
        /// `ported-out`.
        PortedOut => "ported-out",
        /// `port-out-pending`.
        PortOutPending => "port-out-pending",
        /// `requirement-info-pending`.
        RequirementInfoPending => "requirement-info-pending",
        /// `requirement-info-under-review`.
        RequirementInfoUnderReview => "requirement-info-under-review",
        /// `requirement-info-exception`.
        RequirementInfoException => "requirement-info-exception",
        /// `provision-pending`.
        ProvisionPending => "provision-pending",
    }
}
