//! `Notifications` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Notifications` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct NotificationsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> NotificationsApi<'a> {
    /// List notification channels
    ///
    /// `GET /notification_channels`
    pub fn list_notification_channels(
        &self,
        params: ListNotificationChannelsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<NotificationChannel>> {
        self.client
            .op_body(http::Method::GET, "/notification_channels")
            .query(&params)
    }

    /// Create a notification channel
    ///
    /// `POST /notification_channels`
    pub fn create_notification_channels(
        &self,
        body: NotificationChannel,
    ) -> crate::ApiRequest<'a, NotificationChannel> {
        self.client
            .op_data(http::Method::POST, "/notification_channels")
            .json(&body)
    }

    /// Get a notification channel
    ///
    /// `GET /notification_channels/{id}`
    pub fn get_notification_channel(&self, id: &str) -> crate::ApiRequest<'a, NotificationChannel> {
        self.client.op_data(
            http::Method::GET,
            format!("/notification_channels/{}", crate::transport::pct(id)),
        )
    }

    /// Update a notification channel
    ///
    /// `PATCH /notification_channels/{id}`
    pub fn update_notification_channel(
        &self,
        id: &str,
        body: NotificationChannel,
    ) -> crate::ApiRequest<'a, NotificationChannel> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/notification_channels/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete a notification channel
    ///
    /// `DELETE /notification_channels/{id}`
    pub fn delete_notification_channel(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, NotificationChannel> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/notification_channels/{}", crate::transport::pct(id)),
        )
    }

    /// List all Notifications Events Conditions
    ///
    /// `GET /notification_event_conditions`
    pub fn find_notifications_events_conditions(
        &self,
        params: FindNotificationsEventsConditionsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<NotificationEventCondition>> {
        self.client
            .op_body(http::Method::GET, "/notification_event_conditions")
            .query(&params)
    }

    /// List all Notifications Events
    ///
    /// `GET /notification_events`
    pub fn find_notifications_events(
        &self,
        params: FindNotificationsEventsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<NotificationEvent>> {
        self.client
            .op_body(http::Method::GET, "/notification_events")
            .query(&params)
    }

    /// List all Notifications Profiles
    ///
    /// `GET /notification_profiles`
    pub fn find_notifications_profiles(
        &self,
        params: FindNotificationsProfilesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<NotificationProfile>> {
        self.client
            .op_body(http::Method::GET, "/notification_profiles")
            .query(&params)
    }

    /// Create a notification profile
    ///
    /// `POST /notification_profiles`
    pub fn create_notification_profile(
        &self,
        body: NotificationProfile,
    ) -> crate::ApiRequest<'a, NotificationProfile> {
        self.client
            .op_data(http::Method::POST, "/notification_profiles")
            .json(&body)
    }

    /// Get a notification profile
    ///
    /// `GET /notification_profiles/{id}`
    pub fn get_notification_profile(&self, id: &str) -> crate::ApiRequest<'a, NotificationProfile> {
        self.client.op_data(
            http::Method::GET,
            format!("/notification_profiles/{}", crate::transport::pct(id)),
        )
    }

    /// Update a notification profile
    ///
    /// `PATCH /notification_profiles/{id}`
    pub fn update_notification_profile(
        &self,
        id: &str,
        body: NotificationProfile,
    ) -> crate::ApiRequest<'a, NotificationProfile> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/notification_profiles/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete a notification profile
    ///
    /// `DELETE /notification_profiles/{id}`
    pub fn delete_notification_profile(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, NotificationProfile> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/notification_profiles/{}", crate::transport::pct(id)),
        )
    }

    /// List notification settings
    ///
    /// `GET /notification_settings`
    pub fn list_notification_settings(
        &self,
        params: ListNotificationSettingsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<NotificationSetting>> {
        self.client
            .op_body(http::Method::GET, "/notification_settings")
            .query(&params)
    }

    /// Add a Notification Setting
    ///
    /// `POST /notification_settings`
    pub fn create_notification_setting(
        &self,
        body: NotificationSetting,
    ) -> crate::ApiRequest<'a, NotificationSetting> {
        self.client
            .op_data(http::Method::POST, "/notification_settings")
            .json(&body)
    }

    /// Get a notification setting
    ///
    /// `GET /notification_settings/{id}`
    pub fn get_notification_setting(&self, id: &str) -> crate::ApiRequest<'a, NotificationSetting> {
        self.client.op_data(
            http::Method::GET,
            format!("/notification_settings/{}", crate::transport::pct(id)),
        )
    }

    /// Delete a notification setting
    ///
    /// `DELETE /notification_settings/{id}`
    pub fn delete_notification_setting(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, NotificationSetting> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/notification_settings/{}", crate::transport::pct(id)),
        )
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindNotificationsEventsConditionsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<FindNotificationsEventsConditionsParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[associated_record_type\]\[eq\], filter\[channel_type_id\]\[eq\], filter\[notification_profile_id\]\[eq\], filter\[notification_channel\]\[eq\], filter\[notification_event_condition_id\]\[eq\], filter\[status\]\[eq\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<FindNotificationsEventsConditionsParamsFilter>,
}

