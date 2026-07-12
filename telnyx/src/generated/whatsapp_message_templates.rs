//! `Whatsapp Message Templates` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Whatsapp Message Templates` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct WhatsappMessageTemplatesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> WhatsappMessageTemplatesApi<'a> {
    /// List Whatsapp message templates
    ///
    /// `GET /v2/whatsapp/message_templates`
    pub fn list_whatsapp_templates(
        &self,
        params: ListWhatsappTemplatesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<WhatsappTemplateData>> {
        self.client
            .op_body(http::Method::GET, "/v2/whatsapp/message_templates")
            .query(&params)
    }

    /// Create a Whatsapp message template
    ///
    /// `POST /v2/whatsapp/message_templates`
    pub fn post_whatsapp_template(
        &self,
        body: WhatsappCreateTemplateRequest,
    ) -> crate::ApiRequest<'a, WhatsappTemplateData> {
        self.client
            .op_data(http::Method::POST, "/v2/whatsapp/message_templates")
            .json(&body)
    }

    /// Get a Whatsapp message template by ID
    ///
    /// `GET /v2/whatsapp_message_templates/{id}`
    pub fn get_whatsapp_template(&self, id: &str) -> crate::ApiRequest<'a, WhatsappTemplateData> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/v2/whatsapp_message_templates/{}",
                crate::transport::pct(id)
            ),
        )
    }

    /// Update a Whatsapp message template
    ///
    /// `PATCH /v2/whatsapp_message_templates/{id}`
    pub fn patch_whatsapp_template(
        &self,
        id: &str,
        body: WhatsappUpdateTemplateRequest,
    ) -> crate::ApiRequest<'a, WhatsappTemplateData> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!(
                    "/v2/whatsapp_message_templates/{}",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }

    /// Delete a Whatsapp message template
    ///
    /// `DELETE /v2/whatsapp_message_templates/{id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_whatsapp_template(&self, id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/v2/whatsapp_message_templates/{}",
                crate::transport::pct(id)
            ),
        )
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListWhatsappTemplatesParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListWhatsappTemplatesParamsPage>,
    /// Filter by WABA ID
    #[serde(rename = "filter[waba_id]", skip_serializing_if = "Option::is_none")]
    pub filter_waba_id: Option<String>,
    /// Filter by category
    #[serde(rename = "filter[category]", skip_serializing_if = "Option::is_none")]
    pub filter_category: Option<ListWhatsappTemplatesParamsFilterCategory>,
    /// Filter by template status
    #[serde(rename = "filter[status]", skip_serializing_if = "Option::is_none")]
    pub filter_status: Option<String>,
    /// Search templates by name
    #[serde(rename = "filter[search]", skip_serializing_if = "Option::is_none")]
    pub filter_search: Option<String>,
}

crate::open_enum! {
    /// Values of `ListWhatsappTemplatesParamsFilterCategory` (open enum).
    pub enum ListWhatsappTemplatesParamsFilterCategory {
        /// `MARKETING`.
        Marketing => "MARKETING",
        /// `UTILITY`.
        Utility => "UTILITY",
        /// `AUTHENTICATION`.
        Authentication => "AUTHENTICATION",
    }
}

/// Generated from the OpenAPI schema for `ListWhatsappTemplatesParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListWhatsappTemplatesParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `WhatsappCreateTemplateRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappCreateTemplateRequest {
    /// Template category: AUTHENTICATION, UTILITY, or MARKETING.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<WhatsappCreateTemplateRequestCategory>,
    /// Template components defining message structure. Passed through to Meta Graph API. Templates with variables must include example values. Supports HEADER, BODY, FOOTER, BUTTONS, CAROUSEL and any future Meta component types.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<serde_json::Value>>,
    /// Template language code (e.g. en_US, es, pt_BR).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Template name. Lowercase letters, numbers, and underscores only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The WhatsApp Business Account ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waba_id: Option<String>,
}

crate::open_enum! {
    /// Template category: AUTHENTICATION, UTILITY, or MARKETING.
    pub enum WhatsappCreateTemplateRequestCategory {
        /// `MARKETING`.
        Marketing => "MARKETING",
        /// `UTILITY`.
        Utility => "UTILITY",
        /// `AUTHENTICATION`.
        Authentication => "AUTHENTICATION",
    }
}

/// Generated from the OpenAPI schema for `WhatsappTemplateData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappTemplateData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<WhatsappTemplateDataCategory>,
    /// Template components (header, body, footer, buttons) as submitted, including example values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<std::collections::HashMap<String, serde_json::Value>>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rejection_reason: Option<String>,
    /// Current template status from Meta (e.g. PENDING, APPROVED, REJECTED, PAUSED, DISABLED). Additional statuses may be returned as Meta evolves the template lifecycle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whatsapp_business_account: Option<WhatsappTemplateDataWhatsappBusinessAccount>,
}

crate::open_enum! {
    /// Values of `WhatsappTemplateDataCategory` (open enum).
    pub enum WhatsappTemplateDataCategory {
        /// `MARKETING`.
        Marketing => "MARKETING",
        /// `UTILITY`.
        Utility => "UTILITY",
        /// `AUTHENTICATION`.
        Authentication => "AUTHENTICATION",
    }
}

/// Generated from the OpenAPI schema for `WhatsappTemplateDataWhatsappBusinessAccount`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappTemplateDataWhatsappBusinessAccount {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

/// Generated from the OpenAPI schema for `WhatsappUpdateTemplateRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WhatsappUpdateTemplateRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<WhatsappUpdateTemplateRequestCategory>,
    /// Updated template components. Same structure as the create request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<serde_json::Value>>,
}

crate::open_enum! {
    /// Values of `WhatsappUpdateTemplateRequestCategory` (open enum).
    pub enum WhatsappUpdateTemplateRequestCategory {
        /// `MARKETING`.
        Marketing => "MARKETING",
        /// `UTILITY`.
        Utility => "UTILITY",
        /// `AUTHENTICATION`.
        Authentication => "AUTHENTICATION",
    }
}
