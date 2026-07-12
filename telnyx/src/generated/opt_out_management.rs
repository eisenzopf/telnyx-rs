//! `Opt-Out Management` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Opt-Out Management` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct OptOutManagementApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> OptOutManagementApi<'a> {
    /// List opt-outs
    ///
    /// `GET /messaging_optouts`
    pub fn list_opt_outs(
        &self,
        params: ListOptOutsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<OptOutItem>> {
        self.client
            .op_body(http::Method::GET, "/messaging_optouts")
            .query(&params)
    }

    /// List Auto-Response Settings
    ///
    /// `GET /messaging_profiles/{profile_id}/autoresp_configs`
    pub fn get_autoresp_configs(
        &self,
        profile_id: &str,
        params: GetAutorespConfigsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<AutorespConfigSchema>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/messaging_profiles/{}/autoresp_configs",
                    crate::transport::pct(profile_id)
                ),
            )
            .query(&params)
    }

    /// Create auto-response setting
    ///
    /// `POST /messaging_profiles/{profile_id}/autoresp_configs`
    pub fn create_autoresp_config(
        &self,
        profile_id: &str,
        body: AutoRespConfigCreateSchema,
    ) -> crate::ApiRequest<'a, AutorespConfigSchema> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/messaging_profiles/{}/autoresp_configs",
                    crate::transport::pct(profile_id)
                ),
            )
            .json(&body)
    }

    /// Get Auto-Response Setting
    ///
    /// `GET /messaging_profiles/{profile_id}/autoresp_configs/{autoresp_cfg_id}`
    pub fn get_autoresp_config(
        &self,
        profile_id: &str,
        autoresp_cfg_id: &str,
    ) -> crate::ApiRequest<'a, AutorespConfigSchema> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/messaging_profiles/{}/autoresp_configs/{}",
                crate::transport::pct(profile_id),
                crate::transport::pct(autoresp_cfg_id)
            ),
        )
    }

    /// Update Auto-Response Setting
    ///
    /// `PUT /messaging_profiles/{profile_id}/autoresp_configs/{autoresp_cfg_id}`
    pub fn update_auto_resp_config(
        &self,
        profile_id: &str,
        autoresp_cfg_id: &str,
        body: AutoRespConfigCreateSchema,
    ) -> crate::ApiRequest<'a, AutorespConfigSchema> {
        self.client
            .op_data(
                http::Method::PUT,
                format!(
                    "/messaging_profiles/{}/autoresp_configs/{}",
                    crate::transport::pct(profile_id),
                    crate::transport::pct(autoresp_cfg_id)
                ),
            )
            .json(&body)
    }

    /// Delete Auto-Response Setting
    ///
    /// `DELETE /messaging_profiles/{profile_id}/autoresp_configs/{autoresp_cfg_id}`
    pub fn delete_autoresp_config(
        &self,
        profile_id: &str,
        autoresp_cfg_id: &str,
    ) -> crate::ApiRequest<'a, String> {
        self.client.op_body(
            http::Method::DELETE,
            format!(
                "/messaging_profiles/{}/autoresp_configs/{}",
                crate::transport::pct(profile_id),
                crate::transport::pct(autoresp_cfg_id)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `AutoRespConfigCreateSchema`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AutoRespConfigCreateSchema {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keywords: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub op: Option<AutoRespConfigCreateSchemaOp>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resp_text: Option<String>,
}

crate::open_enum! {
    /// Values of `AutoRespConfigCreateSchemaOp` (open enum).
    pub enum AutoRespConfigCreateSchemaOp {
        /// `start`.
        Start => "start",
        /// `stop`.
        Stop => "stop",
        /// `info`.
        Info => "info",
    }
}

/// Generated from the OpenAPI schema for `AutorespConfigSchema`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AutorespConfigSchema {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keywords: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub op: Option<AutorespConfigSchemaOp>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resp_text: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Values of `AutorespConfigSchemaOp` (open enum).
    pub enum AutorespConfigSchemaOp {
        /// `start`.
        Start => "start",
        /// `stop`.
        Stop => "stop",
        /// `info`.
        Info => "info",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetAutorespConfigsParams {
    /// Filter results by country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Consolidated created_at parameter (deepObject style). Originally: created_at\[gte\], created_at\[lte\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<GetAutorespConfigsParamsCreatedAt>,
    /// Consolidated updated_at parameter (deepObject style). Originally: updated_at\[gte\], updated_at\[lte\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<GetAutorespConfigsParamsUpdatedAt>,
}

/// Generated from the OpenAPI schema for `GetAutorespConfigsParamsCreatedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetAutorespConfigsParamsCreatedAt {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

/// Generated from the OpenAPI schema for `GetAutorespConfigsParamsUpdatedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetAutorespConfigsParamsUpdatedAt {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListOptOutsParams {
    /// If receiving address (+E.164 formatted phone number) should be redacted
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redaction_enabled: Option<String>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[messaging_profile_id\], filter\[from\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListOptOutsParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListOptOutsParamsPage>,
    /// Consolidated created_at parameter (deepObject style). Originally: created_at\[gte\], created_at\[lte\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<ListOptOutsParamsCreatedAt>,
}

/// Generated from the OpenAPI schema for `ListOptOutsParamsCreatedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListOptOutsParamsCreatedAt {
    /// Filter opt-outs created after this date (ISO-8601 format)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<chrono::DateTime<chrono::Utc>>,
    /// Filter opt-outs created before this date (ISO-8601 format)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<chrono::DateTime<chrono::Utc>>,
}

/// Generated from the OpenAPI schema for `ListOptOutsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListOptOutsParamsFilter {
    /// The sending address (+E.164 formatted phone number, alphanumeric sender ID, or short code) to retrieve opt-outs for
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The ID of the messaging profile to retrieve opt-outs for
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
}

/// Generated from the OpenAPI schema for `ListOptOutsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListOptOutsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `OptOutItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OptOutItem {
    /// The timestamp when the opt-out was created
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Sending address (+E.164 formatted phone number, alphanumeric sender ID, or short code).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The keyword that triggered the opt-out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyword: Option<String>,
    /// Unique identifier for a messaging profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<ToNumber>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type ToNumber = serde_json::Value;
