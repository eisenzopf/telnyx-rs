//! `SIPREC Connectors` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `SIPREC Connectors` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct SiprecConnectorsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> SiprecConnectorsApi<'a> {
    /// Create a SIPREC connector
    ///
    /// `POST /siprec_connectors`
    pub fn create_siprec_connector(
        &self,
    ) -> crate::ApiRequest<'a, CreateSiprecConnectorResponseData> {
        self.client
            .op_data(http::Method::POST, "/siprec_connectors")
    }

    /// Retrieve a SIPREC connector
    ///
    /// `GET /siprec_connectors/{connector_name}`
    pub fn get_siprec_connector(
        &self,
        connector_name: &str,
    ) -> crate::ApiRequest<'a, GetSiprecConnectorResponseData> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/siprec_connectors/{}",
                crate::transport::pct(connector_name)
            ),
        )
    }

    /// Update a SIPREC connector
    ///
    /// `PUT /siprec_connectors/{connector_name}`
    pub fn update_siprec_connector(
        &self,
        connector_name: &str,
    ) -> crate::ApiRequest<'a, UpdateSiprecConnectorResponseData> {
        self.client.op_data(
            http::Method::PUT,
            format!(
                "/siprec_connectors/{}",
                crate::transport::pct(connector_name)
            ),
        )
    }

    /// Delete a SIPREC connector
    ///
    /// `DELETE /siprec_connectors/{connector_name}`
    pub fn delete_siprec_connector(
        &self,
        connector_name: &str,
    ) -> crate::ApiRequest<'a, SiprecErrors> {
        self.client.op_body(
            http::Method::DELETE,
            format!(
                "/siprec_connectors/{}",
                crate::transport::pct(connector_name)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `CreateSiprecConnectorResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateSiprecConnectorResponseData {
    /// Subdomain to route calls when using Telnyx SRS (optional).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_subdomain: Option<String>,
    /// ISO 8601 formatted date/time of creation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Hostname/IPv4 address of the SIPREC SRS.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// Name for the SIPREC connector resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Port for the SIPREC SRS.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date/time of last update.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `GetSiprecConnectorResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GetSiprecConnectorResponseData {
    /// Subdomain to route calls when using Telnyx SRS (optional).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_subdomain: Option<String>,
    /// ISO 8601 formatted date/time of creation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Hostname/IPv4 address of the SIPREC SRS.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// Name for the SIPREC connector resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Port for the SIPREC SRS.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date/time of last update.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `SiprecError`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SiprecError {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<SiprecErrorSource>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Generated from the OpenAPI schema for `SiprecErrorSource`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SiprecErrorSource {
    /// Indicates which query parameter caused the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameter: Option<String>,
    /// JSON pointer (RFC6901) to the offending entity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pointer: Option<String>,
}

/// Generated from the OpenAPI schema for `SiprecErrors`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SiprecErrors {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<SiprecError>>,
}

/// Generated from the OpenAPI schema for `UpdateSiprecConnectorResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateSiprecConnectorResponseData {
    /// Subdomain to route calls when using Telnyx SRS (optional).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_subdomain: Option<String>,
    /// ISO 8601 formatted date/time of creation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Hostname/IPv4 address of the SIPREC SRS.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// Name for the SIPREC connector resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Port for the SIPREC SRS.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date/time of last update.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}
