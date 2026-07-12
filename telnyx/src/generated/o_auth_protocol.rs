//! `OAuth Protocol` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `OAuth Protocol` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct OAuthProtocolApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> OAuthProtocolApi<'a> {
    /// OAuth authorization endpoint
    ///
    /// `GET /oauth/authorize`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn authorize_o_auth(&self, params: AuthorizeOAuthParams) -> crate::ApiRequest<'a, ()> {
        self.client
            .op_empty(http::Method::GET, "/oauth/authorize")
            .query(&params)
    }

    /// Get OAuth consent token
    ///
    /// `GET /oauth/consent/{consent_token}`
    pub fn get_o_auth_consent_token(
        &self,
        consent_token: &str,
    ) -> crate::ApiRequest<'a, GetOAuthConsentTokenResponseData> {
        self.client.op_data(
            http::Method::GET,
            format!("/oauth/consent/{}", crate::transport::pct(consent_token)),
        )
    }

    /// Create OAuth grant
    ///
    /// `POST /oauth/grants`
    pub fn create_o_auth_grant(
        &self,
        body: CreateOAuthGrantRequest,
    ) -> crate::ApiRequest<'a, CreateGrantResponse> {
        self.client
            .op_body(http::Method::POST, "/oauth/grants")
            .json(&body)
    }

    /// Token introspection
    ///
    /// `POST /oauth/introspect`
    pub fn introspect_o_auth_token(
        &self,
        body: IntrospectRequest,
    ) -> crate::ApiRequest<'a, IntrospectResponse> {
        self.client
            .op_body(http::Method::POST, "/oauth/introspect")
            .json(&body)
    }

    /// JSON Web Key Set
    ///
    /// `GET /oauth/jwks`
    pub fn get_o_auth_jwks(&self) -> crate::ApiRequest<'a, JwkSet> {
        self.client.op_body(http::Method::GET, "/oauth/jwks")
    }

    /// Dynamic client registration
    ///
    /// `POST /oauth/register`
    pub fn register_o_auth_client(
        &self,
        body: OAuthDynamicRegistrationRequest,
    ) -> crate::ApiRequest<'a, OAuthDynamicRegistrationResponse> {
        self.client
            .op_body(http::Method::POST, "/oauth/register")
            .json(&body)
    }

    /// OAuth token endpoint
    ///
    /// `POST /oauth/token`
    pub fn exchange_o_auth_token(
        &self,
        body: TokenRequest,
    ) -> crate::ApiRequest<'a, TokenResponse> {
        self.client
            .op_body(http::Method::POST, "/oauth/token")
            .json(&body)
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct AuthorizeOAuthParams {
    /// OAuth response type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_type: Option<AuthorizeOAuthParamsResponseType>,
    /// OAuth client identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// Redirect URI
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_uri: Option<String>,
    /// Space-separated list of requested scopes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// State parameter for CSRF protection
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// PKCE code challenge
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_challenge: Option<String>,
    /// PKCE code challenge method
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_challenge_method: Option<AuthorizeOAuthParamsCodeChallengeMethod>,
}

crate::open_enum! {
    /// Values of `AuthorizeOAuthParamsCodeChallengeMethod` (open enum).
    pub enum AuthorizeOAuthParamsCodeChallengeMethod {
        /// `plain`.
        Plain => "plain",
        /// `S256`.
        S256 => "S256",
    }
}

crate::open_enum! {
    /// Values of `AuthorizeOAuthParamsResponseType` (open enum).
    pub enum AuthorizeOAuthParamsResponseType {
        /// `code`.
        Code => "code",
    }
}

/// Generated from the OpenAPI schema for `CreateGrantResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateGrantResponse {
    /// Redirect URI with authorization code or error
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_uri: Option<String>,
}

/// Generated from the OpenAPI schema for `CreateOAuthGrantRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateOAuthGrantRequest {
    /// Whether the grant is allowed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed: Option<bool>,
    /// Consent token
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consent_token: Option<String>,
}

/// Generated from the OpenAPI schema for `GetOAuthConsentTokenResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GetOAuthConsentTokenResponseData {
    /// Client ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// URL of the client logo
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_uri: Option<String>,
    /// Client name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// URL of the client's privacy policy
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_uri: Option<String>,
    /// The redirect URI for this authorization
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_uri: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requested_scopes: Option<Vec<GetOAuthConsentTokenResponseDataRequestedScopesItem>>,
    /// URL of the client's terms of service
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tos_uri: Option<String>,
    /// Whether the client is verified
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verified: Option<bool>,
}

/// Generated from the OpenAPI schema for `GetOAuthConsentTokenResponseDataRequestedScopesItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GetOAuthConsentTokenResponseDataRequestedScopesItem {
    /// Scope description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Scope ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Scope name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Generated from the OpenAPI schema for `IntrospectRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct IntrospectRequest {
    /// The token to introspect
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

