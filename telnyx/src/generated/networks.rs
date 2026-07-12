//! `Networks` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Networks` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct NetworksApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> NetworksApi<'a> {
    /// List all Networks
    ///
    /// `GET /networks`
    pub fn list_networks(
        &self,
        params: ListNetworksParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<Network>> {
        self.client
            .op_body(http::Method::GET, "/networks")
            .query(&params)
    }

    /// Create a Network
    ///
    /// `POST /networks`
    pub fn create_network(&self, body: NetworkCreate) -> crate::ApiRequest<'a, Network> {
        self.client
            .op_data(http::Method::POST, "/networks")
            .json(&body)
    }

    /// Retrieve a Network
    ///
    /// `GET /networks/{id}`
    pub fn get_network(&self, id: &str) -> crate::ApiRequest<'a, Network> {
        self.client.op_data(
            http::Method::GET,
            format!("/networks/{}", crate::transport::pct(id)),
        )
    }

    /// Update a Network
    ///
    /// `PATCH /networks/{id}`
    pub fn update_network(&self, id: &str, body: NetworkCreate) -> crate::ApiRequest<'a, Network> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/networks/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete a Network
    ///
    /// `DELETE /networks/{id}`
    pub fn delete_network(&self, id: &str) -> crate::ApiRequest<'a, Network> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/networks/{}", crate::transport::pct(id)),
        )
    }

    /// Get Default Gateway status.
    ///
    /// `GET /networks/{id}/default_gateway`
    pub fn get_default_gateway(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, crate::ListResponse<DefaultGateway>> {
        self.client.op_body(
            http::Method::GET,
            format!("/networks/{}/default_gateway", crate::transport::pct(id)),
        )
    }

    /// Create Default Gateway.
    ///
    /// `POST /networks/{id}/default_gateway`
    pub fn create_default_gateway(
        &self,
        id: &str,
        body: DefaultGateway,
    ) -> crate::ApiRequest<'a, crate::ListResponse<DefaultGateway>> {
        self.client
            .op_body(
                http::Method::POST,
                format!("/networks/{}/default_gateway", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete Default Gateway.
    ///
    /// `DELETE /networks/{id}/default_gateway`
    pub fn delete_default_gateway(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, crate::ListResponse<DefaultGateway>> {
        self.client.op_body(
            http::Method::DELETE,
            format!("/networks/{}/default_gateway", crate::transport::pct(id)),
        )
    }

    /// List all Interfaces for a Network.
    ///
    /// `GET /networks/{id}/network_interfaces`
    pub fn list_network_interfaces(
        &self,
        id: &str,
        params: ListNetworkInterfacesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<NetworkInterface>> {
        self.client
            .op_body(
                http::Method::GET,
                format!("/networks/{}/network_interfaces", crate::transport::pct(id)),
            )
            .query(&params)
    }
}

/// Generated from the OpenAPI schema for `DefaultGateway`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DefaultGateway {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Network ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<InterfaceStatus>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Wireguard peer ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wireguard_peer_id: Option<String>,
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
pub struct ListNetworkInterfacesParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[name\], filter\[type\], filter\[status\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListNetworkInterfacesParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListNetworkInterfacesParamsPage>,
}

/// Generated from the OpenAPI schema for `ListNetworkInterfacesParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNetworkInterfacesParamsFilter {
    /// The interface name to filter on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The interface status to filter on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<InterfaceStatus>,
    /// The interface type to filter on.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
}

/// Generated from the OpenAPI schema for `ListNetworkInterfacesParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNetworkInterfacesParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNetworksParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[name\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListNetworksParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListNetworksParamsPage>,
}

/// Generated from the OpenAPI schema for `ListNetworksParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNetworksParamsFilter {
    /// The network name to filter on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Generated from the OpenAPI schema for `ListNetworksParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNetworksParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `Network`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Network {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// A user specified name for the network.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `NetworkCreate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NetworkCreate {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// A user specified name for the network.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `NetworkInterface`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NetworkInterface {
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
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<NetworkInterfaceRegion>,
    /// The region interface is deployed to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<InterfaceStatus>,
    /// Identifies the type of the interface.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `NetworkInterfaceRegion`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NetworkInterfaceRegion {
    /// Region code of the interface.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Region name of the interface.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}
