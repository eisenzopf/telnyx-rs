//! `Whatsapp Business Accounts` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Whatsapp Business Accounts` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct WhatsappBusinessAccountsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> WhatsappBusinessAccountsApi<'a> {
    /// List Whatsapp Business Accounts
    ///
    /// `GET /v2/whatsapp/business_accounts`
    pub fn list_wabas(
        &self,
        params: ListWabasParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<WabaResponse>> {
        self.client
            .op_body(http::Method::GET, "/v2/whatsapp/business_accounts")
            .query(&params)
    }

    /// Get a single Whatsapp Business Account
    ///
    /// `GET /v2/whatsapp/business_accounts/{id}`
    pub fn get_single_waba(&self, id: &str) -> crate::ApiRequest<'a, WabaResponse> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/v2/whatsapp/business_accounts/{}",
                crate::transport::pct(id)
            ),
        )
    }

    /// Delete a Whatsapp Business Account
    ///
    /// `DELETE /v2/whatsapp/business_accounts/{id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_waba(&self, id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/v2/whatsapp/business_accounts/{}",
                crate::transport::pct(id)
            ),
        )
    }

    /// List phone numbers for a WABA
    ///
    /// `GET /v2/whatsapp/business_accounts/{id}/phone_numbers`
    pub fn list_waba_phones(
        &self,
        id: &str,
        params: ListWabaPhonesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<WhatsappPhoneResponse>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/v2/whatsapp/business_accounts/{}/phone_numbers",
                    crate::transport::pct(id)
                ),
            )
            .query(&params)
    }

    /// Get WABA settings
    ///
    /// `GET /v2/whatsapp/business_accounts/{id}/settings`
    pub fn get_waba_settings(&self, id: &str) -> crate::ApiRequest<'a, WabaSettings> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/v2/whatsapp/business_accounts/{}/settings",
                crate::transport::pct(id)
            ),
        )
    }

    /// Update WABA settings
    ///
    /// `PATCH /v2/whatsapp/business_accounts/{id}/settings`
    pub fn patch_waba_settings(
        &self,
        id: &str,
        body: PatchWabaSettingsRequest,
    ) -> crate::ApiRequest<'a, WabaSettings> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!(
                    "/v2/whatsapp/business_accounts/{}/settings",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }

    /// Fetch Whatsapp user data
    ///
    /// `GET /v2/whatsapp/user_data`
    pub fn get_whatsapp_user_data(&self) -> crate::ApiRequest<'a, WhatsappUserData> {
        self.client
            .op_data(http::Method::GET, "/v2/whatsapp/user_data")
    }

    /// Update Whatsapp user data
    ///
    /// `PATCH /v2/whatsapp/user_data`
    pub fn patch_whatsapp_user_data(
        &self,
        body: PatchWhatsappUserDataRequest,
    ) -> crate::ApiRequest<'a, WhatsappUserData> {
        self.client
            .op_data(http::Method::PATCH, "/v2/whatsapp/user_data")
            .json(&body)
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListWabaPhonesParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListWabaPhonesParamsPage>,
}

/// Generated from the OpenAPI schema for `ListWabaPhonesParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListWabaPhonesParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListWabasParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListWabasParamsPage>,
}

/// Generated from the OpenAPI schema for `ListWabasParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListWabasParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `PatchWabaSettingsRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PatchWabaSettingsRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// IANA timezone identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// Enable/disable receiving Whatsapp events
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_events: Option<Vec<String>>,
    /// Failover URL to send Whatsapp events
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_failover_url: Option<String>,
    /// URL to send Whatsapp events
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// Generated from the OpenAPI schema for `PatchWhatsappUserDataRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PatchWhatsappUserDataRequest {
    /// Failover URL to send Whatsapp signup events
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_failover_url: Option<String>,
    /// URL to send Whatsapp signup events
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// Generated from the OpenAPI schema for `WabaResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WabaResponse {
    /// Account review status of Whatsapp business account
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_review_status: Option<String>,
    /// Business verification status of Whatsapp business account
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_verification_status: Option<String>,
    /// Country associated with Whatsapp business account
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Internal ID of Whatsapp business account
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Name of Whatsapp business account
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Count of phone numbers associated with Whatsapp business account
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers_count: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Status of Whatsapp business account
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// WABA ID of Whatsapp business account
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waba_id: Option<String>,
}

/// Generated from the OpenAPI schema for `WabaSettings`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WabaSettings {
    /// Internal ID of Whatsapp business account
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Enable/disable receiving Whatsapp events
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_events: Option<Vec<String>>,
    /// Failover URL to receive Whatsapp events
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_failover_url: Option<String>,
    /// URL to receive Whatsapp events
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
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

/// Generated from the OpenAPI schema for `WhatsappUserData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappUserData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Failover URL to receive Whatsapp signup events
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_failover_url: Option<String>,
    /// URL to receive Whatsapp signup events
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}
