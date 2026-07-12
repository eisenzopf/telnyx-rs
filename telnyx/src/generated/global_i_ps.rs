//! `Global IPs` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Global IPs` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct GlobalIPsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> GlobalIPsApi<'a> {
    /// List all Global IP Allowed Ports
    ///
    /// `GET /global_ip_allowed_ports`
    pub fn list_global_ip_allowed_ports(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<GlobalIpAllowedPort>> {
        self.client
            .op_body(http::Method::GET, "/global_ip_allowed_ports")
    }

    /// Global IP Assignment Health Check Metrics
    ///
    /// `GET /global_ip_assignment_health`
    pub fn get_global_ip_assignment_health(
        &self,
        params: GetGlobalIpAssignmentHealthParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<GlobalIpAssignmentHealthMetric>> {
        self.client
            .op_body(http::Method::GET, "/global_ip_assignment_health")
            .query(&params)
    }

    /// List all Global IP assignments
    ///
    /// `GET /global_ip_assignments`
    pub fn list_global_ip_assignments(
        &self,
        params: ListGlobalIpAssignmentsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<GlobalIpAssignment>> {
        self.client
            .op_body(http::Method::GET, "/global_ip_assignments")
            .query(&params)
    }

    /// Create a Global IP assignment
    ///
    /// `POST /global_ip_assignments`
    pub fn create_global_ip_assignment(
        &self,
        body: GlobalIpAssignment,
    ) -> crate::ApiRequest<'a, GlobalIpAssignment> {
        self.client
            .op_data(http::Method::POST, "/global_ip_assignments")
            .json(&body)
    }

    /// Retrieve a Global IP
    ///
    /// `GET /global_ip_assignments/{id}`
    pub fn get_global_ip_assignment(&self, id: &str) -> crate::ApiRequest<'a, GlobalIpAssignment> {
        self.client.op_data(
            http::Method::GET,
            format!("/global_ip_assignments/{}", crate::transport::pct(id)),
        )
    }

    /// Update a Global IP assignment
    ///
    /// `PATCH /global_ip_assignments/{id}`
    pub fn update_global_ip_assignment(
        &self,
        id: &str,
        body: GlobalIpAssignmentUpdate,
    ) -> crate::ApiRequest<'a, GlobalIpAssignment> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/global_ip_assignments/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete a Global IP assignment
    ///
    /// `DELETE /global_ip_assignments/{id}`
    pub fn delete_global_ip_assignment(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, GlobalIpAssignment> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/global_ip_assignments/{}", crate::transport::pct(id)),
        )
    }

    /// Global IP Assignment Usage Metrics
    ///
    /// `GET /global_ip_assignments_usage`
    pub fn get_global_ip_assignment_usage(
        &self,
        params: GetGlobalIpAssignmentUsageParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<GlobalIpAssignmentUsageMetric>> {
        self.client
            .op_body(http::Method::GET, "/global_ip_assignments_usage")
            .query(&params)
    }

    /// List all Global IP Health check types
    ///
    /// `GET /global_ip_health_check_types`
    pub fn list_global_ip_health_check_types(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<GlobalIpHealthCheckType>> {
        self.client
            .op_body(http::Method::GET, "/global_ip_health_check_types")
    }

    /// List all Global IP health checks
    ///
    /// `GET /global_ip_health_checks`
    pub fn list_global_ip_health_checks(
        &self,
        params: ListGlobalIpHealthChecksParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<GlobalIpHealthCheck>> {
        self.client
            .op_body(http::Method::GET, "/global_ip_health_checks")
            .query(&params)
    }

    /// Create a Global IP health check
    ///
    /// `POST /global_ip_health_checks`
    pub fn create_global_ip_health_check(
        &self,
        body: GlobalIpHealthCheck,
    ) -> crate::ApiRequest<'a, GlobalIpHealthCheck> {
        self.client
            .op_data(http::Method::POST, "/global_ip_health_checks")
            .json(&body)
    }

    /// Retrieve a Global IP health check
    ///
    /// `GET /global_ip_health_checks/{id}`
    pub fn get_global_ip_health_check(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, GlobalIpHealthCheck> {
        self.client.op_data(
            http::Method::GET,
            format!("/global_ip_health_checks/{}", crate::transport::pct(id)),
        )
    }

    /// Delete a Global IP health check
    ///
    /// `DELETE /global_ip_health_checks/{id}`
    pub fn delete_global_ip_health_check(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, GlobalIpHealthCheck> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/global_ip_health_checks/{}", crate::transport::pct(id)),
        )
    }

    /// Global IP Latency Metrics
    ///
    /// `GET /global_ip_latency`
    pub fn get_global_ip_latency(
        &self,
        params: GetGlobalIpLatencyParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<GlobalIpLatencyMetric>> {
        self.client
            .op_body(http::Method::GET, "/global_ip_latency")
            .query(&params)
    }

    /// List all Global IP Protocols
    ///
    /// `GET /global_ip_protocols`
    pub fn list_global_ip_protocols(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<GlobalIpProtocol>> {
        self.client
            .op_body(http::Method::GET, "/global_ip_protocols")
    }

    /// Global IP Usage Metrics
    ///
    /// `GET /global_ip_usage`
    pub fn get_global_ip_usage(
        &self,
        params: GetGlobalIpUsageParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<GlobalIpUsageMetric>> {
        self.client
            .op_body(http::Method::GET, "/global_ip_usage")
            .query(&params)
    }

    /// List all Global IPs
    ///
    /// `GET /global_ips`
    pub fn list_global_ips(
        &self,
        params: ListGlobalIpsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<GlobalIp>> {
        self.client
            .op_body(http::Method::GET, "/global_ips")
            .query(&params)
    }

    /// Create a Global IP
    ///
    /// `POST /global_ips`
    pub fn create_global_ip(&self, body: GlobalIp) -> crate::ApiRequest<'a, GlobalIp> {
        self.client
            .op_data(http::Method::POST, "/global_ips")
            .json(&body)
    }

    /// Retrieve a Global IP
    ///
    /// `GET /global_ips/{id}`
    pub fn get_global_ip(&self, id: &str) -> crate::ApiRequest<'a, GlobalIp> {
        self.client.op_data(
            http::Method::GET,
            format!("/global_ips/{}", crate::transport::pct(id)),
        )
    }

    /// Delete a Global IP
    ///
    /// `DELETE /global_ips/{id}`
    pub fn delete_global_ip(&self, id: &str) -> crate::ApiRequest<'a, GlobalIp> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/global_ips/{}", crate::transport::pct(id)),
        )
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetGlobalIpAssignmentHealthParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[global_ip_id\]\[in\], filter\[global_ip_assignment_id\]\[in\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<GetGlobalIpAssignmentHealthParamsFilter>,
}

/// Generated from the OpenAPI schema for `GetGlobalIpAssignmentHealthParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetGlobalIpAssignmentHealthParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_ip_assignment_id: Option<serde_json::Value>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_ip_id: Option<serde_json::Value>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetGlobalIpAssignmentUsageParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[global_ip_assignment_id\]\[in\], filter\[global_ip_id\]\[in\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<GetGlobalIpAssignmentUsageParamsFilter>,
}

/// Generated from the OpenAPI schema for `GetGlobalIpAssignmentUsageParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetGlobalIpAssignmentUsageParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_ip_assignment_id: Option<serde_json::Value>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_ip_id: Option<serde_json::Value>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetGlobalIpLatencyParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[global_ip_id\]\[in\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<GetGlobalIpLatencyParamsFilter>,
}

/// Generated from the OpenAPI schema for `GetGlobalIpLatencyParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetGlobalIpLatencyParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_ip_id: Option<serde_json::Value>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetGlobalIpUsageParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[global_ip_id\]\[in\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<GetGlobalIpUsageParamsFilter>,
}

