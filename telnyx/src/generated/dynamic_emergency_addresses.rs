//! `Dynamic Emergency Addresses` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Dynamic Emergency Addresses` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct DynamicEmergencyAddressesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> DynamicEmergencyAddressesApi<'a> {
    /// List dynamic emergency addresses
    ///
    /// `GET /dynamic_emergency_addresses`
    pub fn list_dynamic_emergency_addresses(
        &self,
        params: ListDynamicEmergencyAddressesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<DynamicEmergencyAddress>> {
        self.client
            .op_body(http::Method::GET, "/dynamic_emergency_addresses")
            .query(&params)
    }

    /// Create a dynamic emergency address.
    ///
    /// `POST /dynamic_emergency_addresses`
    pub fn create_dynamic_emergency_address(
        &self,
        body: DynamicEmergencyAddress,
    ) -> crate::ApiRequest<'a, DynamicEmergencyAddress> {
        self.client
            .op_data(http::Method::POST, "/dynamic_emergency_addresses")
            .json(&body)
    }

    /// Get a dynamic emergency address
    ///
    /// `GET /dynamic_emergency_addresses/{id}`
    pub fn get_dynamic_emergency_address(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, DynamicEmergencyAddress> {
        self.client.op_data(
            http::Method::GET,
            format!("/dynamic_emergency_addresses/{}", crate::transport::pct(id)),
        )
    }

    /// Delete a dynamic emergency address
    ///
    /// `DELETE /dynamic_emergency_addresses/{id}`
    pub fn delete_dynamic_emergency_address(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, DynamicEmergencyAddress> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/dynamic_emergency_addresses/{}", crate::transport::pct(id)),
        )
    }
}

/// Generated from the OpenAPI schema for `DynamicEmergencyAddress`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DynamicEmergencyAddress {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub administrative_area: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<DynamicEmergencyAddressCountryCode>,
    /// ISO 8601 formatted date of when the resource was created
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_address: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub house_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub house_suffix: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locality: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Unique location reference string to be used in SIP INVITE from / p-asserted headers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_geolocation_id: Option<String>,
    /// Status of dynamic emergency address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<DynamicEmergencyAddressStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_post_directional: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_pre_directional: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_suffix: Option<String>,
    /// ISO 8601 formatted date of when the resource was last updated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Values of `DynamicEmergencyAddressCountryCode` (open enum).
    pub enum DynamicEmergencyAddressCountryCode {
        /// `US`.
        Us => "US",
        /// `CA`.
        Ca => "CA",
        /// `PR`.
        Pr => "PR",
    }
}

crate::open_enum! {
    /// Status of dynamic emergency address
    pub enum DynamicEmergencyAddressStatus {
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
pub struct ListDynamicEmergencyAddressesParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[status\], filter\[country_code\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListDynamicEmergencyAddressesParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListDynamicEmergencyAddressesParamsPage>,
}

/// Generated from the OpenAPI schema for `ListDynamicEmergencyAddressesParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListDynamicEmergencyAddressesParamsFilter {
    /// Filter by country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Filter by status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListDynamicEmergencyAddressesParamsFilterStatus>,
}

crate::open_enum! {
    /// Filter by status.
    pub enum ListDynamicEmergencyAddressesParamsFilterStatus {
        /// `pending`.
        Pending => "pending",
        /// `activated`.
        Activated => "activated",
        /// `rejected`.
        Rejected => "rejected",
    }
}

/// Generated from the OpenAPI schema for `ListDynamicEmergencyAddressesParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListDynamicEmergencyAddressesParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}
