//! `Mobile Phone Numbers` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Mobile Phone Numbers` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct MobilePhoneNumbersApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> MobilePhoneNumbersApi<'a> {
    /// List Mobile Phone Numbers
    ///
    /// `GET /v2/mobile_phone_numbers`
    pub fn list_mobile_phone_numbers(
        &self,
        params: ListMobilePhoneNumbersParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<MobilePhoneNumber>> {
        self.client
            .op_body(http::Method::GET, "/v2/mobile_phone_numbers")
            .query(&params)
    }

    /// Retrieve a Mobile Phone Number
    ///
    /// `GET /v2/mobile_phone_numbers/{id}`
    pub fn retrieve_mobile_phone_number(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, MobilePhoneNumber> {
        self.client.op_data(
            http::Method::GET,
            format!("/v2/mobile_phone_numbers/{}", crate::transport::pct(id)),
        )
    }

    /// Update a Mobile Phone Number
    ///
    /// `PATCH /v2/mobile_phone_numbers/{id}`
    pub fn update_mobile_phone_number(
        &self,
        id: &str,
        body: MobilePhoneNumberUpdate,
    ) -> crate::ApiRequest<'a, MobilePhoneNumber> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/v2/mobile_phone_numbers/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListMobilePhoneNumbersParams {
    /// The page number to load
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// The size of the page
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

/// Generated from the OpenAPI schema for `MobilePhoneNumber`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobilePhoneNumber {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_forwarding: Option<MobilePhoneNumberCallForwarding>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_recording: Option<MobilePhoneNumberCallRecording>,
    /// Indicates if caller ID name is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caller_id_name_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cnam_listing: Option<MobilePhoneNumberCnamListing>,
    /// The ID of the connection associated with this number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// The name of the connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_name: Option<String>,
    /// The type of the connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_type: Option<String>,
    /// The ISO 3166-1 alpha-2 country code of the number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_iso_alpha2: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// A customer reference string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<MobilePhoneNumberInbound>,
    /// The inbound call screening setting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_call_screening: Option<MobilePhoneNumberInboundCallScreening>,
    /// Indicates if mobile voice is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mobile_voice_enabled: Option<bool>,
    /// The noise suppression setting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_suppression: Option<MobilePhoneNumberNoiseSuppression>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<MobilePhoneNumberOutbound>,
    /// The +E.164-formatted phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The ID of the SIM card associated with this number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_card_id: Option<String>,
    /// The status of the phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// A list of tags associated with the number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// ISO 8601 formatted date indicating when the resource was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `MobilePhoneNumberCallForwarding`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobilePhoneNumberCallForwarding {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_forwarding_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forwarding_type: Option<MobilePhoneNumberCallForwardingForwardingType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forwards_to: Option<String>,
}

crate::open_enum! {
    /// Values of `MobilePhoneNumberCallForwardingForwardingType` (open enum).
    pub enum MobilePhoneNumberCallForwardingForwardingType {
        /// `always`.
        Always => "always",
        /// `on-failure`.
        OnFailure => "on-failure",
    }
}

/// Generated from the OpenAPI schema for `MobilePhoneNumberCallRecording`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobilePhoneNumberCallRecording {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_call_recording_channels:
        Option<MobilePhoneNumberCallRecordingInboundCallRecordingChannels>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_call_recording_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_call_recording_format:
        Option<MobilePhoneNumberCallRecordingInboundCallRecordingFormat>,
}

crate::open_enum! {
    /// Values of `MobilePhoneNumberCallRecordingInboundCallRecordingChannels` (open enum).
    pub enum MobilePhoneNumberCallRecordingInboundCallRecordingChannels {
        /// `single`.
        Single => "single",
        /// `dual`.
        Dual => "dual",
    }
}

crate::open_enum! {
    /// Values of `MobilePhoneNumberCallRecordingInboundCallRecordingFormat` (open enum).
    pub enum MobilePhoneNumberCallRecordingInboundCallRecordingFormat {
        /// `wav`.
        Wav => "wav",
        /// `mp3`.
        Mp3 => "mp3",
    }
}

/// Generated from the OpenAPI schema for `MobilePhoneNumberCnamListing`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobilePhoneNumberCnamListing {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cnam_listing_details: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cnam_listing_enabled: Option<bool>,
}

/// Generated from the OpenAPI schema for `MobilePhoneNumberInbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobilePhoneNumberInbound {
    /// The ID of the app that will intercept inbound calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interception_app_id: Option<String>,
    /// The name of the app that will intercept inbound calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interception_app_name: Option<String>,
}

