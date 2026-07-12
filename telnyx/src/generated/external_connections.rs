//! `External Connections` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `External Connections` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct ExternalConnectionsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> ExternalConnectionsApi<'a> {
    /// List all External Connections
    ///
    /// `GET /external_connections`
    pub fn list_external_connections(
        &self,
        params: ListExternalConnectionsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<ExternalConnection>> {
        self.client
            .op_body(http::Method::GET, "/external_connections")
            .query(&params)
    }

    /// Creates an External Connection
    ///
    /// `POST /external_connections`
    pub fn create_external_connection(
        &self,
        body: CreateExternalConnectionRequest,
    ) -> crate::ApiRequest<'a, ExternalConnection> {
        self.client
            .op_data(http::Method::POST, "/external_connections")
            .json(&body)
    }

    /// List all log messages
    ///
    /// `GET /external_connections/log_messages`
    pub fn list_external_connection_log_messages(
        &self,
        params: ListExternalConnectionLogMessagesParams,
    ) -> crate::ApiRequest<'a, ListExternalConnectionLogMessagesResponse> {
        self.client
            .op_body(http::Method::GET, "/external_connections/log_messages")
            .query(&params)
    }

    /// Retrieve a log message
    ///
    /// `GET /external_connections/log_messages/{id}`
    pub fn get_external_connection_log_message(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, GetExternalConnectionLogMessageResponse> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/external_connections/log_messages/{}",
                crate::transport::pct(id)
            ),
        )
    }

    /// Dismiss a log message
    ///
    /// `DELETE /external_connections/log_messages/{id}`
    pub fn delete_external_connection_log_message(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, DeleteExternalConnectionLogMessageResponse> {
        self.client.op_body(
            http::Method::DELETE,
            format!(
                "/external_connections/log_messages/{}",
                crate::transport::pct(id)
            ),
        )
    }

    /// Retrieve an External Connection
    ///
    /// `GET /external_connections/{id}`
    pub fn get_external_connection(&self, id: &str) -> crate::ApiRequest<'a, ExternalConnection> {
        self.client.op_data(
            http::Method::GET,
            format!("/external_connections/{}", crate::transport::pct(id)),
        )
    }

    /// Update an External Connection
    ///
    /// `PATCH /external_connections/{id}`
    pub fn update_external_connection(
        &self,
        id: &str,
        body: UpdateExternalConnectionRequest,
    ) -> crate::ApiRequest<'a, ExternalConnection> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/external_connections/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Deletes an External Connection
    ///
    /// `DELETE /external_connections/{id}`
    pub fn delete_external_connection(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, ExternalConnection> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/external_connections/{}", crate::transport::pct(id)),
        )
    }

    /// List all civic addresses and locations
    ///
    /// `GET /external_connections/{id}/civic_addresses`
    pub fn list_civic_addresses(
        &self,
        id: &str,
        params: ListCivicAddressesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<CivicAddress>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/external_connections/{}/civic_addresses",
                    crate::transport::pct(id)
                ),
            )
            .query(&params)
    }

    /// Retrieve a Civic Address
    ///
    /// `GET /external_connections/{id}/civic_addresses/{address_id}`
    pub fn get_external_connection_civic_address(
        &self,
        id: &str,
        address_id: &str,
    ) -> crate::ApiRequest<'a, CivicAddress> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/external_connections/{}/civic_addresses/{}",
                crate::transport::pct(id),
                crate::transport::pct(address_id)
            ),
        )
    }

    /// Update a location's static emergency address
    ///
    /// `PATCH /external_connections/{id}/locations/{location_id}`
    pub fn update_location(
        &self,
        id: &str,
        location_id: &str,
        body: UpdateLocationBody,
    ) -> crate::ApiRequest<'a, UpdateLocationResponseData> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!(
                    "/external_connections/{}/locations/{}",
                    crate::transport::pct(id),
                    crate::transport::pct(location_id)
                ),
            )
            .json(&body)
    }

    /// List all phone numbers
    ///
    /// `GET /external_connections/{id}/phone_numbers`
    pub fn list_external_connection_phone_numbers(
        &self,
        id: &str,
        params: ListExternalConnectionPhoneNumbersParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<ExternalConnectionPhoneNumber>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/external_connections/{}/phone_numbers",
                    crate::transport::pct(id)
                ),
            )
            .query(&params)
    }

    /// Retrieve a phone number
    ///
    /// `GET /external_connections/{id}/phone_numbers/{phone_number_id}`
    pub fn get_external_connection_phone_number(
        &self,
        id: &str,
        phone_number_id: &str,
    ) -> crate::ApiRequest<'a, ExternalConnectionPhoneNumber> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/external_connections/{}/phone_numbers/{}",
                crate::transport::pct(id),
                crate::transport::pct(phone_number_id)
            ),
        )
    }

    /// Update a phone number
    ///
    /// `PATCH /external_connections/{id}/phone_numbers/{phone_number_id}`
    pub fn update_external_connection_phone_number(
        &self,
        id: &str,
        phone_number_id: &str,
        body: UpdateExternalConnectionPhoneNumberRequest,
    ) -> crate::ApiRequest<'a, ExternalConnectionPhoneNumber> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!(
                    "/external_connections/{}/phone_numbers/{}",
                    crate::transport::pct(id),
                    crate::transport::pct(phone_number_id)
                ),
            )
            .json(&body)
    }

    /// List all Releases
    ///
    /// `GET /external_connections/{id}/releases`
    pub fn list_external_connection_releases(
        &self,
        id: &str,
        params: ListExternalConnectionReleasesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<Release>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/external_connections/{}/releases",
                    crate::transport::pct(id)
                ),
            )
            .query(&params)
    }

    /// Retrieve a Release request
    ///
    /// `GET /external_connections/{id}/releases/{release_id}`
    pub fn get_external_connection_release(
        &self,
        id: &str,
        release_id: &str,
    ) -> crate::ApiRequest<'a, Release> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/external_connections/{}/releases/{}",
                crate::transport::pct(id),
                crate::transport::pct(release_id)
            ),
        )
    }

    /// List all Upload requests
    ///
    /// `GET /external_connections/{id}/uploads`
    pub fn list_external_connection_uploads(
        &self,
        id: &str,
        params: ListExternalConnectionUploadsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<Upload>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/external_connections/{}/uploads",
                    crate::transport::pct(id)
                ),
            )
            .query(&params)
    }

    /// Creates an Upload request
    ///
    /// `POST /external_connections/{id}/uploads`
    pub fn create_external_connection_upload(
        &self,
        id: &str,
        body: CreateExternalConnectionUploadRequest,
    ) -> crate::ApiRequest<'a, CreateExternalConnectionUploadResponse> {
        self.client
            .op_body(
                http::Method::POST,
                format!(
                    "/external_connections/{}/uploads",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }

    /// Refresh the status of all Upload requests
    ///
    /// `POST /external_connections/{id}/uploads/refresh`
    pub fn refresh_external_connection_uploads(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, RefreshExternalConnectionUploadsResponse> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/external_connections/{}/uploads/refresh",
                crate::transport::pct(id)
            ),
        )
    }

    /// Get the count of pending upload requests
    ///
    /// `GET /external_connections/{id}/uploads/status`
    pub fn get_external_connection_uploads_status(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, GetExternalConnectionUploadsStatusResponseData> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/external_connections/{}/uploads/status",
                crate::transport::pct(id)
            ),
        )
    }

    /// Retrieve an Upload request
    ///
    /// `GET /external_connections/{id}/uploads/{ticket_id}`
    pub fn get_external_connection_upload(
        &self,
        id: &str,
        ticket_id: &str,
    ) -> crate::ApiRequest<'a, Upload> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/external_connections/{}/uploads/{}",
                crate::transport::pct(id),
                crate::transport::pct(ticket_id)
            ),
        )
    }

    /// Retry an Upload request
    ///
    /// `POST /external_connections/{id}/uploads/{ticket_id}/retry`
    pub fn retry_upload(&self, id: &str, ticket_id: &str) -> crate::ApiRequest<'a, Upload> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/external_connections/{}/uploads/{}/retry",
                crate::transport::pct(id),
                crate::transport::pct(ticket_id)
            ),
        )
    }

    /// Refresh Operator Connect integration
    ///
    /// `POST /operator_connect/actions/refresh`
    pub fn operator_connect_refresh(
        &self,
    ) -> crate::ApiRequest<'a, OperatorConnectRefreshResponse> {
        self.client
            .op_body(http::Method::POST, "/operator_connect/actions/refresh")
    }
}

