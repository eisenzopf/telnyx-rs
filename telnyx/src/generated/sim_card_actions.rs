//! `SIM Card Actions` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `SIM Card Actions` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct SimCardActionsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> SimCardActionsApi<'a> {
    /// List bulk SIM card actions
    ///
    /// `GET /bulk_sim_card_actions`
    pub fn list_bulk_sim_card_actions(
        &self,
        params: ListBulkSimCardActionsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<BulkSimCardActionDetailed>> {
        self.client
            .op_body(http::Method::GET, "/bulk_sim_card_actions")
            .query(&params)
    }

    /// Get bulk SIM card action details
    ///
    /// `GET /bulk_sim_card_actions/{id}`
    pub fn get_bulk_sim_card_action(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, BulkSimCardActionDetailed> {
        self.client.op_data(
            http::Method::GET,
            format!("/bulk_sim_card_actions/{}", crate::transport::pct(id)),
        )
    }

    /// List SIM card actions
    ///
    /// `GET /sim_card_actions`
    pub fn list_sim_card_actions(
        &self,
        params: ListSimCardActionsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<SimCardAction>> {
        self.client
            .op_body(http::Method::GET, "/sim_card_actions")
            .query(&params)
    }

    /// Get SIM card action details
    ///
    /// `GET /sim_card_actions/{id}`
    pub fn get_sim_card_action(&self, id: &str) -> crate::ApiRequest<'a, SimCardAction> {
        self.client.op_data(
            http::Method::GET,
            format!("/sim_card_actions/{}", crate::transport::pct(id)),
        )
    }
}

/// Generated from the OpenAPI schema for `BulkSimCardActionDetailed`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BulkSimCardActionDetailed {
    /// The action type. It can be one of the following: \<br/\> \<ul\> \<li\>\<code\>bulk_disable_voice\</code\> - disable voice for every SIM Card in a SIM Card Group.\</li\> \<li\>\<code\>bulk_enable_voice\</code\> - enable voice for every SIM Card in a SIM Card Group.\</li\> \<li\>\<code\>bulk_set_publi…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_type: Option<BulkSimCardActionDetailedActionType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<WirelessCreatedAt>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<WirelessId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// A JSON object representation of the bulk action payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_card_actions_summary: Option<Vec<SimCardActionsSummary>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<WirelessUpdatedAt>,
}