crate::open_enum! {
    /// The inbound call screening setting.
    pub enum MobilePhoneNumberInboundCallScreening {
        /// `disabled`.
        Disabled => "disabled",
        /// `reject_calls`.
        RejectCalls => "reject_calls",
        /// `flag_calls`.
        FlagCalls => "flag_calls",
    }
}

crate::open_enum! {
    /// The noise suppression setting.
    pub enum MobilePhoneNumberNoiseSuppression {
        /// `inbound`.
        Inbound => "inbound",
        /// `outbound`.
        Outbound => "outbound",
        /// `both`.
        Both => "both",
        /// `disabled`.
        Disabled => "disabled",
    }
}

/// Generated from the OpenAPI schema for `MobilePhoneNumberOutbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobilePhoneNumberOutbound {
    /// The ID of the app that will intercept outbound calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interception_app_id: Option<String>,
    /// The name of the app that will intercept outbound calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interception_app_name: Option<String>,
}

/// Generated from the OpenAPI schema for `MobilePhoneNumberUpdate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobilePhoneNumberUpdate {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_forwarding: Option<MobilePhoneNumberUpdateCallForwarding>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_recording: Option<MobilePhoneNumberUpdateCallRecording>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caller_id_name_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cnam_listing: Option<MobilePhoneNumberUpdateCnamListing>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<MobilePhoneNumberUpdateInbound>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_call_screening: Option<MobilePhoneNumberUpdateInboundCallScreening>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_suppression: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<MobilePhoneNumberUpdateOutbound>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

/// Generated from the OpenAPI schema for `MobilePhoneNumberUpdateCallForwarding`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobilePhoneNumberUpdateCallForwarding {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_forwarding_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forwarding_type: Option<MobilePhoneNumberUpdateCallForwardingForwardingType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forwards_to: Option<String>,
}

crate::open_enum! {
    /// Values of `MobilePhoneNumberUpdateCallForwardingForwardingType` (open enum).
    pub enum MobilePhoneNumberUpdateCallForwardingForwardingType {
        /// `always`.
        Always => "always",
        /// `on-failure`.
        OnFailure => "on-failure",
    }
}

/// Generated from the OpenAPI schema for `MobilePhoneNumberUpdateCallRecording`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobilePhoneNumberUpdateCallRecording {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_call_recording_channels:
        Option<MobilePhoneNumberUpdateCallRecordingInboundCallRecordingChannels>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_call_recording_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_call_recording_format:
        Option<MobilePhoneNumberUpdateCallRecordingInboundCallRecordingFormat>,
}

crate::open_enum! {
    /// Values of `MobilePhoneNumberUpdateCallRecordingInboundCallRecordingChannels` (open enum).
    pub enum MobilePhoneNumberUpdateCallRecordingInboundCallRecordingChannels {
        /// `single`.
        Single => "single",
        /// `dual`.
        Dual => "dual",
    }
}

crate::open_enum! {
    /// Values of `MobilePhoneNumberUpdateCallRecordingInboundCallRecordingFormat` (open enum).
    pub enum MobilePhoneNumberUpdateCallRecordingInboundCallRecordingFormat {
        /// `wav`.
        Wav => "wav",
        /// `mp3`.
        Mp3 => "mp3",
    }
}

/// Generated from the OpenAPI schema for `MobilePhoneNumberUpdateCnamListing`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobilePhoneNumberUpdateCnamListing {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cnam_listing_details: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cnam_listing_enabled: Option<bool>,
}

/// Generated from the OpenAPI schema for `MobilePhoneNumberUpdateInbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobilePhoneNumberUpdateInbound {
    /// The ID of the CallControl or TeXML Application that will intercept inbound calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interception_app_id: Option<String>,
}

crate::open_enum! {
    /// Values of `MobilePhoneNumberUpdateInboundCallScreening` (open enum).
    pub enum MobilePhoneNumberUpdateInboundCallScreening {
        /// `disabled`.
        Disabled => "disabled",
        /// `reject_calls`.
        RejectCalls => "reject_calls",
        /// `flag_calls`.
        FlagCalls => "flag_calls",
    }
}

/// Generated from the OpenAPI schema for `MobilePhoneNumberUpdateOutbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MobilePhoneNumberUpdateOutbound {
    /// The ID of the CallControl or TeXML Application that will intercept outbound calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interception_app_id: Option<String>,
}