/// Generated from the OpenAPI schema for `FindNotificationsEventsConditionsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindNotificationsEventsConditionsParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated_record_type:
        Option<FindNotificationsEventsConditionsParamsFilterAssociatedRecordType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_type_id: Option<FindNotificationsEventsConditionsParamsFilterChannelTypeId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_channel:
        Option<FindNotificationsEventsConditionsParamsFilterNotificationChannel>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_event_condition_id:
        Option<FindNotificationsEventsConditionsParamsFilterNotificationEventConditionId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_profile_id:
        Option<FindNotificationsEventsConditionsParamsFilterNotificationProfileId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<FindNotificationsEventsConditionsParamsFilterStatus>,
}

/// Generated from the OpenAPI schema for `FindNotificationsEventsConditionsParamsFilterAssociatedRecordType`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindNotificationsEventsConditionsParamsFilterAssociatedRecordType {
    /// Filter by the associated record type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<FindNotificationsEventsConditionsParamsFilterAssociatedRecordTypeEq>,
}

crate::open_enum! {
    /// Filter by the associated record type
    pub enum FindNotificationsEventsConditionsParamsFilterAssociatedRecordTypeEq {
        /// `account`.
        Account => "account",
        /// `phone_number`.
        PhoneNumber => "phone_number",
    }
}

/// Generated from the OpenAPI schema for `FindNotificationsEventsConditionsParamsFilterChannelTypeId`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindNotificationsEventsConditionsParamsFilterChannelTypeId {
    /// Filter by the id of a channel type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<FindNotificationsEventsConditionsParamsFilterChannelTypeIdEq>,
}

crate::open_enum! {
    /// Filter by the id of a channel type
    pub enum FindNotificationsEventsConditionsParamsFilterChannelTypeIdEq {
        /// `webhook`.
        Webhook => "webhook",
        /// `sms`.
        Sms => "sms",
        /// `email`.
        Email => "email",
        /// `voice`.
        Voice => "voice",
    }
}

