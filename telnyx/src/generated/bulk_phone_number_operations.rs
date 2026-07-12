//! `Bulk Phone Number Operations` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Bulk Phone Number Operations` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct BulkPhoneNumberOperationsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> BulkPhoneNumberOperationsApi<'a> {
    /// Lists the phone numbers jobs
    ///
    /// `GET /phone_numbers/jobs`
    pub fn list_phone_numbers_jobs(
        &self,
        params: ListPhoneNumbersJobsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PhoneNumbersJob>> {
        self.client
            .op_body(http::Method::GET, "/phone_numbers/jobs")
            .query(&params)
    }

    /// Delete a batch of numbers
    ///
    /// `POST /phone_numbers/jobs/delete_phone_numbers`
    pub fn create_delete_phone_numbers_job(
        &self,
        body: PhoneNumbersJobDeletePhoneNumbersRequest,
    ) -> crate::ApiRequest<'a, PhoneNumbersJob> {
        self.client
            .op_data(
                http::Method::POST,
                "/phone_numbers/jobs/delete_phone_numbers",
            )
            .json(&body)
    }

    /// Update the emergency settings from a batch of numbers
    ///
    /// `POST /phone_numbers/jobs/update_emergency_settings`
    pub fn create_phone_numbers_job_update_emergency_settings(
        &self,
        body: PhoneNumbersJobUpdateEmergencySettingsRequest,
    ) -> crate::ApiRequest<'a, PhoneNumbersJob> {
        self.client
            .op_data(
                http::Method::POST,
                "/phone_numbers/jobs/update_emergency_settings",
            )
            .json(&body)
    }

    /// Update a batch of numbers
    ///
    /// `POST /phone_numbers/jobs/update_phone_numbers`
    pub fn create_update_phone_numbers_job(
        &self,
        params: CreateUpdatePhoneNumbersJobParams,
        body: PhoneNumbersJobUpdatePhoneNumbersRequest,
    ) -> crate::ApiRequest<'a, PhoneNumbersJob> {
        self.client
            .op_data(
                http::Method::POST,
                "/phone_numbers/jobs/update_phone_numbers",
            )
            .query(&params)
            .json(&body)
    }

    /// Retrieve a phone numbers job
    ///
    /// `GET /phone_numbers/jobs/{id}`
    pub fn retrieve_phone_numbers_job(&self, id: &str) -> crate::ApiRequest<'a, PhoneNumbersJob> {
        self.client.op_data(
            http::Method::GET,
            format!("/phone_numbers/jobs/{}", crate::transport::pct(id)),
        )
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

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CreateUpdatePhoneNumbersJobParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[has_bundle\], filter\[tag\], filter\[connection_id\], filter\[phone_number\], filter\[status\], filter\[voice.connection_name\], filter\[voice.usage_payment_method\], filter\[billing_group_id\], filter\[emergency_address_id\], fil…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<CreateUpdatePhoneNumbersJobParamsFilter>,
}

/// Generated from the OpenAPI schema for `CreateUpdatePhoneNumbersJobParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CreateUpdatePhoneNumbersJobParamsFilter {
    /// Filter by the billing_group_id associated with phone numbers. To filter to only phone numbers that have no billing group associated them, set the value of this filter to the string 'null'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_group_id: Option<String>,
    /// Filter by connection_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// Filter numbers via the customer_reference set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Filter by the emergency_address_id associated with phone numbers. To filter only phone numbers that have no emergency address associated with them, set the value of this filter to the string 'null'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emergency_address_id: Option<String>,
    /// Filter by phone number that have bundles.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_bundle: Option<String>,
    /// Filter by phone number. Requires at least three digits. Non-numerical characters will result in no values being returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Filter by phone number status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<CreateUpdatePhoneNumbersJobParamsFilterStatus>,
    /// Filter by phone number tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Filter by voice connection name pattern matching.
    #[serde(
        rename = "voice.connection_name",
        skip_serializing_if = "Option::is_none"
    )]
    pub voice_connection_name: Option<CreateUpdatePhoneNumbersJobParamsFilterVoiceConnectionName>,
    /// Filter by usage_payment_method.
    #[serde(
        rename = "voice.usage_payment_method",
        skip_serializing_if = "Option::is_none"
    )]
    pub voice_usage_payment_method:
        Option<CreateUpdatePhoneNumbersJobParamsFilterVoiceUsagePaymentMethod>,
}

