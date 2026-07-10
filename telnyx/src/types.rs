//! Shared cross-product wire types.

/// The `{"data": …}` envelope that wraps most single-resource responses.
///
/// Typed operations unwrap this automatically. You only need it with the
/// escape hatch ([`Client::request`](crate::Client::request) and friends),
/// where the whole body is deserialized:
///
/// ```no_run
/// # async fn demo() -> Result<(), telnyx::Error> {
/// use telnyx::types::Data;
///
/// let client = telnyx::Client::from_env()?;
/// let balance: Data<serde_json::Value> = client.get("/balance").await?;
/// println!("{}", balance.data);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, serde::Deserialize)]
pub struct Data<T> {
    /// The wrapped resource.
    pub data: T,
}

/// Inbound settings of a voice application (Call Control or TeXML).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ApplicationInbound {
    /// Concurrent inbound call limit (`null` = unlimited).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Subdomain receiving inbound SIP (`<subdomain>.sip.telnyx.com`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_subdomain: Option<String>,
    /// Who may call the subdomain: `only_my_connections` or
    /// `from_anyone`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_subdomain_receive_settings: Option<String>,
    /// Codecs to offer inbound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codecs: Option<Vec<String>>,
    /// Destination-number format delivered in webhooks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_number_format: Option<String>,
}

/// Outbound settings of a voice application (Call Control or TeXML).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ApplicationOutbound {
    /// Concurrent outbound call limit (`null` = unlimited).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Outbound voice profile used for dialing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_voice_profile_id: Option<String>,
}
