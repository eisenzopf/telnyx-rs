//! A synchronous facade over the async client (feature `blocking`).
//!
//! [`BlockingClient`] owns a small single-threaded tokio runtime and drives
//! any [`ApiRequest`] to completion on it — every typed operation is
//! available through one closure-based entry point:
//!
//! ```no_run
//! # #[cfg(feature = "messaging")]
//! # fn demo() -> Result<(), telnyx::Error> {
//! use telnyx::blocking::BlockingClient;
//! use telnyx::messaging::SendMessageParams;
//!
//! let client = BlockingClient::from_env()?;
//! let message = client.run(|c| {
//!     c.messages()
//!         .send(SendMessageParams::sms("+13125550101", "+13125550102", "hi"))
//! })?;
//! println!("queued {}", message.id.as_deref().unwrap_or("?"));
//! # Ok(())
//! # }
//! ```
//!
//! Do **not** create or use a `BlockingClient` from inside an async runtime —
//! that's what the plain [`Client`] is for (`block_on` inside a runtime
//! panics by design).

use crate::transport::RawResponse;
use crate::{ApiKey, ApiRequest, Client, ClientBuilder, Error};

/// A synchronous Telnyx client (wraps [`Client`] + a private tokio runtime).
#[derive(Debug)]
pub struct BlockingClient {
    inner: Client,
    runtime: tokio::runtime::Runtime,
}

impl BlockingClient {
    /// Build a blocking client with default configuration.
    ///
    /// # Panics
    ///
    /// Panics if the key contains characters that are invalid in an HTTP
    /// header (see [`Client::new`]).
    pub fn new(api_key: impl Into<ApiKey>) -> Self {
        Self::from_client(Client::new(api_key)).expect("failed to build the blocking runtime")
    }

    /// Build from the environment (`TELNYX_API_KEY`, …), like
    /// [`Client::from_env`].
    pub fn from_env() -> Result<Self, Error> {
        Self::from_client(Client::from_env()?)
    }

    /// Build with custom configuration, like [`Client::builder`].
    pub fn from_builder(builder: ClientBuilder) -> Result<Self, Error> {
        Self::from_client(builder.build()?)
    }

    /// Wrap an existing async [`Client`].
    pub fn from_client(client: Client) -> Result<Self, Error> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| Error::Config(format!("failed to build the blocking runtime: {e}")))?;
        Ok(Self {
            inner: client,
            runtime,
        })
    }

    /// The wrapped async client (for building requests in [`run`](Self::run)
    /// closures, or for moving to async code).
    pub fn client(&self) -> &Client {
        &self.inner
    }

    /// Build a request against the client and drive it to completion
    /// synchronously.
    pub fn run<T, F>(&self, f: F) -> Result<T, Error>
    where
        T: serde::de::DeserializeOwned,
        F: for<'a> FnOnce(&'a Client) -> ApiRequest<'a, T>,
    {
        self.runtime.block_on(f(&self.inner).into_future())
    }

    /// Like [`run`](Self::run), but returns the raw 2xx response.
    pub fn run_raw<T, F>(&self, f: F) -> Result<RawResponse, Error>
    where
        F: for<'a> FnOnce(&'a Client) -> ApiRequest<'a, T>,
    {
        self.runtime.block_on(f(&self.inner).send_raw())
    }

    /// Drive an arbitrary future to completion on the client's runtime
    /// (e.g. a `list_stream().try_collect()` built from
    /// [`client()`](Self::client)).
    pub fn block_on<F: std::future::Future>(&self, future: F) -> F::Output {
        self.runtime.block_on(future)
    }
}
