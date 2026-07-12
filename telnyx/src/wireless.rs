//! Wireless / IoT: SIM cards and SIM card groups.
//!
//! Entry points: [`Client::sim_cards`](crate::Client::sim_cards) and
//! [`Client::sim_card_groups`](crate::Client::sim_card_groups).

use crate::open_enum;
use crate::pagination::{ListResponse, stream_pages};
use crate::transport::{ApiRequest, pct};
use crate::{Client, Error, impl_page_params};
use futures_util::Stream;
use std::future::IntoFuture;

open_enum! {
    /// Lifecycle state of a SIM card.
    pub enum SimCardStatusValue {
        /// Registered but never enabled.
        Registered => "registered",
        /// Enabled and usable.
        Enabled => "enabled",
        /// Disabled.
        Disabled => "disabled",
        /// Waiting on an enable action.
        Enabling => "enabling",
        /// Waiting on a disable action.
        Disabling => "disabling",
        /// In standby (enabled, not yet attached).
        Standby => "standby",
        /// The SIM's data limit was exceeded.
        DataLimitExceeded => "data_limit_exceeded",
        /// Being deleted.
        Deleting => "deleting",
    }
}

/// A data amount with its unit (e.g. `{"amount": "2048", "unit": "MB"}`).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DataAmount {
    /// The amount (decimal string).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    /// The unit (`MB`, `GB`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

/// A SIM card.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct SimCard {
    /// Identifies the SIM.
    pub id: Option<String>,
    /// Always `"sim_card"`.
    pub record_type: Option<String>,
    /// The ICCID printed on the SIM.
    pub iccid: Option<String>,
    /// The IMSI.
    pub imsi: Option<String>,
    /// The SIM's phone number (MSISDN).
    pub msisdn: Option<String>,
    /// Lifecycle status: `{value, reason}`.
    pub status: Option<SimCardStatus>,
    /// The group this SIM belongs to.
    pub sim_card_group_id: Option<String>,
    /// `physical` or `esim`.
    #[serde(rename = "type")]
    pub sim_type: Option<String>,
    /// eSIM install state, when applicable.
    pub esim_installation_status: Option<String>,
    /// The eUICC id (eSIMs).
    pub eid: Option<String>,
    /// Whether voice service is enabled.
    pub voice_enabled: Option<bool>,
    /// Per-SIM data cap.
    pub data_limit: Option<DataAmount>,
    /// Data used this billing period.
    pub current_billing_period_consumed_data: Option<DataAmount>,
    /// IMEI of the device currently using the SIM.
    pub current_imei: Option<String>,
    /// Mobile country code of the current network.
    pub current_mcc: Option<String>,
    /// Mobile network code of the current network.
    pub current_mnc: Option<String>,
    /// IMEIs allowed to use this SIM.
    pub authorized_imeis: Option<Vec<String>>,
    /// Assigned IPv4, when attached.
    pub ipv4: Option<String>,
    /// Assigned IPv6, when attached.
    pub ipv6: Option<String>,
    /// Live data session state (`connected`, `disconnected`).
    pub live_data_session: Option<String>,
    /// Actions currently in progress on this SIM.
    pub actions_in_progress: Option<bool>,
    /// User tags.
    pub tags: Option<Vec<String>>,
    /// Model version of the record.
    pub version: Option<String>,
    /// Creation time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// A SIM card's status with its reason.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct SimCardStatus {
    /// The state.
    pub value: Option<SimCardStatusValue>,
    /// Why the SIM is in this state.
    pub reason: Option<String>,
}

/// A SIM card group (shared settings + data limits for a fleet).
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct SimCardGroup {
    /// Identifies the group.
    pub id: Option<String>,
    /// Always `"sim_card_group"`.
    pub record_type: Option<String>,
    /// Display name.
    pub name: Option<String>,
    /// Whether this is the account's default group.
    pub default: Option<bool>,
    /// Group-wide data cap.
    pub data_limit: Option<DataAmount>,
    /// Data used by the group this period.
    pub consumed_data: Option<DataAmount>,
    /// Private wireless gateway routing traffic, when set.
    pub private_wireless_gateway_id: Option<String>,
    /// Wireless blocklist applied to the group.
    pub wireless_blocklist_id: Option<String>,
    /// Creation time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Query for [`SimCards::list`](SimCards::list) (`GET /sim_cards`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListSimCardsParams {
    /// Page number (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<u32>,
    /// Page size.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// Filter by group.
    #[serde(
        rename = "filter[sim_card_group_id]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_sim_card_group_id: Option<String>,
    /// Filter by ICCID.
    #[serde(rename = "filter[iccid]", skip_serializing_if = "Option::is_none")]
    pub filter_iccid: Option<String>,
    /// Filter by status.
    #[serde(rename = "filter[status]", skip_serializing_if = "Option::is_none")]
    pub filter_status: Option<Vec<SimCardStatusValue>>,
    /// Filter by tag.
    #[serde(rename = "filter[tags]", skip_serializing_if = "Option::is_none")]
    pub filter_tags: Option<Vec<String>>,
    /// Sort key (`current_billing_period_consumed_data.amount`, …).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
}
impl_page_params!(ListSimCardsParams);

