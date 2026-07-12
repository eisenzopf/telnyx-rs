//! `Credentials` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Credentials` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct CredentialsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> CredentialsApi<'a> {
    /// Update a credential
    ///
    /// `PATCH /telephony_credentials/{id}`
    pub fn update_telephony_credential(
        &self,
        id: &str,
        body: TelephonyCredentialUpdateRequest,
    ) -> crate::ApiRequest<'a, TelephonyCredential> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/telephony_credentials/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `TelephonyCredential`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TelephonyCredential {
    /// ISO-8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Defaults to false
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expired: Option<bool>,
    /// ISO-8601 formatted date indicating when the resource will expire.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Identifies the resource this credential is associated with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_id: Option<String>,
    /// The randomly generated SIP password for the credential.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_password: Option<String>,
    /// The randomly generated SIP username for the credential.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_username: Option<String>,
    /// ISO-8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Identifies the user this credential is associated with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

/// Generated from the OpenAPI schema for `TelephonyCredentialUpdateRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TelephonyCredentialUpdateRequest {
    /// Identifies the Credential Connection this credential is associated with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// ISO-8601 formatted date indicating when the credential will expire.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Tags a credential. A single tag can hold at maximum 1000 credentials.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
}