/// Generated from the OpenAPI schema for `IntrospectResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct IntrospectResponse {
    /// Whether the token is active
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Audience
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aud: Option<String>,
    /// Client identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// Expiration timestamp
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exp: Option<i64>,
    /// Issued at timestamp
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iat: Option<i64>,
    /// Issuer
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iss: Option<String>,
    /// Space-separated list of scopes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
}

/// Generated from the OpenAPI schema for `JwkSet`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct JwkSet {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keys: Option<Vec<JwkSetKeysItem>>,
}

/// Generated from the OpenAPI schema for `JwkSetKeysItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct JwkSetKeysItem {
    /// Algorithm
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alg: Option<String>,
    /// Key ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kid: Option<String>,
    /// Key type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kty: Option<String>,
    /// Key use
    #[serde(rename = "use", skip_serializing_if = "Option::is_none")]
    pub use_: Option<String>,
}

/// Generated from the OpenAPI schema for `OAuthDynamicRegistrationRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OAuthDynamicRegistrationRequest {
    /// Human-readable string name of the client to be presented to the end-user
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_name: Option<String>,
    /// Array of OAuth 2.0 grant type strings that the client may use
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grant_types: Option<Vec<OAuthDynamicRegistrationRequestGrantTypesItem>>,
    /// URL of the client logo
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_uri: Option<String>,
    /// URL of the client's privacy policy
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_uri: Option<String>,
    /// Array of redirection URI strings for use in redirect-based flows
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_uris: Option<Vec<String>>,
    /// Array of the OAuth 2.0 response type strings that the client may use
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_types: Option<Vec<String>>,
    /// Space-separated string of scope values that the client may use
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// Authentication method for the token endpoint
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_endpoint_auth_method: Option<OAuthDynamicRegistrationRequestTokenEndpointAuthMethod>,
    /// URL of the client's terms of service
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tos_uri: Option<String>,
}

crate::open_enum! {
    /// Values of `OAuthDynamicRegistrationRequestGrantTypesItem` (open enum).
    pub enum OAuthDynamicRegistrationRequestGrantTypesItem {
        /// `authorization_code`.
        AuthorizationCode => "authorization_code",
        /// `client_credentials`.
        ClientCredentials => "client_credentials",
        /// `refresh_token`.
        RefreshToken => "refresh_token",
    }
}

crate::open_enum! {
    /// Authentication method for the token endpoint
    pub enum OAuthDynamicRegistrationRequestTokenEndpointAuthMethod {
        /// `none`.
        None => "none",
        /// `client_secret_basic`.
        ClientSecretBasic => "client_secret_basic",
        /// `client_secret_post`.
        ClientSecretPost => "client_secret_post",
    }
}

/// Generated from the OpenAPI schema for `OAuthDynamicRegistrationResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OAuthDynamicRegistrationResponse {
    /// Unique client identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// Unix timestamp of when the client ID was issued
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id_issued_at: Option<i64>,
    /// Human-readable client name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_name: Option<String>,
    /// Client secret (only for confidential clients)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
    /// Array of allowed grant types
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grant_types: Option<Vec<String>>,
    /// URL of the client logo
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_uri: Option<String>,
    /// URL of the client's privacy policy
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_uri: Option<String>,
    /// Array of redirection URIs
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_uris: Option<Vec<String>>,
    /// Array of allowed response types
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_types: Option<Vec<String>>,
    /// Space-separated scope values
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// Token endpoint authentication method
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_endpoint_auth_method: Option<String>,
    /// URL of the client's terms of service
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tos_uri: Option<String>,
}

/// Generated from the OpenAPI schema for `TokenRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TokenRequest {
    /// OAuth client ID (if not using HTTP Basic auth)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// OAuth client secret (if not using HTTP Basic auth)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
    /// Authorization code (for authorization_code flow)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// PKCE code verifier (for authorization_code flow)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_verifier: Option<String>,
    /// OAuth 2.0 grant type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grant_type: Option<TokenRequestGrantType>,
    /// Redirect URI (for authorization_code flow)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_uri: Option<String>,
    /// Refresh token (for refresh_token flow)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
    /// Space-separated list of requested scopes (for client_credentials)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
}

crate::open_enum! {
    /// OAuth 2.0 grant type
    pub enum TokenRequestGrantType {
        /// `client_credentials`.
        ClientCredentials => "client_credentials",
        /// `authorization_code`.
        AuthorizationCode => "authorization_code",
        /// `refresh_token`.
        RefreshToken => "refresh_token",
    }
}

/// Generated from the OpenAPI schema for `TokenResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TokenResponse {
    /// The access token
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_token: Option<String>,
    /// Token lifetime in seconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_in: Option<i64>,
    /// Refresh token (if applicable)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
    /// Space-separated list of granted scopes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// Token type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_type: Option<TokenResponseTokenType>,
}

crate::open_enum! {
    /// Token type
    pub enum TokenResponseTokenType {
        /// `Bearer`.
        Bearer => "Bearer",
    }
}
