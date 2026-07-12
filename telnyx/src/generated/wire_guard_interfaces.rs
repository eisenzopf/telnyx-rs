//! `WireGuard Interfaces` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `WireGuard Interfaces` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct WireGuardInterfacesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> WireGuardInterfacesApi<'a> {
    /// List all WireGuard Interfaces
    ///
    /// `GET /wireguard_interfaces`
    pub fn list_wireguard_interfaces(
        &self,
        params: ListWireguardInterfacesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<WireguardInterfaceRead>> {
        self.client
            .op_body(http::Method::GET, "/wireguard_interfaces")
            .query(&params)
    }

    /// Create a WireGuard Interface
    ///
    /// `POST /wireguard_interfaces`
    pub fn create_wireguard_interface(
        &self,
        body: WireguardInterfaceCreate,
    ) -> crate::ApiRequest<'a, WireguardInterfaceRead> {
        self.client
            .op_data(http::Method::POST, "/wireguard_interfaces")
            .json(&body)
    }

    /// Retrieve a WireGuard Interfaces
    ///
    /// `GET /wireguard_interfaces/{id}`
    pub fn get_wireguard_interface(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, WireguardInterfaceRead> {
        self.client.op_data(
            http::Method::GET,
            format!("/wireguard_interfaces/{}", crate::transport::pct(id)),
        )
    }

    /// Delete a WireGuard Interface
    ///
    /// `DELETE /wireguard_interfaces/{id}`
    pub fn delete_wireguard_interface(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, WireguardInterfaceRead> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/wireguard_interfaces/{}", crate::transport::pct(id)),
        )
    }

    /// List all WireGuard Peers
    ///
    /// `GET /wireguard_peers`
    pub fn list_wireguard_peers(
        &self,
        params: ListWireguardPeersParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<WireguardPeer>> {
        self.client
            .op_body(http::Method::GET, "/wireguard_peers")
            .query(&params)
    }

    /// Create a WireGuard Peer
    ///
    /// `POST /wireguard_peers`
    pub fn create_wireguard_peer(
        &self,
        body: WireguardPeerCreate,
    ) -> crate::ApiRequest<'a, WireguardPeer> {
        self.client
            .op_data(http::Method::POST, "/wireguard_peers")
            .json(&body)
    }

    /// Retrieve the WireGuard Peer
    ///
    /// `GET /wireguard_peers/{id}`
    pub fn get_wireguard_peer(&self, id: &str) -> crate::ApiRequest<'a, WireguardPeer> {
        self.client.op_data(
            http::Method::GET,
            format!("/wireguard_peers/{}", crate::transport::pct(id)),
        )
    }

    /// Update the WireGuard Peer
    ///
    /// `PATCH /wireguard_peers/{id}`
    pub fn update_wireguard_peer(
        &self,
        id: &str,
        body: WireguardPeerPatch,
    ) -> crate::ApiRequest<'a, WireguardPeer> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/wireguard_peers/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete the WireGuard Peer
    ///
    /// `DELETE /wireguard_peers/{id}`
    pub fn delete_wireguard_peer(&self, id: &str) -> crate::ApiRequest<'a, WireguardPeer> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/wireguard_peers/{}", crate::transport::pct(id)),
        )
    }

    /// Retrieve Wireguard config template for Peer
    ///
    /// `GET /wireguard_peers/{id}/config`
    pub fn get_wireguard_peer_config(&self, id: &str) -> crate::ApiRequest<'a, NetappsErrors> {
        self.client.op_body(
            http::Method::GET,
            format!("/wireguard_peers/{}/config", crate::transport::pct(id)),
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
pub struct ListWireguardInterfacesParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[network_id\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListWireguardInterfacesParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListWireguardInterfacesParamsPage>,
}

/// Generated from the OpenAPI schema for `ListWireguardInterfacesParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListWireguardInterfacesParamsFilter {
    /// The associated network id to filter on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_id: Option<String>,
}

