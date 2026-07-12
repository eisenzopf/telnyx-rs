//! `UAC Connections` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `UAC Connections` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct UacConnectionsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> UacConnectionsApi<'a> {
    /// SIP Registration Status
    ///
    /// `GET /sip_registration_status`
    pub fn get_sip_registration_status(
        &self,
        params: GetSipRegistrationStatusParams,
    ) -> crate::ApiRequest<'a, SipRegistrationStatus> {
        self.client
            .op_body(http::Method::GET, "/sip_registration_status")
            .query(&params)
    }

    /// List UAC connections
    ///
    /// `GET /uac_connections`
    pub fn list_uac_connections(
        &self,
        params: ListUacConnectionsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<UacConnection>> {
        self.client
            .op_body(http::Method::GET, "/uac_connections")
            .query(&params)
    }

    /// Create a UAC connection
    ///
    /// `POST /uac_connections`
    pub fn create_uac_connection(
        &self,
        body: CreateUacConnectionRequest,
    ) -> crate::ApiRequest<'a, UacConnection> {
        self.client
            .op_data(http::Method::POST, "/uac_connections")
            .json(&body)
    }

    /// Retrieve a UAC connection
    ///
    /// `GET /uac_connections/{id}`
    pub fn retrieve_uac_connection(&self, id: &str) -> crate::ApiRequest<'a, UacConnection> {
        self.client.op_data(
            http::Method::GET,
            format!("/uac_connections/{}", crate::transport::pct(id)),
        )
    }

    /// Update a UAC connection
    ///
    /// `PATCH /uac_connections/{id}`
    pub fn update_uac_connection(
        &self,
        id: &str,
        body: UpdateUacConnectionRequest,
    ) -> crate::ApiRequest<'a, UacConnection> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/uac_connections/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete a UAC connection
    ///
    /// `DELETE /uac_connections/{id}`
    pub fn delete_uac_connection(&self, id: &str) -> crate::ApiRequest<'a, UacConnection> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/uac_connections/{}", crate::transport::pct(id)),
        )
    }

    /// Check a UAC Connection Registration Status
    ///
    /// `POST /uac_connections/{id}/actions/check_registration_status`
    pub fn check_uac_connection_registration_status(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, CheckUacConnectionRegistrationStatusResponseData> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/uac_connections/{}/actions/check_registration_status",
                crate::transport::pct(id)
            ),
        )
    }
}

crate::open_enum! {
    /// `Latency` directs Telnyx to route media through the site with the lowest round-trip time to the user's connection. Telnyx calculates this time using ICMP ping messages. This can be disabled by specifying a site to handle all media.
    pub enum AnchorsiteOverride {
        /// `Latency`.
        Latency => "Latency",
        /// `Chicago, IL`.
        ChicagoIl => "Chicago, IL",
        /// `Ashburn, VA`.
        AshburnVa => "Ashburn, VA",
        /// `San Jose, CA`.
        SanJoseCa => "San Jose, CA",
        /// `Sydney, Australia`.
        SydneyAustralia => "Sydney, Australia",
        /// `Amsterdam, Netherlands`.
        AmsterdamNetherlands => "Amsterdam, Netherlands",
        /// `London, UK`.
        LondonUk => "London, UK",
        /// `Toronto, Canada`.
        TorontoCanada => "Toronto, Canada",
        /// `Vancouver, Canada`.
        VancouverCanada => "Vancouver, Canada",
        /// `Frankfurt, Germany`.
        FrankfurtGermany => "Frankfurt, Germany",
    }
}

/// Generated from the OpenAPI schema for `CheckUacConnectionRegistrationStatusResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CheckUacConnectionRegistrationStatusResponseData {
    /// The ip used during the SIP connection
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_registration: Option<String>,
    /// The port of the SIP connection
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<i64>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The user name of the SIP connection
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_username: Option<String>,
    /// The current registration status of your SIP connection
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<CheckUacConnectionRegistrationStatusResponseDataStatus>,
    /// The protocol of the SIP connection
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport: Option<String>,
    /// The user agent of the SIP connection
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
}