crate::open_enum! {
    /// Filter by phone number status.
    pub enum CreateUpdatePhoneNumbersJobParamsFilterStatus {
        /// `purchase-pending`.
        PurchasePending => "purchase-pending",
        /// `purchase-failed`.
        PurchaseFailed => "purchase-failed",
        /// `port-pending`.
        PortPending => "port-pending",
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

/// Filter by voice connection name pattern matching.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CreateUpdatePhoneNumbersJobParamsFilterVoiceConnectionName {
    /// Filter contains connection name. Requires at least three characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
    /// Filter ends with connection name. Requires at least three characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_with: Option<String>,
    /// Filter by connection name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
    /// Filter starts with connection name. Requires at least three characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starts_with: Option<String>,
}

crate::open_enum! {
    /// Filter by usage_payment_method.
    pub enum CreateUpdatePhoneNumbersJobParamsFilterVoiceUsagePaymentMethod {
        /// `pay-per-minute`.
        PayPerMinute => "pay-per-minute",
        /// `channel`.
        Channel => "channel",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPhoneNumbersJobsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListPhoneNumbersJobsParamsPage>,
    /// Specifies the sort order for results. If not given, results are sorted by created_at in descending order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListPhoneNumbersJobsParamsSort>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[type\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListPhoneNumbersJobsParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListPhoneNumbersJobsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPhoneNumbersJobsParamsFilter {
    /// Identifies the type of the background job.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<ListPhoneNumbersJobsParamsFilterType>,
}

crate::open_enum! {
    /// Identifies the type of the background job.
    pub enum ListPhoneNumbersJobsParamsFilterType {
        /// `update_emergency_settings`.
        UpdateEmergencySettings => "update_emergency_settings",
        /// `delete_phone_numbers`.
        DeletePhoneNumbers => "delete_phone_numbers",
        /// `update_phone_numbers`.
        UpdatePhoneNumbers => "update_phone_numbers",
    }
}

/// Generated from the OpenAPI schema for `ListPhoneNumbersJobsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPhoneNumbersJobsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

crate::open_enum! {
    /// Values of `ListPhoneNumbersJobsParamsSort` (open enum).
    pub enum ListPhoneNumbersJobsParamsSort {
        /// `created_at`.
        CreatedAt => "created_at",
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

/// Generated from the OpenAPI schema for `NumbersError`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NumbersError {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<NumbersErrorMeta>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<NumbersErrorSource>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Generated from the OpenAPI schema for `NumbersErrorMeta`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NumbersErrorMeta {
    /// URL with additional information on the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Generated from the OpenAPI schema for `NumbersErrorSource`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NumbersErrorSource {
    /// Indicates which query parameter caused the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameter: Option<String>,
    /// JSON pointer (RFC6901) to the offending entity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pointer: Option<String>,
}

/// Generated from the OpenAPI schema for `PhoneNumbersJob`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumbersJob {
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// ISO 8601 formatted date indicating when the estimated time of completion of the background job.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etc: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed_operations: Option<Vec<PhoneNumbersJobFailedOperation>>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_operations: Option<Vec<PhoneNumbersJobPendingOperation>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<PhoneNumbersJobPhoneNumber>>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Indicates the completion status of the background update.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<PhoneNumbersJobStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub successful_operations: Option<Vec<PhoneNumbersJobSuccessfulOperation>>,
    /// Identifies the type of the background job.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<PhoneNumbersJobType>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `PhoneNumbersJobDeletePhoneNumbersRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumbersJobDeletePhoneNumbersRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<String>>,
}

/// Generated from the OpenAPI schema for `PhoneNumbersJobFailedOperation`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumbersJobFailedOperation {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<NumbersError>>,
    /// The phone number's ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The phone number in e164 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
}

/// Generated from the OpenAPI schema for `PhoneNumbersJobPendingOperation`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumbersJobPendingOperation {
    /// The phone number's ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The phone number in e164 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
}

/// Generated from the OpenAPI schema for `PhoneNumbersJobPhoneNumber`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumbersJobPhoneNumber {
    /// The phone number's ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The phone number in e164 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
}

