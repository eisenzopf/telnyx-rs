//! `Hosted Numbers` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Hosted Numbers` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct HostedNumbersApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> HostedNumbersApi<'a> {
    /// Check hosted messaging eligibility
    ///
    /// `POST /messaging_hosted_number_orders/eligibility_numbers_check`
    pub fn check_eligibility_numbers(
        &self,
        body: EligibilityNumbersRequest,
    ) -> crate::ApiRequest<'a, EligibilityNumbersResponse> {
        self.client
            .op_body(
                http::Method::POST,
                "/messaging_hosted_number_orders/eligibility_numbers_check",
            )
            .json(&body)
    }

    /// Delete a messaging hosted number order
    ///
    /// `DELETE /messaging_hosted_number_orders/{id}`
    pub fn delete_messaging_hosted_number_order(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, MessagingHostedNumberOrder> {
        self.client.op_data(
            http::Method::DELETE,
            format!(
                "/messaging_hosted_number_orders/{}",
                crate::transport::pct(id)
            ),
        )
    }

    /// Upload hosted number document
    ///
    /// `POST /messaging_hosted_number_orders/{id}/actions/file_upload`
    pub fn upload_messaging_hosted_number_order_file(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, MessagingHostedNumberOrder> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/messaging_hosted_number_orders/{}/actions/file_upload",
                crate::transport::pct(id)
            ),
        )
    }

    /// Validate hosted number codes
    ///
    /// `POST /messaging_hosted_number_orders/{id}/validation_codes`
    pub fn validate_verification_codes_for_messaging_hosted_number_order(
        &self,
        id: &str,
        body: ValidationCodesRequest,
    ) -> crate::ApiRequest<'a, ValidationCodes> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/messaging_hosted_number_orders/{}/validation_codes",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }

    /// Create hosted number verification codes
    ///
    /// `POST /messaging_hosted_number_orders/{id}/verification_codes`
    pub fn create_verification_codes_for_messaging_hosted_number_order(
        &self,
        id: &str,
        body: VerificationCodesRequest,
    ) -> crate::ApiRequest<
        'a,
        crate::ListResponse<CreateVerificationCodesForMessagingHostedNumberOrderResponseItem>,
    > {
        self.client
            .op_body(
                http::Method::POST,
                format!(
                    "/messaging_hosted_number_orders/{}/verification_codes",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }

    /// Delete a messaging hosted number
    ///
    /// `DELETE /messaging_hosted_numbers/{id}`
    pub fn delete_messaging_hosted_number(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, MessagingHostedNumberOrder> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/messaging_hosted_numbers/{}", crate::transport::pct(id)),
        )
    }
}

/// Verification code result response
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateVerificationCodesForMessagingHostedNumberOrderResponseItem {
    /// Error message describing why the verification code creation failed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Phone number for which the verification code was created
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Type of verification method used
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<CreateVerificationCodesForMessagingHostedNumberOrderResponseItemType>,
    /// Unique identifier for the verification code
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verification_code_id: Option<String>,
}

crate::open_enum! {
    /// Type of verification method used
    pub enum CreateVerificationCodesForMessagingHostedNumberOrderResponseItemType {
        /// `sms`.
        Sms => "sms",
        /// `call`.
        Call => "call",
    }
}

/// Generated from the OpenAPI schema for `EligibilityNumberResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EligibilityNumberResponse {
    /// Detailed information about the eligibility status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// Whether the phone number is eligible for hosted messaging.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eligible: Option<bool>,
    /// The eligibility status of the phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eligible_status: Option<EligibilityNumberResponseEligibleStatus>,
    /// The phone number in e164 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
}

crate::open_enum! {
    /// The eligibility status of the phone number.
    pub enum EligibilityNumberResponseEligibleStatus {
        /// `NUMBER_CAN_NOT_BE_REPEATED`.
        NumberCanNotBeRepeated => "NUMBER_CAN_NOT_BE_REPEATED",
        /// `NUMBER_CAN_NOT_BE_VALIDATED`.
        NumberCanNotBeValidated => "NUMBER_CAN_NOT_BE_VALIDATED",
        /// `NUMBER_CAN_NOT_BE_WIRELESS`.
        NumberCanNotBeWireless => "NUMBER_CAN_NOT_BE_WIRELESS",
        /// `NUMBER_CAN_NOT_BE_ACTIVE_IN_YOUR_ACCOUNT`.
        NumberCanNotBeActiveInYourAccount => "NUMBER_CAN_NOT_BE_ACTIVE_IN_YOUR_ACCOUNT",
        /// `NUMBER_CAN_NOT_HOSTED_WITH_A_TELNYX_SUBSCRIBER`.
        NumberCanNotHostedWithATelnyxSubscriber => "NUMBER_CAN_NOT_HOSTED_WITH_A_TELNYX_SUBSCRIBER",
        /// `NUMBER_CAN_NOT_BE_IN_TELNYX`.
        NumberCanNotBeInTelnyx => "NUMBER_CAN_NOT_BE_IN_TELNYX",
        /// `NUMBER_IS_NOT_A_US_NUMBER`.
        NumberIsNotAUsNumber => "NUMBER_IS_NOT_A_US_NUMBER",
        /// `NUMBER_IS_NOT_A_VALID_ROUTING_NUMBER`.
        NumberIsNotAValidRoutingNumber => "NUMBER_IS_NOT_A_VALID_ROUTING_NUMBER",
        /// `NUMBER_IS_NOT_IN_E164_FORMAT`.
        NumberIsNotInE164Format => "NUMBER_IS_NOT_IN_E164_FORMAT",
        /// `BILLING_ACCOUNT_CHECK_FAILED`.
        BillingAccountCheckFailed => "BILLING_ACCOUNT_CHECK_FAILED",
        /// `BILLING_ACCOUNT_IS_ABOLISHED`.
        BillingAccountIsAbolished => "BILLING_ACCOUNT_IS_ABOLISHED",
        /// `ELIGIBLE`.
        Eligible => "ELIGIBLE",
    }
}

