//! `SIM Cards` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `SIM Cards` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct SimCardsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> SimCardsApi<'a> {
    /// Purchase eSIMs
    ///
    /// `POST /actions/purchase/esims`
    pub fn purchase_e_sim(
        &self,
        body: ESimPurchase,
    ) -> crate::ApiRequest<'a, crate::ListResponse<SimpleSimCard>> {
        self.client
            .op_body(http::Method::POST, "/actions/purchase/esims")
            .json(&body)
    }

    /// Register SIM cards
    ///
    /// `POST /actions/register/sim_cards`
    pub fn register_sim_cards(
        &self,
        body: SimCardRegistration,
    ) -> crate::ApiRequest<'a, crate::ListResponse<SimpleSimCard>> {
        self.client
            .op_body(http::Method::POST, "/actions/register/sim_cards")
            .json(&body)
    }

    /// List SIM card data usage notifications
    ///
    /// `GET /sim_card_data_usage_notifications`
    pub fn list_data_usage_notifications(
        &self,
        params: ListDataUsageNotificationsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<SimCardDataUsageNotification>> {
        self.client
            .op_body(http::Method::GET, "/sim_card_data_usage_notifications")
            .query(&params)
    }

    /// Create a new SIM card data usage notification
    ///
    /// `POST /sim_card_data_usage_notifications`
    pub fn post_sim_card_data_usage_notification(
        &self,
        body: PostSimCardDataUsageNotificationBody,
    ) -> crate::ApiRequest<'a, SimCardDataUsageNotification> {
        self.client
            .op_data(http::Method::POST, "/sim_card_data_usage_notifications")
            .json(&body)
    }

    /// Get a single SIM card data usage notification
    ///
    /// `GET /sim_card_data_usage_notifications/{id}`
    pub fn get_sim_card_data_usage_notification(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, SimCardDataUsageNotification> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/sim_card_data_usage_notifications/{}",
                crate::transport::pct(id)
            ),
        )
    }

    /// Updates information for a SIM Card Data Usage Notification
    ///
    /// `PATCH /sim_card_data_usage_notifications/{id}`
    pub fn patch_sim_card_data_usage_notification(
        &self,
        id: &str,
        body: SimCardDataUsageNotification,
    ) -> crate::ApiRequest<'a, SimCardDataUsageNotification> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!(
                    "/sim_card_data_usage_notifications/{}",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }

    /// Delete SIM card data usage notifications
    ///
    /// `DELETE /sim_card_data_usage_notifications/{id}`
    pub fn delete_sim_card_data_usage_notifications(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, SimCardDataUsageNotification> {
        self.client.op_data(
            http::Method::DELETE,
            format!(
                "/sim_card_data_usage_notifications/{}",
                crate::transport::pct(id)
            ),
        )
    }

    /// Request bulk disabling voice on SIM cards.
    ///
    /// `POST /sim_cards/actions/bulk_disable_voice`
    pub fn disable_voice_bulk(
        &self,
        body: DisableVoiceBulkBody,
    ) -> crate::ApiRequest<'a, BulkSimCardAction> {
        self.client
            .op_data(http::Method::POST, "/sim_cards/actions/bulk_disable_voice")
            .json(&body)
    }

    /// Request bulk enabling voice on SIM cards.
    ///
    /// `POST /sim_cards/actions/bulk_enable_voice`
    pub fn enable_voice_bulk(
        &self,
        body: EnableVoiceBulkBody,
    ) -> crate::ApiRequest<'a, BulkSimCardAction> {
        self.client
            .op_data(http::Method::POST, "/sim_cards/actions/bulk_enable_voice")
            .json(&body)
    }

    /// Request bulk setting SIM card public IPs.
    ///
    /// `POST /sim_cards/actions/bulk_set_public_ips`
    pub fn set_public_i_ps_bulk(
        &self,
        body: SetPublicIPsBulkBody,
    ) -> crate::ApiRequest<'a, BulkSimCardAction> {
        self.client
            .op_data(http::Method::POST, "/sim_cards/actions/bulk_set_public_ips")
            .json(&body)
    }

    /// Validate SIM cards registration codes
    ///
    /// `POST /sim_cards/actions/validate_registration_codes`
    pub fn validate_registration_codes(
        &self,
        body: ValidateRegistrationCodesBody,
    ) -> crate::ApiRequest<'a, crate::ListResponse<SimCardRegistrationCodeValidation>> {
        self.client
            .op_body(
                http::Method::POST,
                "/sim_cards/actions/validate_registration_codes",
            )
            .json(&body)
    }

    /// Request removing a SIM card public IP
    ///
    /// `POST /sim_cards/{id}/actions/remove_public_ip`
    pub fn remove_sim_card_public_ip(&self, id: &str) -> crate::ApiRequest<'a, SimCardAction> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/sim_cards/{}/actions/remove_public_ip",
                crate::transport::pct(id)
            ),
        )
    }

    /// Request setting a SIM card public IP
    ///
    /// `POST /sim_cards/{id}/actions/set_public_ip`
    pub fn set_sim_card_public_ip(
        &self,
        id: &str,
        params: SetSimCardPublicIpParams,
    ) -> crate::ApiRequest<'a, SimCardAction> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/sim_cards/{}/actions/set_public_ip",
                    crate::transport::pct(id)
                ),
            )
            .query(&params)
    }

    /// Request setting a SIM card to standby
    ///
    /// `POST /sim_cards/{id}/actions/set_standby`
    pub fn set_sim_card_standby(&self, id: &str) -> crate::ApiRequest<'a, SimCardAction> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/sim_cards/{}/actions/set_standby",
                crate::transport::pct(id)
            ),
        )
    }

    /// Get activation code for an eSIM
    ///
    /// `GET /sim_cards/{id}/activation_code`
    pub fn get_sim_card_activation_code(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, SimCardActivationCode> {
        self.client.op_data(
            http::Method::GET,
            format!("/sim_cards/{}/activation_code", crate::transport::pct(id)),
        )
    }

    /// Get SIM card device details
    ///
    /// `GET /sim_cards/{id}/device_details`
    pub fn get_sim_card_device_details(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, SimCardDeviceDetails> {
        self.client.op_data(
            http::Method::GET,
            format!("/sim_cards/{}/device_details", crate::transport::pct(id)),
        )
    }

    /// Get SIM card public IP definition
    ///
    /// `GET /sim_cards/{id}/public_ip`
    pub fn get_sim_card_public_ip(&self, id: &str) -> crate::ApiRequest<'a, SimCardPublicIp> {
        self.client.op_data(
            http::Method::GET,
            format!("/sim_cards/{}/public_ip", crate::transport::pct(id)),
        )
    }

    /// List wireless connectivity logs
    ///
    /// `GET /sim_cards/{id}/wireless_connectivity_logs`
    pub fn get_wireless_connectivity_logs(
        &self,
        id: &str,
        params: GetWirelessConnectivityLogsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<WirelessConnectivityLog>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/sim_cards/{}/wireless_connectivity_logs",
                    crate::transport::pct(id)
                ),
            )
            .query(&params)
    }
}