crate::open_enum! {
    /// The current registration status of your SIP connection
    pub enum CheckUacConnectionRegistrationStatusResponseDataStatus {
        /// `Not Applicable`.
        NotApplicable => "Not Applicable",
        /// `Not Registered`.
        NotRegistered => "Not Registered",
        /// `Failed`.
        Failed => "Failed",
        /// `Expired`.
        Expired => "Expired",
        /// `Registered`.
        Registered => "Registered",
        /// `Unregistered`.
        Unregistered => "Unregistered",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type ConnectionAndroidPushCredentialId = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type ConnectionIosPushCredentialId = serde_json::Value;

/// Configuration options for Jitter Buffer. Enables Jitter Buffer for RTP streams of SIP Trunking calls. The feature is off unless enabled. You may define min and max values in msec for customized buffering behaviors. Larger values add latency but tolerate more jitter, while smaller values reduce laten…
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConnectionJitterBuffer {
    /// Enables Jitter Buffer for RTP streams of SIP Trunking calls. The feature is off unless enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_jitter_buffer: Option<bool>,
    /// The maximum jitter buffer size in milliseconds. Must be between 40 and 400. Has no effect if enable_jitter_buffer is not true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jitterbuffer_msec_max: Option<i64>,
    /// The minimum jitter buffer size in milliseconds. Must be between 40 and 400. Has no effect if enable_jitter_buffer is not true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jitterbuffer_msec_min: Option<i64>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type ConnectionName = serde_json::Value;

crate::open_enum! {
    /// Controls when noise suppression is applied to calls. When set to 'inbound', noise suppression is applied to incoming audio. When set to 'outbound', it's applied to outgoing audio. When set to 'both', it's applied in both directions. When set to 'disabled', noise suppression is turned off.
    pub enum ConnectionNoiseSuppression {
        /// `inbound`.
        Inbound => "inbound",
        /// `outbound`.
        Outbound => "outbound",
        /// `both`.
        Both => "both",
        /// `disabled`.
        Disabled => "disabled",
    }
}

/// Configuration options for noise suppression. These settings are stored regardless of the noise_suppression value, but only take effect when noise_suppression is not 'disabled'. If you disable noise suppression and later re-enable it, the previously configured settings will be used.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConnectionNoiseSuppressionDetails {
    /// The attenuation limit value for the selected engine. Default values vary by engine: 0 for 'denoiser', 80 for 'deep_filter_net', 'deep_filter_net_large', and all Krisp engines ('krisp_viva_tel', 'krisp_viva_tel_lite', 'krisp_viva_promodel', 'krisp_viva_ss'), 100 for 'quail_voice_focus'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attenuation_limit: Option<i64>,
    /// The noise suppression engine to use. 'denoiser' is the default engine. 'deep_filter_net' and 'deep_filter_net_large' are alternative engines with different performance characteristics. Krisp engines ('krisp_viva_tel', 'krisp_viva_tel_lite', 'krisp_viva_promodel', 'krisp_viva_ss') provide advanced no…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub engine: Option<ConnectionNoiseSuppressionDetailsEngine>,
}

crate::open_enum! {
    /// The noise suppression engine to use. 'denoiser' is the default engine. 'deep_filter_net' and 'deep_filter_net_large' are alternative engines with different performance characteristics. Krisp engines ('krisp_viva_tel', 'krisp_viva_tel_lite', 'krisp_viva_promodel', 'krisp_viva_ss') provide advanced no…
    pub enum ConnectionNoiseSuppressionDetailsEngine {
        /// `denoiser`.
        Denoiser => "denoiser",
        /// `deep_filter_net`.
        DeepFilterNet => "deep_filter_net",
        /// `deep_filter_net_large`.
        DeepFilterNetLarge => "deep_filter_net_large",
        /// `krisp_viva_tel`.
        KrispVivaTel => "krisp_viva_tel",
        /// `krisp_viva_tel_lite`.
        KrispVivaTelLite => "krisp_viva_tel_lite",
        /// `krisp_viva_promodel`.
        KrispVivaPromodel => "krisp_viva_promodel",
        /// `krisp_viva_ss`.
        KrispVivaSs => "krisp_viva_ss",
        /// `quail_voice_focus`.
        QuailVoiceFocus => "quail_voice_focus",
    }
}

/// Generated from the OpenAPI schema for `ConnectionRtcpSettings`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConnectionRtcpSettings {
    /// BETA - Enable the capture and storage of RTCP messages to create QoS reports on the Telnyx Mission Control Portal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capture_enabled: Option<bool>,
    /// RTCP port by default is rtp+1, it can also be set to rtcp-mux
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<ConnectionRtcpSettingsPort>,
    /// RTCP reports are sent to customers based on the frequency set. Frequency is in seconds and it can be set to values from 5 to 3000 seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_frequency_secs: Option<i64>,
}

crate::open_enum! {
    /// RTCP port by default is rtp+1, it can also be set to rtcp-mux
    pub enum ConnectionRtcpSettingsPort {
        /// `rtcp-mux`.
        RtcpMux => "rtcp-mux",
        /// `rtp+1`.
        Rtp1 => "rtp+1",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type ConnectionsOutboundVoiceProfileId = serde_json::Value;

/// A UAC (User Agent Client) Connection registers Telnyx to your PBX — the opposite of a standard SIP trunk, where the PBX registers to Telnyx. Use UAC when your PBX doesn’t support outbound SIP registration or you need Telnyx to maintain the registration.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateUacConnectionRequest {
    /// Defaults to true
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchorsite_override: Option<AnchorsiteOverride>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub android_push_credential_id: Option<ConnectionAndroidPushCredentialId>,
    /// Specifies if call cost webhooks should be sent for this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_cost_in_webhooks: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_name: Option<ConnectionName>,
    /// When enabled, Telnyx will generate comfort noise when you place the call on hold. If disabled, you will need to generate comfort noise or on hold music to avoid RTP timeout.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_on_hold_comfort_noise_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dtmf_type: Option<DtmfType>,
    /// Encode the SIP contact header sent by Telnyx to avoid issues for NAT or ALG scenarios.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encode_contact_header_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encrypted_media: Option<EncryptedMedia>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_uac_settings: Option<UacExternalSettings>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<UacInboundRequest>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub internal_uac_settings: Option<UacInternalSettings>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ios_push_credential_id: Option<ConnectionIosPushCredentialId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jitter_buffer: Option<ConnectionJitterBuffer>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_suppression: Option<ConnectionNoiseSuppression>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_suppression_details: Option<ConnectionNoiseSuppressionDetails>,
    /// Enable on-net T38 if you prefer the sender and receiver negotiating T38 directly if both are on the Telnyx network. If this is disabled, Telnyx will be able to use T38 on just one leg of the call depending on each leg's settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub onnet_t38_passthrough_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<UacOutbound>,
    /// The password to be used as part of the credentials. Must be 8 to 128 characters long.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtcp_settings: Option<ConnectionRtcpSettings>,
    /// This feature enables inbound SIP URI calls to your Credential Auth Connection. If enabled for all (unrestricted) then anyone who calls the SIP URI \<your-username\>@telnyx.com will be connected to your Connection. You can also choose to allow only calls that are originated on any Connections under y…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_uri_calling_preference: Option<CreateUacConnectionRequestSipUriCallingPreference>,
    /// Tags associated with the connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// The user name to be used as part of the credentials. Must be 4-32 characters long and alphanumeric values only (no spaces or special characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_name: Option<String>,
    /// Determines which webhook format will be used, Telnyx API v1, v2 or texml. Note - texml can only be set when the outbound object parameter call_parking_enabled is included and set to true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_api_version: Option<CreateUacConnectionRequestWebhookApiVersion>,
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

crate::open_enum! {
    /// This feature enables inbound SIP URI calls to your Credential Auth Connection. If enabled for all (unrestricted) then anyone who calls the SIP URI \<your-username\>@telnyx.com will be connected to your Connection. You can also choose to allow only calls that are originated on any Connections under y…
    pub enum CreateUacConnectionRequestSipUriCallingPreference {
        /// `disabled`.
        Disabled => "disabled",
        /// `unrestricted`.
        Unrestricted => "unrestricted",
        /// `internal`.
        Internal => "internal",
    }
}

crate::open_enum! {
    /// Determines which webhook format will be used, Telnyx API v1, v2 or texml. Note - texml can only be set when the outbound object parameter call_parking_enabled is included and set to true.
    pub enum CreateUacConnectionRequestWebhookApiVersion {
        /// `1`.
        N1 => "1",
        /// `2`.
        N2 => "2",
        /// `texml`.
        Texml => "texml",
    }
}

crate::open_enum! {
    /// Sets the type of DTMF digits sent from Telnyx to this Connection. Note that DTMF digits sent to Telnyx will be accepted in all formats.
    pub enum DtmfType {
        /// `RFC 2833`.
        Rfc2833 => "RFC 2833",
        /// `Inband`.
        Inband => "Inband",
        /// `SIP INFO`.
        SipInfo => "SIP INFO",
    }
}

crate::open_enum! {
    /// Enable use of SRTP for encryption. Cannot be set if the transport_portocol is TLS.
    pub enum EncryptedMedia {
        /// `SRTP`.
        Srtp => "SRTP",
    }
}

/// Generated from the OpenAPI schema for `Fqdn`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Fqdn {
    /// ID of the FQDN connection to which this FQDN is attached.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// The DNS record type for the FQDN. For cases where a port is not set, the DNS record type must be 'srv'. For cases where a port is set, the DNS record type must be 'a'. If the DNS record type is 'a' and a port is not specified, 5060 will be used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_record_type: Option<String>,
    /// FQDN represented by this resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fqdn: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Port to use when connecting to this FQDN.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<i64>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetSipRegistrationStatusParams {
    /// The kind of credential to look up. `uac_external_credential` is keyed by `connection_id`; `telephony_credential` is keyed by `username`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_type: Option<GetSipRegistrationStatusParamsCredentialType>,
    /// Identifier of the UAC connection to look up. Required when `credential_type` is `uac_external_credential`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// SIP username of the telephony credential to look up. Required when `credential_type` is `telephony_credential`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
}

crate::open_enum! {
    /// Values of `GetSipRegistrationStatusParamsCredentialType` (open enum).
    pub enum GetSipRegistrationStatusParamsCredentialType {
        /// `uac_external_credential`.
        UacExternalCredential => "uac_external_credential",
        /// `telephony_credential`.
        TelephonyCredential => "telephony_credential",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListUacConnectionsParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[connection_name\], filter\[fqdn\], filter\[outbound_voice_profile_id\], filter\[outbound.outbound_voice_profile_id\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListUacConnectionsParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListUacConnectionsParamsPage>,
    /// Specifies the sort order for results. By default sorting direction is ascending. To have the results sorted in descending order add the \<code\> -\</code\> prefix.\<br/\>\<br/\> That is: \<ul\> \<li\> \<code\>connection_name\</code\>: sorts the result by the \<code\>connection_name\</code\> field in…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListUacConnectionsParamsSort>,
}

/// Generated from the OpenAPI schema for `ListUacConnectionsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListUacConnectionsParamsFilter {
    /// Filter by connection_name using nested operations
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_name: Option<ListUacConnectionsParamsFilterConnectionName>,
    /// If present, connections with an `fqdn` that equals the given value will be returned. Matching is case-sensitive, and the full string must match.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fqdn: Option<String>,
    /// Identifies the associated outbound voice profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_voice_profile_id: Option<String>,
}

/// Filter by connection_name using nested operations
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListUacConnectionsParamsFilterConnectionName {
    /// If present, connections with \<code\>connection_name\</code\> containing the given value will be returned. Matching is not case-sensitive. Requires at least three characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
}

/// Generated from the OpenAPI schema for `ListUacConnectionsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListUacConnectionsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

crate::open_enum! {
    /// Values of `ListUacConnectionsParamsSort` (open enum).
    pub enum ListUacConnectionsParamsSort {
        /// `created_at`.
        CreatedAt => "created_at",
        /// `connection_name`.
        ConnectionName => "connection_name",
        /// `active`.
        Active => "active",
    }
}

/// Generated from the OpenAPI schema for `SipRegistrationStatus`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SipRegistrationStatus {
    /// Identifier of the connection associated with the credential.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// Human-readable connection name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_name: Option<String>,
    /// The credential type that was looked up.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_type: Option<SipRegistrationStatusCredentialType>,
    /// SIP username used for the registration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_username: Option<String>,
    /// SIP response from the last registration attempt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_registration_response: Option<String>,
    /// True if the endpoint is currently registered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registered: Option<bool>,
    /// Detailed registration information reported by the registrar. The populated fields depend on `credential_type`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_registration_details: Option<SipRegistrationStatusSipRegistrationDetails>,
    /// Human-readable registration status derived from the registrar state.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_registration_status: Option<SipRegistrationStatusSipRegistrationStatus>,
}

crate::open_enum! {
    /// The credential type that was looked up.
    pub enum SipRegistrationStatusCredentialType {
        /// `uac_external_credential`.
        UacExternalCredential => "uac_external_credential",
        /// `telephony_credential`.
        TelephonyCredential => "telephony_credential",
    }
}

/// Detailed registration information reported by the registrar. The populated fields depend on `credential_type`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SipRegistrationStatusSipRegistrationDetails {
    /// Number of authentication retries on the last attempt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_retries: Option<i64>,
    /// Unix timestamp when the current registration expires.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires: Option<i64>,
    /// Count of consecutive registration failures.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failures: Option<i64>,
    /// Timestamp when the registration row was last modified (telephony_credential).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified: Option<String>,
    /// Unix timestamp of the next scheduled registration action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_action_at: Option<i64>,
    /// Registrar node handling the registration (telephony_credential).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node: Option<String>,
    /// SIP URI user@host of the registered contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_uri_user_host: Option<String>,
    /// Transport used for the registration, e.g. UDP/TCP/TLS (telephony_credential).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport: Option<String>,
    /// IP address of the registered user agent (telephony_credential).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ua_ip: Option<String>,
    /// Port of the registered user agent (telephony_credential).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ua_port: Option<i64>,
    /// Registration uptime reported by the registrar.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uptime: Option<i64>,
}

crate::open_enum! {
    /// Human-readable registration status derived from the registrar state.
    pub enum SipRegistrationStatusSipRegistrationStatus {
        /// `unregistering`.
        Unregistering => "unregistering",
        /// `connection_disabled`.
        ConnectionDisabled => "connection_disabled",
        /// `standby`.
        Standby => "standby",
        /// `failed`.
        Failed => "failed",
        /// `trying`.
        Trying => "trying",
        /// `registered`.
        Registered => "registered",
        /// `unknown`.
        UnknownValue => "unknown",
    }
}

/// A UAC (User Agent Client) Connection registers Telnyx to your PBX — the opposite of a standard SIP trunk, where the PBX registers to Telnyx. Use UAC when your PBX doesn’t support outbound SIP registration or you need Telnyx to maintain the registration.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UacConnection {
    /// Defaults to true
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchorsite_override: Option<AnchorsiteOverride>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub android_push_credential_id: Option<ConnectionAndroidPushCredentialId>,
    /// The authentication strategy used by this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authentication: Option<UacConnectionAuthentication>,
    /// Specifies if call cost webhooks should be sent for this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_cost_in_webhooks: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_name: Option<String>,
    /// ISO-8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// When enabled, Telnyx will generate comfort noise when you place the call on hold. If disabled, you will need to generate comfort noise or on hold music to avoid RTP timeout.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_on_hold_comfort_noise_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dtmf_type: Option<DtmfType>,
    /// Encode the SIP contact header sent by Telnyx to avoid issues for NAT or ALG scenarios.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encode_contact_header_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encrypted_media: Option<EncryptedMedia>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_uac_settings: Option<UacExternalSettings>,
    /// The Telnyx-managed FQDN generated for the UAC connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fqdn: Option<String>,
    /// The fixed outbound authentication mode used by UAC FQDN records.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fqdn_outbound_authentication: Option<UacConnectionFqdnOutboundAuthentication>,
    /// FQDN records managed automatically by the UAC connection lifecycle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fqdns: Option<Vec<Fqdn>>,
    /// Identifies the type of resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<UacInbound>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub internal_uac_settings: Option<UacInternalSettings>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ios_push_credential_id: Option<ConnectionIosPushCredentialId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jitter_buffer: Option<ConnectionJitterBuffer>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_suppression: Option<ConnectionNoiseSuppression>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_suppression_details: Option<ConnectionNoiseSuppressionDetails>,
    /// Enable on-net T38 if you prefer the sender and receiver negotiating T38 directly if both are on the Telnyx network. If this is disabled, Telnyx will be able to use T38 on just one leg of the call depending on each leg's settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub onnet_t38_passthrough_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<UacOutbound>,
    /// The password to be used as part of the credentials. Must be 8 to 128 characters long.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The most recently known SIP registration status for this UAC connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registration_status: Option<String>,
    /// ISO 8601 formatted date indicating when the registration status was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registration_status_updated_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtcp_settings: Option<ConnectionRtcpSettings>,
    /// This feature enables inbound SIP URI calls to your Credential Auth Connection. If enabled for all (unrestricted) then anyone who calls the SIP URI \<your-username\>@telnyx.com will be connected to your Connection. You can also choose to allow only calls that are originated on any Connections under y…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_uri_calling_preference: Option<UacConnectionSipUriCallingPreference>,
    /// Tags associated with the connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// ISO-8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// The user name to be used as part of the credentials. Must be 4-32 characters long and alphanumeric values only (no spaces or special characters). At least one of the first 5 characters must be a letter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_name: Option<String>,
    /// Determines which webhook format will be used, Telnyx API v1 or v2.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_api_version: Option<UacConnectionWebhookApiVersion>,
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

crate::open_enum! {
    /// The authentication strategy used by this connection.
    pub enum UacConnectionAuthentication {
        /// `uac-authentication`.
        UacAuthentication => "uac-authentication",
    }
}

crate::open_enum! {
    /// The fixed outbound authentication mode used by UAC FQDN records.
    pub enum UacConnectionFqdnOutboundAuthentication {
        /// `credential-authentication`.
        CredentialAuthentication => "credential-authentication",
    }
}

crate::open_enum! {
    /// This feature enables inbound SIP URI calls to your Credential Auth Connection. If enabled for all (unrestricted) then anyone who calls the SIP URI \<your-username\>@telnyx.com will be connected to your Connection. You can also choose to allow only calls that are originated on any Connections under y…
    pub enum UacConnectionSipUriCallingPreference {
        /// `disabled`.
        Disabled => "disabled",
        /// `unrestricted`.
        Unrestricted => "unrestricted",
        /// `internal`.
        Internal => "internal",
    }
}

crate::open_enum! {
    /// Determines which webhook format will be used, Telnyx API v1 or v2.
    pub enum UacConnectionWebhookApiVersion {
        /// `1`.
        N1 => "1",
        /// `2`.
        N2 => "2",
    }
}

/// External SIP peer settings used by Telnyx when registering to your PBX and routing outbound calls.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UacExternalSettings {
    /// The authentication username used in SIP digest authentication. If not set, the Username value will be used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_username: Option<String>,
    /// The registration interval, in seconds, indicating how often the system refreshes the SIP registration with the external SIP peer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration_sec: Option<i64>,
    /// The user portion of the SIP From header used in outbound requests. This controls the caller identity presented to the external SIP peer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_user: Option<String>,
    /// An optional SIP proxy used to route outbound requests before reaching the external SIP peer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_proxy: Option<String>,
    /// The SIP password used for digest authentication with the external SIP peer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// The SIP proxy address of the external SIP peer used for registrations and outbound call routing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy: Option<String>,
    /// The transport protocol used for SIP signaling when communicating with the external SIP peer. One of UDP, TLS, or TCP.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport: Option<UacExternalSettingsTransport>,
    /// The SIP username used to authenticate with the external SIP peer for registrations and outbound calls. Must start with a letter or number and contain only letters, numbers, hyphens, and underscores.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
}