/// Generated from the OpenAPI schema for `FindNotificationsEventsConditionsParamsFilterNotificationChannel`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindNotificationsEventsConditionsParamsFilterNotificationChannel {
    /// Filter by the id of a notification channel
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Generated from the OpenAPI schema for `FindNotificationsEventsConditionsParamsFilterNotificationEventConditionId`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindNotificationsEventsConditionsParamsFilterNotificationEventConditionId {
    /// Filter by the id of a notification channel
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Generated from the OpenAPI schema for `FindNotificationsEventsConditionsParamsFilterNotificationProfileId`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindNotificationsEventsConditionsParamsFilterNotificationProfileId {
    /// Filter by the id of a notification profile
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Generated from the OpenAPI schema for `FindNotificationsEventsConditionsParamsFilterStatus`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindNotificationsEventsConditionsParamsFilterStatus {
    /// The status of a notification setting
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<FindNotificationsEventsConditionsParamsFilterStatusEq>,
}

crate::open_enum! {
    /// The status of a notification setting
    pub enum FindNotificationsEventsConditionsParamsFilterStatusEq {
        /// `enabled`.
        Enabled => "enabled",
        /// `enable-received`.
        EnableReceived => "enable-received",
        /// `enable-pending`.
        EnablePending => "enable-pending",
        /// `enable-submtited`.
        EnableSubmtited => "enable-submtited",
        /// `delete-received`.
        DeleteReceived => "delete-received",
        /// `delete-pending`.
        DeletePending => "delete-pending",
        /// `delete-submitted`.
        DeleteSubmitted => "delete-submitted",
        /// `deleted`.
        Deleted => "deleted",
    }
}

/// Generated from the OpenAPI schema for `FindNotificationsEventsConditionsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindNotificationsEventsConditionsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindNotificationsEventsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<FindNotificationsEventsParamsPage>,
}

/// Generated from the OpenAPI schema for `FindNotificationsEventsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindNotificationsEventsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindNotificationsProfilesParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<FindNotificationsProfilesParamsPage>,
}

/// Generated from the OpenAPI schema for `FindNotificationsProfilesParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindNotificationsProfilesParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNotificationChannelsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListNotificationChannelsParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[associated_record_type\]\[eq\], filter\[channel_type_id\]\[eq\], filter\[notification_profile_id\]\[eq\], filter\[notification_channel\]\[eq\], filter\[notification_event_condition_id\]\[eq\], filter\[status\]\[eq\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListNotificationChannelsParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListNotificationChannelsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNotificationChannelsParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated_record_type: Option<ListNotificationChannelsParamsFilterAssociatedRecordType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_type_id: Option<ListNotificationChannelsParamsFilterChannelTypeId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_channel: Option<ListNotificationChannelsParamsFilterNotificationChannel>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_event_condition_id:
        Option<ListNotificationChannelsParamsFilterNotificationEventConditionId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_profile_id: Option<ListNotificationChannelsParamsFilterNotificationProfileId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListNotificationChannelsParamsFilterStatus>,
}

/// Generated from the OpenAPI schema for `ListNotificationChannelsParamsFilterAssociatedRecordType`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNotificationChannelsParamsFilterAssociatedRecordType {
    /// Filter by the associated record type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<ListNotificationChannelsParamsFilterAssociatedRecordTypeEq>,
}

crate::open_enum! {
    /// Filter by the associated record type
    pub enum ListNotificationChannelsParamsFilterAssociatedRecordTypeEq {
        /// `account`.
        Account => "account",
        /// `phone_number`.
        PhoneNumber => "phone_number",
    }
}

/// Generated from the OpenAPI schema for `ListNotificationChannelsParamsFilterChannelTypeId`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNotificationChannelsParamsFilterChannelTypeId {
    /// Filter by the id of a channel type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<ListNotificationChannelsParamsFilterChannelTypeIdEq>,
}

crate::open_enum! {
    /// Filter by the id of a channel type
    pub enum ListNotificationChannelsParamsFilterChannelTypeIdEq {
        /// `webhook`.
        Webhook => "webhook",
        /// `sms`.
        Sms => "sms",
        /// `email`.
        Email => "email",
        /// `voice`.
        Voice => "voice",
    }
}

