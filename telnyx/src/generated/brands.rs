//! `Brands` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Brands` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct BrandsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> BrandsApi<'a> {
    /// Get Brand Feedback By Id
    ///
    /// `GET /10dlc/brand/feedback/{brandId}`
    pub fn get_brand_feedback_by_id(&self, brand_id: &str) -> crate::ApiRequest<'a, BrandFeedback> {
        self.client.op_body(
            http::Method::GET,
            format!("/10dlc/brand/feedback/{}", crate::transport::pct(brand_id)),
        )
    }

    /// Get Brand SMS OTP Status
    ///
    /// `GET /10dlc/brand/smsOtp/{referenceId}`
    pub fn get_brand_sms_otp_status(
        &self,
        reference_id: &str,
        params: GetBrandSmsOtpStatusParams,
    ) -> crate::ApiRequest<'a, BrandSmsOtpStatus> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/10dlc/brand/smsOtp/{}",
                    crate::transport::pct(reference_id)
                ),
            )
            .query(&params)
    }

    /// Resend brand 2FA email
    ///
    /// `POST /10dlc/brand/{brandId}/2faEmail`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn resend_brand2fa_email(&self, brand_id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::POST,
            format!("/10dlc/brand/{}/2faEmail", crate::transport::pct(brand_id)),
        )
    }

    /// List External Vettings
    ///
    /// `GET /10dlc/brand/{brandId}/externalVetting`
    pub fn list_external_vettings(
        &self,
        brand_id: &str,
    ) -> crate::ApiRequest<'a, ExternalVettingList> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/10dlc/brand/{}/externalVetting",
                crate::transport::pct(brand_id)
            ),
        )
    }

    /// Order Brand External Vetting
    ///
    /// `POST /10dlc/brand/{brandId}/externalVetting`
    pub fn post_order_external_vetting(
        &self,
        brand_id: &str,
        body: OrderExternalVetting,
    ) -> crate::ApiRequest<'a, ExternalVetting> {
        self.client
            .op_body(
                http::Method::POST,
                format!(
                    "/10dlc/brand/{}/externalVetting",
                    crate::transport::pct(brand_id)
                ),
            )
            .json(&body)
    }

    /// Import External Vetting Record
    ///
    /// `PUT /10dlc/brand/{brandId}/externalVetting`
    pub fn put_external_vetting_record(
        &self,
        brand_id: &str,
        body: ImportExternalVetting,
    ) -> crate::ApiRequest<'a, ExternalVetting> {
        self.client
            .op_body(
                http::Method::PUT,
                format!(
                    "/10dlc/brand/{}/externalVetting",
                    crate::transport::pct(brand_id)
                ),
            )
            .json(&body)
    }

    /// Revet Brand
    ///
    /// `PUT /10dlc/brand/{brandId}/revet`
    pub fn revet_brand(&self, brand_id: &str) -> crate::ApiRequest<'a, TelnyxBrand> {
        self.client.op_body(
            http::Method::PUT,
            format!("/10dlc/brand/{}/revet", crate::transport::pct(brand_id)),
        )
    }

    /// Get Brand SMS OTP Status by Brand ID
    ///
    /// `GET /10dlc/brand/{brandId}/smsOtp`
    pub fn get_brand_sms_otp_status_by_brand_id(
        &self,
        brand_id: &str,
    ) -> crate::ApiRequest<'a, BrandSmsOtpStatus> {
        self.client.op_body(
            http::Method::GET,
            format!("/10dlc/brand/{}/smsOtp", crate::transport::pct(brand_id)),
        )
    }

    /// Trigger Brand SMS OTP
    ///
    /// `POST /10dlc/brand/{brandId}/smsOtp`
    pub fn trigger_brand_sms_otp(
        &self,
        brand_id: &str,
        body: TriggerBrandSmsOtpRequest,
    ) -> crate::ApiRequest<'a, TriggerBrandSmsOtpResponse> {
        self.client
            .op_body(
                http::Method::POST,
                format!("/10dlc/brand/{}/smsOtp", crate::transport::pct(brand_id)),
            )
            .json(&body)
    }

    /// Verify Brand SMS OTP
    ///
    /// `PUT /10dlc/brand/{brandId}/smsOtp`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn verify_brand_sms_otp(
        &self,
        brand_id: &str,
        body: VerifyBrandSmsOtpRequest,
    ) -> crate::ApiRequest<'a, ()> {
        self.client
            .op_empty(
                http::Method::PUT,
                format!("/10dlc/brand/{}/smsOtp", crate::transport::pct(brand_id)),
            )
            .json(&body)
    }
}