crate::open_enum! {
    /// The transport protocol used for SIP signaling when communicating with the external SIP peer. One of UDP, TLS, or TCP.
    pub enum UacExternalSettingsTransport {
        /// `UDP`.
        Udp => "UDP",
        /// `TLS`.
        Tls => "TLS",
        /// `TCP`.
        Tcp => "TCP",
    }
}

/// Generated from the OpenAPI schema for `UacInbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UacInbound {
    /// This setting allows you to set the format with which the caller's number (ANI) is sent for inbound phone calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ani_number_format: Option<UacInboundAniNumberFormat>,
    /// When set, this will limit the total number of inbound calls to phone numbers associated with this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Defines the list of codecs that Telnyx will send for inbound calls to a specific number on your portal account, in priority order. This only works when the Connection the number is assigned to uses Media Handling mode: default. OPUS and H.264 codecs are available only when using TCP or TLS transport…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codecs: Option<Vec<String>>,
    /// Default routing method to be used when a number is associated with the connection. Must be one of the routing method types or left blank, other values are not allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_routing_method: Option<UacInboundDefaultRoutingMethod>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dnis_number_format: Option<UacInboundDnisNumberFormat>,
    /// Generate ringback tone through 183 session progress message with early media.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generate_ringback_tone: Option<bool>,
    /// When set, inbound phone calls will receive ISUP parameters via SIP headers. (Only when available and only when using TCP or TLS transport.)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub isup_headers_enabled: Option<bool>,
    /// Enable PRACK messages as defined in RFC3262.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prack_enabled: Option<bool>,
    /// When enabled the SIP Connection will receive the Identity header with Shaken/Stir data in the SIP INVITE message of inbound calls, even when using UDP transport.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shaken_stir_enabled: Option<bool>,
    /// When enabled, allows multiple devices to ring simultaneously on incoming calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub simultaneous_ringing: Option<UacInboundSimultaneousRinging>,
    /// Defaults to true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_compact_headers_enabled: Option<bool>,
    /// Selects which `sip_region` to receive inbound calls from. If null, the default region (US) will be used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_region: Option<UacInboundSipRegion>,
    /// The Telnyx-generated SIP subdomain for this UAC connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_subdomain: Option<String>,
    /// Controls which SIP URI callers may reach this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_subdomain_receive_settings: Option<UacInboundSipSubdomainReceiveSettings>,
    /// Time(sec) before aborting if connection is not made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_1xx_secs: Option<i64>,
    /// Time(sec) before aborting if call is unanswered (min: 1, max: 600).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_2xx_secs: Option<i64>,
}

