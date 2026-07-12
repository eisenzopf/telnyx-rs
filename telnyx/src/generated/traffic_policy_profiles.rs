//! `Traffic Policy Profiles` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Traffic Policy Profiles` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct TrafficPolicyProfilesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> TrafficPolicyProfilesApi<'a> {
    /// Get all traffic policy profiles
    ///
    /// `GET /traffic_policy_profiles`
    pub fn get_traffic_policy_profiles(
        &self,
        params: GetTrafficPolicyProfilesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<TrafficPolicyProfile>> {
        self.client
            .op_body(http::Method::GET, "/traffic_policy_profiles")
            .query(&params)
    }

    /// Create a traffic policy profile
    ///
    /// `POST /traffic_policy_profiles`
    pub fn create_traffic_policy_profile(
        &self,
        body: CreateTrafficPolicyProfileBody,
    ) -> crate::ApiRequest<'a, TrafficPolicyProfile> {
        self.client
            .op_data(http::Method::POST, "/traffic_policy_profiles")
            .json(&body)
    }

    /// Get all available traffic policy profile services
    ///
    /// `GET /traffic_policy_profiles/services`
    pub fn get_traffic_policy_profile_services(
        &self,
        params: GetTrafficPolicyProfileServicesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<WirelessPcrfService>> {
        self.client
            .op_body(http::Method::GET, "/traffic_policy_profiles/services")
            .query(&params)
    }

    /// Get a traffic policy profile
    ///
    /// `GET /traffic_policy_profiles/{id}`
    pub fn get_traffic_policy_profile(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, TrafficPolicyProfile> {
        self.client.op_data(
            http::Method::GET,
            format!("/traffic_policy_profiles/{}", crate::transport::pct(id)),
        )
    }

    /// Update a traffic policy profile
    ///
    /// `PATCH /traffic_policy_profiles/{id}`
    pub fn update_traffic_policy_profile(
        &self,
        id: &str,
        body: UpdateTrafficPolicyProfileBody,
    ) -> crate::ApiRequest<'a, TrafficPolicyProfile> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/traffic_policy_profiles/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete a traffic policy profile
    ///
    /// `DELETE /traffic_policy_profiles/{id}`
    pub fn delete_traffic_policy_profile(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, DeleteTrafficPolicyProfileResponseData> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/traffic_policy_profiles/{}", crate::transport::pct(id)),
        )
    }
}

/// Generated from the OpenAPI schema for `CreateTrafficPolicyProfileBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateTrafficPolicyProfileBody {
    /// Array of domain names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domains: Option<Vec<String>>,
    /// Array of IP ranges in CIDR notation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_ranges: Option<Vec<String>>,
    /// Bandwidth limit in kbps. Must be 512 or 1024.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit_bw_kbps: Option<i64>,
    /// Array of PCEF service IDs to include in the profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub services: Option<Vec<String>>,
    /// The type of the traffic policy profile.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<CreateTrafficPolicyProfileBodyType>,
}

crate::open_enum! {
    /// The type of the traffic policy profile.
    pub enum CreateTrafficPolicyProfileBodyType {
        /// `whitelist`.
        Whitelist => "whitelist",
        /// `blacklist`.
        Blacklist => "blacklist",
    }
}

/// Generated from the OpenAPI schema for `DeleteTrafficPolicyProfileResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DeleteTrafficPolicyProfileResponseData {
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetTrafficPolicyProfileServicesParams {
    /// The page number to load.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// The size of the page.
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Filter services by group.
    #[serde(rename = "filter[group]", skip_serializing_if = "Option::is_none")]
    pub filter_group: Option<String>,
    /// Filter services by name.
    #[serde(rename = "filter[name]", skip_serializing_if = "Option::is_none")]
    pub filter_name: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetTrafficPolicyProfilesParams {
    /// The page number to load.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// The size of the page.
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Filter by traffic policy profile type.
    #[serde(rename = "filter[type]", skip_serializing_if = "Option::is_none")]
    pub filter_type: Option<GetTrafficPolicyProfilesParamsFilterType>,
    /// Filter by service ID.
    #[serde(rename = "filter[service]", skip_serializing_if = "Option::is_none")]
    pub filter_service: Option<String>,
    /// Sorts traffic policy profiles by the given field. Defaults to ascending order unless field is prefixed with a minus sign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<GetTrafficPolicyProfilesParamsSort>,
}

crate::open_enum! {
    /// Values of `GetTrafficPolicyProfilesParamsFilterType` (open enum).
    pub enum GetTrafficPolicyProfilesParamsFilterType {
        /// `whitelist`.
        Whitelist => "whitelist",
        /// `blacklist`.
        Blacklist => "blacklist",
        /// `throttling`.
        Throttling => "throttling",
    }
}

crate::open_enum! {
    /// Values of `GetTrafficPolicyProfilesParamsSort` (open enum).
    pub enum GetTrafficPolicyProfilesParamsSort {
        /// `service`.
        Service => "service",
        /// `type`.
        Type => "type",
    }
}

/// Generated from the OpenAPI schema for `TrafficPolicyProfile`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TrafficPolicyProfile {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Array of domain names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domains: Option<Vec<String>>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Array of IP ranges in CIDR notation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_ranges: Option<Vec<String>>,
    /// Bandwidth limit in kbps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit_bw_kbps: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Array of PCEF service IDs included in the profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub services: Option<Vec<String>>,
    /// The type of the traffic policy profile.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<TrafficPolicyProfileType>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// The type of the traffic policy profile.
    pub enum TrafficPolicyProfileType {
        /// `whitelist`.
        Whitelist => "whitelist",
        /// `blacklist`.
        Blacklist => "blacklist",
        /// `throttling`.
        Throttling => "throttling",
    }
}

/// Generated from the OpenAPI schema for `UpdateTrafficPolicyProfileBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateTrafficPolicyProfileBody {
    /// Array of domain names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domains: Option<Vec<String>>,
    /// Array of IP ranges in CIDR notation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_ranges: Option<Vec<String>>,
    /// Bandwidth limit in kbps. Must be 512 or 1024, or null to remove.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit_bw_kbps: Option<i64>,
    /// Array of PCEF service IDs to include in the profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub services: Option<Vec<String>>,
    /// The type of the traffic policy profile.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<UpdateTrafficPolicyProfileBodyType>,
}

crate::open_enum! {
    /// The type of the traffic policy profile.
    pub enum UpdateTrafficPolicyProfileBodyType {
        /// `whitelist`.
        Whitelist => "whitelist",
        /// `blacklist`.
        Blacklist => "blacklist",
        /// `throttling`.
        Throttling => "throttling",
    }
}

/// Generated from the OpenAPI schema for `WirelessPcrfService`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WirelessPcrfService {
    /// The group the service belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// The service identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The name of the service.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_type: Option<String>,
}
