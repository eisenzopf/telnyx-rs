//! SIP trunking request parameters. Each connection type uses one params
//! struct for both create (required fields documented) and update (send only
//! what changes).

use super::models::{ConnectionInbound, ConnectionOutbound};
use crate::impl_page_params;

/// Body for credential-connection create/update
/// (`POST /credential_connections`, `PATCH /credential_connections/{id}`).
/// Create requires `user_name`, `password`, and `connection_name` — see
/// [`CredentialConnectionParams::new`].
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CredentialConnectionParams {
    /// SIP auth username (globally unique across Telnyx). Required on create.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_name: Option<String>,
    /// SIP auth password. Required on create.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// Display name. Required on create.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_name: Option<String>,
    /// Whether the connection can be used (default true).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Inbound settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<ConnectionInbound>,
    /// Outbound settings (set `outbound_voice_profile_id` to dial out).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<ConnectionOutbound>,
    /// Webhook URL for connection events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_url: Option<String>,
    /// Failover webhook URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_failover_url: Option<String>,
    /// `1` or `2`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_api_version: Option<String>,
    /// Webhook delivery timeout in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_timeout_secs: Option<i64>,
    /// `RFC 2833`, `Inband`, or `SIP INFO`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dtmf_type: Option<String>,
    /// Latency-optimized anchorsite selection (`"Latency"` or a site).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchorsite_override: Option<String>,
    /// Prefer SIP URIs over numbers: `disabled`, `unrestricted`, `internal`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_uri_calling_preference: Option<String>,
    /// Encode the Contact header (needed by some SBCs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encode_contact_header_enabled: Option<bool>,
    /// SRTP media encryption setting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encrypted_media: Option<String>,
    /// On-net T.38 passthrough.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub onnet_t38_passthrough_enabled: Option<bool>,
    /// Comfort noise on hold.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_on_hold_comfort_noise_enabled: Option<bool>,
    /// RTCP configuration (see API docs for shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtcp_settings: Option<serde_json::Value>,
    /// Jitter-buffer tuning (see API docs for shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jitter_buffer: Option<serde_json::Value>,
    /// Noise suppression setting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_suppression: Option<serde_json::Value>,
    /// Include cost data in webhooks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_cost_in_webhooks: Option<bool>,
    /// iOS push credential for WebRTC.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ios_push_credential_id: Option<String>,
    /// Android push credential for WebRTC.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub android_push_credential_id: Option<String>,
    /// User tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

impl CredentialConnectionParams {
    /// The three fields the API requires on create.
    pub fn new(
        user_name: impl Into<String>,
        password: impl Into<String>,
        connection_name: impl Into<String>,
    ) -> Self {
        Self {
            user_name: Some(user_name.into()),
            password: Some(password.into()),
            connection_name: Some(connection_name.into()),
            ..Default::default()
        }
    }
}

/// Body for FQDN-connection create/update (`POST /fqdn_connections`,
/// `PATCH /fqdn_connections/{id}`). Create requires `connection_name`.
/// Attach FQDNs to it afterwards via the (not yet typed) `/fqdns` endpoints.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FqdnConnectionParams {
    /// Display name. Required on create.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_name: Option<String>,
    /// Whether the connection can be used (default true).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// `UDP` (default), `TCP`, or `TLS`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport_protocol: Option<String>,
    /// Inbound settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<ConnectionInbound>,
    /// Outbound settings (set `outbound_voice_profile_id` to dial out).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<ConnectionOutbound>,
    /// Register as a Microsoft Teams SBC.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub microsoft_teams_sbc: Option<bool>,
    /// Webhook URL for connection events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_url: Option<String>,
    /// Failover webhook URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_failover_url: Option<String>,
    /// `1` or `2`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_api_version: Option<String>,
    /// Webhook delivery timeout in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_timeout_secs: Option<i64>,
    /// `RFC 2833`, `Inband`, or `SIP INFO`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dtmf_type: Option<String>,
    /// Latency-optimized anchorsite selection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchorsite_override: Option<String>,
    /// Encode the Contact header.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encode_contact_header_enabled: Option<bool>,
    /// SRTP media encryption setting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encrypted_media: Option<String>,
    /// On-net T.38 passthrough.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub onnet_t38_passthrough_enabled: Option<bool>,
    /// Comfort noise on hold.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_on_hold_comfort_noise_enabled: Option<bool>,
    /// RTCP configuration (see API docs for shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtcp_settings: Option<serde_json::Value>,
    /// Jitter-buffer tuning.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jitter_buffer: Option<serde_json::Value>,
    /// Noise suppression setting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_suppression: Option<serde_json::Value>,
    /// Include cost data in webhooks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_cost_in_webhooks: Option<bool>,
    /// iOS push credential for WebRTC.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ios_push_credential_id: Option<String>,
    /// Android push credential for WebRTC.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub android_push_credential_id: Option<String>,
    /// User tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

impl FqdnConnectionParams {
    /// The field the API requires on create.
    pub fn new(connection_name: impl Into<String>) -> Self {
        Self {
            connection_name: Some(connection_name.into()),
            ..Default::default()
        }
    }
}

/// Body for IP-connection create/update (`POST /ip_connections`,
/// `PATCH /ip_connections/{id}`). Attach IPs afterwards via the (not yet
/// typed) `/ips` endpoints.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct IpConnectionParams {
    /// Display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_name: Option<String>,
    /// Whether the connection can be used (default true).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// `UDP` (default), `TCP`, or `TLS`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport_protocol: Option<String>,
    /// Inbound settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<ConnectionInbound>,
    /// Outbound settings (set `outbound_voice_profile_id` to dial out).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<ConnectionOutbound>,
    /// Webhook URL for connection events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_url: Option<String>,
    /// Failover webhook URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_failover_url: Option<String>,
    /// `1` or `2`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_api_version: Option<String>,
    /// Webhook delivery timeout in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_timeout_secs: Option<i64>,
    /// `RFC 2833`, `Inband`, or `SIP INFO`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dtmf_type: Option<String>,
    /// Latency-optimized anchorsite selection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchorsite_override: Option<String>,
    /// Encode the Contact header.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encode_contact_header_enabled: Option<bool>,
    /// SRTP media encryption setting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encrypted_media: Option<String>,
    /// On-net T.38 passthrough.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub onnet_t38_passthrough_enabled: Option<bool>,
    /// Comfort noise on hold.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_on_hold_comfort_noise_enabled: Option<bool>,
    /// RTCP configuration (see API docs for shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtcp_settings: Option<serde_json::Value>,
    /// Jitter-buffer tuning.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jitter_buffer: Option<serde_json::Value>,
    /// Noise suppression setting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_suppression: Option<serde_json::Value>,
    /// Include cost data in webhooks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_cost_in_webhooks: Option<bool>,
    /// iOS push credential for WebRTC.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ios_push_credential_id: Option<String>,
    /// Android push credential for WebRTC.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub android_push_credential_id: Option<String>,
    /// User tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

impl IpConnectionParams {
    /// Start from a display name.
    pub fn new(connection_name: impl Into<String>) -> Self {
        Self {
            connection_name: Some(connection_name.into()),
            ..Default::default()
        }
    }
}

/// Body for outbound-voice-profile create/update
/// (`POST /outbound_voice_profiles`, `PATCH /outbound_voice_profiles/{id}`).
/// Create requires `name`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct OutboundVoiceProfileParams {
    /// Display name. Required on create.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Whether outbound calls are allowed (default true).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// `conversational` (default) or `short_duration`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub traffic_type: Option<String>,
    /// `global` (default), `international`, `us`, …
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_plan: Option<String>,
    /// Cap on concurrent calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub concurrent_call_limit: Option<i64>,
    /// Destination allow-list (ISO 3166-1 alpha-2).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whitelisted_destinations: Option<Vec<String>>,
    /// Max per-minute rate you're willing to pay.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_destination_rate: Option<f64>,
    /// Daily spend cap (decimal string, e.g. `"100.00"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub daily_spend_limit: Option<String>,
    /// Enforce the daily spend cap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub daily_spend_limit_enabled: Option<bool>,
    /// Call-recording configuration (see API docs for shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_recording: Option<serde_json::Value>,
    /// Allowed calling window (see API docs for shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calling_window: Option<serde_json::Value>,
    /// Billing group for usage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_group_id: Option<String>,
    /// `pay-per-minute` (default) or `channel`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_payment_method: Option<String>,
    /// User tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

impl OutboundVoiceProfileParams {
    /// The field the API requires on create.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: Some(name.into()),
            ..Default::default()
        }
    }
}