/// Generated from the OpenAPI schema for `CivicAddress`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CivicAddress {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city_or_town: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city_or_town_alias: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_or_district: Option<String>,
    /// Identifies what is the default location in the list of locations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_location_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub house_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub house_number_suffix: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<Uuid>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locations: Option<Vec<Location>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_or_zip_code: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_or_province: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_suffix: Option<String>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type ConnectionActive = serde_json::Value;

/// Generated from the OpenAPI schema for `CreateExternalConnectionRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateExternalConnectionRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<ConnectionActive>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_sip_connection: Option<ExternalSipConnectionZoomOnly>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<CreateExternalConnectionRequestInbound>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<CreateExternalConnectionRequestOutbound>,
    /// Tags associated with the connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// The failover URL where webhooks related to this connection will be sent if sending to the primary URL fails. Must include a scheme, such as 'https'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_failover_url: Option<String>,
    /// The URL where webhooks related to this connection will be sent. Must include a scheme, such as 'https'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_url: Option<String>,
    /// Specifies how many seconds to wait before timing out a webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_timeout_secs: Option<i64>,
}

/// Generated from the OpenAPI schema for `CreateExternalConnectionRequestInbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateExternalConnectionRequestInbound {
    /// When set, this will limit the number of concurrent inbound calls to phone numbers associated with this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// The ID of the outbound voice profile to use for inbound calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_voice_profile_id: Option<String>,
}

