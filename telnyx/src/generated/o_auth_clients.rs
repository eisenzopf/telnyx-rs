//! `OAuth Clients` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `OAuth Clients` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct OAuthClientsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> OAuthClientsApi<'a> {
    /// List OAuth clients
    ///
    /// `GET /oauth_clients`
    pub fn list_o_auth_clients(
        &self,
        params: ListOAuthClientsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<OAuthClient>> {
        self.client
            .op_body(http::Method::GET, "/oauth_clients")
            .query(&params)
    }

    /// Create OAuth client
    ///
    /// `POST /oauth_clients`
    pub fn create_o_auth_client(
        &self,
        body: OAuthClientCreateRequest,
    ) -> crate::ApiRequest<'a, OAuthClient> {
        self.client
            .op_data(http::Method::POST, "/oauth_clients")
            .json(&body)
    }

    /// Get OAuth client
    ///
    /// `GET /oauth_clients/{id}`
    pub fn get_o_auth_client(&self, id: &str) -> crate::ApiRequest<'a, OAuthClient> {
        self.client.op_data(
            http::Method::GET,
            format!("/oauth_clients/{}", crate::transport::pct(id)),
        )
    }

    /// Update OAuth client
    ///
    /// `PUT /oauth_clients/{id}`
    pub fn update_o_auth_client(
        &self,
        id: &str,
        body: OAuthClientUpdateRequest,
    ) -> crate::ApiRequest<'a, OAuthClient> {
        self.client
            .op_data(
                http::Method::PUT,
                format!("/oauth_clients/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete OAuth client
    ///
    /// `DELETE /oauth_clients/{id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_o_auth_client(&self, id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!("/oauth_clients/{}", crate::transport::pct(id)),
        )
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListOAuthClientsParams {
    /// Number of results per page
    /// Server default: 20, maximum: 100.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Page number
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Filter by client type
    #[serde(
        rename = "filter[client_type]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_client_type: Option<ListOAuthClientsParamsFilterClientType>,
    /// Filter by verification status
    #[serde(rename = "filter[verified]", skip_serializing_if = "Option::is_none")]
    pub filter_verified: Option<bool>,
    /// Filter by allowed grant type
    #[serde(
        rename = "filter[allowed_grant_types][contains]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_allowed_grant_types_contains:
        Option<ListOAuthClientsParamsFilterAllowedGrantTypesContains>,
    /// Filter by exact client name
    #[serde(rename = "filter[name]", skip_serializing_if = "Option::is_none")]
    pub filter_name: Option<String>,
    /// Filter by client name containing text
    #[serde(
        rename = "filter[name][contains]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_name_contains: Option<String>,
    /// Filter by client ID
    #[serde(rename = "filter[client_id]", skip_serializing_if = "Option::is_none")]
    pub filter_client_id: Option<String>,
}

crate::open_enum! {
    /// Values of `ListOAuthClientsParamsFilterAllowedGrantTypesContains` (open enum).
    pub enum ListOAuthClientsParamsFilterAllowedGrantTypesContains {
        /// `client_credentials`.
        ClientCredentials => "client_credentials",
        /// `authorization_code`.
        AuthorizationCode => "authorization_code",
        /// `refresh_token`.
        RefreshToken => "refresh_token",
    }
}

crate::open_enum! {
    /// Values of `ListOAuthClientsParamsFilterClientType` (open enum).
    pub enum ListOAuthClientsParamsFilterClientType {
        /// `confidential`.
        Confidential => "confidential",
        /// `public`.
        Public => "public",
    }
}

/// Generated from the OpenAPI schema for `OAuthClient`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OAuthClient {
    /// List of allowed OAuth grant types
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_grant_types: Option<Vec<OAuthClientAllowedGrantTypesItem>>,
    /// List of allowed OAuth scopes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_scopes: Option<Vec<String>>,
    /// OAuth client identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// Client secret (only included when available, for confidential clients)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
    /// OAuth client type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_type: Option<OAuthClientClientType>,
    /// Timestamp when the client was created
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// URL of the client logo
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_uri: Option<String>,
    /// Human-readable name for the OAuth client
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Organization ID that owns this OAuth client
    #[serde(skip_serializing_if = "Option::is_none")]
    pub org_id: Option<String>,
    /// URL of the client's privacy policy
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_uri: Option<String>,
    /// Record type identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<OAuthClientRecordType>,
    /// List of allowed redirect URIs
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_uris: Option<Vec<String>>,
    /// Whether PKCE (Proof Key for Code Exchange) is required for this client
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_pkce: Option<bool>,
    /// URL of the client's terms of service
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tos_uri: Option<String>,
    /// Timestamp when the client was last updated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// User ID that created this OAuth client
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

crate::open_enum! {
    /// Values of `OAuthClientAllowedGrantTypesItem` (open enum).
    pub enum OAuthClientAllowedGrantTypesItem {
        /// `client_credentials`.
        ClientCredentials => "client_credentials",
        /// `authorization_code`.
        AuthorizationCode => "authorization_code",
        /// `refresh_token`.
        RefreshToken => "refresh_token",
    }
}

crate::open_enum! {
    /// OAuth client type
    pub enum OAuthClientClientType {
        /// `public`.
        Public => "public",
        /// `confidential`.
        Confidential => "confidential",
    }
}

/// Generated from the OpenAPI schema for `OAuthClientCreateRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OAuthClientCreateRequest {
    /// List of allowed OAuth grant types
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_grant_types: Option<Vec<OAuthClientCreateRequestAllowedGrantTypesItem>>,
    /// List of allowed OAuth scopes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_scopes: Option<Vec<String>>,
    /// OAuth client type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_type: Option<OAuthClientCreateRequestClientType>,
    /// URL of the client logo
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_uri: Option<String>,
    /// The name of the OAuth client
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// URL of the client's privacy policy
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_uri: Option<String>,
    /// List of redirect URIs (required for authorization_code flow)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_uris: Option<Vec<String>>,
    /// Whether PKCE (Proof Key for Code Exchange) is required for this client
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_pkce: Option<bool>,
    /// URL of the client's terms of service
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tos_uri: Option<String>,
}

