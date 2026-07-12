//! `Private Wireless Gateways` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Private Wireless Gateways` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct PrivateWirelessGatewaysApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> PrivateWirelessGatewaysApi<'a> {
    /// Get all Private Wireless Gateways
    ///
    /// `GET /private_wireless_gateways`
    pub fn get_private_wireless_gateways(
        &self,
        params: GetPrivateWirelessGatewaysParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PrivateWirelessGateway>> {
        self.client
            .op_body(http::Method::GET, "/private_wireless_gateways")
            .query(&params)
    }

    /// Create a Private Wireless Gateway
    ///
    /// `POST /private_wireless_gateways`
    pub fn create_private_wireless_gateway(
        &self,
        body: CreatePrivateWirelessGatewayBody,
    ) -> crate::ApiRequest<'a, PrivateWirelessGateway> {
        self.client
            .op_data(http::Method::POST, "/private_wireless_gateways")
            .json(&body)
    }

    /// Get a Private Wireless Gateway
    ///
    /// `GET /private_wireless_gateways/{id}`
    pub fn get_private_wireless_gateway(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, PrivateWirelessGateway> {
        self.client.op_data(
            http::Method::GET,
            format!("/private_wireless_gateways/{}", crate::transport::pct(id)),
        )
    }

    /// Delete a Private Wireless Gateway
    ///
    /// `DELETE /private_wireless_gateways/{id}`
    pub fn delete_wireless_gateway(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, PrivateWirelessGateway> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/private_wireless_gateways/{}", crate::transport::pct(id)),
        )
    }
}

/// Generated from the OpenAPI schema for `CreatePrivateWirelessGatewayBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreatePrivateWirelessGatewayBody {
    /// The private wireless gateway name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The identification of the related network resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_id: Option<String>,
    /// The code of the region where the private wireless gateway will be assigned. A list of available regions can be found at the regions endpoint
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_code: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetPrivateWirelessGatewaysParams {
    /// The page number to load.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// The size of the page.
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// The name of the Private Wireless Gateway.
    #[serde(rename = "filter[name]", skip_serializing_if = "Option::is_none")]
    pub filter_name: Option<String>,
    /// The IP address range of the Private Wireless Gateway.
    #[serde(rename = "filter[ip_range]", skip_serializing_if = "Option::is_none")]
    pub filter_ip_range: Option<String>,
    /// The name of the region where the Private Wireless Gateway is deployed.
    #[serde(
        rename = "filter[region_code]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_region_code: Option<String>,
    /// Private Wireless Gateway resource creation date.
    #[serde(rename = "filter[created_at]", skip_serializing_if = "Option::is_none")]
    pub filter_created_at: Option<String>,
    /// When the Private Wireless Gateway was last updated.
    #[serde(rename = "filter[updated_at]", skip_serializing_if = "Option::is_none")]
    pub filter_updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `PrivateWirelessGateway`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PrivateWirelessGateway {
    /// A list of the resources that have been assigned to the Private Wireless Gateway.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assigned_resources: Option<Vec<PwgAssignedResourcesSummary>>,
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// IP block used to assign IPs to the SIM cards in the Private Wireless Gateway.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_range: Option<String>,
    /// The private wireless gateway name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The identification of the related network resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The name of the region where the Private Wireless Gateway is deployed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<PrivateWirelessGatewayStatus>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// The current status or failure details of the Private Wireless Gateway.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PrivateWirelessGatewayStatus {
    /// This attribute is an error code (`https://developers.telnyx.com/development/api-fundamentals/api-errors`) related to the failure reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    /// This attribute provides a human-readable explanation of why a failure happened.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_description: Option<String>,
    /// The current status or failure details of the Private Wireless Gateway. \<ul\> \<li\>\<code\>provisioning\</code\> - the Private Wireless Gateway is being provisioned.\</li\> \<li\>\<code\>provisioned\</code\> - the Private Wireless Gateway was provisioned and able to receive connections.\</li\> \<li…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<PrivateWirelessGatewayStatusValue>,
}

crate::open_enum! {
    /// The current status or failure details of the Private Wireless Gateway. \<ul\> \<li\>\<code\>provisioning\</code\> - the Private Wireless Gateway is being provisioned.\</li\> \<li\>\<code\>provisioned\</code\> - the Private Wireless Gateway was provisioned and able to receive connections.\</li\> \<li…
    pub enum PrivateWirelessGatewayStatusValue {
        /// `provisioning`.
        Provisioning => "provisioning",
        /// `provisioned`.
        Provisioned => "provisioned",
        /// `failed`.
        Failed => "failed",
        /// `decommissioning`.
        Decommissioning => "decommissioning",
    }
}

/// The summary of the resource that have been assigned to the Private Wireless Gateway.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PwgAssignedResourcesSummary {
    /// The current count of a resource type assigned to the Private Wireless Gateway.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// The type of the resource assigned to the Private Wireless Gateway.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}