/// Generated from the OpenAPI schema for `CreateExternalConnectionRequestOutbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateExternalConnectionRequestOutbound {
    /// When set, this will limit the number of concurrent outbound calls to phone numbers associated with this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_voice_profile_id: Option<ExternalVoiceIntegrationsOutboundVoiceProfileId>,
}

/// Generated from the OpenAPI schema for `CreateExternalConnectionUploadRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateExternalConnectionUploadRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_usages: Option<Vec<CreateExternalConnectionUploadRequestAdditionalUsagesItem>>,
    /// Identifies the civic address to assign all phone numbers to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub civic_address_id: Option<String>,
    /// Identifies the location to assign all phone numbers to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_ids: Option<Vec<String>>,
    /// The use case of the upload request. NOTE: `calling_user_assignment` is not supported for toll free numbers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<CreateExternalConnectionUploadRequestUsage>,
}

crate::open_enum! {
    /// Additional use cases of the upload request. If not provided, all supported usages will be used.
    pub enum CreateExternalConnectionUploadRequestAdditionalUsagesItem {
        /// `calling_user_assignment`.
        CallingUserAssignment => "calling_user_assignment",
        /// `first_party_app_assignment`.
        FirstPartyAppAssignment => "first_party_app_assignment",
    }
}

crate::open_enum! {
    /// The use case of the upload request. NOTE: `calling_user_assignment` is not supported for toll free numbers.
    pub enum CreateExternalConnectionUploadRequestUsage {
        /// `calling_user_assignment`.
        CallingUserAssignment => "calling_user_assignment",
        /// `first_party_app_assignment`.
        FirstPartyAppAssignment => "first_party_app_assignment",
    }
}

/// Generated from the OpenAPI schema for `CreateExternalConnectionUploadResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateExternalConnectionUploadResponse {
    /// Describes wether or not the operation was successful
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success: Option<bool>,
    /// Ticket id of the upload request
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticket_id: Option<String>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type CredentialActive = serde_json::Value;

/// Generated from the OpenAPI schema for `DeleteExternalConnectionLogMessageResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DeleteExternalConnectionLogMessageResponse {
    /// Describes wether or not the operation was successful
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success: Option<bool>,
}