crate::open_enum! {
    /// Indicates the completion status of the background update.
    pub enum PhoneNumbersJobStatus {
        /// `pending`.
        Pending => "pending",
        /// `in_progress`.
        InProgress => "in_progress",
        /// `completed`.
        Completed => "completed",
        /// `failed`.
        Failed => "failed",
        /// `expired`.
        Expired => "expired",
    }
}

/// Generated from the OpenAPI schema for `PhoneNumbersJobSuccessfulOperation`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumbersJobSuccessfulOperation {
    /// The phone number's ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The phone number in e164 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
}

crate::open_enum! {
    /// Identifies the type of the background job.
    pub enum PhoneNumbersJobType {
        /// `update_emergency_settings`.
        UpdateEmergencySettings => "update_emergency_settings",
        /// `delete_phone_numbers`.
        DeletePhoneNumbers => "delete_phone_numbers",
        /// `update_phone_numbers`.
        UpdatePhoneNumbers => "update_phone_numbers",
    }
}

/// Generated from the OpenAPI schema for `PhoneNumbersJobUpdateEmergencySettingsRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumbersJobUpdateEmergencySettingsRequest {
    /// Identifies the address to be used with emergency services. Required if emergency_enabled is true, must be null or omitted if emergency_enabled is false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emergency_address_id: Option<String>,
    /// Indicates whether to enable or disable emergency services on the numbers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emergency_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<String>>,
}

/// Generated from the OpenAPI schema for `PhoneNumbersJobUpdatePhoneNumbersRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumbersJobUpdatePhoneNumbersRequest {
    /// Identifies the billing group associated with the phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_group_id: Option<String>,
    /// Identifies the connection associated with the phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// A customer reference string for customer look ups.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Indicates whether to enable or disable the deletion lock on each phone number. When enabled, this prevents the phone number from being deleted via the API or Telnyx portal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deletion_lock_enabled: Option<bool>,
    /// If someone attempts to port your phone number away from Telnyx and your phone number has an external PIN set, we will attempt to verify that you provided the correct external PIN to the winning carrier. Note that not all carriers cooperate with this security mechanism.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_pin: Option<String>,
    /// Indicates whether to enable or disable HD Voice on each phone number. HD Voice is a paid feature and may not be available for all phone numbers, more details about it can be found in the Telnyx support documentation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hd_voice_enabled: Option<bool>,
    /// Array of phone number ids and/or phone numbers in E164 format to update. This parameter is required if no filter parameters are provided. If you want to update specific numbers rather than all numbers matching a filter, you must use this parameter. Each item must be either a valid phone number ID or…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<String>>,
    /// A list of user-assigned tags to help organize phone numbers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<UpdatePhoneNumberVoiceSettingsRequest>,
}

/// Generated from the OpenAPI schema for `UpdatePhoneNumberVoiceSettingsRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdatePhoneNumberVoiceSettingsRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_forwarding: Option<CallForwarding>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_recording: Option<CallRecording>,
    /// Controls whether the caller ID name is enabled for this phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caller_id_name_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cnam_listing: Option<CnamListing>,
    /// The inbound_call_screening setting is a phone number configuration option variable that allows users to configure their settings to block or flag fraudulent calls. It can be set to disabled, reject_calls, or flag_calls. This feature has an additional per-number monthly cost associated with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_call_screening: Option<UpdatePhoneNumberVoiceSettingsRequestInboundCallScreening>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_features: Option<MediaFeatures>,
    /// Controls whether a tech prefix is enabled for this phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tech_prefix_enabled: Option<bool>,
    /// This field allows you to rewrite the destination number of an inbound call before the call is routed to you. The value of this field may be any alphanumeric value, and the value will replace the number originally dialed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub translated_number: Option<String>,
    /// Controls whether a number is billed per minute or uses your concurrent channels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_payment_method: Option<UpdatePhoneNumberVoiceSettingsRequestUsagePaymentMethod>,
}

crate::open_enum! {
    /// The inbound_call_screening setting is a phone number configuration option variable that allows users to configure their settings to block or flag fraudulent calls. It can be set to disabled, reject_calls, or flag_calls. This feature has an additional per-number monthly cost associated with it.
    pub enum UpdatePhoneNumberVoiceSettingsRequestInboundCallScreening {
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
    pub enum UpdatePhoneNumberVoiceSettingsRequestUsagePaymentMethod {
        /// `pay-per-minute`.
        PayPerMinute => "pay-per-minute",
        /// `channel`.
        Channel => "channel",
    }
}
