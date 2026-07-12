//! `FQDN Connections` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `FQDN Connections` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct FqdnConnectionsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> FqdnConnectionsApi<'a> {
    /// List FQDN connections
    ///
    /// `GET /fqdn_connections`
    pub fn list_fqdn_connections(
        &self,
        params: ListFqdnConnectionsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<FqdnConnection>> {
        self.client
            .op_body(http::Method::GET, "/fqdn_connections")
            .query(&params)
    }

    /// Retrieve an FQDN connection
    ///
    /// `GET /fqdn_connections/{id}`
    pub fn retrieve_fqdn_connection(&self, id: &str) -> crate::ApiRequest<'a, FqdnConnection> {
        self.client.op_data(
            http::Method::GET,
            format!("/fqdn_connections/{}", crate::transport::pct(id)),
        )
    }

    /// Delete an FQDN connection
    ///
    /// `DELETE /fqdn_connections/{id}`
    pub fn delete_fqdn_connection(&self, id: &str) -> crate::ApiRequest<'a, FqdnConnection> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/fqdn_connections/{}", crate::transport::pct(id)),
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

/// Free-form schema in the spec; kept as raw JSON.
pub type CreatedAt = serde_json::Value;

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

/// Generated from the OpenAPI schema for `FqdnConnection`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct FqdnConnection {
    /// Defaults to true
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Indicates whether DTMF timestamp adjustment is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adjust_dtmf_timestamp: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchorsite_override: Option<AnchorsiteOverride>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub android_push_credential_id: Option<ConnectionAndroidPushCredentialId>,
    /// Indicates whether call cost calculation is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_cost_enabled: Option<bool>,
    /// Specifies if call cost webhooks should be sent for this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_cost_in_webhooks: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_name: Option<ConnectionName>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<CreatedAt>,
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
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Indicates whether DTMF duration should be ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignore_dtmf_duration: Option<bool>,
    /// Indicates whether the mark bit should be ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignore_mark_bit: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<InboundFqdn>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ios_push_credential_id: Option<ConnectionIosPushCredentialId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jitter_buffer: Option<ConnectionJitterBuffer>,
    /// The connection is enabled for Microsoft Teams Direct Routing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub microsoft_teams_sbc: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_suppression: Option<ConnectionNoiseSuppression>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_suppression_details: Option<ConnectionNoiseSuppressionDetails>,
    /// Enable on-net T38 if you prefer that the sender and receiver negotiate T38 directly when both are on the Telnyx network. If this is disabled, Telnyx will be able to use T38 on just one leg of the call according to each leg's settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub onnet_t38_passthrough_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundFqdn>,
    /// The password for the FQDN connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtcp_settings: Option<ConnectionRtcpSettings>,
    /// Defines if codecs should be passed on stream change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtp_pass_codecs_on_stream_change: Option<bool>,
    /// Indicates whether normalized timestamps should be sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_normalized_timestamps: Option<bool>,
    /// Tags associated with the connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Indicates whether third-party control is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub third_party_control_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport_protocol: Option<FqdnConnectionTransportProtocol>,
    /// The name for the TXT record associated with the FQDN connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub txt_name: Option<String>,
    /// The time to live for the TXT record associated with the FQDN connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub txt_ttl: Option<i64>,
    /// The value for the TXT record associated with the FQDN connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub txt_value: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<UpdatedAt>,
    /// The username for the FQDN connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_api_version: Option<WebhookApiVersion>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_failover_url: Option<WebhookEventFailoverUrl>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_url: Option<WebhookEventUrl>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_timeout_secs: Option<WebhookTimeoutSecs>,
}

crate::open_enum! {
    /// One of UDP, TLS, or TCP. Applies only to connections with IP authentication or FQDN authentication.
    pub enum FqdnConnectionTransportProtocol {
        /// `UDP`.
        Udp => "UDP",
        /// `TCP`.
        Tcp => "TCP",
        /// `TLS`.
        Tls => "TLS",
    }
}