/// Generated from the OpenAPI schema for `ExternalConnection`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ExternalConnection {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<ConnectionActive>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_active: Option<CredentialActive>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_sip_connection: Option<ExternalSipConnection>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<ExternalVoiceIntegrationsIntId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<ExternalConnectionInbound>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<ExternalConnectionOutbound>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Tags associated with the connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Determines which webhook format will be used, Telnyx API v1 or v2.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_api_version: Option<ExternalConnectionWebhookApiVersion>,
    /// The failover URL where webhooks related to this connection will be sent if sending to the primary URL fails. Must include a scheme, such as 'https'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_failover_url: Option<String>,
    /// The URL where webhooks related to this connection will be sent. Must include a scheme, such as 'https'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_url: Option<String>,
    /// Specifies how many seconds to wait before timing out a webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_timeout_secs: Option<i64>,
}

/// Generated from the OpenAPI schema for `ExternalConnectionInbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ExternalConnectionInbound {
    /// When set, this will limit the number of concurrent inbound calls to phone numbers associated with this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
}

/// Generated from the OpenAPI schema for `ExternalConnectionOutbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ExternalConnectionOutbound {
    /// When set, this will limit the number of concurrent outbound calls to phone numbers associated with this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_voice_profile_id: Option<ExternalVoiceIntegrationsOutboundVoiceProfileId>,
}

/// Generated from the OpenAPI schema for `ExternalConnectionPhoneNumber`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ExternalConnectionPhoneNumber {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acquired_capabilities: Option<Vec<ExternalConnectionPhoneNumberAcquiredCapabilitiesItem>>,
    /// Identifies the civic address assigned to the phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub civic_address_id: Option<String>,
    /// The iso country code that will be displayed to the user when they receive a call from this phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub displayed_country_code: Option<String>,
    /// Identifies the location assigned to the phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_id: Option<String>,
    /// Phone number ID from the Telnyx API.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_id: Option<String>,
    /// Phone number in E164 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telephone_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticket_id: Option<Uuid>,
}

crate::open_enum! {
    /// The capabilities that are available for this phone number on Microsoft Teams.
    pub enum ExternalConnectionPhoneNumberAcquiredCapabilitiesItem {
        /// `FirstPartyAppAssignment`.
        FirstPartyAppAssignment => "FirstPartyAppAssignment",
        /// `InboundCalling`.
        InboundCalling => "InboundCalling",
        /// `Office365`.
        Office365 => "Office365",
        /// `OutboundCalling`.
        OutboundCalling => "OutboundCalling",
        /// `UserAssignment`.
        UserAssignment => "UserAssignment",
    }
}

crate::open_enum! {
    /// Determines which webhook format will be used, Telnyx API v1 or v2.
    pub enum ExternalConnectionWebhookApiVersion {
        /// `1`.
        N1 => "1",
        /// `2`.
        N2 => "2",
    }
}

crate::open_enum! {
    /// The service that will be consuming this connection.
    pub enum ExternalSipConnection {
        /// `zoom`.
        Zoom => "zoom",
        /// `operator_connect`.
        OperatorConnect => "operator_connect",
    }
}

crate::open_enum! {
    /// The service that will be consuming this connection.
    pub enum ExternalSipConnectionZoomOnly {
        /// `zoom`.
        Zoom => "zoom",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type ExternalVoiceIntegrationsIntId = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type ExternalVoiceIntegrationsOutboundVoiceProfileId = serde_json::Value;

/// Generated from the OpenAPI schema for `ExternalVoiceIntegrationsPaginationMeta`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ExternalVoiceIntegrationsPaginationMeta {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_pages: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_results: Option<i64>,
}

/// Generated from the OpenAPI schema for `GetExternalConnectionLogMessageResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GetExternalConnectionLogMessageResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_messages: Option<Vec<LogMessage>>,
}

/// Generated from the OpenAPI schema for `GetExternalConnectionUploadsStatusResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GetExternalConnectionUploadsStatusResponseData {
    /// The count of phone numbers that are pending assignment to the external connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_numbers_count: Option<i64>,
    /// The count of number uploads that have not yet been uploaded to Microsoft.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_orders_count: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCivicAddressesParams {
    /// Filter parameter for civic addresses (deepObject style). Supports filtering by country.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListCivicAddressesParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListCivicAddressesParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCivicAddressesParamsFilter {
    /// The country (or countries) to filter addresses by.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<Vec<String>>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionLogMessagesParams {
    /// Filter parameter for log messages (deepObject style). Supports filtering by external_connection_id and telephone_number with eq/contains operations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListExternalConnectionLogMessagesParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListExternalConnectionLogMessagesParamsPage>,
}