/// Generated from the OpenAPI schema for `GetGlobalIpUsageParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetGlobalIpUsageParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_ip_id: Option<serde_json::Value>,
}

/// Generated from the OpenAPI schema for `GlobalIp`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIp {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// A user specified description for the address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The Global IP address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    /// A user specified name for the address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// A Global IP ports grouped by protocol code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ports: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpAllowedPort`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpAllowedPort {
    /// First port of a range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_port: Option<i64>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Last port of a range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_port: Option<i64>,
    /// A name for the Global IP ports range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The Global IP Protocol code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protocol_code: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpAssignment`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpAssignment {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Global IP ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_ip_id: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Status of BGP announcement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_announced: Option<bool>,
    /// Wireguard peer is connected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_connected: Option<bool>,
    /// Enable/disable BGP announcement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_in_maintenance: Option<bool>,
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

/// Generated from the OpenAPI schema for `GlobalIpAssignmentHealthMetric`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpAssignmentHealthMetric {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_ip: Option<GlobalIpAssignmentHealthMetricGlobalIp>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_ip_assignment: Option<GlobalIpAssignmentHealthMetricGlobalIpAssignment>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health: Option<GlobalIpAssignmentHealthMetricHealth>,
    /// The timestamp of the metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpAssignmentHealthMetricGlobalIp`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpAssignmentHealthMetricGlobalIp {
    /// Global IP ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The Global IP address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpAssignmentHealthMetricGlobalIpAssignment`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpAssignmentHealthMetricGlobalIpAssignment {
    /// Global IP assignment ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wireguard_peer: Option<GlobalIpAssignmentHealthMetricGlobalIpAssignmentWireguardPeer>,
    /// Wireguard peer ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wireguard_peer_id: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpAssignmentHealthMetricGlobalIpAssignmentWireguardPeer`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpAssignmentHealthMetricGlobalIpAssignmentWireguardPeer {
    /// The IP address of the interface.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    /// A user specified name for the interface.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpAssignmentHealthMetricHealth`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpAssignmentHealthMetricHealth {
    /// The number of failed health checks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fail: Option<f64>,
    /// The number of successful health checks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pass: Option<f64>,
}

