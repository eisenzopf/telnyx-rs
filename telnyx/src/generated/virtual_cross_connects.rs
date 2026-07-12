//! `Virtual Cross Connects` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Virtual Cross Connects` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct VirtualCrossConnectsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> VirtualCrossConnectsApi<'a> {
    /// List all Virtual Cross Connects
    ///
    /// `GET /virtual_cross_connects`
    pub fn list_virtual_cross_connects(
        &self,
        params: ListVirtualCrossConnectsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<VirtualCrossConnectCombined>> {
        self.client
            .op_body(http::Method::GET, "/virtual_cross_connects")
            .query(&params)
    }

    /// Create a Virtual Cross Connect
    ///
    /// `POST /virtual_cross_connects`
    pub fn create_virtual_cross_connect(
        &self,
        body: VirtualCrossConnectCreate,
    ) -> crate::ApiRequest<'a, VirtualCrossConnectCombined> {
        self.client
            .op_data(http::Method::POST, "/virtual_cross_connects")
            .json(&body)
    }

    /// Retrieve a Virtual Cross Connect
    ///
    /// `GET /virtual_cross_connects/{id}`
    pub fn get_virtual_cross_connect(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, VirtualCrossConnectCombined> {
        self.client.op_data(
            http::Method::GET,
            format!("/virtual_cross_connects/{}", crate::transport::pct(id)),
        )
    }

    /// Update the Virtual Cross Connect
    ///
    /// `PATCH /virtual_cross_connects/{id}`
    pub fn update_virtual_cross_connect(
        &self,
        id: &str,
        body: VirtualCrossConnectPatch,
    ) -> crate::ApiRequest<'a, VirtualCrossConnectCombined> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/virtual_cross_connects/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete a Virtual Cross Connect
    ///
    /// `DELETE /virtual_cross_connects/{id}`
    pub fn delete_virtual_cross_connect(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, VirtualCrossConnectCombined> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/virtual_cross_connects/{}", crate::transport::pct(id)),
        )
    }

    /// List Virtual Cross Connect Cloud Coverage
    ///
    /// `GET /virtual_cross_connects_coverage`
    pub fn list_virtual_cross_connect_coverage(
        &self,
        params: ListVirtualCrossConnectCoverageParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<VirtualCrossConnectCoverage>> {
        self.client
            .op_body(http::Method::GET, "/virtual_cross_connects_coverage")
            .query(&params)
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
pub struct ListVirtualCrossConnectCoverageParams {
    /// Consolidated filters parameter (deepObject style). Originally: filters\[available_bandwidth\]\[contains\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<ListVirtualCrossConnectCoverageParamsFilters>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[cloud_provider\], filter\[cloud_provider_region\], filter\[location.region\], filter\[location.site\], filter\[location.pop\], filter\[location.code\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListVirtualCrossConnectCoverageParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListVirtualCrossConnectCoverageParamsPage>,
}

/// Generated from the OpenAPI schema for `ListVirtualCrossConnectCoverageParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListVirtualCrossConnectCoverageParamsFilter {
    /// The Virtual Private Cloud provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud_provider: Option<ListVirtualCrossConnectCoverageParamsFilterCloudProvider>,
    /// The region of specific cloud provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud_provider_region: Option<String>,
    /// The code of associated location to filter on.
    #[serde(rename = "location.code", skip_serializing_if = "Option::is_none")]
    pub location_code: Option<String>,
    /// The POP of associated location to filter on.
    #[serde(rename = "location.pop", skip_serializing_if = "Option::is_none")]
    pub location_pop: Option<String>,
    /// The region of associated location to filter on.
    #[serde(rename = "location.region", skip_serializing_if = "Option::is_none")]
    pub location_region: Option<String>,
    /// The site of associated location to filter on.
    #[serde(rename = "location.site", skip_serializing_if = "Option::is_none")]
    pub location_site: Option<String>,
}

crate::open_enum! {
    /// The Virtual Private Cloud provider.
    pub enum ListVirtualCrossConnectCoverageParamsFilterCloudProvider {
        /// `aws`.
        Aws => "aws",
        /// `azure`.
        Azure => "azure",
        /// `gce`.
        Gce => "gce",
    }
}

/// Generated from the OpenAPI schema for `ListVirtualCrossConnectCoverageParamsFilters`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListVirtualCrossConnectCoverageParamsFilters {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_bandwidth: Option<serde_json::Value>,
}