/// This object represents a bulk SIM card action. It groups SIM card actions created through a bulk endpoint under a single resource for further lookup.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BulkSimCardAction {
    /// The action type. It can be one of the following: \<br/\> \<ul\> \<li\>\<code\>bulk_disable_voice\</code\> - disable voice for every SIM Card in a SIM Card Group.\</li\> \<li\>\<code\>bulk_enable_voice\</code\> - enable voice for every SIM Card in a SIM Card Group.\</li\> \<li\>\<code\>bulk_set_publi…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_type: Option<BulkSimCardActionActionType>,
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
    pub updated_at: Option<WirelessUpdatedAt>,
}

crate::open_enum! {
    /// The action type. It can be one of the following: \<br/\> \<ul\> \<li\>\<code\>bulk_disable_voice\</code\> - disable voice for every SIM Card in a SIM Card Group.\</li\> \<li\>\<code\>bulk_enable_voice\</code\> - enable voice for every SIM Card in a SIM Card Group.\</li\> \<li\>\<code\>bulk_set_publi…
    pub enum BulkSimCardActionActionType {
        /// `bulk_disable_voice`.
        BulkDisableVoice => "bulk_disable_voice",
        /// `bulk_enable_voice`.
        BulkEnableVoice => "bulk_enable_voice",
        /// `bulk_set_public_ips`.
        BulkSetPublicIps => "bulk_set_public_ips",
    }
}

/// Generated from the OpenAPI schema for `DisableVoiceBulkBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DisableVoiceBulkBody {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_card_group_id: Option<String>,
}