/// Generated from the OpenAPI schema for `ListExternalConnectionLogMessagesParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionLogMessagesParamsFilter {
    /// The external connection ID to filter by or "null" to filter for logs without an external connection ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_connection_id: Option<String>,
    /// Telephone number filter operations for log messages. Use 'eq' for exact matches or 'contains' for partial matches.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telephone_number: Option<ListExternalConnectionLogMessagesParamsFilterTelephoneNumber>,
}

/// Telephone number filter operations for log messages. Use 'eq' for exact matches or 'contains' for partial matches.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionLogMessagesParamsFilterTelephoneNumber {
    /// The partial phone number to filter log messages for. Requires 3-15 digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
    /// The phone number to filter log messages for or "null" to filter for logs without a phone number
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Generated from the OpenAPI schema for `ListExternalConnectionLogMessagesParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionLogMessagesParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `ListExternalConnectionLogMessagesResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ListExternalConnectionLogMessagesResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_messages: Option<Vec<LogMessage>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<ExternalVoiceIntegrationsPaginationMeta>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionPhoneNumbersParams {
    /// Filter parameter for phone numbers (deepObject style). Supports filtering by phone_number, civic_address_id, and location_id with eq/contains operations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListExternalConnectionPhoneNumbersParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListExternalConnectionPhoneNumbersParamsPage>,
}

/// Generated from the OpenAPI schema for `ListExternalConnectionPhoneNumbersParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionPhoneNumbersParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub civic_address_id: Option<ListExternalConnectionPhoneNumbersParamsFilterCivicAddressId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_id: Option<ListExternalConnectionPhoneNumbersParamsFilterLocationId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<ListExternalConnectionPhoneNumbersParamsFilterPhoneNumber>,
}

/// Generated from the OpenAPI schema for `ListExternalConnectionPhoneNumbersParamsFilterCivicAddressId`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionPhoneNumbersParamsFilterCivicAddressId {
    /// The civic address ID to filter by
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Generated from the OpenAPI schema for `ListExternalConnectionPhoneNumbersParamsFilterLocationId`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionPhoneNumbersParamsFilterLocationId {
    /// The location ID to filter by
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Generated from the OpenAPI schema for `ListExternalConnectionPhoneNumbersParamsFilterPhoneNumber`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionPhoneNumbersParamsFilterPhoneNumber {
    /// The phone number to filter by (partial match)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
    /// The phone number to filter by (exact match)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Generated from the OpenAPI schema for `ListExternalConnectionPhoneNumbersParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionPhoneNumbersParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionReleasesParams {
    /// Filter parameter for releases (deepObject style). Supports filtering by status, civic_address_id, location_id, and phone_number with eq/contains operations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListExternalConnectionReleasesParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListExternalConnectionReleasesParamsPage>,
}

/// Generated from the OpenAPI schema for `ListExternalConnectionReleasesParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionReleasesParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub civic_address_id: Option<ListExternalConnectionReleasesParamsFilterCivicAddressId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_id: Option<ListExternalConnectionReleasesParamsFilterLocationId>,
    /// Phone number filter operations. Use 'eq' for exact matches or 'contains' for partial matches.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<ListExternalConnectionReleasesParamsFilterPhoneNumber>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListExternalConnectionReleasesParamsFilterStatus>,
}

