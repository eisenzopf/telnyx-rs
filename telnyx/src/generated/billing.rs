//! `Billing` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Billing` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct BillingApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> BillingApi<'a> {
    /// Get user balance details
    ///
    /// `GET /balance`
    pub fn get_user_balance(&self) -> crate::ApiRequest<'a, UserBalance> {
        self.client.op_data(http::Method::GET, "/balance")
    }
}

/// Generated from the OpenAPI schema for `UserBalance`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UserBalance {
    /// Available amount to spend (balance + credit limit)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_credit: Option<String>,
    /// The account's current balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance: Option<String>,
    /// The account's credit limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit_limit: Option<String>,
    /// The ISO 4217 currency identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// The account’s pending amount.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<UserBalanceRecordType>,
}

crate::open_enum! {
    /// Identifies the type of the resource.
    pub enum UserBalanceRecordType {
        /// `balance`.
        Balance => "balance",
    }
}
