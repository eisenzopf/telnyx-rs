//! `Whatsapp Phone Numbers` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Whatsapp Phone Numbers` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct WhatsappPhoneNumbersApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> WhatsappPhoneNumbersApi<'a> {
    /// Initialize Whatsapp phone number verification
    ///
    /// `POST /v2/whatsapp/business_accounts/{id}/phone_numbers`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn initialize_whatsapp_verification(
        &self,
        id: &str,
        body: WhatsappPhoneNumberVerificationRequest,
    ) -> crate::ApiRequest<'a, ()> {
        self.client
            .op_empty(
                http::Method::POST,
                format!(
                    "/v2/whatsapp/business_accounts/{}/phone_numbers",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }

    /// List Whatsapp phone numbers
    ///
    /// `GET /v2/whatsapp/phone_numbers`
    pub fn list_phone_numbers(
        &self,
        params: ListPhoneNumbersParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<WhatsappPhoneResponse>> {
        self.client
            .op_body(http::Method::GET, "/v2/whatsapp/phone_numbers")
            .query(&params)
    }

    /// Delete a Whatsapp phone number
    ///
    /// `DELETE /v2/whatsapp/phone_numbers/{phone_number}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_whatsapp_phone_number(&self, phone_number: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/v2/whatsapp/phone_numbers/{}",
                crate::transport::pct(phone_number)
            ),
        )
    }

    /// Get calling settings for a phone number
    ///
    /// `GET /v2/whatsapp/phone_numbers/{phone_number}/calling_settings`
    pub fn get_whatsapp_calling_settings(
        &self,
        phone_number: &str,
    ) -> crate::ApiRequest<'a, WhatsappCallingSettingsData> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/v2/whatsapp/phone_numbers/{}/calling_settings",
                crate::transport::pct(phone_number)
            ),
        )
    }

    /// Enable or disable Whatsapp calling for a phone number
    ///
    /// `PATCH /v2/whatsapp/phone_numbers/{phone_number}/calling_settings`
    pub fn patch_whatsapp_calling_settings(
        &self,
        phone_number: &str,
        body: WhatsappPatchCallingSettingsRequest,
    ) -> crate::ApiRequest<'a, WhatsappCallingSettingsData> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!(
                    "/v2/whatsapp/phone_numbers/{}/calling_settings",
                    crate::transport::pct(phone_number)
                ),
            )
            .json(&body)
    }

    /// Get conversation window status for a phone number
    ///
    /// `GET /v2/whatsapp/phone_numbers/{phone_number}/conversation_window`
    pub fn get_whatsapp_conversation_window(
        &self,
        phone_number: &str,
        params: GetWhatsappConversationWindowParams,
    ) -> crate::ApiRequest<'a, WhatsappConversationWindowData> {
        self.client
            .op_data(
                http::Method::GET,
                format!(
                    "/v2/whatsapp/phone_numbers/{}/conversation_window",
                    crate::transport::pct(phone_number)
                ),
            )
            .query(&params)
    }

    /// Get phone number business profile
    ///
    /// `GET /v2/whatsapp/phone_numbers/{phone_number}/profile`
    pub fn get_whatsapp_profile(
        &self,
        phone_number: &str,
    ) -> crate::ApiRequest<'a, WhatsappProfileData> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/v2/whatsapp/phone_numbers/{}/profile",
                crate::transport::pct(phone_number)
            ),
        )
    }

    /// Update phone number business profile
    ///
    /// `PATCH /v2/whatsapp/phone_numbers/{phone_number}/profile`
    pub fn patch_whatsapp_profile(
        &self,
        phone_number: &str,
        body: WhatsappUpdateProfileRequest,
    ) -> crate::ApiRequest<'a, WhatsappProfileData> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!(
                    "/v2/whatsapp/phone_numbers/{}/profile",
                    crate::transport::pct(phone_number)
                ),
            )
            .json(&body)
    }

    /// Get Whatsapp profile photo
    ///
    /// `GET /v2/whatsapp/phone_numbers/{phone_number}/profile/photo`
    pub fn get_whatsapp_profile_photo(
        &self,
        phone_number: &str,
    ) -> crate::ApiRequest<'a, WhatsappProfilePhotoData> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/v2/whatsapp/phone_numbers/{}/profile/photo",
                crate::transport::pct(phone_number)
            ),
        )
    }

    /// Upload Whatsapp profile photo
    ///
    /// `POST /v2/whatsapp/phone_numbers/{phone_number}/profile/photo`
    pub fn post_whatsapp_profile_photo(
        &self,
        phone_number: &str,
    ) -> crate::ApiRequest<'a, WhatsappProfileData> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/v2/whatsapp/phone_numbers/{}/profile/photo",
                crate::transport::pct(phone_number)
            ),
        )
    }

    /// Delete Whatsapp profile photo
    ///
    /// `DELETE /v2/whatsapp/phone_numbers/{phone_number}/profile/photo`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_whatsapp_profile_photo(&self, phone_number: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/v2/whatsapp/phone_numbers/{}/profile/photo",
                crate::transport::pct(phone_number)
            ),
        )
    }

    /// Resend verification code
    ///
    /// `POST /v2/whatsapp/phone_numbers/{phone_number}/resend_verification`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn resend_whatsapp_verification(
        &self,
        phone_number: &str,
        body: WhatsappResendVerificationRequest,
    ) -> crate::ApiRequest<'a, ()> {
        self.client
            .op_empty(
                http::Method::POST,
                format!(
                    "/v2/whatsapp/phone_numbers/{}/resend_verification",
                    crate::transport::pct(phone_number)
                ),
            )
            .json(&body)
    }

    /// Submit verification code for a phone number
    ///
    /// `POST /v2/whatsapp/phone_numbers/{phone_number}/verify`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn verify_whatsapp_phone_number(
        &self,
        phone_number: &str,
        body: WhatsappVerifyCodeRequest,
    ) -> crate::ApiRequest<'a, ()> {
        self.client
            .op_empty(
                http::Method::POST,
                format!(
                    "/v2/whatsapp/phone_numbers/{}/verify",
                    crate::transport::pct(phone_number)
                ),
            )
            .json(&body)
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetWhatsappConversationWindowParams {
    /// Destination phone number in E.164 format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination_number: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPhoneNumbersParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListPhoneNumbersParamsPage>,
}