/// Generated from the OpenAPI schema for `ListExternalConnectionReleasesParamsFilterCivicAddressId`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionReleasesParamsFilterCivicAddressId {
    /// The civic address ID to filter by
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Generated from the OpenAPI schema for `ListExternalConnectionReleasesParamsFilterLocationId`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionReleasesParamsFilterLocationId {
    /// The location ID to filter by
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Phone number filter operations. Use 'eq' for exact matches or 'contains' for partial matches.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionReleasesParamsFilterPhoneNumber {
    /// The partial phone number to filter by. Requires 3-15 digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
    /// The phone number to filter by
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Generated from the OpenAPI schema for `ListExternalConnectionReleasesParamsFilterStatus`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionReleasesParamsFilterStatus {
    /// The status of the release to filter by
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<Vec<ListExternalConnectionReleasesParamsFilterStatusEqItem>>,
}

crate::open_enum! {
    /// Values of `ListExternalConnectionReleasesParamsFilterStatusEqItem` (open enum).
    pub enum ListExternalConnectionReleasesParamsFilterStatusEqItem {
        /// `pending_upload`.
        PendingUpload => "pending_upload",
        /// `pending`.
        Pending => "pending",
        /// `in_progress`.
        InProgress => "in_progress",
        /// `complete`.
        Complete => "complete",
        /// `failed`.
        Failed => "failed",
        /// `expired`.
        Expired => "expired",
        /// `unknown`.
        UnknownValue => "unknown",
    }
}

/// Generated from the OpenAPI schema for `ListExternalConnectionReleasesParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionReleasesParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionUploadsParams {
    /// Filter parameter for uploads (deepObject style). Supports filtering by status, civic_address_id, location_id, and phone_number with eq/contains operations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListExternalConnectionUploadsParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListExternalConnectionUploadsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListExternalConnectionUploadsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionUploadsParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub civic_address_id: Option<ListExternalConnectionUploadsParamsFilterCivicAddressId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_id: Option<ListExternalConnectionUploadsParamsFilterLocationId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<ListExternalConnectionUploadsParamsFilterPhoneNumber>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListExternalConnectionUploadsParamsFilterStatus>,
}

/// Generated from the OpenAPI schema for `ListExternalConnectionUploadsParamsFilterCivicAddressId`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionUploadsParamsFilterCivicAddressId {
    /// The civic address ID to filter by
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Generated from the OpenAPI schema for `ListExternalConnectionUploadsParamsFilterLocationId`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionUploadsParamsFilterLocationId {
    /// The location ID to filter by
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Generated from the OpenAPI schema for `ListExternalConnectionUploadsParamsFilterPhoneNumber`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionUploadsParamsFilterPhoneNumber {
    /// The phone number to filter by (partial match)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
    /// The phone number to filter by (exact match)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Generated from the OpenAPI schema for `ListExternalConnectionUploadsParamsFilterStatus`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionUploadsParamsFilterStatus {
    /// The status of the upload to filter by
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<Vec<ListExternalConnectionUploadsParamsFilterStatusEqItem>>,
}

crate::open_enum! {
    /// Values of `ListExternalConnectionUploadsParamsFilterStatusEqItem` (open enum).
    pub enum ListExternalConnectionUploadsParamsFilterStatusEqItem {
        /// `pending_upload`.
        PendingUpload => "pending_upload",
        /// `pending`.
        Pending => "pending",
        /// `in_progress`.
        InProgress => "in_progress",
        /// `success`.
        Success => "success",
        /// `error`.
        Error => "error",
    }
}

/// Generated from the OpenAPI schema for `ListExternalConnectionUploadsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionUploadsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionsParams {
    /// Filter parameter for external connections (deepObject style). Supports filtering by connection_name, external_sip_connection, id, created_at, and phone_number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListExternalConnectionsParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListExternalConnectionsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListExternalConnectionsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionsParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_name: Option<ListExternalConnectionsParamsFilterConnectionName>,
    /// If present, connections with \<code\>created_at\</code\> date matching the given YYYY-MM-DD date will be returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// If present, connections with \<code\>external_sip_connection\</code\> matching the given value will be returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_sip_connection: Option<ListExternalConnectionsParamsFilterExternalSipConnection>,
    /// If present, connections with \<code\>id\</code\> matching the given value will be returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Phone number filter for connections. Note: Despite the 'contains' name, this requires a full E164 match per the original specification.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<ListExternalConnectionsParamsFilterPhoneNumber>,
}

/// Generated from the OpenAPI schema for `ListExternalConnectionsParamsFilterConnectionName`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionsParamsFilterConnectionName {
    /// If present, connections with \<code\>connection_name\</code\> containing the given value will be returned. Matching is not case-sensitive. Requires at least three characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
}