/// Body for [`SimCards::update`](SimCards::update) (`PATCH /sim_cards/{id}`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct UpdateSimCardParams {
    /// Move the SIM to a different group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_card_group_id: Option<String>,
    /// Replace the user tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Set a per-SIM data cap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_limit: Option<DataAmount>,
    /// Restrict usage to these IMEIs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorized_imeis: Option<Vec<String>>,
}

/// Body for SIM-card-group create/update (`POST /sim_card_groups`,
/// `PATCH /sim_card_groups/{id}`). Create requires `name`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct SimCardGroupParams {
    /// Display name. Required on create.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Group-wide data cap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_limit: Option<DataAmount>,
}

impl SimCardGroupParams {
    /// The field the API requires on create.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: Some(name.into()),
            ..Default::default()
        }
    }
}

/// Query for [`SimCardGroups::list`](SimCardGroups::list)
/// (`GET /sim_card_groups`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListSimCardGroupsParams {
    /// Page number (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<u32>,
    /// Page size.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// Filter by name.
    #[serde(rename = "filter[name]", skip_serializing_if = "Option::is_none")]
    pub filter_name: Option<String>,
}
impl_page_params!(ListSimCardGroupsParams);

/// Manage SIM cards. Obtained from
/// [`Client::sim_cards`](crate::Client::sim_cards).
#[derive(Clone, Copy, Debug)]
pub struct SimCards<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> SimCards<'a> {
    /// List SIM cards — one page.
    ///
    /// `GET /sim_cards`
    pub fn list(&self, params: ListSimCardsParams) -> ApiRequest<'a, ListResponse<SimCard>> {
        self.client
            .op_body(http::Method::GET, "/sim_cards")
            .query(&params)
    }

    /// All SIM cards across every page, as a stream.
    pub fn list_stream(
        &self,
        params: ListSimCardsParams,
    ) -> impl Stream<Item = Result<SimCard, Error>> + 'a {
        let this = *self;
        stream_pages(params, move |p| this.list(p).into_future())
    }

    /// Retrieve a SIM card.
    ///
    /// `GET /sim_cards/{id}`
    pub fn get(&self, id: &str) -> ApiRequest<'a, SimCard> {
        self.client
            .op_data(http::Method::GET, format!("/sim_cards/{}", pct(id)))
    }

    /// Update a SIM card.
    ///
    /// `PATCH /sim_cards/{id}`
    pub fn update(&self, id: &str, params: UpdateSimCardParams) -> ApiRequest<'a, SimCard> {
        self.client
            .op_data(http::Method::PATCH, format!("/sim_cards/{}", pct(id)))
            .json(&params)
    }

    /// Deregister a SIM card from the account; returns the deleted resource.
    ///
    /// `DELETE /sim_cards/{id}`
    pub fn delete(&self, id: &str) -> ApiRequest<'a, SimCard> {
        self.client
            .op_data(http::Method::DELETE, format!("/sim_cards/{}", pct(id)))
    }

    /// Enable a SIM (async: poll the returned action / SIM status).
    ///
    /// `POST /sim_cards/{id}/actions/enable`
    pub fn enable(&self, id: &str) -> ApiRequest<'a, serde_json::Value> {
        self.client.op_data(
            http::Method::POST,
            format!("/sim_cards/{}/actions/enable", pct(id)),
        )
    }

    /// Disable a SIM (async: poll the returned action / SIM status).
    ///
    /// `POST /sim_cards/{id}/actions/disable`
    pub fn disable(&self, id: &str) -> ApiRequest<'a, serde_json::Value> {
        self.client.op_data(
            http::Method::POST,
            format!("/sim_cards/{}/actions/disable", pct(id)),
        )
    }
}

/// Manage SIM card groups. Obtained from
/// [`Client::sim_card_groups`](crate::Client::sim_card_groups).
#[derive(Clone, Copy, Debug)]
pub struct SimCardGroups<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> SimCardGroups<'a> {
    /// List groups — one page.
    ///
    /// `GET /sim_card_groups`
    pub fn list(
        &self,
        params: ListSimCardGroupsParams,
    ) -> ApiRequest<'a, ListResponse<SimCardGroup>> {
        self.client
            .op_body(http::Method::GET, "/sim_card_groups")
            .query(&params)
    }

    /// Create a group.
    ///
    /// `POST /sim_card_groups`
    pub fn create(&self, params: SimCardGroupParams) -> ApiRequest<'a, SimCardGroup> {
        self.client
            .op_data(http::Method::POST, "/sim_card_groups")
            .json(&params)
    }

    /// Retrieve a group.
    ///
    /// `GET /sim_card_groups/{id}`
    pub fn get(&self, id: &str) -> ApiRequest<'a, SimCardGroup> {
        self.client
            .op_data(http::Method::GET, format!("/sim_card_groups/{}", pct(id)))
    }

    /// Update a group.
    ///
    /// `PATCH /sim_card_groups/{id}`
    pub fn update(&self, id: &str, params: SimCardGroupParams) -> ApiRequest<'a, SimCardGroup> {
        self.client
            .op_data(http::Method::PATCH, format!("/sim_card_groups/{}", pct(id)))
            .json(&params)
    }

    /// Delete a group; returns the deleted resource.
    ///
    /// `DELETE /sim_card_groups/{id}`
    pub fn delete(&self, id: &str) -> ApiRequest<'a, SimCardGroup> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/sim_card_groups/{}", pct(id)),
        )
    }
}