/// Generated from the OpenAPI schema for `ESimPurchase`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ESimPurchase {
    /// The amount of eSIMs to be purchased.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
    /// Type of product to be purchased, specify "whitelabel" to use a custom SPN
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// The group SIMCardGroup identification. This attribute can be \<code\>null\</code\> when it's present in an associated resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_card_group_id: Option<String>,
    /// Status on which the SIM cards will be set after being successfully registered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ESimPurchaseStatus>,
    /// Searchable tags associated with the SIM cards
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Service Provider Name (SPN) for the Whitelabel eSIM product. It will be displayed as the mobile service name by operating systems of smartphones. This parameter must only contain letters, numbers and whitespaces.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whitelabel_name: Option<String>,
}

crate::open_enum! {
    /// Status on which the SIM cards will be set after being successfully registered.
    pub enum ESimPurchaseStatus {
        /// `enabled`.
        Enabled => "enabled",
        /// `disabled`.
        Disabled => "disabled",
        /// `standby`.
        Standby => "standby",
    }
}

/// Generated from the OpenAPI schema for `EnableVoiceBulkBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EnableVoiceBulkBody {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_card_group_id: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetWirelessConnectivityLogsParams {
    /// The page number to load.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// The size of the page.
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListDataUsageNotificationsParams {
    /// The page number to load.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// The size of the page.
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// A valid SIM card ID.
    #[serde(
        rename = "filter[sim_card_id]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_sim_card_id: Option<String>,
}

/// Generated from the OpenAPI schema for `PostSimCardDataUsageNotificationBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PostSimCardDataUsageNotificationBody {
    /// The identification UUID of the related SIM card resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_card_id: Option<String>,
    /// Data usage threshold that will trigger the notification.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threshold: Option<PostSimCardDataUsageNotificationBodyThreshold>,
}

/// Data usage threshold that will trigger the notification.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PostSimCardDataUsageNotificationBodyThreshold {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<PostSimCardDataUsageNotificationBodyThresholdUnit>,
}

crate::open_enum! {
    /// Values of `PostSimCardDataUsageNotificationBodyThresholdUnit` (open enum).
    pub enum PostSimCardDataUsageNotificationBodyThresholdUnit {
        /// `MB`.
        Mb => "MB",
        /// `GB`.
        Gb => "GB",
    }
}

/// Generated from the OpenAPI schema for `SetPublicIPsBulkBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SetPublicIPsBulkBody {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_card_ids: Option<Vec<WirelessId>>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct SetSimCardPublicIpParams {
    /// The code of the region where the public IP should be assigned. A list of available regions can be found at the regions endpoint
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_code: Option<String>,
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

/// Generated from the OpenAPI schema for `SimCardActivationCode`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimCardActivationCode {
    /// Contents of the eSIM activation QR code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activation_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}

/// The SIM card individual data usage notification information.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimCardDataUsageNotification {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The identification UUID of the related SIM card resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_card_id: Option<String>,
    /// Data usage threshold that will trigger the notification.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threshold: Option<SimCardDataUsageNotificationThreshold>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Data usage threshold that will trigger the notification.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimCardDataUsageNotificationThreshold {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<SimCardDataUsageNotificationThresholdUnit>,
}

crate::open_enum! {
    /// Values of `SimCardDataUsageNotificationThresholdUnit` (open enum).
    pub enum SimCardDataUsageNotificationThresholdUnit {
        /// `MB`.
        Mb => "MB",
        /// `GB`.
        Gb => "GB",
    }
}

/// Generated from the OpenAPI schema for `SimCardDeviceDetails`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimCardDeviceDetails {
    /// Brand of the device where the SIM card is being used in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand_name: Option<String>,
    /// Type of the device where the SIM card is being used in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_type: Option<String>,
    /// IMEI of the device where the SIM card is being used in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub imei: Option<String>,
    /// Brand of the device where the SIM card is being used in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_name: Option<String>,
    /// Operating system of the device where the SIM card is being used in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operating_system: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}

/// Generated from the OpenAPI schema for `SimCardPublicIp`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimCardPublicIp {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// The provisioned IP address. This attribute will only be available when underlying resource status is in a "provisioned" status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_card_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<SimCardPublicIpType>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Values of `SimCardPublicIpType` (open enum).
    pub enum SimCardPublicIpType {
        /// `ipv4`.
        Ipv4 => "ipv4",
    }
}

