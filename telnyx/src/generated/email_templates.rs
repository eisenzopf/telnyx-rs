//! `Email Templates` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Email Templates` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct EmailTemplatesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> EmailTemplatesApi<'a> {
    /// List email templates
    ///
    /// `GET /email_templates`
    pub fn list_email_templates(
        &self,
        params: ListEmailTemplatesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<EmailTemplate>> {
        self.client
            .op_body(http::Method::GET, "/email_templates")
            .query(&params)
    }

    /// Create an email template
    ///
    /// `POST /email_templates`
    pub fn create_email_template(
        &self,
        body: CreateEmailTemplateRequest,
    ) -> crate::ApiRequest<'a, EmailTemplate> {
        self.client
            .op_data(http::Method::POST, "/email_templates")
            .json(&body)
    }

    /// Get an email template
    ///
    /// `GET /email_templates/{id}`
    pub fn get_email_template(&self, id: &str) -> crate::ApiRequest<'a, EmailTemplate> {
        self.client.op_data(
            http::Method::GET,
            format!("/email_templates/{}", crate::transport::pct(id)),
        )
    }

    /// Replace an email template
    ///
    /// `PUT /email_templates/{id}`
    pub fn replace_email_template(
        &self,
        id: &str,
        body: UpdateEmailTemplateRequest,
    ) -> crate::ApiRequest<'a, EmailTemplate> {
        self.client
            .op_data(
                http::Method::PUT,
                format!("/email_templates/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Update an email template
    ///
    /// `PATCH /email_templates/{id}`
    pub fn update_email_template(
        &self,
        id: &str,
        body: UpdateEmailTemplateRequest,
    ) -> crate::ApiRequest<'a, EmailTemplate> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/email_templates/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete an email template
    ///
    /// `DELETE /email_templates/{id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_email_template(&self, id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!("/email_templates/{}", crate::transport::pct(id)),
        )
    }

    /// Render an email template
    ///
    /// `POST /email_templates/{id}/render`
    pub fn render_email_template(
        &self,
        id: &str,
        body: RenderEmailTemplateRequest,
    ) -> crate::ApiRequest<'a, RenderedEmailTemplate> {
        self.client
            .op_data(
                http::Method::POST,
                format!("/email_templates/{}/render", crate::transport::pct(id)),
            )
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `CreateEmailTemplateRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateEmailTemplateRequest {
    /// Liquid template HTML body.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html_body: Option<String>,
    /// Letters, numbers, spaces, hyphens, and underscores only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Liquid template subject.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Liquid template text body.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_body: Option<String>,
    /// Template variables. Auto-extracted from subject/body fields when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variables: Option<Vec<String>>,
}

/// Generated from the OpenAPI schema for `EmailTemplate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailTemplate {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html_body: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<EmailTemplateRecordType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_body: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variables: Option<Vec<String>>,
}

crate::open_enum! {
    /// Values of `EmailTemplateRecordType` (open enum).
    pub enum EmailTemplateRecordType {
        /// `email_template`.
        EmailTemplate => "email_template",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListEmailTemplatesParams {
    /// Number of results to return. Defaults to 25; maximum is 100. Invalid values are clamped to the valid range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Opaque URL-safe Base64 cursor returned by a previous list response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_cursor: Option<String>,
}

/// Generated from the OpenAPI schema for `RenderEmailTemplateRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RenderEmailTemplateRequest {
    /// Variables for Liquid template rendering. Non-object values are silently treated as an empty object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_variables: Option<std::collections::HashMap<String, serde_json::Value>>,
}

/// Generated from the OpenAPI schema for `RenderedEmailTemplate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RenderedEmailTemplate {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html_body: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<RenderedEmailTemplateRecordType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_body: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variables: Option<Vec<String>>,
}

crate::open_enum! {
    /// Values of `RenderedEmailTemplateRecordType` (open enum).
    pub enum RenderedEmailTemplateRecordType {
        /// `email_template`.
        EmailTemplate => "email_template",
    }
}

/// Generated from the OpenAPI schema for `UpdateEmailTemplateRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateEmailTemplateRequest {
    /// Liquid template HTML body.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html_body: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Liquid template subject.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Liquid template text body.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_body: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variables: Option<Vec<String>>,
}