crate::open_enum! {
    /// This setting allows you to set the format with which the caller's number (ANI) is sent for inbound phone calls.
    pub enum UacInboundAniNumberFormat {
        /// `+E.164`.
        E164 => "+E.164",
        /// `+E.164-national`.
        E164National => "+E.164-national",
    }
}

crate::open_enum! {
    /// Default routing method to be used when a number is associated with the connection. Must be one of the routing method types or left blank, other values are not allowed.
    pub enum UacInboundDefaultRoutingMethod {
        /// `sequential`.
        Sequential => "sequential",
        /// `round-robin`.
        RoundRobin => "round-robin",
    }
}

crate::open_enum! {
    /// Values of `UacInboundDnisNumberFormat` (open enum).
    pub enum UacInboundDnisNumberFormat {
        /// `+e164`.
        E164 => "+e164",
        /// `national`.
        National => "national",
        /// `sip_username`.
        SipUsername => "sip_username",
    }
}

/// Inbound settings that can be supplied when creating or updating a UAC connection. The SIP subdomain fields returned in UAC connection responses are generated by Telnyx and are not accepted as request parameters.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UacInboundRequest {
    /// This setting allows you to set the format with which the caller's number (ANI) is sent for inbound phone calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ani_number_format: Option<UacInboundRequestAniNumberFormat>,
    /// When set, this will limit the total number of inbound calls to phone numbers associated with this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Defines the list of codecs that Telnyx will send for inbound calls to a specific number on your portal account, in priority order. This only works when the Connection the number is assigned to uses Media Handling mode: default. OPUS and H.264 codecs are available only when using TCP or TLS transport…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codecs: Option<Vec<String>>,
    /// Default routing method to be used when a number is associated with the connection. Must be one of the routing method types or left blank, other values are not allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_routing_method: Option<UacInboundRequestDefaultRoutingMethod>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dnis_number_format: Option<UacInboundRequestDnisNumberFormat>,
    /// Generate ringback tone through 183 session progress message with early media.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generate_ringback_tone: Option<bool>,
    /// When set, inbound phone calls will receive ISUP parameters via SIP headers. (Only when available and only when using TCP or TLS transport.)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub isup_headers_enabled: Option<bool>,
    /// Enable PRACK messages as defined in RFC3262.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prack_enabled: Option<bool>,
    /// When enabled the SIP Connection will receive the Identity header with Shaken/Stir data in the SIP INVITE message of inbound calls, even when using UDP transport.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shaken_stir_enabled: Option<bool>,
    /// When enabled, allows multiple devices to ring simultaneously on incoming calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub simultaneous_ringing: Option<UacInboundRequestSimultaneousRinging>,
    /// Defaults to true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_compact_headers_enabled: Option<bool>,
    /// Selects which `sip_region` to receive inbound calls from. If null, the default region (US) will be used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_region: Option<UacInboundRequestSipRegion>,
    /// Time(sec) before aborting if connection is not made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_1xx_secs: Option<i64>,
    /// Time(sec) before aborting if call is unanswered (min: 1, max: 600).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_2xx_secs: Option<i64>,
}

