//! `Verify` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Verify` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct VerifyApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> VerifyApi<'a> {
    /// Retrieve Verify profile message templates
    ///
    /// `GET /verify_profiles/templates`
    pub fn list_profile_message_templates(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<VerifyProfileMessageTemplateResponse>> {
        self.client
            .op_body(http::Method::GET, "/verify_profiles/templates")
    }

    /// Create message template
    ///
    /// `POST /verify_profiles/templates`
    pub fn create_message_template(
        &self,
        body: CreateMessageTemplateRequest,
    ) -> crate::ApiRequest<'a, VerifyProfileMessageTemplateResponse> {
        self.client
            .op_data(http::Method::POST, "/verify_profiles/templates")
            .json(&body)
    }

    /// Update message template
    ///
    /// `PATCH /verify_profiles/templates/{template_id}`
    pub fn update_message_template(
        &self,
        template_id: &str,
        body: UpdateMessageTemplateRequest,
    ) -> crate::ApiRequest<'a, VerifyProfileMessageTemplateResponse> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!(
                    "/verify_profiles/templates/{}",
                    crate::transport::pct(template_id)
                ),
            )
            .json(&body)
    }
}

/// The request body when creating a message template.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateMessageTemplateRequest {
    /// The text content of the message template.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// The request body when updating a message template.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateMessageTemplateRequest {
    /// The text content of the message template.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Generated from the OpenAPI schema for `VerifyProfileMessageTemplateResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VerifyProfileMessageTemplateResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}
