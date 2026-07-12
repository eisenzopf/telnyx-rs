//! `Messaging URL Domains` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Messaging URL Domains` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct MessagingUrlDomainsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> MessagingUrlDomainsApi<'a> {
    /// List messaging URL domains
    ///
    /// `GET /messaging_url_domains`
    pub fn list_messaging_url_domains(
        &self,
        params: ListMessagingUrlDomainsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<MessagingUrlDomain>> {
        self.client
            .op_body(http::Method::GET, "/messaging_url_domains")
            .query(&params)
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListMessagingUrlDomainsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListMessagingUrlDomainsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListMessagingUrlDomainsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListMessagingUrlDomainsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `MessagingUrlDomain`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MessagingUrlDomain {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_domain: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_case: Option<String>,
}