crate::open_enum! {
    /// This setting allows you to set the format with which the caller's number (ANI) is sent for inbound phone calls.
    pub enum UacInboundRequestAniNumberFormat {
        /// `+E.164`.
        E164 => "+E.164",
        /// `+E.164-national`.
        E164National => "+E.164-national",
    }
}

crate::open_enum! {
    /// Default routing method to be used when a number is associated with the connection. Must be one of the routing method types or left blank, other values are not allowed.
    pub enum UacInboundRequestDefaultRoutingMethod {
        /// `sequential`.
        Sequential => "sequential",
        /// `round-robin`.
        RoundRobin => "round-robin",
    }
}

crate::open_enum! {
    /// Values of `UacInboundRequestDnisNumberFormat` (open enum).
    pub enum UacInboundRequestDnisNumberFormat {
        /// `+e164`.
        E164 => "+e164",
        /// `national`.
        National => "national",
        /// `sip_username`.
        SipUsername => "sip_username",
    }
}

crate::open_enum! {
    /// When enabled, allows multiple devices to ring simultaneously on incoming calls.
    pub enum UacInboundRequestSimultaneousRinging {
        /// `disabled`.
        Disabled => "disabled",
        /// `enabled`.
        Enabled => "enabled",
    }
}

crate::open_enum! {
    /// Selects which `sip_region` to receive inbound calls from. If null, the default region (US) will be used.
    pub enum UacInboundRequestSipRegion {
        /// `US`.
        Us => "US",
        /// `Europe`.
        Europe => "Europe",
        /// `Australia`.
        Australia => "Australia",
    }
}

