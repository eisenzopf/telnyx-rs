//! `Verification Requests` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Verification Requests` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct VerificationRequestsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> VerificationRequestsApi<'a> {
    /// List Verification Requests
    ///
    /// `GET /messaging_tollfree/verification/requests`
    pub fn list_verification_requests(
        &self,
        params: ListVerificationRequestsParams,
    ) -> crate::ApiRequest<'a, PaginatedVerificationRequestStatus> {
        self.client
            .op_body(
                http::Method::GET,
                "/messaging_tollfree/verification/requests",
            )
            .query(&params)
    }

    /// Submit Verification Request
    ///
    /// `POST /messaging_tollfree/verification/requests`
    pub fn submit_verification_request(
        &self,
        body: TfVerificationRequest,
    ) -> crate::ApiRequest<'a, VerificationRequestEgress> {
        self.client
            .op_body(
                http::Method::POST,
                "/messaging_tollfree/verification/requests",
            )
            .json(&body)
    }

    /// Get Verification Request
    ///
    /// `GET /messaging_tollfree/verification/requests/{id}`
    pub fn get_verification_request(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, VerificationRequestStatus> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/messaging_tollfree/verification/requests/{}",
                crate::transport::pct(id)
            ),
        )
    }

    /// Update Verification Request
    ///
    /// `PATCH /messaging_tollfree/verification/requests/{id}`
    pub fn update_verification_request(
        &self,
        id: &str,
        body: TfVerificationRequest,
    ) -> crate::ApiRequest<'a, VerificationRequestEgress> {
        self.client
            .op_body(
                http::Method::PATCH,
                format!(
                    "/messaging_tollfree/verification/requests/{}",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }

    /// Delete Verification Request
    ///
    /// `DELETE /messaging_tollfree/verification/requests/{id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_verification_request(&self, id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/messaging_tollfree/verification/requests/{}",
                crate::transport::pct(id)
            ),
        )
    }

    /// Get Verification Request Status History
    ///
    /// `GET /messaging_tollfree/verification/requests/{id}/status_history`
    pub fn get_verification_status_history(
        &self,
        id: &str,
        params: GetVerificationStatusHistoryParams,
    ) -> crate::ApiRequest<'a, PaginatedVerificationStatusHistoryEntry> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/messaging_tollfree/verification/requests/{}/status_history",
                    crate::transport::pct(id)
                ),
            )
            .query(&params)
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetVerificationStatusHistoryParams {
    /// Page number to retrieve (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Number of items to return per page.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListVerificationRequestsParams {
    /// Page number to retrieve (1-based).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// Request this many records per page This value is automatically clamped if the provided value is too large.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Start of the date range filter (inclusive, ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_start: Option<chrono::DateTime<chrono::Utc>>,
    /// End of the date range filter (inclusive, ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_end: Option<chrono::DateTime<chrono::Utc>>,
    /// Filter results by status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<TfVerificationStatus>,
    /// Filter results by phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Filter verification requests by business name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_name: Option<String>,
}

/// A paginated response
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PaginatedVerificationRequestStatus {
    /// The records yielded by this request
    #[serde(skip_serializing_if = "Option::is_none")]
    pub records: Option<Vec<VerificationRequestStatus>>,
    /// The total amount of records for these query parameters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_records: Option<i64>,
}

/// A paginated response
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PaginatedVerificationStatusHistoryEntry {
    /// The records yielded by this request
    #[serde(skip_serializing_if = "Option::is_none")]
    pub records: Option<Vec<VerificationStatusHistoryEntry>>,
    /// The total amount of records for these query parameters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_records: Option<i64>,
}

/// A phone number
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TfPhoneNumber {
    /// Undocumented by the spec.
    #[serde(rename = "phoneNumber", skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
}