crate::open_enum! {
    /// If present, connections with \<code\>external_sip_connection\</code\> matching the given value will be returned.
    pub enum ListExternalConnectionsParamsFilterExternalSipConnection {
        /// `zoom`.
        Zoom => "zoom",
        /// `operator_connect`.
        OperatorConnect => "operator_connect",
    }
}

/// Phone number filter for connections. Note: Despite the 'contains' name, this requires a full E164 match per the original specification.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionsParamsFilterPhoneNumber {
    /// If present, connections associated with the given phone_number will be returned. A full match is necessary with a e164 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
}

/// Generated from the OpenAPI schema for `ListExternalConnectionsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListExternalConnectionsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `Location`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Location {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_info: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<Uuid>,
    /// Represents whether the location is the default or not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_default: Option<bool>,
}

/// Generated from the OpenAPI schema for `LogMessage`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LogMessage {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<LogMessageMeta>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<LogMessageSource>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Generated from the OpenAPI schema for `LogMessageMeta`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LogMessageMeta {
    /// The external connection the log message is associated with, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_connection_id: Option<String>,
    /// The telephone number the log message is associated with, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telephone_number: Option<String>,
    /// The ticket ID for an operation that generated the log message, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticket_id: Option<String>,
}

/// Generated from the OpenAPI schema for `LogMessageSource`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LogMessageSource {
    /// JSON pointer (RFC6901) to the offending entity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pointer: Option<String>,
}

/// Generated from the OpenAPI schema for `OperatorConnectRefreshResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OperatorConnectRefreshResponse {
    /// A message describing the result of the operation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Describes wether or not the operation was successful
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success: Option<bool>,
}

/// Generated from the OpenAPI schema for `RefreshExternalConnectionUploadsResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RefreshExternalConnectionUploadsResponse {
    /// Describes wether or not the operation was successful
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success: Option<bool>,
}

/// Generated from the OpenAPI schema for `Release`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Release {
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// A message set if there is an error with the upload process.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    /// Represents the status of the release on Microsoft Teams.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ReleaseStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telephone_numbers: Option<Vec<TnReleaseEntry>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tenant_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticket_id: Option<Uuid>,
}

crate::open_enum! {
    /// Represents the status of the release on Microsoft Teams.
    pub enum ReleaseStatus {
        /// `pending_upload`.
        PendingUpload => "pending_upload",
        /// `pending`.
        Pending => "pending",
        /// `in_progress`.
        InProgress => "in_progress",
        /// `complete`.
        Complete => "complete",
        /// `failed`.
        Failed => "failed",
        /// `expired`.
        Expired => "expired",
        /// `unknown`.
        UnknownValue => "unknown",
    }
}

/// Generated from the OpenAPI schema for `TnReleaseEntry`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TnReleaseEntry {
    /// Phone number ID from the Telnyx API.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_id: Option<String>,
    /// Phone number in E164 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
}

/// Generated from the OpenAPI schema for `TnUploadEntry`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TnUploadEntry {
    /// Identifies the civic address assigned to the phone number entry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub civic_address_id: Option<String>,
    /// A code returned by Microsoft Teams if there is an error with the phone number entry upload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<TnUploadEntryErrorCode>,
    /// A message returned by Microsoft Teams if there is an error with the upload process.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    /// Represents the status of the phone number entry upload on Telnyx.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub internal_status: Option<TnUploadEntryInternalStatus>,
    /// Identifies the location assigned to the phone number entry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_id: Option<Uuid>,
    /// Phone number in E164 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Represents the status of the phone number entry upload on Microsoft Teams.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<TnUploadEntryStatus>,
}

crate::open_enum! {
    /// A code returned by Microsoft Teams if there is an error with the phone number entry upload.
    pub enum TnUploadEntryErrorCode {
        /// `internal_error`.
        InternalError => "internal_error",
        /// `unable_to_retrieve_default_location`.
        UnableToRetrieveDefaultLocation => "unable_to_retrieve_default_location",
        /// `unknown_country_code`.
        UnknownCountryCode => "unknown_country_code",
        /// `unable_to_retrieve_location`.
        UnableToRetrieveLocation => "unable_to_retrieve_location",
        /// `unable_to_retrieve_partner_info`.
        UnableToRetrievePartnerInfo => "unable_to_retrieve_partner_info",
        /// `unable_to_match_geography_entry`.
        UnableToMatchGeographyEntry => "unable_to_match_geography_entry",
    }
}

