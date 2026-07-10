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