/// Generated from the OpenAPI schema for `ListNotificationChannelsParamsFilterNotificationChannel`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNotificationChannelsParamsFilterNotificationChannel {
    /// Filter by the id of a notification channel
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Generated from the OpenAPI schema for `ListNotificationChannelsParamsFilterNotificationEventConditionId`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNotificationChannelsParamsFilterNotificationEventConditionId {
    /// Filter by the id of a notification channel
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Generated from the OpenAPI schema for `ListNotificationChannelsParamsFilterNotificationProfileId`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNotificationChannelsParamsFilterNotificationProfileId {
    /// Filter by the id of a notification profile
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Generated from the OpenAPI schema for `ListNotificationChannelsParamsFilterStatus`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNotificationChannelsParamsFilterStatus {
    /// The status of a notification setting
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<ListNotificationChannelsParamsFilterStatusEq>,
}

crate::open_enum! {
    /// The status of a notification setting
    pub enum ListNotificationChannelsParamsFilterStatusEq {
        /// `enabled`.
        Enabled => "enabled",
        /// `enable-received`.
        EnableReceived => "enable-received",
        /// `enable-pending`.
        EnablePending => "enable-pending",
        /// `enable-submtited`.
        EnableSubmtited => "enable-submtited",
        /// `delete-received`.
        DeleteReceived => "delete-received",
        /// `delete-pending`.
        DeletePending => "delete-pending",
        /// `delete-submitted`.
        DeleteSubmitted => "delete-submitted",
        /// `deleted`.
        Deleted => "deleted",
    }
}

/// Generated from the OpenAPI schema for `ListNotificationChannelsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNotificationChannelsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNotificationSettingsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListNotificationSettingsParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[associated_record_type\]\[eq\], filter\[channel_type_id\]\[eq\], filter\[notification_profile_id\]\[eq\], filter\[notification_channel\]\[eq\], filter\[notification_event_condition_id\]\[eq\], filter\[status\]\[eq\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListNotificationSettingsParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListNotificationSettingsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNotificationSettingsParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated_record_type: Option<ListNotificationSettingsParamsFilterAssociatedRecordType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_type_id: Option<ListNotificationSettingsParamsFilterChannelTypeId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_channel: Option<ListNotificationSettingsParamsFilterNotificationChannel>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_event_condition_id:
        Option<ListNotificationSettingsParamsFilterNotificationEventConditionId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_profile_id: Option<ListNotificationSettingsParamsFilterNotificationProfileId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListNotificationSettingsParamsFilterStatus>,
}

/// Generated from the OpenAPI schema for `ListNotificationSettingsParamsFilterAssociatedRecordType`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNotificationSettingsParamsFilterAssociatedRecordType {
    /// Filter by the associated record type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<ListNotificationSettingsParamsFilterAssociatedRecordTypeEq>,
}

crate::open_enum! {
    /// Filter by the associated record type
    pub enum ListNotificationSettingsParamsFilterAssociatedRecordTypeEq {
        /// `account`.
        Account => "account",
        /// `phone_number`.
        PhoneNumber => "phone_number",
    }
}

/// Generated from the OpenAPI schema for `ListNotificationSettingsParamsFilterChannelTypeId`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNotificationSettingsParamsFilterChannelTypeId {
    /// Filter by the id of a channel type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<ListNotificationSettingsParamsFilterChannelTypeIdEq>,
}

crate::open_enum! {
    /// Filter by the id of a channel type
    pub enum ListNotificationSettingsParamsFilterChannelTypeIdEq {
        /// `webhook`.
        Webhook => "webhook",
        /// `sms`.
        Sms => "sms",
        /// `email`.
        Email => "email",
        /// `voice`.
        Voice => "voice",
    }
}

