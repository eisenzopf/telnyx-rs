//! SIP trunking response models.

crate::open_enum! {
    /// Simultaneous-ring setting of a credential connection.
    ///
    /// Despite the boolean-looking name, the wire type is this string enum
    /// (confirmed against production; the spec agrees).
    pub enum SimultaneousRinging {
        /// Ring all registered endpoints at once.
        Enabled => "enabled",
        /// Ring the most recently registered endpoint only.
        Disabled => "disabled",
    }
}

/// Inbound call settings shared by credential/FQDN/IP connections. The
/// `default_primary_*` fields apply only to the matching connection type.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConnectionInbound {
    /// Format of the caller number presented to you (`+e164`, `e164`,
    /// `national`, …).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ani_number_format: Option<String>,
    /// Format of the dialed number presented to you.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dnis_number_format: Option<String>,
    /// Concurrent inbound call limit (`null` = unlimited).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Codecs to offer inbound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codecs: Option<Vec<String>>,
    /// `sequential` or `round-robin` across endpoints.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_routing_method: Option<String>,
    /// Play ringback if no early media arrives.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generate_ringback_tone: Option<bool>,
    /// Pass ISUP headers through.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub isup_headers_enabled: Option<bool>,
    /// Enable PRACK (RFC 3262).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prack_enabled: Option<bool>,
    /// Verify SHAKEN/STIR on inbound calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shaken_stir_enabled: Option<bool>,
    /// Ring registered credential endpoints simultaneously (credential
    /// connections). String enum on the wire: `enabled`/`disabled`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub simultaneous_ringing: Option<SimultaneousRinging>,
    /// Use compact SIP headers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_compact_headers_enabled: Option<bool>,
    /// Region handling inbound SIP.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_region: Option<String>,
    /// Subdomain receiving inbound calls (`<subdomain>.sip.telnyx.com`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_subdomain: Option<String>,
    /// Who may call the subdomain: `only_my_connections` or `from_anyone`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_subdomain_receive_settings: Option<String>,
    /// Seconds to wait for a 1xx before failover.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_1xx_secs: Option<i64>,
    /// Seconds to wait for a 2xx before failover.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_2xx_secs: Option<i64>,
    /// Primary FQDN to route to (FQDN connections).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_primary_fqdn_id: Option<String>,
    /// Secondary FQDN (FQDN connections).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_secondary_fqdn_id: Option<String>,
    /// Tertiary FQDN (FQDN connections).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_tertiary_fqdn_id: Option<String>,
    /// Primary IP to route to (IP connections).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_primary_ip_id: Option<String>,
    /// Secondary IP (IP connections).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_secondary_ip_id: Option<String>,
    /// Tertiary IP (IP connections).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_tertiary_ip_id: Option<String>,
}

/// Outbound call settings shared by credential/FQDN/IP connections.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConnectionOutbound {
    /// The outbound voice profile authorizing outbound calls. Practically
    /// required for dialing out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_voice_profile_id: Option<String>,
    /// Override the caller number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ani_override: Option<String>,
    /// When the override applies: `always`, `normal`, `emergency`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ani_override_type: Option<String>,
    /// Allow SIP calls to be parked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_parking_enabled: Option<bool>,
    /// Concurrent outbound call limit (`null` = unlimited).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Encrypted media for outbound (FQDN connections).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encrypted_media: Option<String>,
    /// Play ringback if no early media arrives.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generate_ringback_tone: Option<bool>,
    /// Ringback immediately, without waiting for early media.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instant_ringback_enabled: Option<bool>,
    /// `token` or `credentials` (IP/FQDN auth).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_authentication_method: Option<String>,
    /// Token when `ip_authentication_method` is `token`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_authentication_token: Option<String>,
    /// Localization country (ISO 3166-1 alpha-2) for number formats.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub localization: Option<String>,
    /// Which side re-invites for T.38: `telnyx`, `customer`, `disabled`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub t38_reinvite_source: Option<String>,
    /// Tech prefix routed to this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tech_prefix: Option<String>,
    /// Seconds to wait for a 1xx.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_1xx_secs: Option<i64>,
    /// Seconds to wait for a 2xx.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_2xx_secs: Option<i64>,
}

