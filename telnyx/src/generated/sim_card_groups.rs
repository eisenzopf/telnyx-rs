//! `SIM Card Groups` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `SIM Card Groups` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct SimCardGroupsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> SimCardGroupsApi<'a> {
    /// Request Private Wireless Gateway removal from SIM card group
    ///
    /// `POST /sim_card_groups/{id}/actions/remove_private_wireless_gateway`
    pub fn remove_sim_card_group_private_wireless_gateway(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, SimCardGroupAction> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/sim_card_groups/{}/actions/remove_private_wireless_gateway",
                crate::transport::pct(id)
            ),
        )
    }

    /// Request Wireless Blocklist removal from SIM card group
    ///
    /// `POST /sim_card_groups/{id}/actions/remove_wireless_blocklist`
    pub fn remove_wireless_blocklist_for_sim_card_group(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, SimCardGroupAction> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/sim_card_groups/{}/actions/remove_wireless_blocklist",
                crate::transport::pct(id)
            ),
        )
    }

    /// Request Private Wireless Gateway assignment for SIM card group
    ///
    /// `POST /sim_card_groups/{id}/actions/set_private_wireless_gateway`
    pub fn set_private_wireless_gateway_for_sim_card_group(
        &self,
        id: &str,
        body: SetPrivateWirelessGatewayForSimCardGroupBody,
    ) -> crate::ApiRequest<'a, SimCardGroupAction> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/sim_card_groups/{}/actions/set_private_wireless_gateway",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }

    /// Request Wireless Blocklist assignment for SIM card group
    ///
    /// `POST /sim_card_groups/{id}/actions/set_wireless_blocklist`
    pub fn set_wireless_blocklist_for_sim_card_group(
        &self,
        id: &str,
        body: SetWirelessBlocklistForSimCardGroupBody,
    ) -> crate::ApiRequest<'a, SimCardGroupAction> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/sim_card_groups/{}/actions/set_wireless_blocklist",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `SetPrivateWirelessGatewayForSimCardGroupBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SetPrivateWirelessGatewayForSimCardGroupBody {
    /// The identification of the related Private Wireless Gateway resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private_wireless_gateway_id: Option<String>,
}

/// Generated from the OpenAPI schema for `SetWirelessBlocklistForSimCardGroupBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SetWirelessBlocklistForSimCardGroupBody {
    /// The identification of the related Wireless Blocklist resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wireless_blocklist_id: Option<String>,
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
