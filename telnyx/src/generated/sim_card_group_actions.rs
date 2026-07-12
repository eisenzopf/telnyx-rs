//! `SIM Card Group Actions` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `SIM Card Group Actions` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct SimCardGroupActionsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> SimCardGroupActionsApi<'a> {
    /// List SIM card group actions
    ///
    /// `GET /sim_card_group_actions`
    pub fn get_sim_card_group_actions(
        &self,
        params: GetSimCardGroupActionsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<SimCardGroupAction>> {
        self.client
            .op_body(http::Method::GET, "/sim_card_group_actions")
            .query(&params)
    }

    /// Get SIM card group action details
    ///
    /// `GET /sim_card_group_actions/{id}`
    pub fn get_sim_card_group_action(&self, id: &str) -> crate::ApiRequest<'a, SimCardGroupAction> {
        self.client.op_data(
            http::Method::GET,
            format!("/sim_card_group_actions/{}", crate::transport::pct(id)),
        )
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetSimCardGroupActionsParams {
    /// The page number to load.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// The size of the page.
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// A valid SIM card group ID.
    #[serde(
        rename = "filter[sim_card_group_id]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_sim_card_group_id: Option<String>,
    /// Filter by a specific status of the resource's lifecycle.
    #[serde(rename = "filter[status]", skip_serializing_if = "Option::is_none")]
    pub filter_status: Option<GetSimCardGroupActionsParamsFilterStatus>,
    /// Filter by action type.
    #[serde(rename = "filter[type]", skip_serializing_if = "Option::is_none")]
    pub filter_type: Option<GetSimCardGroupActionsParamsFilterType>,
}

crate::open_enum! {
    /// Values of `GetSimCardGroupActionsParamsFilterStatus` (open enum).
    pub enum GetSimCardGroupActionsParamsFilterStatus {
        /// `in-progress`.
        InProgress => "in-progress",
        /// `completed`.
        Completed => "completed",
        /// `failed`.
        Failed => "failed",
    }
}

crate::open_enum! {
    /// Values of `GetSimCardGroupActionsParamsFilterType` (open enum).
    pub enum GetSimCardGroupActionsParamsFilterType {
        /// `set_private_wireless_gateway`.
        SetPrivateWirelessGateway => "set_private_wireless_gateway",
        /// `remove_private_wireless_gateway`.
        RemovePrivateWirelessGateway => "remove_private_wireless_gateway",
        /// `set_wireless_blocklist`.
        SetWirelessBlocklist => "set_wireless_blocklist",
        /// `remove_wireless_blocklist`.
        RemoveWirelessBlocklist => "remove_wireless_blocklist",
    }
}

/// This object represents a SIM card group action request. It allows tracking the current status of an operation that impacts the SIM card group and SIM card in it.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimCardGroupAction {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// A JSON object representation of the action params.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<SimCardGroupActionSettings>,
    /// The SIM card group identification.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_card_group_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<SimCardGroupActionStatus>,
    /// Represents the type of the operation requested.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<SimCardGroupActionType>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// A JSON object representation of the action params.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimCardGroupActionSettings {
    /// The identification of the related Private Wireless Gateway resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private_wireless_gateway_id: Option<String>,
}

crate::open_enum! {
    /// Values of `SimCardGroupActionStatus` (open enum).
    pub enum SimCardGroupActionStatus {
        /// `in-progress`.
        InProgress => "in-progress",
        /// `completed`.
        Completed => "completed",
        /// `failed`.
        Failed => "failed",
    }
}

crate::open_enum! {
    /// Represents the type of the operation requested.
    pub enum SimCardGroupActionType {
        /// `set_private_wireless_gateway`.
        SetPrivateWirelessGateway => "set_private_wireless_gateway",
        /// `remove_private_wireless_gateway`.
        RemovePrivateWirelessGateway => "remove_private_wireless_gateway",
        /// `set_wireless_blocklist`.
        SetWirelessBlocklist => "set_wireless_blocklist",
        /// `remove_wireless_blocklist`.
        RemoveWirelessBlocklist => "remove_wireless_blocklist",
    }
}