/// The body of a tollfree verification request
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TfVerificationRequest {
    /// Any additional information
    #[serde(
        rename = "additionalInformation",
        skip_serializing_if = "Option::is_none"
    )]
    pub additional_information: Option<String>,
    /// Indicates if messaging content requires age gating (e.g., 18+). Defaults to false if not provided.
    #[serde(rename = "ageGatedContent", skip_serializing_if = "Option::is_none")]
    pub age_gated_content: Option<bool>,
    /// Line 1 of the business address
    #[serde(rename = "businessAddr1", skip_serializing_if = "Option::is_none")]
    pub business_addr1: Option<String>,
    /// Line 2 of the business address
    #[serde(rename = "businessAddr2", skip_serializing_if = "Option::is_none")]
    pub business_addr2: Option<String>,
    /// The city of the business address; the first letter should be capitalized
    #[serde(rename = "businessCity", skip_serializing_if = "Option::is_none")]
    pub business_city: Option<String>,
    /// The email address of the business contact
    #[serde(
        rename = "businessContactEmail",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_contact_email: Option<String>,
    /// First name of the business contact; there are no specific requirements on formatting
    #[serde(
        rename = "businessContactFirstName",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_contact_first_name: Option<String>,
    /// Last name of the business contact; there are no specific requirements on formatting
    #[serde(
        rename = "businessContactLastName",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_contact_last_name: Option<String>,
    /// The phone number of the business contact in E.164 format
    #[serde(
        rename = "businessContactPhone",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_contact_phone: Option<String>,
    /// Name of the business; there are no specific formatting requirements
    #[serde(rename = "businessName", skip_serializing_if = "Option::is_none")]
    pub business_name: Option<String>,
    /// ISO 3166-1 alpha-2 country code of the issuing business authority. Must be exactly 2 letters. Automatically converted to uppercase. Required from January 2026.
    #[serde(
        rename = "businessRegistrationCountry",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_registration_country: Option<String>,
    /// Official business registration number (e.g., Employer Identification Number (EIN) in the U.S.). Required from January 2026.
    #[serde(
        rename = "businessRegistrationNumber",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_registration_number: Option<String>,
    /// Type of business registration being provided. Required from January 2026.
    #[serde(
        rename = "businessRegistrationType",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_registration_type: Option<String>,
    /// The full name of the state (not the 2 letter code) of the business address; the first letter should be capitalized
    #[serde(rename = "businessState", skip_serializing_if = "Option::is_none")]
    pub business_state: Option<String>,
    /// The ZIP code of the business address
    #[serde(rename = "businessZip", skip_serializing_if = "Option::is_none")]
    pub business_zip: Option<String>,
    /// Campaign Verify Authorization Token required for Political use case submissions starting February 17, 2026. This token is validated by Zipwhip and must be provided for all Political use case verifications after the deadline.
    #[serde(
        rename = "campaignVerifyAuthorizationToken",
        skip_serializing_if = "Option::is_none"
    )]
    pub campaign_verify_authorization_token: Option<String>,
    /// A URL, including the scheme, pointing to the corporate website
    #[serde(rename = "corporateWebsite", skip_serializing_if = "Option::is_none")]
    pub corporate_website: Option<String>,
    /// Doing Business As (DBA) name if different from legal name
    #[serde(rename = "doingBusinessAs", skip_serializing_if = "Option::is_none")]
    pub doing_business_as: Option<String>,
    /// Business entity classification. Must be one of the 5 valid enum values.
    #[serde(rename = "entityType", skip_serializing_if = "Option::is_none")]
    pub entity_type: Option<TollFreeVerificationEntityType>,
    /// The message returned when users text 'HELP'
    #[serde(
        rename = "helpMessageResponse",
        skip_serializing_if = "Option::is_none"
    )]
    pub help_message_response: Option<String>,
    /// ISV name
    #[serde(rename = "isvReseller", skip_serializing_if = "Option::is_none")]
    pub isv_reseller: Option<String>,
    /// Estimated monthly volume of messages from the given phone numbers
    #[serde(rename = "messageVolume", skip_serializing_if = "Option::is_none")]
    pub message_volume: Option<TfVerificationRequestMessageVolume>,
    /// Message sent to users confirming their opt-in to receive messages
    #[serde(
        rename = "optInConfirmationResponse",
        skip_serializing_if = "Option::is_none"
    )]
    pub opt_in_confirmation_response: Option<String>,
    /// Keywords used to collect and process consumer opt-ins
    #[serde(rename = "optInKeywords", skip_serializing_if = "Option::is_none")]
    pub opt_in_keywords: Option<String>,
    /// Human-readable description of how end users will opt into receiving messages from the given phone numbers
    #[serde(rename = "optInWorkflow", skip_serializing_if = "Option::is_none")]
    pub opt_in_workflow: Option<String>,
    /// Images showing the opt-in workflow
    #[serde(
        rename = "optInWorkflowImageURLs",
        skip_serializing_if = "Option::is_none"
    )]
    pub opt_in_workflow_image_ur_ls: Option<Vec<Url>>,
    /// The phone numbers to request the verification of
    #[serde(rename = "phoneNumbers", skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<TfPhoneNumber>>,
    /// URL pointing to the business's privacy policy. Plain string, no URL format validation.
    #[serde(rename = "privacyPolicyURL", skip_serializing_if = "Option::is_none")]
    pub privacy_policy_url: Option<String>,
    /// An example of a message that will be sent from the given phone numbers
    #[serde(
        rename = "productionMessageContent",
        skip_serializing_if = "Option::is_none"
    )]
    pub production_message_content: Option<String>,
    /// URL pointing to the business's terms and conditions. Plain string, no URL format validation.
    #[serde(
        rename = "termsAndConditionURL",
        skip_serializing_if = "Option::is_none"
    )]
    pub terms_and_condition_url: Option<String>,
    /// Machine-readable use-case for the phone numbers
    #[serde(rename = "useCase", skip_serializing_if = "Option::is_none")]
    pub use_case: Option<TfVerificationRequestUseCase>,
    /// Human-readable summary of the desired use-case
    #[serde(rename = "useCaseSummary", skip_serializing_if = "Option::is_none")]
    pub use_case_summary: Option<String>,
    /// URL that should receive webhooks relating to this verification request
    #[serde(rename = "webhookUrl", skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type TfVerificationRequestMessageVolume = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type TfVerificationRequestUseCase = serde_json::Value;