/// Generated from the OpenAPI schema for `ListWireguardInterfacesParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListWireguardInterfacesParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListWireguardPeersParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[wireguard_interface_id\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListWireguardPeersParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListWireguardPeersParamsPage>,
}

/// Generated from the OpenAPI schema for `ListWireguardPeersParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListWireguardPeersParamsFilter {
    /// The id of the associated WireGuard interface to filter on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wireguard_interface_id: Option<String>,
}

/// Generated from the OpenAPI schema for `ListWireguardPeersParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListWireguardPeersParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `NetappsError`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NetappsError {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<NetappsErrorSource>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Generated from the OpenAPI schema for `NetappsErrorSource`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NetappsErrorSource {
    /// Indicates which query parameter caused the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameter: Option<String>,
    /// JSON pointer (RFC6901) to the offending entity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pointer: Option<String>,
}

/// Generated from the OpenAPI schema for `NetappsErrors`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NetappsErrors {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<NetappsError>>,
}

/// Generated from the OpenAPI schema for `WireguardInterfaceCreate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WireguardInterfaceCreate {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Enable SIP traffic forwarding over VPN interface.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_sip_trunking: Option<bool>,
    /// The Telnyx WireGuard peers `Peer.endpoint` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// A user specified name for the interface.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The id of the network associated with the interface.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_id: Option<String>,
    /// The Telnyx WireGuard peers `Peer.PublicKey`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_key: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The region the interface should be deployed to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<InterfaceStatus>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `WireguardInterfaceRead`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WireguardInterfaceRead {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Enable SIP traffic forwarding over VPN interface.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_sip_trunking: Option<bool>,
    /// The Telnyx WireGuard peers `Peer.endpoint` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// A user specified name for the interface.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The id of the network associated with the interface.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_id: Option<String>,
    /// The Telnyx WireGuard peers `Peer.PublicKey`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_key: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<WireguardInterfaceReadRegion>,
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

/// Generated from the OpenAPI schema for `WireguardInterfaceReadRegion`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WireguardInterfaceReadRegion {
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

/// Generated from the OpenAPI schema for `WireguardPeer`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WireguardPeer {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// ISO 8601 formatted date-time indicating when peer sent traffic last time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen: Option<String>,
    /// Your WireGuard `Interface.PrivateKey`.<br /\>\<br /\>This attribute is only ever utlised if, on POST, you do NOT provide your own `public_key`. In which case, a new Public and Private key pair will be generated for you. When your `private_key` is returned, you must save this immediately as we do not…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private_key: Option<String>,
    /// The WireGuard `PublicKey`.<br /\>\<br /\>If you do not provide a Public Key, a new Public and Private key pair will be generated for you.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_key: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// The id of the wireguard interface associated with the peer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wireguard_interface_id: Option<String>,
}

/// Generated from the OpenAPI schema for `WireguardPeerCreate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WireguardPeerCreate {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// ISO 8601 formatted date-time indicating when peer sent traffic last time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen: Option<String>,
    /// Your WireGuard `Interface.PrivateKey`.<br /\>\<br /\>This attribute is only ever utlised if, on POST, you do NOT provide your own `public_key`. In which case, a new Public and Private key pair will be generated for you. When your `private_key` is returned, you must save this immediately as we do not…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private_key: Option<String>,
    /// The WireGuard `PublicKey`.<br /\>\<br /\>If you do not provide a Public Key, a new Public and Private key pair will be generated for you.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_key: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// The id of the wireguard interface associated with the peer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wireguard_interface_id: Option<String>,
}

/// Generated from the OpenAPI schema for `WireguardPeerPatch`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WireguardPeerPatch {
    /// The WireGuard `PublicKey`.<br /\>\<br /\>If you do not provide a Public Key, a new Public and Private key pair will be generated for you.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_key: Option<String>,
}