crate::open_enum! {
    /// An enumeration.
    pub enum AltBusinessIdType {
        /// `NONE`.
        None => "NONE",
        /// `DUNS`.
        Duns => "DUNS",
        /// `GIIN`.
        Giin => "GIIN",
        /// `LEI`.
        Lei => "LEI",
    }
}

/// Generated from the OpenAPI schema for `BrandFeedback`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BrandFeedback {
    /// ID of the brand being queried about
    #[serde(rename = "brandId", skip_serializing_if = "Option::is_none")]
    pub brand_id: Option<String>,
    /// A list of reasons why brand creation/revetting didn't go as planned
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<Vec<BrandFeedbackCategory>>,
}

/// Generated from the OpenAPI schema for `BrandFeedbackCategory`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BrandFeedbackCategory {
    /// Long-form description of the feedback with additional information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Human-readable version of the `id` field
    #[serde(rename = "displayName", skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// List of relevant fields in the originally-submitted brand json
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<String>>,
    /// One of `TAX_ID`, `STOCK_SYMBOL`, `GOVERNMENT_ENTITY`, `NONPROFIT`, and `OTHERS`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

crate::open_enum! {
    /// The verification status of an active brand
    pub enum BrandIdentityStatus {
        /// `VERIFIED`.
        Verified => "VERIFIED",
        /// `UNVERIFIED`.
        Unverified => "UNVERIFIED",
        /// `SELF_DECLARED`.
        SelfDeclared => "SELF_DECLARED",
        /// `VETTED_VERIFIED`.
        VettedVerified => "VETTED_VERIFIED",
    }
}

/// Generated from the OpenAPI schema for `BrandOptionalAttributes`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BrandOptionalAttributes {
    /// The tax exempt status of the brand
    #[serde(rename = "taxExemptStatus", skip_serializing_if = "Option::is_none")]
    pub tax_exempt_status: Option<String>,
}

/// Status information for an SMS OTP sent during Sole Proprietor brand verification
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BrandSmsOtpStatus {
    /// The Brand ID associated with this OTP request
    #[serde(rename = "brandId", skip_serializing_if = "Option::is_none")]
    pub brand_id: Option<String>,
    /// The current delivery status of the OTP SMS message. Common values include: `DELIVERED_HANDSET`, `PENDING`, `FAILED`, `EXPIRED`
    #[serde(rename = "deliveryStatus", skip_serializing_if = "Option::is_none")]
    pub delivery_status: Option<String>,
    /// The timestamp when the delivery status was last updated
    #[serde(rename = "deliveryStatusDate", skip_serializing_if = "Option::is_none")]
    pub delivery_status_date: Option<String>,
    /// Additional details about the delivery status
    #[serde(
        rename = "deliveryStatusDetails",
        skip_serializing_if = "Option::is_none"
    )]
    pub delivery_status_details: Option<String>,
    /// The mobile phone number where the OTP was sent, in E.164 format
    #[serde(rename = "mobilePhone", skip_serializing_if = "Option::is_none")]
    pub mobile_phone: Option<String>,
    /// The reference ID for this OTP request, used for status queries
    #[serde(rename = "referenceId", skip_serializing_if = "Option::is_none")]
    pub reference_id: Option<String>,
    /// The timestamp when the OTP request was initiated
    #[serde(rename = "requestDate", skip_serializing_if = "Option::is_none")]
    pub request_date: Option<String>,
    /// The timestamp when the OTP was successfully verified (if applicable)
    #[serde(rename = "verifyDate", skip_serializing_if = "Option::is_none")]
    pub verify_date: Option<String>,
}

