//! `Stored Payment Transactions` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Stored Payment Transactions` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct StoredPaymentTransactionsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> StoredPaymentTransactionsApi<'a> {
    /// Create a stored payment transaction
    ///
    /// `POST /v2/payment/stored_payment_transactions`
    pub fn create_stored_payment_transaction(
        &self,
        body: StoredPaymentTransactionRequest,
    ) -> crate::ApiRequest<'a, CreateStoredPaymentTransactionResponseData> {
        self.client
            .op_data(
                http::Method::POST,
                "/v2/payment/stored_payment_transactions",
            )
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `CreateStoredPaymentTransactionResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateStoredPaymentTransactionResponseData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_cents: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_currency: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_recharge: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub processor_status: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<CreateStoredPaymentTransactionResponseDataRecordType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_processing_type:
        Option<CreateStoredPaymentTransactionResponseDataTransactionProcessingType>,
}

crate::open_enum! {
    /// Values of `CreateStoredPaymentTransactionResponseDataRecordType` (open enum).
    pub enum CreateStoredPaymentTransactionResponseDataRecordType {
        /// `transaction`.
        Transaction => "transaction",
    }
}

crate::open_enum! {
    /// Values of `CreateStoredPaymentTransactionResponseDataTransactionProcessingType` (open enum).
    pub enum CreateStoredPaymentTransactionResponseDataTransactionProcessingType {
        /// `stored_payment`.
        StoredPayment => "stored_payment",
    }
}

/// Generated from the OpenAPI schema for `StoredPaymentTransactionRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct StoredPaymentTransactionRequest {
    /// Amount in dollars and cents, e.g. "120.00"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
}