crate::open_enum! {
    /// When enabled, allows multiple devices to ring simultaneously on incoming calls.
    pub enum UacInboundSimultaneousRinging {
        /// `disabled`.
        Disabled => "disabled",
        /// `enabled`.
        Enabled => "enabled",
    }
}

crate::open_enum! {
    /// Selects which `sip_region` to receive inbound calls from. If null, the default region (US) will be used.
    pub enum UacInboundSipRegion {
        /// `US`.
        Us => "US",
        /// `Europe`.
        Europe => "Europe",
        /// `Australia`.
        Australia => "Australia",
    }
}

crate::open_enum! {
    /// Controls which SIP URI callers may reach this connection.
    pub enum UacInboundSipSubdomainReceiveSettings {
        /// `only_my_connections`.
        OnlyMyConnections => "only_my_connections",
        /// `from_anyone`.
        FromAnyone => "from_anyone",
    }
}

/// Internal Telnyx-side settings for a UAC connection.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UacInternalSettings {
    /// The SIP URI that Telnyx will call when handling an inbound request from the external peer. Do not include a `sip:` prefix. The value must be in the format `userinfo@<subdomain.>sip.telnyx.com` or `userinfo@<subdomain.>sipdev.telnyx.com`; the userinfo portion may contain only letters, digits, hyphens…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination_uri: Option<String>,
}

