//! `Verified Numbers` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Verified Numbers` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct VerifiedNumbersApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> VerifiedNumbersApi<'a> {
    /// List all Verified Numbers
    ///
    /// `GET /verified_numbers`
    pub fn list_verified_numbers(
        &self,
        params: ListVerifiedNumbersParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<VerifiedNumberResponse>> {
        self.client
            .op_body(http::Method::GET, "/verified_numbers")
            .query(&params)
    }

    /// Request phone number verification
    ///
    /// `POST /verified_numbers`
    pub fn create_verified_number(
        &self,
        body: CreateVerifiedNumberBody,
    ) -> crate::ApiRequest<'a, CreateVerifiedNumberResponse> {
        self.client
            .op_body(http::Method::POST, "/verified_numbers")
            .json(&body)
    }

    /// Retrieve a verified number
    ///
    /// `GET /verified_numbers/{phone_number}`
    pub fn get_verified_number(
        &self,
        phone_number: &str,
    ) -> crate::ApiRequest<'a, VerifiedNumberResponse> {
        self.client.op_data(
            http::Method::GET,
            format!("/verified_numbers/{}", crate::transport::pct(phone_number)),
        )
    }

    /// Delete a verified number
    ///
    /// `DELETE /verified_numbers/{phone_number}`
    pub fn delete_verified_number(
        &self,
        phone_number: &str,
    ) -> crate::ApiRequest<'a, VerifiedNumberResponse> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/verified_numbers/{}", crate::transport::pct(phone_number)),
        )
    }

    /// Submit verification code
    ///
    /// `POST /verified_numbers/{phone_number}/actions/verify`
    pub fn verify_verification_code(
        &self,
        phone_number: &str,
        body: VerifyVerificationCodeBody,
    ) -> crate::ApiRequest<'a, VerifiedNumberResponse> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/verified_numbers/{}/actions/verify",
                    crate::transport::pct(phone_number)
                ),
            )
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `CreateVerifiedNumberBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateVerifiedNumberBody {
    /// Optional DTMF extension sequence to dial after the call is answered. This parameter enables verification of phone numbers behind IVR systems that require extension dialing. Valid characters: digits 0-9, letters A-D, symbols * and #. Pauses: w = 0.5 second pause, W = 1 second pause. Maximum length: 5…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extension: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Verification method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verification_method: Option<CreateVerifiedNumberBodyVerificationMethod>,
}

crate::open_enum! {
    /// Verification method.
    pub enum CreateVerifiedNumberBodyVerificationMethod {
        /// `sms`.
        Sms => "sms",
        /// `call`.
        Call => "call",
    }
}

/// Generated from the OpenAPI schema for `CreateVerifiedNumberResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateVerifiedNumberResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verification_method: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListVerifiedNumbersParams {
    /// Consolidated page parameter (deepObject style). Use page\[size\] and page\[number\] in the query string. Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListVerifiedNumbersParamsPage>,
}

/// Generated from the OpenAPI schema for `ListVerifiedNumbersParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListVerifiedNumbersParamsPage {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

crate::open_enum! {
    /// The possible verified numbers record types.
    pub enum VerifiedNumberRecordType {
        /// `verified_number`.
        VerifiedNumber => "verified_number",
    }
}

/// Generated from the OpenAPI schema for `VerifiedNumberResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VerifiedNumberResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<VerifiedNumberRecordType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verified_at: Option<String>,
}

/// Generated from the OpenAPI schema for `VerifyVerificationCodeBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VerifyVerificationCodeBody {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verification_code: Option<String>,
}
