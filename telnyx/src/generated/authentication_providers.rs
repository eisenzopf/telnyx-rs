//! `Authentication Providers` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Authentication Providers` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct AuthenticationProvidersApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> AuthenticationProvidersApi<'a> {
    /// List all SSO authentication providers
    ///
    /// `GET /authentication_providers`
    pub fn find_authentication_providers(
        &self,
        params: FindAuthenticationProvidersParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<AuthenticationProvider>> {
        self.client
            .op_body(http::Method::GET, "/authentication_providers")
            .query(&params)
    }

    /// Creates an authentication provider
    ///
    /// `POST /authentication_providers`
    pub fn create_authentication_provider(
        &self,
        body: AuthenticationProviderCreate,
    ) -> crate::ApiRequest<'a, AuthenticationProvider> {
        self.client
            .op_data(http::Method::POST, "/authentication_providers")
            .json(&body)
    }

    /// Retrieve an authentication provider
    ///
    /// `GET /authentication_providers/{id}`
    pub fn get_authentication_provider(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, AuthenticationProvider> {
        self.client.op_data(
            http::Method::GET,
            format!("/authentication_providers/{}", crate::transport::pct(id)),
        )
    }

    /// Update an authentication provider
    ///
    /// `PATCH /authentication_providers/{id}`
    pub fn update_authentication_provider(
        &self,
        id: &str,
        body: UpdateAuthenticationProviderRequest,
    ) -> crate::ApiRequest<'a, AuthenticationProvider> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/authentication_providers/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Deletes an authentication provider
    ///
    /// `DELETE /authentication_providers/{id}`
    pub fn delete_authentication_provider(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, AuthenticationProvider> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/authentication_providers/{}", crate::transport::pct(id)),
        )
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type Active = serde_json::Value;

/// Generated from the OpenAPI schema for `AuthenticationProvider`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AuthenticationProvider {
    /// ISO 8601 formatted date indicating when the authentication provider was activated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activated_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<Active>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Uniquely identifies the authentication provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_id: Option<OrganizationId>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The settings associated with the authentication provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<AuthenticationProviderSettings>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_name: Option<ShortName>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `AuthenticationProviderCreate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AuthenticationProviderCreate {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<Active>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<Settings>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings_url: Option<SettingsUrl>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_name: Option<ShortName>,
}

/// The settings associated with the authentication provider.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AuthenticationProviderSettings {
    /// The Assertion Consumer Service URL for the service provider (Telnyx).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assertion_consumer_service_url: Option<String>,
    /// Mapping of SAML attribute names used by the identity provider (IdP).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idp_attribute_names: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// The certificate fingerprint for the identity provider (IdP)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idp_cert_fingerprint: Option<String>,
    /// The algorithm used to generate the identity provider's (IdP) certificate fingerprint
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idp_cert_fingerprint_algorithm:
        Option<AuthenticationProviderSettingsIdpCertFingerprintAlgorithm>,
    /// The full X.509 certificate for the identity provider (IdP).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idp_certificate: Option<String>,
    /// The Entity ID for the identity provider (IdP).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idp_entity_id: Option<String>,
    /// The Single Logout (SLO) target URL for the identity provider (IdP).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idp_slo_target_url: Option<String>,
    /// The SSO target url for the identity provider (IdP).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idp_sso_target_url: Option<String>,
    /// The name identifier format associated with the authentication provider. This must be the same for both the Identity Provider (IdP) and the service provider (Telnyx).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_identifier_format: Option<String>,
    /// Whether group provisioning is enabled for this authentication provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provision_groups: Option<bool>,
    /// The Entity ID for the service provider (Telnyx).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_provider_entity_id: Option<String>,
    /// The login URL for the service provider (Telnyx). Users navigate to this URL to initiate SSO login.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_provider_login_url: Option<String>,
}

crate::open_enum! {
    /// The algorithm used to generate the identity provider's (IdP) certificate fingerprint
    pub enum AuthenticationProviderSettingsIdpCertFingerprintAlgorithm {
        /// `sha1`.
        Sha1 => "sha1",
        /// `sha256`.
        Sha256 => "sha256",
        /// `sha384`.
        Sha384 => "sha384",
        /// `sha512`.
        Sha512 => "sha512",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindAuthenticationProvidersParams {
    /// Specifies the sort order for results. By default sorting direction is ascending. To have the results sorted in descending order add the \<code\>-\</code\> prefix.\<br/\>\<br/\> That is: \<ul\> \<li\> \<code\>name\</code\>: sorts the result by the \<code\>name\</code\> field in ascending order. \</li…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<FindAuthenticationProvidersParamsSort>,
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<FindAuthenticationProvidersParamsPage>,
}

/// Generated from the OpenAPI schema for `FindAuthenticationProvidersParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindAuthenticationProvidersParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

crate::open_enum! {
    /// Values of `FindAuthenticationProvidersParamsSort` (open enum).
    pub enum FindAuthenticationProvidersParamsSort {
        /// `name`.
        Name => "name",
        /// `short_name`.
        ShortName => "short_name",
        /// `active`.
        Active => "active",
        /// `created_at`.
        CreatedAt => "created_at",
        /// `updated_at`.
        UpdatedAt => "updated_at",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type Name = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type OrganizationId = serde_json::Value;

/// The settings associated with the authentication provider.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Settings {
    /// The certificate fingerprint for the identity provider (IdP)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idp_cert_fingerprint: Option<String>,
    /// The algorithm used to generate the identity provider's (IdP) certificate fingerprint
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idp_cert_fingerprint_algorithm: Option<SettingsIdpCertFingerprintAlgorithm>,
    /// The Entity ID for the identity provider (IdP).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idp_entity_id: Option<String>,
    /// The SSO target url for the identity provider (IdP).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idp_sso_target_url: Option<String>,
}

crate::open_enum! {
    /// The algorithm used to generate the identity provider's (IdP) certificate fingerprint
    pub enum SettingsIdpCertFingerprintAlgorithm {
        /// `sha1`.
        Sha1 => "sha1",
        /// `sha256`.
        Sha256 => "sha256",
        /// `sha384`.
        Sha384 => "sha384",
        /// `sha512`.
        Sha512 => "sha512",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type SettingsUrl = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type ShortName = serde_json::Value;

/// Generated from the OpenAPI schema for `UpdateAuthenticationProviderRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateAuthenticationProviderRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<Active>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<Settings>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings_url: Option<SettingsUrl>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_name: Option<ShortName>,
}
