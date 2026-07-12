//! The [`Client`], its builder, and configuration.

use crate::error::Error;
use crate::transport::{ApiRequest, Extract};
use std::sync::Arc;
use std::time::Duration;

/// The default API base URL. Includes the `/v2` prefix — operation paths (and
/// escape-hatch paths) are appended to it, e.g. `/messages`.
pub const DEFAULT_BASE_URL: &str = "https://api.telnyx.com/v2";

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);
const DEFAULT_MAX_RETRIES: u32 = 2;

pub(crate) const ENV_API_KEY: &str = "TELNYX_API_KEY";
pub(crate) const ENV_BASE_URL: &str = "TELNYX_BASE_URL";
pub(crate) const ENV_PUBLIC_KEY: &str = "TELNYX_PUBLIC_KEY";

/// A Telnyx v2 API key (`KEY…`). Redacts itself in `Debug` output so it never
/// leaks into logs.
#[derive(Clone)]
pub struct ApiKey(String);

impl ApiKey {
    /// Wrap an API key string.
    pub fn new(key: impl Into<String>) -> Self {
        Self(key.into())
    }

    pub(crate) fn expose(&self) -> &str {
        &self.0
    }
}

impl From<String> for ApiKey {
    fn from(s: String) -> Self {
        Self(s)
    }
}

impl From<&str> for ApiKey {
    fn from(s: &str) -> Self {
        Self(s.to_owned())
    }
}

impl std::fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ApiKey(\"KEY…redacted\")")
    }
}

/// Retry backoff configuration: exponential with full jitter.
///
/// Defaults: base 500 ms, doubling per attempt, capped at 10 s; a 429's
/// `x-ratelimit-reset` raises the wait, capped at 30 s.
#[derive(Debug, Clone)]
pub struct BackoffConfig {
    pub(crate) base: Duration,
    pub(crate) max_delay: Duration,
    pub(crate) max_ratelimit_wait: Duration,
}

impl BackoffConfig {
    /// Build a custom backoff: `base * 2^attempt` with full jitter, capped at
    /// `max_delay`; rate-limited requests wait at least the server's reset
    /// hint, capped at `max_ratelimit_wait`.
    pub fn new(base: Duration, max_delay: Duration, max_ratelimit_wait: Duration) -> Self {
        Self {
            base,
            max_delay,
            max_ratelimit_wait,
        }
    }
}

impl Default for BackoffConfig {
    fn default() -> Self {
        Self {
            base: Duration::from_millis(500),
            max_delay: Duration::from_secs(10),
            max_ratelimit_wait: Duration::from_secs(30),
        }
    }
}

#[derive(Debug)]
pub(crate) struct Config {
    pub(crate) base_url: url::Url,
    pub(crate) timeout: Duration,
    pub(crate) max_retries: u32,
    pub(crate) backoff: BackoffConfig,
    // Read by the calls / webhooks modules respectively (later phases).
    #[allow(dead_code)]
    pub(crate) auto_command_id: bool,
    #[allow(dead_code)]
    pub(crate) public_key: Option<String>,
    pub(crate) user_agent: http::HeaderValue,
}

#[derive(Debug)]
pub(crate) struct ClientInner {
    pub(crate) http: reqwest::Client,
    pub(crate) cfg: Config,
    /// `Bearer KEY…` — marked sensitive so `Debug` never prints it.
    pub(crate) auth_header: http::HeaderValue,
}

/// The Telnyx API client. Cheap to `Clone` (the connection pool and
/// configuration live behind an `Arc`).
///
/// ```no_run
/// # async fn demo() -> Result<(), telnyx::Error> {
/// // Explicit key:
/// let client = telnyx::Client::new("KEY_from_portal");
///
/// // Or from TELNYX_API_KEY (+ optional TELNYX_BASE_URL / TELNYX_PUBLIC_KEY):
/// let client = telnyx::Client::from_env()?;
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug)]
pub struct Client {
    inner: Arc<ClientInner>,
}