/// Generated from the OpenAPI schema for `ListNotificationSettingsParamsFilterNotificationChannel`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNotificationSettingsParamsFilterNotificationChannel {
    /// Filter by the id of a notification channel
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Generated from the OpenAPI schema for `ListNotificationSettingsParamsFilterNotificationEventConditionId`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNotificationSettingsParamsFilterNotificationEventConditionId {
    /// Filter by the id of a notification channel
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Generated from the OpenAPI schema for `ListNotificationSettingsParamsFilterNotificationProfileId`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNotificationSettingsParamsFilterNotificationProfileId {
    /// Filter by the id of a notification profile
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Generated from the OpenAPI schema for `ListNotificationSettingsParamsFilterStatus`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNotificationSettingsParamsFilterStatus {
    /// The status of a notification setting
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<ListNotificationSettingsParamsFilterStatusEq>,
}

crate::open_enum! {
    /// The status of a notification setting
    pub enum ListNotificationSettingsParamsFilterStatusEq {
        /// `enabled`.
        Enabled => "enabled",
        /// `enable-received`.
        EnableReceived => "enable-received",
        /// `enable-pending`.
        EnablePending => "enable-pending",
        /// `enable-submtited`.
        EnableSubmtited => "enable-submtited",
        /// `delete-received`.
        DeleteReceived => "delete-received",
        /// `delete-pending`.
        DeletePending => "delete-pending",
        /// `delete-submitted`.
        DeleteSubmitted => "delete-submitted",
        /// `deleted`.
        Deleted => "deleted",
    }
}

/// Generated from the OpenAPI schema for `ListNotificationSettingsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNotificationSettingsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// A Notification Channel
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NotificationChannel {
    /// The destination associated with the channel type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_destination: Option<String>,
    /// A Channel Type ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_type_id: Option<NotificationChannelChannelTypeId>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// A UUID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// A UUID reference to the associated Notification Profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_profile_id: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// A Channel Type ID
    pub enum NotificationChannelChannelTypeId {
        /// `sms`.
        Sms => "sms",
        /// `voice`.
        Voice => "voice",
        /// `email`.
        Email => "email",
        /// `webhook`.
        Webhook => "webhook",
    }
}

/// An object representing the available notifications.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NotificationEvent {
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// A UUID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// A human readable name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_category: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `NotificationEventCondition`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NotificationEventCondition {
    /// Dictates whether a notification channel id needs to be provided when creating a notficiation setting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_multiple_channels: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated_record_type: Option<NotificationEventConditionAssociatedRecordType>,
    /// Dictates whether a notification setting will take effect immediately.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asynchronous: Option<bool>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// A UUID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_event_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<Vec<NotificationEventConditionParametersItem>>,
    /// Dictates the supported notification channel types that can be emitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supported_channels: Option<Vec<String>>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Values of `NotificationEventConditionAssociatedRecordType` (open enum).
    pub enum NotificationEventConditionAssociatedRecordType {
        /// `account`.
        Account => "account",
        /// `phone_number`.
        PhoneNumber => "phone_number",
    }
}

/// Generated from the OpenAPI schema for `NotificationEventConditionParametersItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NotificationEventConditionParametersItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub optional: Option<bool>,
}

/// A Collection of Notification Channels
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NotificationProfile {
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// A UUID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// A human readable name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `NotificationSetting`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NotificationSetting {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated_record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated_record_type_value: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// A UUID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// A UUID reference to the associated Notification Channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_channel_id: Option<String>,
    /// A UUID reference to the associated Notification Event Condition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_event_condition_id: Option<String>,
    /// A UUID reference to the associated Notification Profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_profile_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<Vec<NotificationSettingParametersItem>>,
    /// Most preferences apply immediately; however, other may needs to propagate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<NotificationSettingStatus>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `NotificationSettingParametersItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NotificationSettingParametersItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

crate::open_enum! {
    /// Most preferences apply immediately; however, other may needs to propagate.
    pub enum NotificationSettingStatus {
        /// `enabled`.
        Enabled => "enabled",
        /// `enable-received`.
        EnableReceived => "enable-received",
        /// `enable-pending`.
        EnablePending => "enable-pending",
        /// `enable-submtited`.
        EnableSubmtited => "enable-submtited",
        /// `delete-received`.
        DeleteReceived => "delete-received",
        /// `delete-pending`.
        DeletePending => "delete-pending",
        /// `delete-submitted`.
        DeleteSubmitted => "delete-submitted",
        /// `deleted`.
        Deleted => "deleted",
    }
}