/// Generated from the OpenAPI schema for `ListVirtualCrossConnectCoverageParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListVirtualCrossConnectCoverageParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListVirtualCrossConnectsParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[network_id\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListVirtualCrossConnectsParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListVirtualCrossConnectsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListVirtualCrossConnectsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListVirtualCrossConnectsParamsFilter {
    /// The associated network id to filter on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_id: Option<String>,
}

/// Generated from the OpenAPI schema for `ListVirtualCrossConnectsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListVirtualCrossConnectsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `NetappsLocation`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NetappsLocation {
    /// Location code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Human readable name of location.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Point of presence of location.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pop: Option<String>,
    /// Identifies the geographical region of location.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// Site of location.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site: Option<String>,
}

/// Generated from the OpenAPI schema for `VirtualCrossConnectCombined`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VirtualCrossConnectCombined {
    /// The desired throughput in Megabits per Second (Mbps) for your Virtual Cross Connect.\<br /\>\<br /\>The available bandwidths can be found using the /virtual_cross_connect_regions endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bandwidth_mbps: Option<f64>,
    /// The Border Gateway Protocol (BGP) Autonomous System Number (ASN). If null, value will be assigned by Telnyx.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bgp_asn: Option<f64>,
    /// The Virtual Private Cloud with which you would like to establish a cross connect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud_provider: Option<VirtualCrossConnectCombinedCloudProvider>,
    /// The region where your Virtual Private Cloud hosts are located.\<br /\>\<br /\>The available regions can be found using the /virtual_cross_connect_regions endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud_provider_region: Option<String>,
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
    /// The authentication key for BGP peer configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_bgp_key: Option<String>,
    /// The identifier for your Virtual Private Cloud. The number will be different based upon your Cloud provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_cloud_account_id: Option<String>,
    /// The IP address assigned for your side of the Virtual Cross Connect.\<br /\>\<br /\>If none is provided, one will be generated for you.\<br /\>\<br /\>This value should be null for GCE as Google will only inform you of your assigned IP once the connection has been accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_cloud_ip: Option<String>,
    /// Indicates whether the primary circuit is enabled. Setting this to `false` will disable the circuit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_enabled: Option<bool>,
    /// Whether the primary BGP route is being announced.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_routing_announcement: Option<bool>,
    /// The IP address assigned to the Telnyx side of the Virtual Cross Connect.\<br /\>\<br /\>If none is provided, one will be generated for you.\<br /\>\<br /\>This value should be null for GCE as Google will only inform you of your assigned IP once the connection has been accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_telnyx_ip: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<VirtualCrossConnectCombinedRegion>,
    /// The region the interface should be deployed to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_code: Option<String>,
    /// The authentication key for BGP peer configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_bgp_key: Option<String>,
    /// The identifier for your Virtual Private Cloud. The number will be different based upon your Cloud provider.\<br /\>\<br /\>This attribute is only necessary for GCE.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_cloud_account_id: Option<String>,
    /// The IP address assigned for your side of the Virtual Cross Connect.\<br /\>\<br /\>If none is provided, one will be generated for you.\<br /\>\<br /\>This value should be null for GCE as Google will only inform you of your assigned IP once the connection has been accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_cloud_ip: Option<String>,
    /// Indicates whether the secondary circuit is enabled. Setting this to `false` will disable the circuit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_enabled: Option<bool>,
    /// Whether the secondary BGP route is being announced.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_routing_announcement: Option<bool>,
    /// The IP address assigned to the Telnyx side of the Virtual Cross Connect.\<br /\>\<br /\>If none is provided, one will be generated for you.\<br /\>\<br /\>This value should be null for GCE as Google will only inform you of your assigned IP once the connection has been accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_telnyx_ip: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<InterfaceStatus>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// The Virtual Private Cloud with which you would like to establish a cross connect.
    pub enum VirtualCrossConnectCombinedCloudProvider {
        /// `aws`.
        Aws => "aws",
        /// `azure`.
        Azure => "azure",
        /// `gce`.
        Gce => "gce",
    }
}

/// Generated from the OpenAPI schema for `VirtualCrossConnectCombinedRegion`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VirtualCrossConnectCombinedRegion {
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

/// Generated from the OpenAPI schema for `VirtualCrossConnectCoverage`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VirtualCrossConnectCoverage {
    /// The available throughput in Megabits per Second (Mbps) for your Virtual Cross Connect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_bandwidth: Option<Vec<f64>>,
    /// The Virtual Private Cloud with which you would like to establish a cross connect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud_provider: Option<VirtualCrossConnectCoverageCloudProvider>,
    /// The region where your Virtual Private Cloud hosts are located. Should be identical to how the cloud provider names region, i.e. us-east-1 for AWS but Frankfurt for Azure
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud_provider_region: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<NetappsLocation>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}