/// A credential (username/password) SIP connection.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CredentialConnection {
    /// Identifies the connection.
    pub id: Option<String>,
    /// Always `"credential_connection"`.
    pub record_type: Option<String>,
    /// Display name.
    pub connection_name: Option<String>,
    /// Whether the connection can be used.
    pub active: Option<bool>,
    /// SIP auth username (globally unique).
    pub user_name: Option<String>,
    /// SIP auth password.
    pub password: Option<String>,
    /// Inbound settings.
    pub inbound: Option<ConnectionInbound>,
    /// Outbound settings.
    pub outbound: Option<ConnectionOutbound>,
    /// Webhook URL for connection events.
    pub webhook_event_url: Option<String>,
    /// Failover webhook URL.
    pub webhook_event_failover_url: Option<String>,
    /// `1` or `2`.
    pub webhook_api_version: Option<String>,
    /// Webhook delivery timeout in seconds.
    pub webhook_timeout_secs: Option<i64>,
    /// `RFC 2833`, `Inband`, or `SIP INFO`.
    pub dtmf_type: Option<String>,
    /// Latency-optimized anchorsite selection.
    pub anchorsite_override: Option<String>,
    /// Prefer SIP URIs over numbers when calling endpoints:
    /// `disabled`, `unrestricted`, `internal`.
    pub sip_uri_calling_preference: Option<String>,
    /// Encode the Contact header (needed by some SBCs).
    pub encode_contact_header_enabled: Option<bool>,
    /// SRTP media encryption setting.
    pub encrypted_media: Option<String>,
    /// On-net T.38 passthrough.
    pub onnet_t38_passthrough_enabled: Option<bool>,
    /// Comfort noise on hold.
    pub default_on_hold_comfort_noise_enabled: Option<bool>,
    /// RTCP configuration (see API docs for shape).
    pub rtcp_settings: Option<serde_json::Value>,
    /// Jitter-buffer tuning (see API docs for shape).
    pub jitter_buffer: Option<serde_json::Value>,
    /// Noise suppression setting.
    pub noise_suppression: Option<serde_json::Value>,
    /// Noise suppression details.
    pub noise_suppression_details: Option<serde_json::Value>,
    /// Include cost data in webhooks.
    pub call_cost_in_webhooks: Option<bool>,
    /// iOS push credential for WebRTC.
    pub ios_push_credential_id: Option<String>,
    /// Android push credential for WebRTC.
    pub android_push_credential_id: Option<String>,
    /// User tags.
    pub tags: Option<Vec<String>>,
    /// Creation time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// An FQDN (DNS-based) SIP connection.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct FqdnConnection {
    /// Identifies the connection.
    pub id: Option<String>,
    /// Always `"fqdn_connection"`.
    pub record_type: Option<String>,
    /// Display name.
    pub connection_name: Option<String>,
    /// Whether the connection can be used.
    pub active: Option<bool>,
    /// `UDP`, `TCP`, or `TLS`.
    pub transport_protocol: Option<String>,
    /// Inbound settings.
    pub inbound: Option<ConnectionInbound>,
    /// Outbound settings.
    pub outbound: Option<ConnectionOutbound>,
    /// SIP auth username (when using credentials auth outbound).
    pub user_name: Option<String>,
    /// SIP auth password.
    pub password: Option<String>,
    /// Webhook URL for connection events.
    pub webhook_event_url: Option<String>,
    /// Failover webhook URL.
    pub webhook_event_failover_url: Option<String>,
    /// `1` or `2`.
    pub webhook_api_version: Option<String>,
    /// Webhook delivery timeout in seconds.
    pub webhook_timeout_secs: Option<i64>,
    /// `RFC 2833`, `Inband`, or `SIP INFO`.
    pub dtmf_type: Option<String>,
    /// Latency-optimized anchorsite selection.
    pub anchorsite_override: Option<String>,
    /// Encode the Contact header.
    pub encode_contact_header_enabled: Option<bool>,
    /// SRTP media encryption setting.
    pub encrypted_media: Option<String>,
    /// Registered as a Microsoft Teams SBC.
    pub microsoft_teams_sbc: Option<bool>,
    /// TXT record name for domain verification (Teams).
    pub txt_name: Option<String>,
    /// TXT record TTL.
    pub txt_ttl: Option<i64>,
    /// TXT record value.
    pub txt_value: Option<String>,
    /// On-net T.38 passthrough.
    pub onnet_t38_passthrough_enabled: Option<bool>,
    /// Comfort noise on hold.
    pub default_on_hold_comfort_noise_enabled: Option<bool>,
    /// RTCP configuration (see API docs for shape).
    pub rtcp_settings: Option<serde_json::Value>,
    /// Jitter-buffer tuning.
    pub jitter_buffer: Option<serde_json::Value>,
    /// Noise suppression setting.
    pub noise_suppression: Option<serde_json::Value>,
    /// Noise suppression details.
    pub noise_suppression_details: Option<serde_json::Value>,
    /// Include cost data in webhooks.
    pub call_cost_in_webhooks: Option<bool>,
    /// iOS push credential for WebRTC.
    pub ios_push_credential_id: Option<String>,
    /// Android push credential for WebRTC.
    pub android_push_credential_id: Option<String>,
    /// User tags.
    pub tags: Option<Vec<String>>,
    /// Creation time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// An IP-authenticated SIP connection.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct IpConnection {
    /// Identifies the connection.
    pub id: Option<String>,
    /// Always `"ip_connection"`.
    pub record_type: Option<String>,
    /// Display name.
    pub connection_name: Option<String>,
    /// Whether the connection can be used.
    pub active: Option<bool>,
    /// `UDP`, `TCP`, or `TLS`.
    pub transport_protocol: Option<String>,
    /// Inbound settings.
    pub inbound: Option<ConnectionInbound>,
    /// Outbound settings.
    pub outbound: Option<ConnectionOutbound>,
    /// Webhook URL for connection events.
    pub webhook_event_url: Option<String>,
    /// Failover webhook URL.
    pub webhook_event_failover_url: Option<String>,
    /// `1` or `2`.
    pub webhook_api_version: Option<String>,
    /// Webhook delivery timeout in seconds.
    pub webhook_timeout_secs: Option<i64>,
    /// `RFC 2833`, `Inband`, or `SIP INFO`.
    pub dtmf_type: Option<String>,
    /// Latency-optimized anchorsite selection.
    pub anchorsite_override: Option<String>,
    /// Encode the Contact header.
    pub encode_contact_header_enabled: Option<bool>,
    /// SRTP media encryption setting.
    pub encrypted_media: Option<String>,
    /// On-net T.38 passthrough.
    pub onnet_t38_passthrough_enabled: Option<bool>,
    /// Comfort noise on hold.
    pub default_on_hold_comfort_noise_enabled: Option<bool>,
    /// RTCP configuration (see API docs for shape).
    pub rtcp_settings: Option<serde_json::Value>,
    /// Jitter-buffer tuning.
    pub jitter_buffer: Option<serde_json::Value>,
    /// Noise suppression setting.
    pub noise_suppression: Option<serde_json::Value>,
    /// Noise suppression details.
    pub noise_suppression_details: Option<serde_json::Value>,
    /// Include cost data in webhooks.
    pub call_cost_in_webhooks: Option<bool>,
    /// iOS push credential for WebRTC.
    pub ios_push_credential_id: Option<String>,
    /// Android push credential for WebRTC.
    pub android_push_credential_id: Option<String>,
    /// User tags.
    pub tags: Option<Vec<String>>,
    /// Creation time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// An outbound voice profile: authorizes and constrains outbound calling for