/// Generated from the OpenAPI schema for `GlobalIpAssignmentUpdate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpAssignmentUpdate {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Global IP ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_ip_id: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Status of BGP announcement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_announced: Option<bool>,
    /// Wireguard peer is connected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_connected: Option<bool>,
    /// Enable/disable BGP announcement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_in_maintenance: Option<bool>,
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

/// Generated from the OpenAPI schema for `GlobalIpAssignmentUsageMetric`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpAssignmentUsageMetric {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_ip: Option<GlobalIpAssignmentUsageMetricGlobalIp>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_ip_assignment: Option<GlobalIpAssignmentUsageMetricGlobalIpAssignment>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub received: Option<GlobalIpAssignmentUsageMetricReceived>,
    /// The timestamp of the metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transmitted: Option<GlobalIpAssignmentUsageMetricTransmitted>,
}

/// Generated from the OpenAPI schema for `GlobalIpAssignmentUsageMetricGlobalIp`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpAssignmentUsageMetricGlobalIp {
    /// Global IP ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The Global IP address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpAssignmentUsageMetricGlobalIpAssignment`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpAssignmentUsageMetricGlobalIpAssignment {
    /// Global IP assignment ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wireguard_peer: Option<GlobalIpAssignmentUsageMetricGlobalIpAssignmentWireguardPeer>,
    /// Wireguard peer ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wireguard_peer_id: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpAssignmentUsageMetricGlobalIpAssignmentWireguardPeer`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpAssignmentUsageMetricGlobalIpAssignmentWireguardPeer {
    /// The IP address of the interface.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    /// A user specified name for the interface.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpAssignmentUsageMetricReceived`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpAssignmentUsageMetricReceived {
    /// The amount of data received.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// The unit of the amount of data received.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpAssignmentUsageMetricTransmitted`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpAssignmentUsageMetricTransmitted {
    /// The amount of data transmitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// The unit of the amount of data transmitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpHealthCheck`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpHealthCheck {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Global IP ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_ip_id: Option<String>,
    /// A Global IP health check params.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health_check_params: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// The Global IP health check type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health_check_type: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpHealthCheckType`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpHealthCheckType {
    /// Global IP Health check params.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health_check_params: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Global IP Health check type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health_check_type: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpLatencyMetric`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpLatencyMetric {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_ip: Option<GlobalIpLatencyMetricGlobalIp>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mean_latency: Option<GlobalIpLatencyMetricMeanLatency>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percentile_latency: Option<GlobalIpLatencyMetricPercentileLatency>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prober_location: Option<GlobalIpLatencyMetricProberLocation>,
    /// The timestamp of the metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpLatencyMetricGlobalIp`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpLatencyMetricGlobalIp {
    /// Global IP ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The Global IP address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpLatencyMetricMeanLatency`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpLatencyMetricMeanLatency {
    /// The average latency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// The unit of the average latency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpLatencyMetricPercentileLatency`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpLatencyMetricPercentileLatency {
    /// Undocumented by the spec.
    #[serde(rename = "0", skip_serializing_if = "Option::is_none")]
    pub n0: Option<GlobalIpLatencyMetricPercentileLatencyN0>,
    /// Undocumented by the spec.
    #[serde(rename = "100", skip_serializing_if = "Option::is_none")]
    pub n100: Option<GlobalIpLatencyMetricPercentileLatencyN100>,
    /// Undocumented by the spec.
    #[serde(rename = "25", skip_serializing_if = "Option::is_none")]
    pub n25: Option<GlobalIpLatencyMetricPercentileLatencyN25>,
    /// Undocumented by the spec.
    #[serde(rename = "50", skip_serializing_if = "Option::is_none")]
    pub n50: Option<GlobalIpLatencyMetricPercentileLatencyN50>,
    /// Undocumented by the spec.
    #[serde(rename = "75", skip_serializing_if = "Option::is_none")]
    pub n75: Option<GlobalIpLatencyMetricPercentileLatencyN75>,
    /// Undocumented by the spec.
    #[serde(rename = "90", skip_serializing_if = "Option::is_none")]
    pub n90: Option<GlobalIpLatencyMetricPercentileLatencyN90>,
    /// Undocumented by the spec.
    #[serde(rename = "99", skip_serializing_if = "Option::is_none")]
    pub n99: Option<GlobalIpLatencyMetricPercentileLatencyN99>,
}