/// Body for [`TelephonyCredentials::create`](super::TelephonyCredentials::create)
/// (`POST /telephony_credentials`). Requires `connection_id` (a credential
/// connection).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CreateTelephonyCredentialParams {
    /// The credential connection to authenticate against. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// Display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Expiry time (RFC 3339).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    /// A tag for grouping credentials.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
}

impl CreateTelephonyCredentialParams {
    /// Create credentials on the given credential connection.
    pub fn on_connection(connection_id: impl Into<String>) -> Self {
        Self {
            connection_id: Some(connection_id.into()),
            ..Default::default()
        }
    }
}

/// Shared list query for the three connection resources.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListConnectionsParams {
    /// Page number (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<u32>,
    /// Page size.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// Substring filter on the name.
    #[serde(
        rename = "filter[connection_name][contains]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_connection_name_contains: Option<String>,
    /// Filter by attached outbound voice profile.
    #[serde(
        rename = "filter[outbound_voice_profile_id]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_outbound_voice_profile_id: Option<String>,
    /// Sort key (`created_at`, `connection_name`, `active`; `-` prefix for
    /// descending).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
}
impl_page_params!(ListConnectionsParams);

/// Query for [`OutboundVoiceProfiles::list`](super::OutboundVoiceProfiles::list)
/// (`GET /outbound_voice_profiles`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListOutboundVoiceProfilesParams {
    /// Page number (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<u32>,
    /// Page size.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// Substring filter on the name.
    #[serde(
        rename = "filter[name][contains]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_name_contains: Option<String>,
    /// Sort key (`enabled`, `created_at`, `name`, `service_plan`, …).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
}
impl_page_params!(ListOutboundVoiceProfilesParams);

/// Query for [`TelephonyCredentials::list`](super::TelephonyCredentials::list)
/// (`GET /telephony_credentials`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListTelephonyCredentialsParams {
    /// Page number (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<u32>,
    /// Page size.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// Filter by tag.
    #[serde(rename = "filter[tag]", skip_serializing_if = "Option::is_none")]
    pub filter_tag: Option<String>,
    /// Filter by name.
    #[serde(rename = "filter[name]", skip_serializing_if = "Option::is_none")]
    pub filter_name: Option<String>,
    /// Filter by connection.
    #[serde(
        rename = "filter[resource_id]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_resource_id: Option<String>,
    /// Filter by status.
    #[serde(rename = "filter[status]", skip_serializing_if = "Option::is_none")]
    pub filter_status: Option<String>,
}
impl_page_params!(ListTelephonyCredentialsParams);
