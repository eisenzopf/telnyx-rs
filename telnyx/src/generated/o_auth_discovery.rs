//! `OAuth Discovery` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `OAuth Discovery` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct OAuthDiscoveryApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> OAuthDiscoveryApi<'a> {
    /// Authorization server metadata
    ///
    /// `GET /.well-known/oauth-authorization-server`
    pub fn get_o_auth_authorization_server_metadata(
        &self,
    ) -> crate::ApiRequest<'a, AuthorizationServerMetadata> {
        self.client
            .op_body(http::Method::GET, "/.well-known/oauth-authorization-server")
    }

    /// Protected resource metadata
    ///
    /// `GET /.well-known/oauth-protected-resource`
    pub fn get_o_auth_protected_resource_metadata(
        &self,
    ) -> crate::ApiRequest<'a, ResourceMetadata> {
        self.client
            .op_body(http::Method::GET, "/.well-known/oauth-protected-resource")
    }
}

/// Generated from the OpenAPI schema for `AuthorizationServerMetadata`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AuthorizationServerMetadata {
    /// Authorization endpoint URL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorization_endpoint: Option<String>,
    /// Supported PKCE code challenge methods
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_challenge_methods_supported: Option<Vec<String>>,
    /// Supported grant types
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grant_types_supported: Option<Vec<String>>,
    /// Token introspection endpoint URL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub introspection_endpoint: Option<String>,
    /// Authorization server issuer URL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issuer: Option<String>,
    /// JWK Set endpoint URL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jwks_uri: Option<String>,
    /// Dynamic client registration endpoint URL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registration_endpoint: Option<String>,
    /// Supported response types
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_types_supported: Option<Vec<String>>,
    /// Supported OAuth scopes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scopes_supported: Option<Vec<String>>,
    /// Token endpoint URL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_endpoint: Option<String>,
    /// Supported token endpoint authentication methods
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_endpoint_auth_methods_supported: Option<Vec<String>>,
}

/// Generated from the OpenAPI schema for `ResourceMetadata`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ResourceMetadata {
    /// List of authorization server URLs
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorization_servers: Option<Vec<String>>,
    /// Protected resource URL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
}