/// the connections attached to it.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct OutboundVoiceProfile {
    /// Identifies the profile.
    pub id: Option<String>,
    /// Always `"outbound_voice_profile"`.
    pub record_type: Option<String>,
    /// Display name.
    pub name: Option<String>,
    /// Whether outbound calls are allowed.
    pub enabled: Option<bool>,
    /// `conversational`, `short_duration`.
    pub traffic_type: Option<String>,
    /// `global`, `international`, `us`, …
    pub service_plan: Option<String>,
    /// Cap on concurrent calls (`null` = unlimited).
    pub concurrent_call_limit: Option<i64>,
    /// Number of connections using this profile.
    pub connections_count: Option<i64>,
    /// Destination allow-list (ISO 3166-1 alpha-2).
    pub whitelisted_destinations: Option<Vec<String>>,
    /// Max per-minute rate you're willing to pay.
    pub max_destination_rate: Option<f64>,
    /// Daily spend cap (decimal string).
    pub daily_spend_limit: Option<String>,
    /// Whether the daily cap is enforced.
    pub daily_spend_limit_enabled: Option<bool>,
    /// Call-recording configuration (see API docs for shape).
    pub call_recording: Option<serde_json::Value>,
    /// Allowed calling window (see API docs for shape).
    pub calling_window: Option<serde_json::Value>,
    /// Billing group for usage.
    pub billing_group_id: Option<String>,
    /// `pay-per-minute` or `channel`.
    pub usage_payment_method: Option<String>,
    /// User tags.
    pub tags: Option<Vec<String>>,
    /// Creation time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// On-demand SIP credentials (for WebRTC clients and dynamic endpoints).
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct TelephonyCredential {
    /// Identifies the credential.
    pub id: Option<String>,
    /// Always `"telephony_credential"`.
    pub record_type: Option<String>,
    /// Display name.
    pub name: Option<String>,
    /// SIP username.
    pub sip_username: Option<String>,
    /// SIP password.
    pub sip_password: Option<String>,
    /// The connection this credential authenticates against.
    pub resource_id: Option<String>,
    /// Whether the credential has expired.
    pub expired: Option<bool>,
    /// Expiry time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
    /// The user that created the credential.
    pub user_id: Option<String>,
    /// Creation time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}