/// Generated from the OpenAPI schema for `SimCardRegistration`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimCardRegistration {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registration_codes: Option<Vec<String>>,
    /// The group SIMCardGroup identification. This attribute can be \<code\>null\</code\> when it's present in an associated resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_card_group_id: Option<String>,
    /// Status on which the SIM card will be set after being successful registered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<SimCardRegistrationStatus>,
    /// Searchable tags associated with the SIM card
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

/// Generated from the OpenAPI schema for `SimCardRegistrationCodeValidation`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimCardRegistrationCodeValidation {
    /// The validation message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invalid_detail: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The 10-digit SIM card registration code
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registration_code: Option<String>,
    /// The attribute that denotes whether the code is valid or not
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid: Option<bool>,
}

crate::open_enum! {
    /// Status on which the SIM card will be set after being successful registered.
    pub enum SimCardRegistrationStatus {
        /// `enabled`.
        Enabled => "enabled",
        /// `disabled`.
        Disabled => "disabled",
        /// `standby`.
        Standby => "standby",
    }
}

/// Generated from the OpenAPI schema for `SimCardStatus`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimCardStatus {
    /// It describes why the SIM card is in the current status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The current status of the SIM card. It will be one of the following: \<br/\> \<ul\> \<li\>\<code\>registering\</code\> - the card is being registered\</li\> \<li\>\<code\>enabling\</code\> - the card is being enabled\</li\> \<li\>\<code\>enabled\</code\> - the card is enabled and ready for use\</li\…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<SimCardStatusValue>,
}

crate::open_enum! {
    /// The current status of the SIM card. It will be one of the following: \<br/\> \<ul\> \<li\>\<code\>registering\</code\> - the card is being registered\</li\> \<li\>\<code\>enabling\</code\> - the card is being enabled\</li\> \<li\>\<code\>enabled\</code\> - the card is enabled and ready for use\</li\…
    pub enum SimCardStatusValue {
        /// `registering`.
        Registering => "registering",
        /// `enabling`.
        Enabling => "enabling",
        /// `enabled`.
        Enabled => "enabled",
        /// `disabling`.
        Disabling => "disabling",
        /// `disabled`.
        Disabled => "disabled",
        /// `data_limit_exceeded`.
        DataLimitExceeded => "data_limit_exceeded",
        /// `setting_standby`.
        SettingStandby => "setting_standby",
        /// `standby`.
        Standby => "standby",
    }
}

/// Generated from the OpenAPI schema for `SimpleSimCard`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimpleSimCard {
    /// Indicate whether the SIM card has any pending (in-progress) actions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions_in_progress: Option<bool>,
    /// List of IMEIs authorized to use a given SIM card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorized_imeis: Option<Vec<String>>,
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// The SIM card consumption so far in the current billing cycle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_billing_period_consumed_data: Option<SimpleSimCardCurrentBillingPeriodConsumedData>,
    /// The SIM card individual data limit configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_limit: Option<SimpleSimCardDataLimit>,
    /// The Embedded Identity Document (eID) for eSIM cards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eid: Option<String>,
    /// The installation status of the eSIM. Only applicable for eSIM cards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub esim_installation_status: Option<SimpleSimCardEsimInstallationStatus>,
    /// The ICCID is the identifier of the specific SIM card/chip. Each SIM is internationally identified by its integrated circuit card identifier (ICCID). ICCIDs are stored in the SIM card's memory and are also engraved or printed on the SIM card body during a process called personalization.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iccid: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// SIM cards are identified on their individual network operators by a unique International Mobile Subscriber Identity (IMSI). \<br/\> Mobile network operators connect mobile phone calls and communicate with their market SIM cards using their IMSIs. The IMSI is stored in the Subscriber Identity Module …
    #[serde(skip_serializing_if = "Option::is_none")]
    pub imsi: Option<String>,
    /// Mobile Station International Subscriber Directory Number (MSISDN) is a number used to identify a mobile phone number internationally. \<br/\> MSISDN is defined by the E.164 numbering plan. It includes a country code and a National Destination Code which identifies the subscriber's operator.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub msisdn: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// List of resources with actions in progress.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resources_with_in_progress_actions:
        Option<Vec<std::collections::HashMap<String, serde_json::Value>>>,
    /// The group SIMCardGroup identification. This attribute can be \<code\>null\</code\> when it's present in an associated resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_card_group_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<SimCardStatus>,
    /// Searchable tags associated with the SIM card
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// The type of SIM card
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<SimpleSimCardType>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// The version of the SIM card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Indicates whether voice services are enabled for the SIM card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_enabled: Option<bool>,
}