/// Generated from the OpenAPI schema for `UacOutbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UacOutbound {
    /// Set a phone number as the ani_override value to override caller id number on outbound calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ani_override: Option<String>,
    /// Specifies when we apply your ani_override setting. Only applies when ani_override is not blank.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ani_override_type: Option<UacOutboundAniOverrideType>,
    /// Forces all SIP calls originated on this connection to be "parked" instead of "bridged" to the destination specified on the URI. Parked calls will return ringback to the caller and will await for a Call Control command to define which action will be taken next.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_parking_enabled: Option<bool>,
    /// When set, this will limit the total number of outbound calls to phone numbers associated with this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Generate ringback tone through 183 session progress message with early media.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generate_ringback_tone: Option<bool>,
    /// When set, ringback will not wait for indication before sending ringback tone to calling party.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instant_ringback_enabled: Option<bool>,
    /// A 2-character country code specifying the country whose national dialing rules should be used. For example, if set to `US` then any US number can be dialed without preprending +1 to the number. When left blank, Telnyx will try US and GB dialing rules, in that order, by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub localization: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_voice_profile_id: Option<ConnectionsOutboundVoiceProfileId>,
    /// This setting only affects connections with Fax-type Outbound Voice Profiles. The setting dictates whether or not Telnyx sends a t.38 reinvite.\<br/\>\<br/\> By default, Telnyx will send the re-invite. If set to `customer`, the caller is expected to send the t.38 reinvite.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub t38_reinvite_source: Option<UacOutboundT38ReinviteSource>,
}

