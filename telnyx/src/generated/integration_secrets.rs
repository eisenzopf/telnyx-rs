//! `Integration Secrets` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Integration Secrets` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct IntegrationSecretsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> IntegrationSecretsApi<'a> {
    /// List integration secrets
    ///
    /// `GET /integration_secrets`
    pub fn list_integration_secrets(
        &self,
        params: ListIntegrationSecretsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<IntegrationSecret>> {
        self.client
            .op_body(http::Method::GET, "/integration_secrets")
            .query(&params)
    }

    /// Create a secret
    ///
    /// `POST /integration_secrets`
    pub fn create_integration_secret(
        &self,
        body: CreateIntegrationSecretRequest,
    ) -> crate::ApiRequest<'a, IntegrationSecret> {
        self.client
            .op_data(http::Method::POST, "/integration_secrets")
            .json(&body)
    }

    /// Delete an integration secret
    ///
    /// `DELETE /integration_secrets/{id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_integration_secret(&self, id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!("/integration_secrets/{}", crate::transport::pct(id)),
        )
    }
}

/// Generated from the OpenAPI schema for `CreateIntegrationSecretRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateIntegrationSecretRequest {
    /// The unique identifier of the secret.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identifier: Option<String>,
    /// The password for the secret. Required for basic type secrets, ignored otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// The token for the secret. Required for bearer type secrets, ignored otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// The type of secret.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<CreateIntegrationSecretRequestType>,
    /// The username for the secret. Required for basic type secrets, ignored otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
}

crate::open_enum! {
    /// The type of secret.
    pub enum CreateIntegrationSecretRequestType {
        /// `bearer`.
        Bearer => "bearer",
        /// `basic`.
        Basic => "basic",
    }
}

/// Generated from the OpenAPI schema for `IntegrationSecret`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct IntegrationSecret {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identifier: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListIntegrationSecretsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListIntegrationSecretsParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[type\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListIntegrationSecretsParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListIntegrationSecretsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListIntegrationSecretsParamsFilter {
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<ListIntegrationSecretsParamsFilterType>,
}

crate::open_enum! {
    /// Values of `ListIntegrationSecretsParamsFilterType` (open enum).
    pub enum ListIntegrationSecretsParamsFilterType {
        /// `bearer`.
        Bearer => "bearer",
        /// `basic`.
        Basic => "basic",
    }
}

/// Generated from the OpenAPI schema for `ListIntegrationSecretsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListIntegrationSecretsParamsPage {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}