crate::open_enum! {
    /// Values of `OAuthClientCreateRequestAllowedGrantTypesItem` (open enum).
    pub enum OAuthClientCreateRequestAllowedGrantTypesItem {
        /// `client_credentials`.
        ClientCredentials => "client_credentials",
        /// `authorization_code`.
        AuthorizationCode => "authorization_code",
        /// `refresh_token`.
        RefreshToken => "refresh_token",
    }
}

crate::open_enum! {
    /// OAuth client type
    pub enum OAuthClientCreateRequestClientType {
        /// `public`.
        Public => "public",
        /// `confidential`.
        Confidential => "confidential",
    }
}

crate::open_enum! {
    /// Record type identifier
    pub enum OAuthClientRecordType {
        /// `oauth_client`.
        OauthClient => "oauth_client",
    }
}

/// Generated from the OpenAPI schema for `OAuthClientUpdateRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OAuthClientUpdateRequest {
    /// List of allowed OAuth grant types
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_grant_types: Option<Vec<OAuthClientUpdateRequestAllowedGrantTypesItem>>,
    /// List of allowed OAuth scopes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_scopes: Option<Vec<String>>,
    /// URL of the client logo
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_uri: Option<String>,
    /// The name of the OAuth client
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// URL of the client's privacy policy
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_uri: Option<String>,
    /// List of redirect URIs
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_uris: Option<Vec<String>>,
    /// Whether PKCE (Proof Key for Code Exchange) is required for this client
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_pkce: Option<bool>,
    /// URL of the client's terms of service
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tos_uri: Option<String>,
}

crate::open_enum! {
    /// Values of `OAuthClientUpdateRequestAllowedGrantTypesItem` (open enum).
    pub enum OAuthClientUpdateRequestAllowedGrantTypesItem {
        /// `client_credentials`.
        ClientCredentials => "client_credentials",
        /// `authorization_code`.
        AuthorizationCode => "authorization_code",
        /// `refresh_token`.
        RefreshToken => "refresh_token",
    }
}
