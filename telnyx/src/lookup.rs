//! Number Lookup: carrier, caller-name, and portability data for any number.
//!
//! Entry point: [`Client::number_lookup`](crate::Client::number_lookup).
//!
//! ```no_run
//! # async fn demo() -> Result<(), telnyx::Error> {
//! use telnyx::lookup::LookupType;
//!
//! let client = telnyx::Client::from_env()?;
//! let info = client
//!     .number_lookup()
//!     .lookup("+13125550101", [LookupType::Carrier])
//!     .await?;
//! println!(
//!     "{} is {:?} on {:?}",
//!     info.phone_number.as_deref().unwrap_or("?"),
//!     info.carrier.as_ref().and_then(|c| c.line_type.as_ref()),
//!     info.carrier.as_ref().and_then(|c| c.name.as_deref()),
//! );
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::open_enum;
use crate::transport::{ApiRequest, pct};

open_enum! {
    /// Extra data sets a lookup can include (billed per data set).
    pub enum LookupType {
        /// Carrier and line-type data.
        Carrier => "carrier",
        /// CNAM caller-name data (US numbers).
        CallerName => "caller-name",
    }
}

/// The result of a number lookup.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct NumberLookupRecord {
    /// The looked-up number (E.164).
    pub phone_number: Option<String>,
    /// Always `"number_lookup"`.
    pub record_type: Option<String>,
    /// Two-letter country code.
    pub country_code: Option<String>,
    /// Nationally formatted number.
    pub national_format: Option<String>,
    /// Carrier data (when requested with [`LookupType::Carrier`]).
    pub carrier: Option<LookupCarrier>,
    /// Caller-name data (when requested with [`LookupType::CallerName`]).
    pub caller_name: Option<LookupCallerName>,
    /// Portability data.
    pub portability: Option<LookupPortability>,
    /// Fraud signals, when available.
    pub fraud: Option<serde_json::Value>,
}

/// Carrier data for a looked-up number.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct LookupCarrier {
    /// Carrier name.
    pub name: Option<String>,
    /// Line type, e.g. `mobile`, `landline`, `voip`.
    #[serde(rename = "type")]
    pub line_type: Option<String>,
    /// Mobile country code (MCC).
    pub mobile_country_code: Option<String>,
    /// Mobile network code (MNC).
    pub mobile_network_code: Option<String>,
    /// Normalized carrier name, when available.
    pub normalized_carrier: Option<String>,
    /// Error code when carrier data could not be fetched.
    pub error_code: Option<String>,
}

/// CNAM caller-name data.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct LookupCallerName {
    /// The listed caller name.
    pub caller_name: Option<String>,
    /// Error code when caller-name data could not be fetched.
    pub error_code: Option<String>,
}

/// Portability data for a looked-up number.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct LookupPortability {
    /// Local routing number.
    pub lrn: Option<String>,
    /// Whether/when the number was ported (`Y`/`N`/empty).
    pub ported_status: Option<String>,
    /// Date the number was ported.
    pub ported_date: Option<String>,
    /// Operating company number.
    pub ocn: Option<String>,
    /// Line type from portability data.
    pub line_type: Option<String>,
    /// Service provider id.
    pub spid: Option<String>,
    /// Service provider name.
    pub spid_carrier_name: Option<String>,
    /// Service provider type.
    pub spid_carrier_type: Option<String>,
    /// Alternative service provider id.
    pub altspid: Option<String>,
    /// Alternative provider name.
    pub altspid_carrier_name: Option<String>,
    /// Alternative provider type.
    pub altspid_carrier_type: Option<String>,
    /// City associated with the number.
    pub city: Option<String>,
    /// State associated with the number.
    pub state: Option<String>,
}

/// Look up numbers. Obtained from
/// [`Client::number_lookup`](crate::Client::number_lookup).
#[derive(Clone, Copy, Debug)]
pub struct NumberLookup<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> NumberLookup<'a> {
    /// Look up a number, optionally including billed data sets
    /// (carrier / caller-name).
    ///
    /// `GET /number_lookup/{phone_number}`
    pub fn lookup(
        &self,
        phone_number: &str,
        types: impl IntoIterator<Item = LookupType>,
    ) -> ApiRequest<'a, NumberLookupRecord> {
        let mut request = self.client.op_data(
            http::Method::GET,
            format!("/number_lookup/{}", pct(phone_number)),
        );
        for t in types {
            request = request.query_pair("type", t.as_str());
        }
        request
    }
}