impl Client {
    /// Build a client with default configuration.
    ///
    /// # Panics
    ///
    /// Panics if the key contains characters that are invalid in an HTTP
    /// header (real Telnyx keys never do). Use [`Client::builder`] for
    /// fallible construction.
    pub fn new(api_key: impl Into<ApiKey>) -> Self {
        Self::builder()
            .api_key(api_key)
            .build()
            .expect("default telnyx client configuration is valid")
    }

    /// Build a client from the environment: `TELNYX_API_KEY` (required),
    /// `TELNYX_BASE_URL` and `TELNYX_PUBLIC_KEY` (optional).
    ///
    /// This is the only constructor that reads environment variables — the
    /// builder is fully explicit.
    pub fn from_env() -> Result<Self, Error> {
        let key = std::env::var(ENV_API_KEY)
            .map_err(|_| Error::Config(format!("{ENV_API_KEY} is not set")))?;
        let mut builder = Self::builder().api_key(key);
        if let Ok(url) = std::env::var(ENV_BASE_URL) {
            if !url.is_empty() {
                builder = builder.base_url(url);
            }
        }
        if let Ok(pk) = std::env::var(ENV_PUBLIC_KEY) {
            if !pk.is_empty() {
                builder = builder.public_key(pk);
            }
        }
        builder.build()
    }

    /// Start building a client with custom configuration.
    pub fn builder() -> ClientBuilder {
        ClientBuilder::default()
    }

    pub(crate) fn config(&self) -> &Config {
        &self.inner.cfg
    }

    pub(crate) fn inner(&self) -> &ClientInner {
        &self.inner
    }

    // ---- Resources ---------------------------------------------------------