/// Generated from the OpenAPI schema for `InboundFqdn`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InboundFqdn {
    /// This setting allows you to set the format with which the caller's number (ANI) is sent for inbound phone calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ani_number_format: Option<InboundFqdnAniNumberFormat>,
    /// When set, this will limit the total number of inbound calls to phone numbers associated with this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Defines the list of codecs that Telnyx will send for inbound calls to a specific number on your portal account, in priority order. This only works when the Connection the number is assigned to uses Media Handling mode: default. OPUS and H.264 codecs are available only when using TCP or TLS transport…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codecs: Option<Vec<String>>,
    /// The default primary FQDN to use for the number. Only settable if the connection is of FQDN type. Value must be the ID of an FQDN set on the connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_primary_fqdn_id: Option<String>,
    /// Default routing method to be used when a number is associated with the connection. Must be one of the routing method types or null, other values are not allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_routing_method: Option<InboundFqdnDefaultRoutingMethod>,
    /// The default secondary FQDN to use for the number. Only settable if the connection is of FQDN type. Value must be the ID of an FQDN set on the connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_secondary_fqdn_id: Option<String>,
    /// The default tertiary FQDN to use for the number. Only settable if the connection is of FQDN type. Value must be the ID of an FQDN set on the connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_tertiary_fqdn_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dnis_number_format: Option<InboundFqdnDnisNumberFormat>,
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
    /// Defaults to true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_compact_headers_enabled: Option<bool>,
    /// Selects which `sip_region` to receive inbound calls from. If null, the default region (US) will be used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_region: Option<InboundFqdnSipRegion>,
    /// Specifies a subdomain that can be used to receive Inbound calls to a Connection, in the same way a phone number is used, from a SIP endpoint. Example: the subdomain "example.sip.telnyx.com" can be called from any SIP endpoint by using the SIP URI "sip:@example.sip.telnyx.com" where the user part can…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_subdomain: Option<String>,
    /// This option can be enabled to receive calls from: "Anyone" (any SIP endpoint in the public Internet) or "Only my connections" (any connection assigned to the same Telnyx user).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_subdomain_receive_settings: Option<InboundFqdnSipSubdomainReceiveSettings>,
    /// Time(sec) before aborting if connection is not made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_1xx_secs: Option<i64>,
    /// Time(sec) before aborting if call is unanswered (min: 1, max: 600).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_2xx_secs: Option<i64>,
}

crate::open_enum! {
    /// This setting allows you to set the format with which the caller's number (ANI) is sent for inbound phone calls.
    pub enum InboundFqdnAniNumberFormat {
        /// `+E.164`.
        E164 => "+E.164",
        /// `+E.164-national`.
        E164National => "+E.164-national",
    }
}

crate::open_enum! {
    /// Default routing method to be used when a number is associated with the connection. Must be one of the routing method types or null, other values are not allowed.
    pub enum InboundFqdnDefaultRoutingMethod {
        /// `sequential`.
        Sequential => "sequential",
        /// `round-robin`.
        RoundRobin => "round-robin",
    }
}

crate::open_enum! {
    /// Values of `InboundFqdnDnisNumberFormat` (open enum).
    pub enum InboundFqdnDnisNumberFormat {
        /// `+e164`.
        E164 => "+e164",
        /// `national`.
        National => "national",
        /// `sip_username`.
        SipUsername => "sip_username",
    }
}

crate::open_enum! {
    /// Selects which `sip_region` to receive inbound calls from. If null, the default region (US) will be used.
    pub enum InboundFqdnSipRegion {
        /// `US`.
        Us => "US",
        /// `Europe`.
        Europe => "Europe",
        /// `Australia`.
        Australia => "Australia",
    }
}