crate::open_enum! {
    /// The action type. It can be one of the following: \<br/\> \<ul\> \<li\>\<code\>bulk_disable_voice\</code\> - disable voice for every SIM Card in a SIM Card Group.\</li\> \<li\>\<code\>bulk_enable_voice\</code\> - enable voice for every SIM Card in a SIM Card Group.\</li\> \<li\>\<code\>bulk_set_publi…
    pub enum BulkSimCardActionDetailedActionType {
        /// `bulk_disable_voice`.
        BulkDisableVoice => "bulk_disable_voice",
        /// `bulk_enable_voice`.
        BulkEnableVoice => "bulk_enable_voice",
        /// `bulk_set_public_ips`.
        BulkSetPublicIps => "bulk_set_public_ips",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListBulkSimCardActionsParams {
    /// The page number to load.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// The size of the page.
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Filter by action type.
    #[serde(
        rename = "filter[action_type]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_action_type: Option<ListBulkSimCardActionsParamsFilterActionType>,
}

crate::open_enum! {
    /// Values of `ListBulkSimCardActionsParamsFilterActionType` (open enum).
    pub enum ListBulkSimCardActionsParamsFilterActionType {
        /// `bulk_disable_voice`.
        BulkDisableVoice => "bulk_disable_voice",
        /// `bulk_enable_voice`.
        BulkEnableVoice => "bulk_enable_voice",
        /// `bulk_set_public_ips`.
        BulkSetPublicIps => "bulk_set_public_ips",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListSimCardActionsParams {
    /// Consolidated filter parameter for SIM card actions (deepObject style). Originally: filter\[sim_card_id\], filter\[status\], filter\[bulk_sim_card_action_id\], filter\[action_type\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListSimCardActionsParamsFilter>,
    /// Consolidated pagination parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListSimCardActionsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListSimCardActionsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListSimCardActionsParamsFilter {
    /// Filter by action type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_type: Option<ListSimCardActionsParamsFilterActionType>,
    /// Filter by a bulk SIM card action ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bulk_sim_card_action_id: Option<String>,
    /// A valid SIM card ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_card_id: Option<String>,
    /// Filter by a specific status of the resource's lifecycle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListSimCardActionsParamsFilterStatus>,
}

crate::open_enum! {
    /// Filter by action type.
    pub enum ListSimCardActionsParamsFilterActionType {
        /// `enable`.
        Enable => "enable",
        /// `enable_standby_sim_card`.
        EnableStandbySimCard => "enable_standby_sim_card",
        /// `disable`.
        Disable => "disable",
        /// `set_standby`.
        SetStandby => "set_standby",
        /// `remove_public_ip`.
        RemovePublicIp => "remove_public_ip",
        /// `set_public_ip`.
        SetPublicIp => "set_public_ip",
    }
}

crate::open_enum! {
    /// Filter by a specific status of the resource's lifecycle.
    pub enum ListSimCardActionsParamsFilterStatus {
        /// `in-progress`.
        InProgress => "in-progress",
        /// `completed`.
        Completed => "completed",
        /// `failed`.
        Failed => "failed",
    }
}

/// Generated from the OpenAPI schema for `ListSimCardActionsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListSimCardActionsParamsPage {
    /// The page number to load.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// This object represents a SIM card action. It allows tracking the current status of an operation that impacts the SIM card.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimCardAction {
    /// The operation type. It can be one of the following: \<br/\> \<ul\> \<li\>\<code\>enable\</code\> - move the SIM card to the \<code\>enabled\</code\> status\</li\> \<li\>\<code\>enable_standby_sim_card\</code\> - move a SIM card previously on the \<code\>standby\</code\> status to the \<code\>enabled…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_type: Option<SimCardActionActionType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<WirelessCreatedAt>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<WirelessId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// A JSON object representation of the action params.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// The related SIM card identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_card_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<SimCardActionStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<WirelessUpdatedAt>,
}

crate::open_enum! {
    /// The operation type. It can be one of the following: \<br/\> \<ul\> \<li\>\<code\>enable\</code\> - move the SIM card to the \<code\>enabled\</code\> status\</li\> \<li\>\<code\>enable_standby_sim_card\</code\> - move a SIM card previously on the \<code\>standby\</code\> status to the \<code\>enabled…
    pub enum SimCardActionActionType {
        /// `enable`.
        Enable => "enable",
        /// `enable_standby_sim_card`.
        EnableStandbySimCard => "enable_standby_sim_card",
        /// `disable`.
        Disable => "disable",
        /// `set_standby`.
        SetStandby => "set_standby",
    }
}

/// Generated from the OpenAPI schema for `SimCardActionStatus`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimCardActionStatus {
    /// It describes why the SIM card action is in the current status. This will be \<code\>null\</code\> for self-explanatory statuses, such as \<code\>in-progress\</code\> and \<code\>completed\</code\> but will include further information on statuses like \<code\>interrupted\</code\> and \<code\>failed\<…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The current status of the SIM card action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<SimCardActionStatusValue>,
}

crate::open_enum! {
    /// The current status of the SIM card action.
    pub enum SimCardActionStatusValue {
        /// `in-progress`.
        InProgress => "in-progress",
        /// `completed`.
        Completed => "completed",
        /// `failed`.
        Failed => "failed",
        /// `interrupted`.
        Interrupted => "interrupted",
    }
}

/// Generated from the OpenAPI schema for `SimCardActionsSummary`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimCardActionsSummary {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<SimCardActionsSummaryStatus>,
}

crate::open_enum! {
    /// Values of `SimCardActionsSummaryStatus` (open enum).
    pub enum SimCardActionsSummaryStatus {
        /// `in-progress`.
        InProgress => "in-progress",
        /// `completed`.
        Completed => "completed",
        /// `failed`.
        Failed => "failed",
        /// `interrupted`.
        Interrupted => "interrupted",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type WirelessCreatedAt = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type WirelessId = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type WirelessUpdatedAt = serde_json::Value;