    /// Dial and command calls (Call Control).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    pub fn calls(&self) -> crate::calls::Calls<'_> {
        crate::calls::Calls { client: self }
    }

    /// Manage conferences.
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    pub fn conferences(&self) -> crate::calls::Conferences<'_> {
        crate::calls::Conferences { client: self }
    }

    /// Manage Call Control applications.
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    pub fn call_control_applications(&self) -> crate::calls::CallControlApplications<'_> {
        crate::calls::CallControlApplications { client: self }
    }

    /// Send and retrieve SMS/MMS messages.
    #[cfg(feature = "messaging")]
    #[cfg_attr(docsrs, doc(cfg(feature = "messaging")))]
    pub fn messages(&self) -> crate::messaging::Messages<'_> {
        crate::messaging::Messages { client: self }
    }

    /// Manage messaging profiles.
    #[cfg(feature = "messaging")]
    #[cfg_attr(docsrs, doc(cfg(feature = "messaging")))]
    pub fn messaging_profiles(&self) -> crate::messaging::MessagingProfiles<'_> {
        crate::messaging::MessagingProfiles { client: self }
    }

    /// Search purchasable phone numbers.
    #[cfg(feature = "numbers")]
    #[cfg_attr(docsrs, doc(cfg(feature = "numbers")))]
    pub fn available_phone_numbers(&self) -> crate::numbers::AvailablePhoneNumbers<'_> {
        crate::numbers::AvailablePhoneNumbers { client: self }
    }

    /// Purchase phone numbers.
    #[cfg(feature = "numbers")]
    #[cfg_attr(docsrs, doc(cfg(feature = "numbers")))]
    pub fn number_orders(&self) -> crate::numbers::NumberOrders<'_> {
        crate::numbers::NumberOrders { client: self }
    }

    /// Hold phone numbers during a purchase flow.
    #[cfg(feature = "numbers")]
    #[cfg_attr(docsrs, doc(cfg(feature = "numbers")))]
    pub fn number_reservations(&self) -> crate::numbers::NumberReservations<'_> {
        crate::numbers::NumberReservations { client: self }
    }

    /// Manage the phone numbers you own.
    #[cfg(feature = "numbers")]
    #[cfg_attr(docsrs, doc(cfg(feature = "numbers")))]
    pub fn phone_numbers(&self) -> crate::numbers::PhoneNumbers<'_> {
        crate::numbers::PhoneNumbers { client: self }
    }

    /// Manage credential (username/password) SIP connections.
    #[cfg(feature = "sip")]
    #[cfg_attr(docsrs, doc(cfg(feature = "sip")))]
    pub fn credential_connections(&self) -> crate::sip::CredentialConnections<'_> {
        crate::sip::CredentialConnections { client: self }
    }

    /// Manage FQDN (DNS-based) SIP connections.
    #[cfg(feature = "sip")]
    #[cfg_attr(docsrs, doc(cfg(feature = "sip")))]
    pub fn fqdn_connections(&self) -> crate::sip::FqdnConnections<'_> {
        crate::sip::FqdnConnections { client: self }
    }

    /// Manage IP-authenticated SIP connections.
    #[cfg(feature = "sip")]
    #[cfg_attr(docsrs, doc(cfg(feature = "sip")))]
    pub fn ip_connections(&self) -> crate::sip::IpConnections<'_> {
        crate::sip::IpConnections { client: self }
    }

    /// Manage outbound voice profiles.
    #[cfg(feature = "sip")]
    #[cfg_attr(docsrs, doc(cfg(feature = "sip")))]
    pub fn outbound_voice_profiles(&self) -> crate::sip::OutboundVoiceProfiles<'_> {
        crate::sip::OutboundVoiceProfiles { client: self }
    }

    /// Manage on-demand telephony credentials.
    #[cfg(feature = "sip")]
    #[cfg_attr(docsrs, doc(cfg(feature = "sip")))]
    pub fn telephony_credentials(&self) -> crate::sip::TelephonyCredentials<'_> {
        crate::sip::TelephonyCredentials { client: self }
    }

    /// Trigger and check 2FA verifications.
    #[cfg(feature = "verify")]
    #[cfg_attr(docsrs, doc(cfg(feature = "verify")))]
    pub fn verifications(&self) -> crate::verify::Verifications<'_> {
        crate::verify::Verifications { client: self }
    }

    /// Manage verify (2FA) profiles.
    #[cfg(feature = "verify")]
    #[cfg_attr(docsrs, doc(cfg(feature = "verify")))]
    pub fn verify_profiles(&self) -> crate::verify::VerifyProfiles<'_> {
        crate::verify::VerifyProfiles { client: self }
    }

    /// Look up carrier/caller-name/portability data for a number.
    #[cfg(feature = "lookup")]
    #[cfg_attr(docsrs, doc(cfg(feature = "lookup")))]
    pub fn number_lookup(&self) -> crate::lookup::NumberLookup<'_> {
        crate::lookup::NumberLookup { client: self }
    }

    /// Search billed usage detail records (CDRs/MDRs).
    #[cfg(feature = "reporting")]
    #[cfg_attr(docsrs, doc(cfg(feature = "reporting")))]
    pub fn detail_records(&self) -> crate::reporting::DetailRecords<'_> {
        crate::reporting::DetailRecords { client: self }
    }

    /// Inspect call queues.
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    pub fn queues(&self) -> crate::calls::Queues<'_> {
        crate::calls::Queues { client: self }
    }

    /// Send and track faxes.
    #[cfg(feature = "fax")]
    #[cfg_attr(docsrs, doc(cfg(feature = "fax")))]
    pub fn faxes(&self) -> crate::fax::Faxes<'_> {
        crate::fax::Faxes { client: self }
    }

    /// Manage TeXML (Twilio-compatible XML) applications.
    #[cfg(feature = "texml")]
    #[cfg_attr(docsrs, doc(cfg(feature = "texml")))]
    pub fn texml_applications(&self) -> crate::texml::TexmlApplications<'_> {
        crate::texml::TexmlApplications { client: self }
    }

    /// Manage stored media (for playback, fax, and hold music).
    #[cfg(feature = "storage")]
    #[cfg_attr(docsrs, doc(cfg(feature = "storage")))]
    pub fn media(&self) -> crate::storage::Media<'_> {
        crate::storage::Media { client: self }
    }

    /// Manage 10DLC brands (US A2P compliance).
    #[cfg(feature = "messaging")]
    #[cfg_attr(docsrs, doc(cfg(feature = "messaging")))]
    pub fn tendlc_brands(&self) -> crate::messaging::TendlcBrands<'_> {
        crate::messaging::TendlcBrands { client: self }
    }

    /// Manage 10DLC campaigns.
    #[cfg(feature = "messaging")]
    #[cfg_attr(docsrs, doc(cfg(feature = "messaging")))]
    pub fn tendlc_campaigns(&self) -> crate::messaging::TendlcCampaigns<'_> {
        crate::messaging::TendlcCampaigns { client: self }
    }

    /// Manage 10DLC number-to-campaign assignments.
    #[cfg(feature = "messaging")]
    #[cfg_attr(docsrs, doc(cfg(feature = "messaging")))]
    pub fn tendlc_phone_number_campaigns(&self) -> crate::messaging::PhoneNumberCampaigns<'_> {
        crate::messaging::PhoneNumberCampaigns { client: self }
    }

    /// Manage hosted-messaging number orders.
    #[cfg(feature = "messaging")]
    #[cfg_attr(docsrs, doc(cfg(feature = "messaging")))]
    pub fn messaging_hosted_number_orders(
        &self,
    ) -> crate::messaging::MessagingHostedNumberOrders<'_> {
        crate::messaging::MessagingHostedNumberOrders { client: self }
    }

    /// Manage porting orders (numbers moving to Telnyx).
    #[cfg(feature = "porting")]
    #[cfg_attr(docsrs, doc(cfg(feature = "porting")))]
    pub fn porting_orders(&self) -> crate::porting::PortingOrders<'_> {
        crate::porting::PortingOrders { client: self }
    }

    /// Track port-out requests (numbers leaving Telnyx).
    #[cfg(feature = "porting")]
    #[cfg_attr(docsrs, doc(cfg(feature = "porting")))]
    pub fn portouts(&self) -> crate::porting::Portouts<'_> {
        crate::porting::Portouts { client: self }
    }

    /// Manage SIM cards.
    #[cfg(feature = "wireless")]
    #[cfg_attr(docsrs, doc(cfg(feature = "wireless")))]
    pub fn sim_cards(&self) -> crate::wireless::SimCards<'_> {
        crate::wireless::SimCards { client: self }
    }

    /// Manage SIM card groups.
    #[cfg(feature = "wireless")]
    #[cfg_attr(docsrs, doc(cfg(feature = "wireless")))]
    pub fn sim_card_groups(&self) -> crate::wireless::SimCardGroups<'_> {
        crate::wireless::SimCardGroups { client: self }
    }

    /// Telnyx AI inference (chat completions, model catalog).
    #[cfg(feature = "ai")]
    #[cfg_attr(docsrs, doc(cfg(feature = "ai")))]
    pub fn ai(&self) -> crate::ai::Ai<'_> {
        crate::ai::Ai { client: self }
    }

    /// The generated tier: machine-generated coverage for every operation
    /// outside the curated modules (see [`crate::generated`]).
    #[cfg(feature = "generated")]
    #[cfg_attr(docsrs, doc(cfg(feature = "generated")))]
    pub fn generated(&self) -> crate::generated::Generated<'_> {
        crate::generated::Generated { client: self }
    }

    // ---- Escape hatch -----------------------------------------------------
    //
    // Typed coverage grows release by release; these let you call any of the
    // 1,100+ Telnyx endpoints today with the same auth, retries, error
    // parsing, and request-id capture as typed operations.

    /// Prepare a request against any API path (relative to the base URL,
    /// e.g. `"/messages"`). Deserializes the **whole** body — wrap your
    /// target in [`types::Data`](crate::types::Data) or
    /// [`ListResponse`](crate::ListResponse) as appropriate.
    ///
    /// ```no_run
    /// # async fn demo() -> Result<(), telnyx::Error> {
    /// # let client = telnyx::Client::from_env()?;
    /// use telnyx::ListResponse;
    ///
    /// #[derive(serde::Serialize, Default)]
    /// struct Params {
    ///     #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    ///     page_size: Option<u32>,
    /// }
    ///
    /// let sims: ListResponse<serde_json::Value> = client
    ///     .request(http::Method::GET, "/sim_cards")
    ///     .query(&Params { page_size: Some(5) })
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn request<T>(&self, method: http::Method, path: impl Into<String>) -> ApiRequest<'_, T> {
        self.op(method, path, Extract::Body)
    }

    /// `GET` shorthand for [`request`](Self::request).
    pub fn get<T>(&self, path: impl Into<String>) -> ApiRequest<'_, T> {
        self.request(http::Method::GET, path)
    }

    /// `POST` shorthand for [`request`](Self::request) with a JSON body.
    pub fn post<T>(
        &self,
        path: impl Into<String>,
        body: &(impl serde::Serialize + ?Sized),
    ) -> ApiRequest<'_, T> {
        self.request(http::Method::POST, path).json(body)
    }

    /// `PATCH` shorthand for [`request`](Self::request) with a JSON body.
    pub fn patch<T>(
        &self,
        path: impl Into<String>,
        body: &(impl serde::Serialize + ?Sized),
    ) -> ApiRequest<'_, T> {
        self.request(http::Method::PATCH, path).json(body)
    }

    /// `PUT` shorthand for [`request`](Self::request) with a JSON body.
    pub fn put<T>(
        &self,
        path: impl Into<String>,
        body: &(impl serde::Serialize + ?Sized),
    ) -> ApiRequest<'_, T> {
        self.request(http::Method::PUT, path).json(body)
    }

    /// `DELETE` shorthand for [`request`](Self::request).
    pub fn delete<T>(&self, path: impl Into<String>) -> ApiRequest<'_, T> {
        self.request(http::Method::DELETE, path)
    }
}