crate::open_enum! {
    /// Tollfree verification status
    pub enum TfVerificationStatus {
        /// `Verified`.
        Verified => "Verified",
        /// `Rejected`.
        Rejected => "Rejected",
        /// `Waiting For Vendor`.
        WaitingForVendor => "Waiting For Vendor",
        /// `Waiting For Customer`.
        WaitingForCustomer => "Waiting For Customer",
        /// `Waiting For Telnyx`.
        WaitingForTelnyx => "Waiting For Telnyx",
        /// `In Progress`.
        InProgress => "In Progress",
    }
}

crate::open_enum! {
    /// Business entity classification
    pub enum TollFreeVerificationEntityType {
        /// `SOLE_PROPRIETOR`.
        SoleProprietor => "SOLE_PROPRIETOR",
        /// `PRIVATE_PROFIT`.
        PrivateProfit => "PRIVATE_PROFIT",
        /// `PUBLIC_PROFIT`.
        PublicProfit => "PUBLIC_PROFIT",
        /// `NON_PROFIT`.
        NonProfit => "NON_PROFIT",
        /// `GOVERNMENT`.
        Government => "GOVERNMENT",
    }
}

/// Generated from the OpenAPI schema for `Url`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Url {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// A verification request as it comes out of the database
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VerificationRequestEgress {
    /// Undocumented by the spec.
    #[serde(
        rename = "additionalInformation",
        skip_serializing_if = "Option::is_none"
    )]
    pub additional_information: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "ageGatedContent", skip_serializing_if = "Option::is_none")]
    pub age_gated_content: Option<bool>,
    /// Undocumented by the spec.
    #[serde(rename = "businessAddr1", skip_serializing_if = "Option::is_none")]
    pub business_addr1: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "businessAddr2", skip_serializing_if = "Option::is_none")]
    pub business_addr2: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "businessCity", skip_serializing_if = "Option::is_none")]
    pub business_city: Option<String>,
    /// Undocumented by the spec.
    #[serde(
        rename = "businessContactEmail",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_contact_email: Option<String>,
    /// Undocumented by the spec.
    #[serde(
        rename = "businessContactFirstName",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_contact_first_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(
        rename = "businessContactLastName",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_contact_last_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(
        rename = "businessContactPhone",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_contact_phone: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "businessName", skip_serializing_if = "Option::is_none")]
    pub business_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(
        rename = "businessRegistrationCountry",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_registration_country: Option<String>,
    /// Undocumented by the spec.
    #[serde(
        rename = "businessRegistrationNumber",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_registration_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(
        rename = "businessRegistrationType",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_registration_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "businessState", skip_serializing_if = "Option::is_none")]
    pub business_state: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "businessZip", skip_serializing_if = "Option::is_none")]
    pub business_zip: Option<String>,
    /// Campaign Verify Authorization Token required for Political use case submissions starting February 17, 2026
    #[serde(
        rename = "campaignVerifyAuthorizationToken",
        skip_serializing_if = "Option::is_none"
    )]
    pub campaign_verify_authorization_token: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "corporateWebsite", skip_serializing_if = "Option::is_none")]
    pub corporate_website: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "doingBusinessAs", skip_serializing_if = "Option::is_none")]
    pub doing_business_as: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "entityType", skip_serializing_if = "Option::is_none")]
    pub entity_type: Option<VerificationRequestEgressEntityType>,
    /// Undocumented by the spec.
    #[serde(
        rename = "helpMessageResponse",
        skip_serializing_if = "Option::is_none"
    )]
    pub help_message_response: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "isvReseller", skip_serializing_if = "Option::is_none")]
    pub isv_reseller: Option<String>,
    /// One of the following exact values: 10; 100; 1,000; 10,000; 100,000; 250,000; 500,000; 750,000; 1,000,000; 5,000,000; 10,000,000+
    #[serde(rename = "messageVolume", skip_serializing_if = "Option::is_none")]
    pub message_volume: Option<VerificationRequestEgressMessageVolume>,
    /// Undocumented by the spec.
    #[serde(
        rename = "optInConfirmationResponse",
        skip_serializing_if = "Option::is_none"
    )]
    pub opt_in_confirmation_response: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "optInKeywords", skip_serializing_if = "Option::is_none")]
    pub opt_in_keywords: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "optInWorkflow", skip_serializing_if = "Option::is_none")]
    pub opt_in_workflow: Option<String>,
    /// Undocumented by the spec.
    #[serde(
        rename = "optInWorkflowImageURLs",
        skip_serializing_if = "Option::is_none"
    )]
    pub opt_in_workflow_image_ur_ls: Option<Vec<Url>>,
    /// Undocumented by the spec.
    #[serde(rename = "phoneNumbers", skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<TfPhoneNumber>>,
    /// Undocumented by the spec.
    #[serde(rename = "privacyPolicyURL", skip_serializing_if = "Option::is_none")]
    pub privacy_policy_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(
        rename = "productionMessageContent",
        skip_serializing_if = "Option::is_none"
    )]
    pub production_message_content: Option<String>,
    /// Undocumented by the spec.
    #[serde(
        rename = "termsAndConditionURL",
        skip_serializing_if = "Option::is_none"
    )]
    pub terms_and_condition_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "useCase", skip_serializing_if = "Option::is_none")]
    pub use_case: Option<VerificationRequestEgressUseCase>,
    /// Undocumented by the spec.
    #[serde(rename = "useCaseSummary", skip_serializing_if = "Option::is_none")]
    pub use_case_summary: Option<String>,
    /// Undocumented by the spec.
    #[serde(
        rename = "verificationRequestId",
        skip_serializing_if = "Option::is_none"
    )]
    pub verification_request_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "verificationStatus", skip_serializing_if = "Option::is_none")]
    pub verification_status: Option<VerificationRequestEgressVerificationStatus>,
    /// Undocumented by the spec.
    #[serde(rename = "webhookUrl", skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type VerificationRequestEgressEntityType = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type VerificationRequestEgressMessageVolume = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type VerificationRequestEgressUseCase = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type VerificationRequestEgressVerificationStatus = serde_json::Value;