/// The SIM card consumption so far in the current billing cycle.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimpleSimCardCurrentBillingPeriodConsumedData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

/// The SIM card individual data limit configuration.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimpleSimCardDataLimit {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<SimpleSimCardDataLimitUnit>,
}

crate::open_enum! {
    /// Values of `SimpleSimCardDataLimitUnit` (open enum).
    pub enum SimpleSimCardDataLimitUnit {
        /// `MB`.
        Mb => "MB",
        /// `GB`.
        Gb => "GB",
    }
}

crate::open_enum! {
    /// The installation status of the eSIM. Only applicable for eSIM cards.
    pub enum SimpleSimCardEsimInstallationStatus {
        /// `released`.
        Released => "released",
        /// `disabled`.
        Disabled => "disabled",
    }
}

crate::open_enum! {
    /// The type of SIM card
    pub enum SimpleSimCardType {
        /// `physical`.
        Physical => "physical",
        /// `esim`.
        Esim => "esim",
    }
}

/// The object containing the Array of SIM card registration codes.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ValidateRegistrationCodesBody {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registration_codes: Option<Vec<String>>,
}

/// This object represents a wireless connectivity session log that happened through a SIM card. It aids in finding out potential problems when the SIM is not able to attach properly.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WirelessConnectivityLog {
    /// The Access Point Name (APN) identifies the packet data network that a mobile data user wants to communicate with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub apn: Option<String>,
    /// The cell ID to which the SIM connected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cell_id: Option<String>,
    /// ISO 8601 formatted date-time indicating when the record was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Uniquely identifies the session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// The International Mobile Equipment Identity (or IMEI) is a number, usually unique, that identifies the device currently being used connect to the network.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub imei: Option<String>,
    /// SIM cards are identified on their individual network operators by a unique International Mobile Subscriber Identity (IMSI). \<br/\> Mobile network operators connect mobile phone calls and communicate with their market SIM cards using their IMSIs. The IMSI is stored in the Subscriber Identity Module …
    #[serde(skip_serializing_if = "Option::is_none")]
    pub imsi: Option<String>,
    /// The SIM's address in the currently connected network. This IPv4 address is usually obtained dynamically, so it may vary according to the location or new connections.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ipv4: Option<String>,
    /// The SIM's address in the currently connected network. This IPv6 address is usually obtained dynamically, so it may vary according to the location or new connections.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ipv6: Option<String>,
    /// ISO 8601 formatted date-time indicating when the last heartbeat to the device was successfully recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen: Option<String>,
    /// The type of the session, 'registration' being the initial authentication session and 'data' the actual data transfer sessions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_type: Option<WirelessConnectivityLogLogType>,
    /// It's a three decimal digit that identifies a country.\<br/\>\<br/\> This code is commonly seen joined with a Mobile Network Code (MNC) in a tuple that allows identifying a carrier known as PLMN (Public Land Mobile Network) code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mobile_country_code: Option<String>,
    /// It's a two to three decimal digits that identify a network.\<br/\>\<br/\> This code is commonly seen joined with a Mobile Country Code (MCC) in a tuple that allows identifying a carrier known as PLMN (Public Land Mobile Network) code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mobile_network_code: Option<String>,
    /// The radio technology the SIM card used during the session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radio_access_technology: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The identification UUID of the related SIM card resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_card_id: Option<String>,
    /// ISO 8601 formatted date-time indicating when the session started.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// The state of the SIM card after when the session happened.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// ISO 8601 formatted date-time indicating when the session ended.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_time: Option<String>,
}

crate::open_enum! {
    /// The type of the session, 'registration' being the initial authentication session and 'data' the actual data transfer sessions.
    pub enum WirelessConnectivityLogLogType {
        /// `registration`.
        Registration => "registration",
        /// `data`.
        Data => "data",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type WirelessCreatedAt = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type WirelessId = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type WirelessUpdatedAt = serde_json::Value;
