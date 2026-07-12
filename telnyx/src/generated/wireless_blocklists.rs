//! `Wireless Blocklists` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Wireless Blocklists` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct WirelessBlocklistsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> WirelessBlocklistsApi<'a> {
    /// Get all possible wireless blocklist values
    ///
    /// `GET /wireless_blocklist_values`
    pub fn wireless_blocklists_get_all(
        &self,
        params: WirelessBlocklistsGetAllParams,
    ) -> crate::ApiRequest<'a, serde_json::Value> {
        self.client
            .op_data(http::Method::GET, "/wireless_blocklist_values")
            .query(&params)
    }

    /// Get all Wireless Blocklists
    ///
    /// `GET /wireless_blocklists`
    pub fn get_wireless_blocklists_gateways(
        &self,
        params: GetWirelessBlocklistsGatewaysParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<WirelessBlocklist>> {
        self.client
            .op_body(http::Method::GET, "/wireless_blocklists")
            .query(&params)
    }

    /// Create a Wireless Blocklist
    ///
    /// `POST /wireless_blocklists`
    pub fn create_wireless_blocklist(
        &self,
        body: CreateWirelessBlocklistBody,
    ) -> crate::ApiRequest<'a, WirelessBlocklist> {
        self.client
            .op_data(http::Method::POST, "/wireless_blocklists")
            .json(&body)
    }

    /// Get a Wireless Blocklist
    ///
    /// `GET /wireless_blocklists/{id}`
    pub fn get_wireless_blocklist(&self, id: &str) -> crate::ApiRequest<'a, WirelessBlocklist> {
        self.client.op_data(
            http::Method::GET,
            format!("/wireless_blocklists/{}", crate::transport::pct(id)),
        )
    }

    /// Update a Wireless Blocklist
    ///
    /// `PATCH /wireless_blocklists/{id}`
    pub fn update_wireless_blocklist(
        &self,
        id: &str,
        body: UpdateWirelessBlocklistBody,
    ) -> crate::ApiRequest<'a, WirelessBlocklist> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/wireless_blocklists/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete a Wireless Blocklist
    ///
    /// `DELETE /wireless_blocklists/{id}`
    pub fn delete_wireless_blocklist(&self, id: &str) -> crate::ApiRequest<'a, WirelessBlocklist> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/wireless_blocklists/{}", crate::transport::pct(id)),
        )
    }
}

/// Generated from the OpenAPI schema for `CreateWirelessBlocklistBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateWirelessBlocklistBody {
    /// The name of the Wireless Blocklist.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The type of wireless blocklist.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<CreateWirelessBlocklistBodyType>,
    /// Values to block. The values here depend on the `type` of Wireless Blocklist.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<serde_json::Value>>,
}

crate::open_enum! {
    /// The type of wireless blocklist.
    pub enum CreateWirelessBlocklistBodyType {
        /// `country`.
        Country => "country",
        /// `mcc`.
        Mcc => "mcc",
        /// `plmn`.
        Plmn => "plmn",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetWirelessBlocklistsGatewaysParams {
    /// The page number to load.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// The size of the page.
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// The name of the Wireless Blocklist.
    #[serde(rename = "filter[name]", skip_serializing_if = "Option::is_none")]
    pub filter_name: Option<String>,
    /// When the Private Wireless Gateway was last updated.
    #[serde(rename = "filter[type]", skip_serializing_if = "Option::is_none")]
    pub filter_type: Option<String>,
    /// Values to filter on (inclusive).
    #[serde(rename = "filter[values]", skip_serializing_if = "Option::is_none")]
    pub filter_values: Option<String>,
}

/// Generated from the OpenAPI schema for `UpdateWirelessBlocklistBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateWirelessBlocklistBody {
    /// The name of the Wireless Blocklist.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Values to block. The values here depend on the `type` of Wireless Blocklist.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<serde_json::Value>>,
}

/// Generated from the OpenAPI schema for `WirelessBlocklist`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WirelessBlocklist {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The wireless blocklist name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The type of the wireless blocklist.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<WirelessBlocklistType>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Values to block. The values here depend on the `type` of Wireless Blocklist.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<serde_json::Value>>,
}

crate::open_enum! {
    /// The type of the wireless blocklist.
    pub enum WirelessBlocklistType {
        /// `country`.
        Country => "country",
        /// `mcc`.
        Mcc => "mcc",
        /// `plmn`.
        Plmn => "plmn",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct WirelessBlocklistsGetAllParams {
    /// The Wireless Blocklist type for which to list possible values (e.g., `country`, `mcc`, `plmn`).
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<WirelessBlocklistsGetAllParamsType>,
}

crate::open_enum! {
    /// Values of `WirelessBlocklistsGetAllParamsType` (open enum).
    pub enum WirelessBlocklistsGetAllParamsType {
        /// `country`.
        Country => "country",
        /// `mcc`.
        Mcc => "mcc",
        /// `plmn`.
        Plmn => "plmn",
    }
}