/// Generated from the OpenAPI schema for `ListPhoneNumbersParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPhoneNumbersParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `WhatsappCallingSettingsData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappCallingSettingsData {
    /// True if calling is enabled on the phone
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Phone number in E164 format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappConversationWindowData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappConversationWindowData {
    /// Timestamp of the last inbound message that opened the window
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_user_message_at: Option<String>,
    /// Whether the 24-hour conversation window is currently open
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_active: Option<bool>,
    /// When the window closes. Null if no active window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_expires_at: Option<String>,
    /// Window type. Currently always 24h when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_type: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappPatchCallingSettingsRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappPatchCallingSettingsRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

/// Generated from the OpenAPI schema for `WhatsappPhoneNumberVerificationRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappPhoneNumberVerificationRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verification_method: Option<WhatsappPhoneNumberVerificationRequestVerificationMethod>,
}

crate::open_enum! {
    /// Values of `WhatsappPhoneNumberVerificationRequestVerificationMethod` (open enum).
    pub enum WhatsappPhoneNumberVerificationRequestVerificationMethod {
        /// `sms`.
        Sms => "sms",
        /// `voice`.
        Voice => "voice",
    }
}

/// Generated from the OpenAPI schema for `WhatsappPhoneResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappPhoneResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calling_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Phone number in E164 format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Whatsapp phone number ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_id: Option<String>,
    /// Whatsapp quality rating
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality_rating: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// User ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// WABA ID of Whatsapp business account
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waba_id: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappProfileData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappProfileData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Whatsapp phone number ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_photo_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappProfilePhotoData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappProfilePhotoData {
    /// Meta phone number ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_id: Option<String>,
    /// URL of the business profile photo (served by Meta's CDN). May be empty if no photo is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_photo_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappResendVerificationRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappResendVerificationRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verification_method: Option<WhatsappResendVerificationRequestVerificationMethod>,
}

crate::open_enum! {
    /// Values of `WhatsappResendVerificationRequestVerificationMethod` (open enum).
    pub enum WhatsappResendVerificationRequestVerificationMethod {
        /// `sms`.
        Sms => "sms",
        /// `voice`.
        Voice => "voice",
    }
}

/// Generated from the OpenAPI schema for `WhatsappUpdateProfileRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappUpdateProfileRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Messaging profile ID for inbound messages
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappVerifyCodeRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappVerifyCodeRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}