/// Generated from the OpenAPI schema for `EligibilityNumbersRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EligibilityNumbersRequest {
    /// List of phone numbers to check eligibility
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<String>>,
}

/// Generated from the OpenAPI schema for `EligibilityNumbersResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EligibilityNumbersResponse {
    /// List of phone numbers with their eligibility status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<EligibilityNumberResponse>>,
}

/// Generated from the OpenAPI schema for `HostedNumber`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct HostedNumber {
    /// Identifies the type of resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The messaging hosted phone number (+E.164 format)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<HostedNumberStatus>,
}

crate::open_enum! {
    /// Values of `HostedNumberStatus` (open enum).
    pub enum HostedNumberStatus {
        /// `deleted`.
        Deleted => "deleted",
        /// `failed`.
        Failed => "failed",
        /// `failed_activation`.
        FailedActivation => "failed_activation",
        /// `failed_carrier_rejected`.
        FailedCarrierRejected => "failed_carrier_rejected",
        /// `failed_ineligible_carrier`.
        FailedIneligibleCarrier => "failed_ineligible_carrier",
        /// `failed_number_already_hosted`.
        FailedNumberAlreadyHosted => "failed_number_already_hosted",
        /// `failed_number_not_found`.
        FailedNumberNotFound => "failed_number_not_found",
        /// `failed_ownership_verification`.
        FailedOwnershipVerification => "failed_ownership_verification",
        /// `failed_timeout`.
        FailedTimeout => "failed_timeout",
        /// `pending`.
        Pending => "pending",
        /// `provisioning`.
        Provisioning => "provisioning",
        /// `successful`.
        Successful => "successful",
    }
}

/// Generated from the OpenAPI schema for `MessagingHostedNumberOrder`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MessagingHostedNumberOrder {
    /// Resource unique identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Automatically associate the number with this messaging profile ID when the order is complete.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<HostedNumber>>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<MessagingHostedNumberOrderStatus>,
}

crate::open_enum! {
    /// Values of `MessagingHostedNumberOrderStatus` (open enum).
    pub enum MessagingHostedNumberOrderStatus {
        /// `carrier_rejected`.
        CarrierRejected => "carrier_rejected",
        /// `compliance_review_failed`.
        ComplianceReviewFailed => "compliance_review_failed",
        /// `deleted`.
        Deleted => "deleted",
        /// `failed`.
        Failed => "failed",
        /// `incomplete_documentation`.
        IncompleteDocumentation => "incomplete_documentation",
        /// `incorrect_billing_information`.
        IncorrectBillingInformation => "incorrect_billing_information",
        /// `ineligible_carrier`.
        IneligibleCarrier => "ineligible_carrier",
        /// `loa_file_invalid`.
        LoaFileInvalid => "loa_file_invalid",
        /// `loa_file_successful`.
        LoaFileSuccessful => "loa_file_successful",
        /// `pending`.
        Pending => "pending",
        /// `provisioning`.
        Provisioning => "provisioning",
        /// `successful`.
        Successful => "successful",
    }
}

/// Generated from the OpenAPI schema for `ValidationCodes`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ValidationCodes {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<ValidationCodesPhoneNumbersItem>>,
}

/// Generated from the OpenAPI schema for `ValidationCodesPhoneNumbersItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ValidationCodesPhoneNumbersItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ValidationCodesPhoneNumbersItemStatus>,
}

crate::open_enum! {
    /// Values of `ValidationCodesPhoneNumbersItemStatus` (open enum).
    pub enum ValidationCodesPhoneNumbersItemStatus {
        /// `verified`.
        Verified => "verified",
        /// `rejected`.
        Rejected => "rejected",
        /// `already_verified`.
        AlreadyVerified => "already_verified",
    }
}

/// Generated from the OpenAPI schema for `ValidationCodesRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ValidationCodesRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verification_codes: Option<Vec<ValidationCodesRequestVerificationCodesItem>>,
}

/// Generated from the OpenAPI schema for `ValidationCodesRequestVerificationCodesItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ValidationCodesRequestVerificationCodesItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
}

/// Generated from the OpenAPI schema for `VerificationCodesRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VerificationCodesRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verification_method: Option<VerificationCodesRequestVerificationMethod>,
}

crate::open_enum! {
    /// Values of `VerificationCodesRequestVerificationMethod` (open enum).
    pub enum VerificationCodesRequestVerificationMethod {
        /// `sms`.
        Sms => "sms",
        /// `call`.
        Call => "call",
    }
}
