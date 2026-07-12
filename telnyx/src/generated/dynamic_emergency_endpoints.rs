//! `Dynamic Emergency Endpoints` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Dynamic Emergency Endpoints` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct DynamicEmergencyEndpointsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> DynamicEmergencyEndpointsApi<'a> {
    /// List dynamic emergency endpoints
    ///
    /// `GET /dynamic_emergency_endpoints`
    pub fn list_dynamic_emergency_endpoints(
        &self,
        params: ListDynamicEmergencyEndpointsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<DynamicEmergencyEndpoint>> {
        self.client
            .op_body(http::Method::GET, "/dynamic_emergency_endpoints")
            .query(&params)
    }

    /// Create a dynamic emergency endpoint.
    ///
    /// `POST /dynamic_emergency_endpoints`
    pub fn create_dynamic_emergency_endpoint(
        &self,
        body: DynamicEmergencyEndpoint,
    ) -> crate::ApiRequest<'a, DynamicEmergencyEndpoint> {
        self.client
            .op_data(http::Method::POST, "/dynamic_emergency_endpoints")
            .json(&body)
    }

    /// Get a dynamic emergency endpoint
    ///
    /// `GET /dynamic_emergency_endpoints/{id}`
    pub fn get_dynamic_emergency_endpoint(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, DynamicEmergencyEndpoint> {
        self.client.op_data(
            http::Method::GET,
            format!("/dynamic_emergency_endpoints/{}", crate::transport::pct(id)),
        )
    }

    /// Delete a dynamic emergency endpoint
    ///
    /// `DELETE /dynamic_emergency_endpoints/{id}`
    pub fn delete_dynamic_emergency_endpoint(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, DynamicEmergencyEndpoint> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/dynamic_emergency_endpoints/{}", crate::transport::pct(id)),
        )
    }
}

/// Generated from the OpenAPI schema for `DynamicEmergencyEndpoint`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DynamicEmergencyEndpoint {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callback_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caller_name: Option<String>,
    /// ISO 8601 formatted date of when the resource was created
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// An id of a currently active dynamic emergency location.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_emergency_address_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_from_id: Option<String>,
    /// Status of dynamic emergency address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<DynamicEmergencyEndpointStatus>,
    /// ISO 8601 formatted date of when the resource was last updated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Status of dynamic emergency address
    pub enum DynamicEmergencyEndpointStatus {
        /// `pending`.
        Pending => "pending",
        /// `activated`.
        Activated => "activated",
        /// `rejected`.
        Rejected => "rejected",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListDynamicEmergencyEndpointsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListDynamicEmergencyEndpointsParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[status\], filter\[country_code\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListDynamicEmergencyEndpointsParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListDynamicEmergencyEndpointsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListDynamicEmergencyEndpointsParamsFilter {
    /// Filter by country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Filter by status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListDynamicEmergencyEndpointsParamsFilterStatus>,
}

crate::open_enum! {
    /// Filter by status.
    pub enum ListDynamicEmergencyEndpointsParamsFilterStatus {
        /// `pending`.
        Pending => "pending",
        /// `activated`.
        Activated => "activated",
        /// `rejected`.
        Rejected => "rejected",
    }
}

/// Generated from the OpenAPI schema for `ListDynamicEmergencyEndpointsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListDynamicEmergencyEndpointsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}