crate::open_enum! {
    /// Represents the status of the phone number entry upload on Telnyx.
    pub enum TnUploadEntryInternalStatus {
        /// `pending_assignment`.
        PendingAssignment => "pending_assignment",
        /// `in_progress`.
        InProgress => "in_progress",
        /// `all_internal_jobs_completed`.
        AllInternalJobsCompleted => "all_internal_jobs_completed",
        /// `release_requested`.
        ReleaseRequested => "release_requested",
        /// `release_completed`.
        ReleaseCompleted => "release_completed",
        /// `error`.
        Error => "error",
    }
}

crate::open_enum! {
    /// Represents the status of the phone number entry upload on Microsoft Teams.
    pub enum TnUploadEntryStatus {
        /// `pending_upload`.
        PendingUpload => "pending_upload",
        /// `pending`.
        Pending => "pending",
        /// `in_progress`.
        InProgress => "in_progress",
        /// `success`.
        Success => "success",
        /// `error`.
        Error => "error",
    }
}

/// Generated from the OpenAPI schema for `UpdateExternalConnectionPhoneNumberRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateExternalConnectionPhoneNumberRequest {
    /// Identifies the location to assign the phone number to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_id: Option<String>,
}

/// Generated from the OpenAPI schema for `UpdateExternalConnectionRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateExternalConnectionRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<ConnectionActive>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<UpdateExternalConnectionRequestInbound>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<UpdateExternalConnectionRequestOutbound>,
    /// Tags associated with the connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// The failover URL where webhooks related to this connection will be sent if sending to the primary URL fails. Must include a scheme, such as 'https'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_failover_url: Option<String>,
    /// The URL where webhooks related to this connection will be sent. Must include a scheme, such as 'https'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_url: Option<String>,
    /// Specifies how many seconds to wait before timing out a webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_timeout_secs: Option<i64>,
}

/// Generated from the OpenAPI schema for `UpdateExternalConnectionRequestInbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateExternalConnectionRequestInbound {
    /// When set, this will limit the number of concurrent inbound calls to phone numbers associated with this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
}

/// Generated from the OpenAPI schema for `UpdateExternalConnectionRequestOutbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateExternalConnectionRequestOutbound {
    /// When set, this will limit the number of concurrent outbound calls to phone numbers associated with this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_voice_profile_id: Option<ExternalVoiceIntegrationsOutboundVoiceProfileId>,
}

/// Generated from the OpenAPI schema for `UpdateLocationBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateLocationBody {
    /// A new static emergency address ID to update the location with
    #[serde(skip_serializing_if = "Option::is_none")]
    pub static_emergency_address_id: Option<String>,
}

/// Generated from the OpenAPI schema for `UpdateLocationResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateLocationResponseData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accepted_address_suggestions: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub static_emergency_address_id: Option<String>,
}

/// Generated from the OpenAPI schema for `Upload`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Upload {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_usages: Option<Vec<UploadAvailableUsagesItem>>,
    /// A code returned by Microsoft Teams if there is an error with the upload process.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    /// A message set if there is an error with the upload process.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_id: Option<String>,
    /// Represents the status of the upload on Microsoft Teams.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<UploadStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tenant_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticket_id: Option<Uuid>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tn_upload_entries: Option<Vec<TnUploadEntry>>,
}

crate::open_enum! {
    /// Available usages for the numbers in the upload on Microsoft Teams.
    pub enum UploadAvailableUsagesItem {
        /// `calling_user_assignment`.
        CallingUserAssignment => "calling_user_assignment",
        /// `first_party_app_assignment`.
        FirstPartyAppAssignment => "first_party_app_assignment",
    }
}

crate::open_enum! {
    /// Represents the status of the upload on Microsoft Teams.
    pub enum UploadStatus {
        /// `pending_upload`.
        PendingUpload => "pending_upload",
        /// `pending`.
        Pending => "pending",
        /// `in_progress`.
        InProgress => "in_progress",
        /// `partial_success`.
        PartialSuccess => "partial_success",
        /// `success`.
        Success => "success",
        /// `error`.
        Error => "error",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type Uuid = serde_json::Value;