crate::open_enum! {
    /// This option can be enabled to receive calls from: "Anyone" (any SIP endpoint in the public Internet) or "Only my connections" (any connection assigned to the same Telnyx user).
    pub enum InboundFqdnSipSubdomainReceiveSettings {
        /// `only_my_connections`.
        OnlyMyConnections => "only_my_connections",
        /// `from_anyone`.
        FromAnyone => "from_anyone",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListFqdnConnectionsParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[connection_name\], filter\[fqdn\], filter\[outbound_voice_profile_id\], filter\[outbound.outbound_voice_profile_id\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListFqdnConnectionsParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListFqdnConnectionsParamsPage>,
    /// Specifies the sort order for results. By default sorting direction is ascending. To have the results sorted in descending order add the \<code\> -\</code\> prefix.\<br/\>\<br/\> That is: \<ul\> \<li\> \<code\>connection_name\</code\>: sorts the result by the \<code\>connection_name\</code\> field in…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListFqdnConnectionsParamsSort>,
}

/// Generated from the OpenAPI schema for `ListFqdnConnectionsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListFqdnConnectionsParamsFilter {
    /// Filter by connection_name using nested operations
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_name: Option<ListFqdnConnectionsParamsFilterConnectionName>,
    /// If present, connections with an `fqdn` that equals the given value will be returned. Matching is case-sensitive, and the full string must match.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fqdn: Option<String>,
    /// Identifies the associated outbound voice profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_voice_profile_id: Option<String>,
}

/// Filter by connection_name using nested operations
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListFqdnConnectionsParamsFilterConnectionName {
    /// If present, connections with \<code\>connection_name\</code\> containing the given value will be returned. Matching is not case-sensitive. Requires at least three characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
}

/// Generated from the OpenAPI schema for `ListFqdnConnectionsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListFqdnConnectionsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

crate::open_enum! {
    /// Values of `ListFqdnConnectionsParamsSort` (open enum).
    pub enum ListFqdnConnectionsParamsSort {
        /// `created_at`.
        CreatedAt => "created_at",
        /// `connection_name`.
        ConnectionName => "connection_name",
        /// `active`.
        Active => "active",
    }
}

/// Generated from the OpenAPI schema for `OutboundFqdn`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OutboundFqdn {
    /// Set a phone number as the ani_override value to override caller id number on outbound calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ani_override: Option<String>,
    /// Specifies when we should apply your ani_override setting. Only applies when ani_override is not blank.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ani_override_type: Option<OutboundFqdnAniOverrideType>,
    /// Forces all SIP calls originated on this connection to be \"parked\" instead of \"bridged\" to the destination specified on the URI. Parked calls will return ringback to the caller and will await for a Call Control command to define which action will be taken next.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_parking_enabled: Option<bool>,
    /// When set, this will limit the total number of inbound calls to phone numbers associated with this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encrypted_media: Option<EncryptedMedia>,
    /// Generate ringback tone through 183 session progress message with early media.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generate_ringback_tone: Option<bool>,
    /// When set, ringback will not wait for indication before sending ringback tone to calling party.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instant_ringback_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_authentication_method: Option<OutboundFqdnIpAuthenticationMethod>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_authentication_token: Option<String>,
    /// A 2-character country code specifying the country whose national dialing rules should be used. For example, if set to `US` then any US number can be dialed without preprending +1 to the number. When left blank, Telnyx will try US and GB dialing rules, in that order, by default.",
    #[serde(skip_serializing_if = "Option::is_none")]
    pub localization: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_voice_profile_id: Option<ConnectionsOutboundVoiceProfileId>,
    /// This setting only affects connections with Fax-type Outbound Voice Profiles. The setting dictates whether or not Telnyx sends a t.38 reinvite. By default, Telnyx will send the re-invite. If set to `customer`, the caller is expected to send the t.38 reinvite.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub t38_reinvite_source: Option<OutboundFqdnT38ReinviteSource>,
    /// Numerical chars only, exactly 4 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tech_prefix: Option<String>,
    /// Time(sec) before aborting if connection is not made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_1xx_secs: Option<i64>,
    /// Time(sec) before aborting if call is unanswered (min: 1, max: 600).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_2xx_secs: Option<i64>,
}

crate::open_enum! {
    /// Specifies when we should apply your ani_override setting. Only applies when ani_override is not blank.
    pub enum OutboundFqdnAniOverrideType {
        /// `always`.
        Always => "always",
        /// `normal`.
        Normal => "normal",
        /// `emergency`.
        Emergency => "emergency",
    }
}

crate::open_enum! {
    /// Values of `OutboundFqdnIpAuthenticationMethod` (open enum).
    pub enum OutboundFqdnIpAuthenticationMethod {
        /// `credential-authentication`.
        CredentialAuthentication => "credential-authentication",
        /// `ip-authentication`.
        IpAuthentication => "ip-authentication",
    }
}

crate::open_enum! {
    /// This setting only affects connections with Fax-type Outbound Voice Profiles. The setting dictates whether or not Telnyx sends a t.38 reinvite. By default, Telnyx will send the re-invite. If set to `customer`, the caller is expected to send the t.38 reinvite.
    pub enum OutboundFqdnT38ReinviteSource {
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

/// Free-form schema in the spec; kept as raw JSON.
pub type UpdatedAt = serde_json::Value;

crate::open_enum! {
    /// Determines which webhook format will be used, Telnyx API v1 or v2.
    pub enum WebhookApiVersion {
        /// `1`.
        N1 => "1",
        /// `2`.
        N2 => "2",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type WebhookEventFailoverUrl = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type WebhookEventUrl = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type WebhookTimeoutSecs = serde_json::Value;
