//! `OAuth Grants` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `OAuth Grants` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct OAuthGrantsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> OAuthGrantsApi<'a> {
    /// List OAuth grants
    ///
    /// `GET /oauth_grants`
    pub fn list_o_auth_grants(
        &self,
        params: ListOAuthGrantsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<OAuthGrant>> {
        self.client
            .op_body(http::Method::GET, "/oauth_grants")
            .query(&params)
    }

    /// Get OAuth grant
    ///
    /// `GET /oauth_grants/{id}`
    pub fn get_o_auth_grant(&self, id: &str) -> crate::ApiRequest<'a, OAuthGrant> {
        self.client.op_data(
            http::Method::GET,
            format!("/oauth_grants/{}", crate::transport::pct(id)),
        )
    }

    /// Revoke OAuth grant
    ///
    /// `DELETE /oauth_grants/{id}`
    pub fn revoke_o_auth_grant(&self, id: &str) -> crate::ApiRequest<'a, OAuthGrant> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/oauth_grants/{}", crate::transport::pct(id)),
        )
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListOAuthGrantsParams {
    /// Number of results per page
    /// Server default: 20, maximum: 100.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Page number
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
}

/// Generated from the OpenAPI schema for `OAuthGrant`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OAuthGrant {
    /// OAuth client identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// Timestamp when the grant was created
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Unique identifier for the OAuth grant
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Timestamp when the grant was last used
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_used_at: Option<String>,
    /// Record type identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<OAuthGrantRecordType>,
    /// List of granted OAuth scopes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<String>>,
}

crate::open_enum! {
    /// Record type identifier
    pub enum OAuthGrantRecordType {
        /// `oauth_grant`.
        OauthGrant => "oauth_grant",
    }
}
