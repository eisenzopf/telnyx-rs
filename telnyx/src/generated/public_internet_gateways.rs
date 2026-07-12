//! `Public Internet Gateways` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Public Internet Gateways` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct PublicInternetGatewaysApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> PublicInternetGatewaysApi<'a> {
    /// List all Public Internet Gateways
    ///
    /// `GET /public_internet_gateways`
    pub fn list_public_internet_gateways(
        &self,
        params: ListPublicInternetGatewaysParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PublicInternetGatewayRead>> {
        self.client
            .op_body(http::Method::GET, "/public_internet_gateways")
            .query(&params)
    }

    /// Create a Public Internet Gateway
    ///
    /// `POST /public_internet_gateways`
    pub fn create_public_internet_gateway(
        &self,
        body: PublicInternetGatewayCreate,
    ) -> crate::ApiRequest<'a, PublicInternetGatewayRead> {
        self.client
            .op_data(http::Method::POST, "/public_internet_gateways")
            .json(&body)
    }

    /// Retrieve a Public Internet Gateway
    ///
    /// `GET /public_internet_gateways/{id}`
    pub fn get_public_internet_gateway(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, PublicInternetGatewayRead> {
        self.client.op_data(
            http::Method::GET,
            format!("/public_internet_gateways/{}", crate::transport::pct(id)),
        )
    }

    /// Delete a Public Internet Gateway
    ///
    /// `DELETE /public_internet_gateways/{id}`
    pub fn delete_public_internet_gateway(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, PublicInternetGatewayRead> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/public_internet_gateways/{}", crate::transport::pct(id)),
        )
    }
}

crate::open_enum! {
    /// The current status of the interface deployment.
    pub enum InterfaceStatus {
        /// `created`.
        Created => "created",
        /// `provisioning`.
        Provisioning => "provisioning",
        /// `provisioned`.
        Provisioned => "provisioned",
        /// `deleting`.
        Deleting => "deleting",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPublicInternetGatewaysParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[network_id\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListPublicInternetGatewaysParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListPublicInternetGatewaysParamsPage>,
}

/// Generated from the OpenAPI schema for `ListPublicInternetGatewaysParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPublicInternetGatewaysParamsFilter {
    /// The associated network id to filter on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_id: Option<String>,
}

/// Generated from the OpenAPI schema for `ListPublicInternetGatewaysParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPublicInternetGatewaysParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `PublicInternetGatewayCreate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PublicInternetGatewayCreate {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// A user specified name for the interface.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The id of the network associated with the interface.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_id: Option<String>,
    /// The publically accessible ip for this interface.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_ip: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The region interface is deployed to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<InterfaceStatus>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `PublicInternetGatewayRead`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PublicInternetGatewayRead {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// A user specified name for the interface.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The id of the network associated with the interface.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_id: Option<String>,
    /// The publically accessible ip for this interface.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_ip: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The region interface is deployed to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<InterfaceStatus>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}