/// Generated from the OpenAPI schema for `GlobalIpLatencyMetricPercentileLatencyN0`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpLatencyMetricPercentileLatencyN0 {
    /// The minimum latency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// The unit of the minimum latency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpLatencyMetricPercentileLatencyN100`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpLatencyMetricPercentileLatencyN100 {
    /// The maximum latency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// The unit of the maximum latency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpLatencyMetricPercentileLatencyN25`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpLatencyMetricPercentileLatencyN25 {
    /// The 25th percentile latency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// The unit of the 25th percentile latency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpLatencyMetricPercentileLatencyN50`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpLatencyMetricPercentileLatencyN50 {
    /// The 50th percentile latency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// The unit of the 50th percentile latency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpLatencyMetricPercentileLatencyN75`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpLatencyMetricPercentileLatencyN75 {
    /// The 75th percentile latency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// The unit of the 75th percentile latency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpLatencyMetricPercentileLatencyN90`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpLatencyMetricPercentileLatencyN90 {
    /// The 90th percentile latency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// The unit of the 90th percentile latency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpLatencyMetricPercentileLatencyN99`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpLatencyMetricPercentileLatencyN99 {
    /// The 99th percentile latency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// The unit of the 99th percentile latency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpLatencyMetricProberLocation`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpLatencyMetricProberLocation {
    /// Location ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Latitude.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lat: Option<f64>,
    /// Longitude.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lon: Option<f64>,
    /// Location name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpProtocol`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpProtocol {
    /// The Global IP Protocol code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// A name for Global IP Protocol.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpUsageMetric`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpUsageMetric {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_ip: Option<GlobalIpUsageMetricGlobalIp>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub received: Option<GlobalIpUsageMetricReceived>,
    /// The timestamp of the metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transmitted: Option<GlobalIpUsageMetricTransmitted>,
}

/// Generated from the OpenAPI schema for `GlobalIpUsageMetricGlobalIp`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpUsageMetricGlobalIp {
    /// Global IP ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The Global IP address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpUsageMetricReceived`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpUsageMetricReceived {
    /// The amount of data received.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// The unit of the amount of data received.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

/// Generated from the OpenAPI schema for `GlobalIpUsageMetricTransmitted`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalIpUsageMetricTransmitted {
    /// The amount of data transmitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// The unit of the amount of data transmitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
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
pub struct ListGlobalIpAssignmentsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListGlobalIpAssignmentsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListGlobalIpAssignmentsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListGlobalIpAssignmentsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListGlobalIpHealthChecksParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListGlobalIpHealthChecksParamsPage>,
}

/// Generated from the OpenAPI schema for `ListGlobalIpHealthChecksParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListGlobalIpHealthChecksParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListGlobalIpsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListGlobalIpsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListGlobalIpsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListGlobalIpsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}