/// Builds a [`Client`]. Obtain via [`Client::builder`].
///
/// ```no_run
/// # fn demo() -> Result<(), telnyx::Error> {
/// use std::time::Duration;
///
/// let client = telnyx::Client::builder()
///     .api_key("KEY_from_portal")
///     .timeout(Duration::from_secs(15))
///     .max_retries(3)
///     .build()?;
/// # Ok(())
/// # }
/// ```
#[derive(Default)]
pub struct ClientBuilder {
    api_key: Option<ApiKey>,
    base_url: Option<String>,
    timeout: Option<Duration>,
    max_retries: Option<u32>,
    backoff: Option<BackoffConfig>,
    public_key: Option<String>,
    auto_command_id: Option<bool>,
    user_agent_suffix: Option<String>,
    http_client: Option<reqwest::Client>,
}

impl ClientBuilder {
    /// The Telnyx v2 API key (required). Create keys in the Mission Control
    /// Portal under **Auth**.
    pub fn api_key(mut self, key: impl Into<ApiKey>) -> Self {
        self.api_key = Some(key.into());
        self
    }

    /// Override the base URL (default [`DEFAULT_BASE_URL`]). Point it at a
    /// mock server for tests. A path prefix (like the standard `/v2`) is
    /// preserved when operation paths are appended.
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = Some(url.into());
        self
    }

    /// Per-request timeout (default 60 s, matching the official SDKs).
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Retry budget for failed requests (default 2, matching the official
    /// SDKs). Retried: connection errors, timeouts, 408, 409, 429, and 5xx.
    pub fn max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = Some(max_retries);
        self
    }

    /// Customize retry backoff timing (see [`BackoffConfig`]).
    pub fn backoff(mut self, backoff: BackoffConfig) -> Self {
        self.backoff = Some(backoff);
        self
    }

    /// The account's Ed25519 public key (base64, from the portal) used to
    /// verify webhook signatures via `Client::webhooks()`.
    pub fn public_key(mut self, public_key_base64: impl Into<String>) -> Self {
        self.public_key = Some(public_key_base64.into());
        self
    }

    /// Automatically generate a UUID `command_id` on Call Control commands
    /// that don't set one (default `true`). Telnyx deduplicates commands with
    /// the same `command_id` per call, which is what makes retried command
    /// POSTs safe.
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    pub fn auto_command_id(mut self, on: bool) -> Self {
        self.auto_command_id = Some(on);
        self
    }

    /// Append your application's identifier to the `User-Agent` header
    /// (`telnyx-rs/x.y.z your-app/1.0`).
    pub fn user_agent_suffix(mut self, suffix: impl Into<String>) -> Self {
        self.user_agent_suffix = Some(suffix.into());
        self
    }

    /// Bring your own `reqwest::Client` (custom proxies, pools, TLS). The
    /// SDK still sets auth, user-agent, and per-request timeouts.
    pub fn http_client(mut self, client: reqwest::Client) -> Self {
        self.http_client = Some(client);
        self
    }

    /// Build the client.
    ///
    /// Errors ([`Error::Config`]) on a missing API key, an unparseable base
    /// URL, or header-invalid key/user-agent characters.
    pub fn build(self) -> Result<Client, Error> {
        let api_key = self.api_key.ok_or_else(|| {
            Error::Config("an API key is required — pass ClientBuilder::api_key".into())
        })?;

        let base_url_str = self.base_url.as_deref().unwrap_or(DEFAULT_BASE_URL);
        let base_url = url::Url::parse(base_url_str)
            .map_err(|e| Error::Config(format!("invalid base URL `{base_url_str}`: {e}")))?;
        if base_url.cannot_be_a_base() {
            return Err(Error::Config(format!(
                "invalid base URL `{base_url_str}`: not an HTTP(S) URL"
            )));
        }

        let auth_header = {
            let mut v = http::HeaderValue::from_str(&format!("Bearer {}", api_key.expose()))
                .map_err(|_| {
                    Error::Config(
                        "the API key contains characters that are not valid in an HTTP header"
                            .into(),
                    )
                })?;
            v.set_sensitive(true);
            v
        };

        let mut user_agent = format!("telnyx-rs/{}", env!("CARGO_PKG_VERSION"));
        if let Some(suffix) = &self.user_agent_suffix {
            user_agent.push(' ');
            user_agent.push_str(suffix);
        }
        let user_agent = http::HeaderValue::from_str(&user_agent).map_err(|_| {
            Error::Config("the user-agent suffix contains invalid header characters".into())
        })?;

        let http = match self.http_client {
            Some(c) => c,
            None => reqwest::Client::builder()
                .connect_timeout(Duration::from_secs(10))
                .build()
                .map_err(|e| Error::Config(format!("failed to build the HTTP client: {e}")))?,
        };

        Ok(Client {
            inner: Arc::new(ClientInner {
                http,
                cfg: Config {
                    base_url,
                    timeout: self.timeout.unwrap_or(DEFAULT_TIMEOUT),
                    max_retries: self.max_retries.unwrap_or(DEFAULT_MAX_RETRIES),
                    backoff: self.backoff.unwrap_or_default(),
                    auto_command_id: self.auto_command_id.unwrap_or(true),
                    public_key: self.public_key,
                    user_agent,
                },
                auth_header,
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_key_debug_is_redacted() {
        let key = ApiKey::new("KEYsupersecret");
        assert_eq!(format!("{key:?}"), "ApiKey(\"KEY…redacted\")");
        let client = Client::new("KEYsupersecret");
        assert!(!format!("{client:?}").contains("supersecret"));
    }

    #[test]
    fn builder_requires_api_key() {
        let err = Client::builder().build().unwrap_err();
        assert!(matches!(err, Error::Config(_)), "{err}");
    }

    #[test]
    fn builder_rejects_bad_base_url() {
        let err = Client::builder()
            .api_key("KEYx")
            .base_url("not a url")
            .build()
            .unwrap_err();
        assert!(matches!(err, Error::Config(_)), "{err}");
    }
}