/// Generated from the OpenAPI schema for `ExternalVetting`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ExternalVetting {
    /// Vetting submission date. This is the date when the vetting request is generated in ISO 8601 format.
    #[serde(rename = "createDate", skip_serializing_if = "Option::is_none")]
    pub create_date: Option<String>,
    /// External vetting provider ID for the brand.
    #[serde(rename = "evpId", skip_serializing_if = "Option::is_none")]
    pub evp_id: Option<String>,
    /// Vetting effective date. This is the date when vetting was completed, or the starting effective date in ISO 8601 format. If this date is missing, then the vetting was not complete or not valid.
    #[serde(rename = "vettedDate", skip_serializing_if = "Option::is_none")]
    pub vetted_date: Option<String>,
    /// Identifies the vetting classification.
    #[serde(rename = "vettingClass", skip_serializing_if = "Option::is_none")]
    pub vetting_class: Option<String>,
    /// Unique ID that identifies a vetting transaction performed by a vetting provider. This ID is provided by the vetting provider at time of vetting.
    #[serde(rename = "vettingId", skip_serializing_if = "Option::is_none")]
    pub vetting_id: Option<String>,
    /// Vetting score ranging from 0-100.
    #[serde(rename = "vettingScore", skip_serializing_if = "Option::is_none")]
    pub vetting_score: Option<i64>,
    /// Required by some providers for vetting record confirmation.
    #[serde(rename = "vettingToken", skip_serializing_if = "Option::is_none")]
    pub vetting_token: Option<String>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type ExternalVettingList = serde_json::Value;

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetBrandSmsOtpStatusParams {
    /// Filter by Brand ID for easier lookup in portal applications
    #[serde(rename = "brandId", skip_serializing_if = "Option::is_none")]
    pub brand_id: Option<String>,
}

/// Generated from the OpenAPI schema for `ImportExternalVetting`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ImportExternalVetting {
    /// External vetting provider ID for the brand.
    #[serde(rename = "evpId", skip_serializing_if = "Option::is_none")]
    pub evp_id: Option<String>,
    /// Unique ID that identifies a vetting transaction performed by a vetting provider. This ID is provided by the vetting provider at time of vetting.
    #[serde(rename = "vettingId", skip_serializing_if = "Option::is_none")]
    pub vetting_id: Option<String>,
    /// Required by some providers for vetting record confirmation.
    #[serde(rename = "vettingToken", skip_serializing_if = "Option::is_none")]
    pub vetting_token: Option<String>,
}

/// Generated from the OpenAPI schema for `OrderExternalVetting`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OrderExternalVetting {
    /// External vetting provider ID for the brand.
    #[serde(rename = "evpId", skip_serializing_if = "Option::is_none")]
    pub evp_id: Option<String>,
    /// Identifies the vetting classification.
    #[serde(rename = "vettingClass", skip_serializing_if = "Option::is_none")]
    pub vetting_class: Option<String>,
}

