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

/// Parse a Telnyx timestamp leniently. Older surfaces send RFC 3339 with an
/// offset (`2018-02-02T22:25:27.521992Z`); newer ones (Verify, AI, …) send
/// *naive* datetimes (`2026-07-12T04:10:38.392002`), which are interpreted
/// as UTC. Confirmed against production — chrono's plain RFC 3339 parser
/// rejects the naive form with "premature end of input".
pub(crate) fn parse_datetime(s: &str) -> Result<chrono::DateTime<chrono::Utc>, chrono::ParseError> {
    chrono::DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.with_timezone(&chrono::Utc))
        .or_else(|_| {
            chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.f")
                .map(|naive| naive.and_utc())
        })
}

/// serde adapter: lenient `Option<DateTime<Utc>>` (see [`parse_datetime`]).
pub(crate) fn de_opt_datetime<'de, D>(
    d: D,
) -> Result<Option<chrono::DateTime<chrono::Utc>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::Deserialize;
    match Option::<String>::deserialize(d)? {
        None => Ok(None),
        Some(s) => parse_datetime(&s)
            .map(Some)
            .map_err(serde::de::Error::custom),
    }
}

/// serde adapter: lenient required `DateTime<Utc>` (see [`parse_datetime`]).
pub(crate) fn de_datetime<'de, D>(d: D) -> Result<chrono::DateTime<chrono::Utc>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::Deserialize;
    let s = String::deserialize(d)?;
    parse_datetime(&s).map_err(serde::de::Error::custom)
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