crate::open_enum! {
    /// Specifies when we apply your ani_override setting. Only applies when ani_override is not blank.
    pub enum UacOutboundAniOverrideType {
        /// `always`.
        Always => "always",
        /// `normal`.
        Normal => "normal",
        /// `emergency`.
        Emergency => "emergency",
    }
}

crate::open_enum! {
    /// This setting only affects connections with Fax-type Outbound Voice Profiles. The setting dictates whether or not Telnyx sends a t.38 reinvite.\<br/\>\<br/\> By default, Telnyx will send the re-invite. If set to `customer`, the caller is expected to send the t.38 reinvite.
    pub enum UacOutboundT38ReinviteSource {
        /// `telnyx`.
        Telnyx => "telnyx",
        /// `customer`.
        Customer => "customer",
        /// `disabled`.
        Disabled => "disabled",
        /// `passthru`.
        Passthru => "passthru",
        /// `caller-passthru`.
        CallerPassthru => "caller-passthru",
        /// `callee-passthru`.
        CalleePassthru => "callee-passthru",
    }
}

/// Parameters that can be updated in a UAC connection. A UAC (User Agent Client) Connection registers Telnyx to your PBX — the opposite of a standard SIP trunk, where the PBX registers to Telnyx. Use UAC when your PBX doesn’t support outbound SIP registration or you need Telnyx to maintain the registra…
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateUacConnectionRequest {
    /// Defaults to true
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchorsite_override: Option<AnchorsiteOverride>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub android_push_credential_id: Option<ConnectionAndroidPushCredentialId>,
    /// Specifies if call cost webhooks should be sent for this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_cost_in_webhooks: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_name: Option<ConnectionName>,
    /// When enabled, Telnyx will generate comfort noise when you place the call on hold. If disabled, you will need to generate comfort noise or on hold music to avoid RTP timeout.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_on_hold_comfort_noise_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dtmf_type: Option<DtmfType>,
    /// Encode the SIP contact header sent by Telnyx to avoid issues for NAT or ALG scenarios.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encode_contact_header_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encrypted_media: Option<EncryptedMedia>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_uac_settings: Option<UacExternalSettings>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<UacInboundRequest>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub internal_uac_settings: Option<UacInternalSettings>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ios_push_credential_id: Option<ConnectionIosPushCredentialId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jitter_buffer: Option<ConnectionJitterBuffer>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_suppression: Option<ConnectionNoiseSuppression>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_suppression_details: Option<ConnectionNoiseSuppressionDetails>,
    /// Enable on-net T38 if you prefer the sender and receiver negotiating T38 directly if both are on the Telnyx network. If this is disabled, Telnyx will be able to use T38 on just one leg of the call depending on each leg's settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub onnet_t38_passthrough_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<UacOutbound>,
    /// The password to be used as part of the credentials. Must be 8 to 128 characters long.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtcp_settings: Option<ConnectionRtcpSettings>,
    /// This feature enables inbound SIP URI calls to your Credential Auth Connection. If enabled for all (unrestricted) then anyone who calls the SIP URI \<your-username\>@telnyx.com will be connected to your Connection. You can also choose to allow only calls that are originated on any Connections under y…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_uri_calling_preference: Option<UpdateUacConnectionRequestSipUriCallingPreference>,
    /// Tags associated with the connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// The user name to be used as part of the credentials. Must be 4-32 characters long and alphanumeric values only (no spaces or special characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_name: Option<String>,
    /// Determines which webhook format will be used, Telnyx API v1 or v2.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_api_version: Option<UpdateUacConnectionRequestWebhookApiVersion>,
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

crate::open_enum! {
    /// This feature enables inbound SIP URI calls to your Credential Auth Connection. If enabled for all (unrestricted) then anyone who calls the SIP URI \<your-username\>@telnyx.com will be connected to your Connection. You can also choose to allow only calls that are originated on any Connections under y…
    pub enum UpdateUacConnectionRequestSipUriCallingPreference {
        /// `disabled`.
        Disabled => "disabled",
        /// `unrestricted`.
        Unrestricted => "unrestricted",
        /// `internal`.
        Internal => "internal",
    }
}

crate::open_enum! {
    /// Determines which webhook format will be used, Telnyx API v1 or v2.
    pub enum UpdateUacConnectionRequestWebhookApiVersion {
        /// `1`.
        N1 => "1",
        /// `2`.
        N2 => "2",
    }
}