crate::open_enum! {
    /// The Virtual Private Cloud with which you would like to establish a cross connect.
    pub enum VirtualCrossConnectCoverageCloudProvider {
        /// `aws`.
        Aws => "aws",
        /// `azure`.
        Azure => "azure",
        /// `gce`.
        Gce => "gce",
    }
}

/// Generated from the OpenAPI schema for `VirtualCrossConnectCreate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VirtualCrossConnectCreate {
    /// The desired throughput in Megabits per Second (Mbps) for your Virtual Cross Connect.\<br /\>\<br /\>The available bandwidths can be found using the /virtual_cross_connect_regions endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bandwidth_mbps: Option<f64>,
    /// The Border Gateway Protocol (BGP) Autonomous System Number (ASN). If null, value will be assigned by Telnyx.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bgp_asn: Option<f64>,
    /// The Virtual Private Cloud with which you would like to establish a cross connect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud_provider: Option<VirtualCrossConnectCreateCloudProvider>,
    /// The region where your Virtual Private Cloud hosts are located.\<br /\>\<br /\>The available regions can be found using the /virtual_cross_connect_regions endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud_provider_region: Option<String>,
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
    /// The authentication key for BGP peer configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_bgp_key: Option<String>,
    /// The identifier for your Virtual Private Cloud. The number will be different based upon your Cloud provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_cloud_account_id: Option<String>,
    /// The IP address assigned for your side of the Virtual Cross Connect.\<br /\>\<br /\>If none is provided, one will be generated for you.\<br /\>\<br /\>This value should be null for GCE as Google will only inform you of your assigned IP once the connection has been accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_cloud_ip: Option<String>,
    /// Indicates whether the primary circuit is enabled. Setting this to `false` will disable the circuit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_enabled: Option<bool>,
    /// The IP address assigned to the Telnyx side of the Virtual Cross Connect.\<br /\>\<br /\>If none is provided, one will be generated for you.\<br /\>\<br /\>This value should be null for GCE as Google will only inform you of your assigned IP once the connection has been accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_telnyx_ip: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The region the interface should be deployed to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_code: Option<String>,
    /// The authentication key for BGP peer configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_bgp_key: Option<String>,
    /// The identifier for your Virtual Private Cloud. The number will be different based upon your Cloud provider.\<br /\>\<br /\>This attribute is only necessary for GCE.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_cloud_account_id: Option<String>,
    /// The IP address assigned for your side of the Virtual Cross Connect.\<br /\>\<br /\>If none is provided, one will be generated for you.\<br /\>\<br /\>This value should be null for GCE as Google will only inform you of your assigned IP once the connection has been accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_cloud_ip: Option<String>,
    /// Indicates whether the secondary circuit is enabled. Setting this to `false` will disable the circuit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_enabled: Option<bool>,
    /// The IP address assigned to the Telnyx side of the Virtual Cross Connect.\<br /\>\<br /\>If none is provided, one will be generated for you.\<br /\>\<br /\>This value should be null for GCE as Google will only inform you of your assigned IP once the connection has been accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_telnyx_ip: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<InterfaceStatus>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// The Virtual Private Cloud with which you would like to establish a cross connect.
    pub enum VirtualCrossConnectCreateCloudProvider {
        /// `aws`.
        Aws => "aws",
        /// `azure`.
        Azure => "azure",
        /// `gce`.
        Gce => "gce",
    }
}

/// Generated from the OpenAPI schema for `VirtualCrossConnectPatch`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VirtualCrossConnectPatch {
    /// The IP address assigned for your side of the Virtual Cross Connect.\<br /\>\<br /\>If none is provided, one will be generated for you.\<br /\>\<br /\>This value can not be patched once the VXC has bene provisioned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_cloud_ip: Option<String>,
    /// Indicates whether the primary circuit is enabled. Setting this to `false` will disable the circuit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_enabled: Option<bool>,
    /// Whether the primary BGP route is being announced.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_routing_announcement: Option<bool>,
    /// The IP address assigned for your side of the Virtual Cross Connect.\<br /\>\<br /\>If none is provided, one will be generated for you.\<br /\>\<br /\>This value can not be patched once the VXC has bene provisioned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_cloud_ip: Option<String>,
    /// Indicates whether the secondary circuit is enabled. Setting this to `false` will disable the circuit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_enabled: Option<bool>,
    /// Whether the secondary BGP route is being announced.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_routing_announcement: Option<bool>,
}
