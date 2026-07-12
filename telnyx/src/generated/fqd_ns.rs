//! `FQDNs` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `FQDNs` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct FqdNsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> FqdNsApi<'a> {
    /// List FQDNs
    ///
    /// `GET /fqdns`
    pub fn list_fqdns(
        &self,
        params: ListFqdnsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<Fqdn>> {
        self.client
            .op_body(http::Method::GET, "/fqdns")
            .query(&params)
    }

    /// Create an FQDN
    ///
    /// `POST /fqdns`
    pub fn create_fqdn(&self, body: CreateFqdnRequest) -> crate::ApiRequest<'a, Fqdn> {
        self.client
            .op_data(http::Method::POST, "/fqdns")
            .json(&body)
    }

    /// Retrieve an FQDN
    ///
    /// `GET /fqdns/{id}`
    pub fn retrieve_fqdn(&self, id: &str) -> crate::ApiRequest<'a, Fqdn> {
        self.client.op_data(
            http::Method::GET,
            format!("/fqdns/{}", crate::transport::pct(id)),
        )
    }

    /// Update an FQDN
    ///
    /// `PATCH /fqdns/{id}`
    pub fn update_fqdn(&self, id: &str, body: UpdateFqdnRequest) -> crate::ApiRequest<'a, Fqdn> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/fqdns/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete an FQDN
    ///
    /// `DELETE /fqdns/{id}`
    pub fn delete_fqdn(&self, id: &str) -> crate::ApiRequest<'a, Fqdn> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/fqdns/{}", crate::transport::pct(id)),
        )
    }
}

/// Generated from the OpenAPI schema for `CreateFqdnRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateFqdnRequest {
    /// ID of the FQDN connection to which this IP should be attached.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// The DNS record type for the FQDN. For cases where a port is not set, the DNS record type must be 'srv'. For cases where a port is set, the DNS record type must be 'a'. If the DNS record type is 'a' and a port is not specified, 5060 will be used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_record_type: Option<String>,
    /// FQDN represented by this resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fqdn: Option<String>,
    /// Port to use when connecting to this FQDN.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<i64>,
}

/// Generated from the OpenAPI schema for `Fqdn`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Fqdn {
    /// ID of the FQDN connection to which this FQDN is attached.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// The DNS record type for the FQDN. For cases where a port is not set, the DNS record type must be 'srv'. For cases where a port is set, the DNS record type must be 'a'. If the DNS record type is 'a' and a port is not specified, 5060 will be used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_record_type: Option<String>,
    /// FQDN represented by this resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fqdn: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Port to use when connecting to this FQDN.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<i64>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListFqdnsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListFqdnsParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[connection_id\], filter\[fqdn\], filter\[port\], filter\[dns_record_type\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListFqdnsParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListFqdnsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListFqdnsParamsFilter {
    /// ID of the FQDN connection to which the FQDN belongs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// DNS record type used by the FQDN.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_record_type: Option<String>,
    /// FQDN represented by the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fqdn: Option<String>,
    /// Port to use when connecting to the FQDN.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<i64>,
}

/// Generated from the OpenAPI schema for `ListFqdnsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListFqdnsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `UpdateFqdnRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateFqdnRequest {
    /// ID of the FQDN connection to which this IP should be attached.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// The DNS record type for the FQDN. For cases where a port is not set, the DNS record type must be 'srv'. For cases where a port is set, the DNS record type must be 'a'. If the DNS record type is 'a' and a port is not specified, 5060 will be used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_record_type: Option<String>,
    /// FQDN represented by this resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fqdn: Option<String>,
    /// Port to use when connecting to this FQDN.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<i64>,
}