/// A verification request and its status, suitable for returning to users
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VerificationRequestStatus {
    /// Undocumented by the spec.
    #[serde(
        rename = "additionalInformation",
        skip_serializing_if = "Option::is_none"
    )]
    pub additional_information: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "ageGatedContent", skip_serializing_if = "Option::is_none")]
    pub age_gated_content: Option<bool>,
    /// Undocumented by the spec.
    #[serde(rename = "businessAddr1", skip_serializing_if = "Option::is_none")]
    pub business_addr1: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "businessAddr2", skip_serializing_if = "Option::is_none")]
    pub business_addr2: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "businessCity", skip_serializing_if = "Option::is_none")]
    pub business_city: Option<String>,
    /// Undocumented by the spec.
    #[serde(
        rename = "businessContactEmail",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_contact_email: Option<String>,
    /// Undocumented by the spec.
    #[serde(
        rename = "businessContactFirstName",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_contact_first_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(
        rename = "businessContactLastName",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_contact_last_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(
        rename = "businessContactPhone",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_contact_phone: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "businessName", skip_serializing_if = "Option::is_none")]
    pub business_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(
        rename = "businessRegistrationCountry",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_registration_country: Option<String>,
    /// Undocumented by the spec.
    #[serde(
        rename = "businessRegistrationNumber",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_registration_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(
        rename = "businessRegistrationType",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_registration_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "businessState", skip_serializing_if = "Option::is_none")]
    pub business_state: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "businessZip", skip_serializing_if = "Option::is_none")]
    pub business_zip: Option<String>,
    /// Campaign Verify Authorization Token required for Political use case submissions starting February 17, 2026
    #[serde(
        rename = "campaignVerifyAuthorizationToken",
        skip_serializing_if = "Option::is_none"
    )]
    pub campaign_verify_authorization_token: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "corporateWebsite", skip_serializing_if = "Option::is_none")]
    pub corporate_website: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "createdAt", skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "doingBusinessAs", skip_serializing_if = "Option::is_none")]
    pub doing_business_as: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "entityType", skip_serializing_if = "Option::is_none")]
    pub entity_type: Option<VerificationRequestStatusEntityType>,
    /// Undocumented by the spec.
    #[serde(
        rename = "helpMessageResponse",
        skip_serializing_if = "Option::is_none"
    )]
    pub help_message_response: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "isvReseller", skip_serializing_if = "Option::is_none")]
    pub isv_reseller: Option<String>,
    /// One of the following exact values: 10; 100; 1,000; 10,000; 100,000; 250,000; 500,000; 750,000; 1,000,000; 5,000,000; 10,000,000+
    #[serde(rename = "messageVolume", skip_serializing_if = "Option::is_none")]
    pub message_volume: Option<VerificationRequestStatusMessageVolume>,
    /// Undocumented by the spec.
    #[serde(
        rename = "optInConfirmationResponse",
        skip_serializing_if = "Option::is_none"
    )]
    pub opt_in_confirmation_response: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "optInKeywords", skip_serializing_if = "Option::is_none")]
    pub opt_in_keywords: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "optInWorkflow", skip_serializing_if = "Option::is_none")]
    pub opt_in_workflow: Option<String>,
    /// Undocumented by the spec.
    #[serde(
        rename = "optInWorkflowImageURLs",
        skip_serializing_if = "Option::is_none"
    )]
    pub opt_in_workflow_image_ur_ls: Option<Vec<Url>>,
    /// Undocumented by the spec.
    #[serde(rename = "phoneNumbers", skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<TfPhoneNumber>>,
    /// Undocumented by the spec.
    #[serde(rename = "privacyPolicyURL", skip_serializing_if = "Option::is_none")]
    pub privacy_policy_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(
        rename = "productionMessageContent",
        skip_serializing_if = "Option::is_none"
    )]
    pub production_message_content: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Undocumented by the spec.
    #[serde(
        rename = "termsAndConditionURL",
        skip_serializing_if = "Option::is_none"
    )]
    pub terms_and_condition_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "updatedAt", skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "useCase", skip_serializing_if = "Option::is_none")]
    pub use_case: Option<VerificationRequestStatusUseCase>,
    /// Undocumented by the spec.
    #[serde(rename = "useCaseSummary", skip_serializing_if = "Option::is_none")]
    pub use_case_summary: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "verificationStatus", skip_serializing_if = "Option::is_none")]
    pub verification_status: Option<VerificationRequestStatusVerificationStatus>,
    /// Undocumented by the spec.
    #[serde(rename = "webhookUrl", skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type VerificationRequestStatusEntityType = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type VerificationRequestStatusMessageVolume = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type VerificationRequestStatusUseCase = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type VerificationRequestStatusVerificationStatus = serde_json::Value;

/// A single entry in the verification request status history
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VerificationStatusHistoryEntry {
    /// An explanation of why this request has its current status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The timestamp at which this status change occurred
    #[serde(rename = "updatedAt", skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// The verification status at this point in time
    #[serde(rename = "verificationStatus", skip_serializing_if = "Option::is_none")]
    pub verification_status: Option<VerificationStatusHistoryEntryVerificationStatus>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type VerificationStatusHistoryEntryVerificationStatus = serde_json::Value;
