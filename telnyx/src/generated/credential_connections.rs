//! `Credential Connections` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Credential Connections` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct CredentialConnectionsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> CredentialConnectionsApi<'a> {
    /// List credential connections
    ///
    /// `GET /credential_connections`
    pub fn list_credential_connections(
        &self,
        params: ListCredentialConnectionsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<CredentialConnection>> {
        self.client
            .op_body(http::Method::GET, "/credential_connections")
            .query(&params)
    }

    /// Retrieve a credential connection
    ///
    /// `GET /credential_connections/{id}`
    pub fn retrieve_credential_connection(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, CredentialConnection> {
        self.client.op_data(
            http::Method::GET,
            format!("/credential_connections/{}", crate::transport::pct(id)),
        )
    }

    /// Delete a credential connection
    ///
    /// `DELETE /credential_connections/{id}`
    pub fn delete_credential_connection(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, CredentialConnection> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/credential_connections/{}", crate::transport::pct(id)),
        )
    }

    /// Check a Credential Connection Registration Status
    ///
    /// `POST /credential_connections/{id}/actions/check_registration_status`
    pub fn check_registration_status(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, CheckRegistrationStatusResponseData> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/credential_connections/{}/actions/check_registration_status",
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

/// Generated from the OpenAPI schema for `CheckRegistrationStatusResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CheckRegistrationStatusResponseData {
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
    pub status: Option<CheckRegistrationStatusResponseDataStatus>,
    /// The protocol of the SIP connection
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport: Option<String>,
    /// The user agent of the SIP connection
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
}

crate::open_enum! {
    /// The current registration status of your SIP connection
    pub enum CheckRegistrationStatusResponseDataStatus {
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

/// Generated from the OpenAPI schema for `CredentialConnection`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CredentialConnection {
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
    /// Identifies the type of resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<CredentialInbound>,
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
    pub outbound: Option<CredentialOutbound>,
    /// The password to be used as part of the credentials. Must be 8 to 128 characters long.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtcp_settings: Option<ConnectionRtcpSettings>,
    /// This feature enables inbound SIP URI calls to your Credential Auth Connection. If enabled for all (unrestricted) then anyone who calls the SIP URI \<your-username\>@telnyx.com will be connected to your Connection. You can also choose to allow only calls that are originated on any Connections under y…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_uri_calling_preference: Option<CredentialConnectionSipUriCallingPreference>,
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
    pub webhook_api_version: Option<CredentialConnectionWebhookApiVersion>,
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
    pub enum CredentialConnectionSipUriCallingPreference {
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
    pub enum CredentialConnectionWebhookApiVersion {
        /// `1`.
        N1 => "1",
        /// `2`.
        N2 => "2",
    }
}

/// Generated from the OpenAPI schema for `CredentialInbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CredentialInbound {
    /// This setting allows you to set the format with which the caller's number (ANI) is sent for inbound phone calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ani_number_format: Option<CredentialInboundAniNumberFormat>,
    /// When set, this will limit the total number of inbound calls to phone numbers associated with this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Defines the list of codecs that Telnyx will send for inbound calls to a specific number on your portal account, in priority order. This only works when the Connection the number is assigned to uses Media Handling mode: default. OPUS and H.264 codecs are available only when using TCP or TLS transport…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codecs: Option<Vec<String>>,
    /// Default routing method to be used when a number is associated with the connection. Must be one of the routing method types or left blank, other values are not allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_routing_method: Option<CredentialInboundDefaultRoutingMethod>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dnis_number_format: Option<CredentialInboundDnisNumberFormat>,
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
    pub simultaneous_ringing: Option<CredentialInboundSimultaneousRinging>,
    /// Defaults to true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_compact_headers_enabled: Option<bool>,
    /// Time(sec) before aborting if connection is not made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_1xx_secs: Option<i64>,
    /// Time(sec) before aborting if call is unanswered (min: 1, max: 600).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_2xx_secs: Option<i64>,
}

crate::open_enum! {
    /// This setting allows you to set the format with which the caller's number (ANI) is sent for inbound phone calls.
    pub enum CredentialInboundAniNumberFormat {
        /// `+E.164`.
        E164 => "+E.164",
        /// `+E.164-national`.
        E164National => "+E.164-national",
    }
}

crate::open_enum! {
    /// Default routing method to be used when a number is associated with the connection. Must be one of the routing method types or left blank, other values are not allowed.
    pub enum CredentialInboundDefaultRoutingMethod {
        /// `sequential`.
        Sequential => "sequential",
        /// `round-robin`.
        RoundRobin => "round-robin",
    }
}

crate::open_enum! {
    /// Values of `CredentialInboundDnisNumberFormat` (open enum).
    pub enum CredentialInboundDnisNumberFormat {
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
    pub enum CredentialInboundSimultaneousRinging {
        /// `disabled`.
        Disabled => "disabled",
        /// `enabled`.
        Enabled => "enabled",
    }
}

/// Generated from the OpenAPI schema for `CredentialOutbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CredentialOutbound {
    /// Set a phone number as the ani_override value to override caller id number on outbound calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ani_override: Option<String>,
    /// Specifies when we apply your ani_override setting. Only applies when ani_override is not blank.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ani_override_type: Option<CredentialOutboundAniOverrideType>,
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
    pub t38_reinvite_source: Option<CredentialOutboundT38ReinviteSource>,
}

crate::open_enum! {
    /// Specifies when we apply your ani_override setting. Only applies when ani_override is not blank.
    pub enum CredentialOutboundAniOverrideType {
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
    pub enum CredentialOutboundT38ReinviteSource {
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

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCredentialConnectionsParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[connection_name\], filter\[fqdn\], filter\[outbound_voice_profile_id\], filter\[outbound.outbound_voice_profile_id\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListCredentialConnectionsParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListCredentialConnectionsParamsPage>,
    /// Specifies the sort order for results. By default sorting direction is ascending. To have the results sorted in descending order add the \<code\> -\</code\> prefix.\<br/\>\<br/\> That is: \<ul\> \<li\> \<code\>connection_name\</code\>: sorts the result by the \<code\>connection_name\</code\> field in…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListCredentialConnectionsParamsSort>,
}

/// Generated from the OpenAPI schema for `ListCredentialConnectionsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCredentialConnectionsParamsFilter {
    /// Filter by connection_name using nested operations
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_name: Option<ListCredentialConnectionsParamsFilterConnectionName>,
    /// If present, connections with an `fqdn` that equals the given value will be returned. Matching is case-sensitive, and the full string must match.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fqdn: Option<String>,
    /// Identifies the associated outbound voice profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_voice_profile_id: Option<String>,
}

/// Filter by connection_name using nested operations
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCredentialConnectionsParamsFilterConnectionName {
    /// If present, connections with \<code\>connection_name\</code\> containing the given value will be returned. Matching is not case-sensitive. Requires at least three characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
}

/// Generated from the OpenAPI schema for `ListCredentialConnectionsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCredentialConnectionsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

crate::open_enum! {
    /// Values of `ListCredentialConnectionsParamsSort` (open enum).
    pub enum ListCredentialConnectionsParamsSort {
        /// `created_at`.
        CreatedAt => "created_at",
        /// `connection_name`.
        ConnectionName => "connection_name",
        /// `active`.
        Active => "active",
    }
}