/// Telnyx-specific extensions to The Campaign Registry's `Brand` type
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TelnyxBrand {
    /// Alternate business identifier such as DUNS, LEI, or GIIN
    #[serde(rename = "altBusinessId", skip_serializing_if = "Option::is_none")]
    pub alt_business_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "altBusinessIdType", skip_serializing_if = "Option::is_none")]
    pub alt_business_id_type: Option<AltBusinessIdType>,
    /// Unique identifier assigned to the brand.
    #[serde(rename = "brandId", skip_serializing_if = "Option::is_none")]
    pub brand_id: Option<String>,
    /// Brand relationship to the CSP
    #[serde(rename = "brandRelationship", skip_serializing_if = "Option::is_none")]
    pub brand_relationship: Option<TelnyxBrandBrandRelationship>,
    /// Business contact email. Required if `entityType` is `PUBLIC_PROFIT`.
    #[serde(
        rename = "businessContactEmail",
        skip_serializing_if = "Option::is_none"
    )]
    pub business_contact_email: Option<String>,
    /// City name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// (Required for Non-profit/private/public) Legal company name.
    #[serde(rename = "companyName", skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// ISO2 2 characters country code. Example: US - United States
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Date and time that the brand was created at.
    #[serde(rename = "createdAt", skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Unique identifier assigned to the csp by the registry.
    #[serde(rename = "cspId", skip_serializing_if = "Option::is_none")]
    pub csp_id: Option<String>,
    /// Display or marketing name of the brand.
    #[serde(rename = "displayName", skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// (Required for Non-profit) Government assigned corporate tax ID. EIN is 9-digits in U.S.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ein: Option<String>,
    /// Valid email address of brand support contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Entity type behind the brand. This is the form of business establishment.
    #[serde(rename = "entityType", skip_serializing_if = "Option::is_none")]
    pub entity_type: Option<TelnyxBrandEntityType>,
    /// Failure reasons for brand
    #[serde(rename = "failureReasons", skip_serializing_if = "Option::is_none")]
    pub failure_reasons: Option<String>,
    /// First name of business contact.
    #[serde(rename = "firstName", skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "identityStatus", skip_serializing_if = "Option::is_none")]
    pub identity_status: Option<BrandIdentityStatus>,
    /// IP address of the browser requesting to create brand identity.
    #[serde(rename = "ipAddress", skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    /// Indicates whether this brand is known to be a reseller
    #[serde(rename = "isReseller", skip_serializing_if = "Option::is_none")]
    pub is_reseller: Option<bool>,
    /// Last name of business contact.
    #[serde(rename = "lastName", skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Valid mobile phone number in e.164 international format.
    #[serde(rename = "mobilePhone", skip_serializing_if = "Option::is_none")]
    pub mobile_phone: Option<String>,
    /// Mock brand for testing purposes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mock: Option<bool>,
    /// Undocumented by the spec.
    #[serde(rename = "optionalAttributes", skip_serializing_if = "Option::is_none")]
    pub optional_attributes: Option<BrandOptionalAttributes>,
    /// Valid phone number in e.164 international format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Postal codes. Use 5 digit zipcode for United States
    #[serde(rename = "postalCode", skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /// Unique identifier Telnyx assigned to the brand - the brandId
    #[serde(rename = "referenceId", skip_serializing_if = "Option::is_none")]
    pub reference_id: Option<String>,
    /// State. Must be 2 letters code for United States.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Status of the brand
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<TelnyxBrandStatus>,
    /// (Required for public company) stock exchange.
    #[serde(rename = "stockExchange", skip_serializing_if = "Option::is_none")]
    pub stock_exchange: Option<TelnyxBrandStockExchange>,
    /// (Required for public company) stock symbol.
    #[serde(rename = "stockSymbol", skip_serializing_if = "Option::is_none")]
    pub stock_symbol: Option<String>,
    /// Street number and name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    /// Unique identifier assigned to the brand by the registry.
    #[serde(rename = "tcrBrandId", skip_serializing_if = "Option::is_none")]
    pub tcr_brand_id: Option<String>,
    /// Universal EIN of Brand, Read Only.
    #[serde(rename = "universalEin", skip_serializing_if = "Option::is_none")]
    pub universal_ein: Option<String>,
    /// Date and time that the brand was last updated at.
    #[serde(rename = "updatedAt", skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Vertical or industry segment of the brand.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vertical: Option<String>,
    /// Failover webhook to which brand status updates are sent.
    #[serde(rename = "webhookFailoverURL", skip_serializing_if = "Option::is_none")]
    pub webhook_failover_url: Option<String>,
    /// Webhook to which brand status updates are sent.
    #[serde(rename = "webhookURL", skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    /// Brand website URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type TelnyxBrandBrandRelationship = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type TelnyxBrandEntityType = serde_json::Value;

crate::open_enum! {
    /// Status of the brand
    pub enum TelnyxBrandStatus {
        /// `OK`.
        Ok => "OK",
        /// `REGISTRATION_PENDING`.
        RegistrationPending => "REGISTRATION_PENDING",
        /// `REGISTRATION_FAILED`.
        RegistrationFailed => "REGISTRATION_FAILED",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type TelnyxBrandStockExchange = serde_json::Value;

/// Request body for triggering a Brand SMS OTP
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TriggerBrandSmsOtpRequest {
    /// SMS message template to send the OTP. Must include `@OTP_PIN@` placeholder which will be replaced with the actual PIN
    #[serde(rename = "pinSms", skip_serializing_if = "Option::is_none")]
    pub pin_sms: Option<String>,
    /// SMS message to send upon successful OTP verification
    #[serde(rename = "successSms", skip_serializing_if = "Option::is_none")]
    pub success_sms: Option<String>,
}

/// Response after successfully triggering a Brand SMS OTP
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TriggerBrandSmsOtpResponse {
    /// The Brand ID for which the OTP was triggered
    #[serde(rename = "brandId", skip_serializing_if = "Option::is_none")]
    pub brand_id: Option<String>,
    /// The reference ID that can be used to check OTP status
    #[serde(rename = "referenceId", skip_serializing_if = "Option::is_none")]
    pub reference_id: Option<String>,
}

/// Request body for verifying a Brand SMS OTP
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VerifyBrandSmsOtpRequest {
    /// The OTP PIN received via SMS
    #[serde(rename = "otpPin", skip_serializing_if = "Option::is_none")]
    pub otp_pin: Option<String>,
}
