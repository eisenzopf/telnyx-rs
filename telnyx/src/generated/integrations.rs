//! `Integrations` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Integrations` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct IntegrationsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> IntegrationsApi<'a> {
    /// List Integrations
    ///
    /// `GET /ai/integrations`
    pub fn list_integrations_public_integrations_get(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<Integration>> {
        self.client.op_body(http::Method::GET, "/ai/integrations")
    }

    /// List User Integrations
    ///
    /// `GET /ai/integrations/connections`
    pub fn list_user_integrations_public_integrations_connections_get(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<IntegrationConnection>> {
        self.client
            .op_body(http::Method::GET, "/ai/integrations/connections")
    }

    /// Get User Integration connection By Id
    ///
    /// `GET /ai/integrations/connections/{user_connection_id}`
    pub fn get_user_integration_by_id_public_integrations_connections_user_connection_id_get(
        &self,
        user_connection_id: &str,
    ) -> crate::ApiRequest<'a, IntegrationConnection> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/ai/integrations/connections/{}",
                crate::transport::pct(user_connection_id)
            ),
        )
    }

    /// Delete Integration Connection
    ///
    /// `DELETE /ai/integrations/connections/{user_connection_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_integration_connection(
        &self,
        user_connection_id: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/ai/integrations/connections/{}",
                crate::transport::pct(user_connection_id)
            ),
        )
    }

    /// List Integration By Id
    ///
    /// `GET /ai/integrations/{integration_id}`
    pub fn list_integration_by_id_public_integrations_integration_id_get(
        &self,
        integration_id: &str,
    ) -> crate::ApiRequest<'a, Integration> {
        self.client.op_body(
            http::Method::GET,
            format!("/ai/integrations/{}", crate::transport::pct(integration_id)),
        )
    }
}

/// Generated from the OpenAPI schema for `Integration`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Integration {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_tools: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<IntegrationStatus>,
}

/// Generated from the OpenAPI schema for `IntegrationConnection`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct IntegrationConnection {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_tools: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration_id: Option<String>,
}

crate::open_enum! {
    /// Values of `IntegrationStatus` (open enum).
    pub enum IntegrationStatus {
        /// `disconnected`.
        Disconnected => "disconnected",
        /// `connected`.
        Connected => "connected",
    }
}
