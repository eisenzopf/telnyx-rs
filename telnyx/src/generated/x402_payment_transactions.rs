//! `x402 Payment Transactions` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `x402 Payment Transactions` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct X402PaymentTransactionsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> X402PaymentTransactionsApi<'a> {
    /// Settle a payment
    ///
    /// `POST /v2/x402/credit_account`
    pub fn settle_x402_payment(
        &self,
        body: X402SettleRequest,
    ) -> crate::ApiRequest<'a, SettleX402PaymentResponseData> {
        self.client
            .op_data(http::Method::POST, "/v2/x402/credit_account")
            .json(&body)
    }

    /// Create a payment quote
    ///
    /// `POST /v2/x402/credit_account/quote`
    pub fn create_x402_quote(
        &self,
        body: X402QuoteRequest,
    ) -> crate::ApiRequest<'a, CreateX402QuoteResponseData> {
        self.client
            .op_data(http::Method::POST, "/v2/x402/credit_account/quote")
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `CreateX402QuoteResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateX402QuoteResponseData {
    /// The equivalent amount in the payment cryptocurrency's smallest unit (e.g. USDC has 6 decimals, so $50.00 = "50000000").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_crypto: Option<String>,
    /// The quoted amount in USD.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_usd: Option<String>,
    /// ISO 8601 timestamp when the quote expires.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    /// Unique quote identifier. Use this to settle the payment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The blockchain network for the payment in CAIP-2 format (e.g. eip155:8453 for Base).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_requirements: Option<X402PaymentRequirements>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<CreateX402QuoteResponseDataRecordType>,
}

crate::open_enum! {
    /// Values of `CreateX402QuoteResponseDataRecordType` (open enum).
    pub enum CreateX402QuoteResponseDataRecordType {
        /// `quote`.
        Quote => "quote",
    }
}

/// Generated from the OpenAPI schema for `SettleX402PaymentResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SettleX402PaymentResponseData {
    /// The transaction amount in the specified currency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    /// ISO 8601 timestamp when the transaction was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// The currency of the transaction amount (e.g. USD).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Unique transaction identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The original quote ID associated with this transaction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<SettleX402PaymentResponseDataRecordType>,
    /// The settlement status of the transaction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<SettleX402PaymentResponseDataStatus>,
    /// The on-chain transaction hash, if available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tx_hash: Option<String>,
}

crate::open_enum! {
    /// Values of `SettleX402PaymentResponseDataRecordType` (open enum).
    pub enum SettleX402PaymentResponseDataRecordType {
        /// `x402_transaction`.
        X402Transaction => "x402_transaction",
    }
}

crate::open_enum! {
    /// The settlement status of the transaction.
    pub enum SettleX402PaymentResponseDataStatus {
        /// `settled`.
        Settled => "settled",
    }
}

/// x402 protocol v2 payment requirements. Contains all information needed to construct and sign a payment authorization.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct X402PaymentRequirements {
    /// Accepted payment schemes. Currently only the `exact` EVM scheme is supported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accepts: Option<Vec<X402PaymentRequirementsAcceptsItem>>,
    /// The resource being paid for. Included in the payment signature.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource: Option<X402PaymentRequirementsResource>,
    /// x402 protocol version. Currently always 2.
    #[serde(rename = "x402Version", skip_serializing_if = "Option::is_none")]
    pub x402_version: Option<i64>,
}

/// Generated from the OpenAPI schema for `X402PaymentRequirementsAcceptsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct X402PaymentRequirementsAcceptsItem {
    /// Amount in the token's smallest unit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    /// Token contract address (e.g. USDC on Base).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset: Option<String>,
    /// Additional scheme-specific parameters including EIP-712 domain info and the facilitator URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra: Option<X402PaymentRequirementsAcceptsItemExtra>,
    /// Maximum time in seconds before the payment authorization expires.
    #[serde(rename = "maxTimeoutSeconds", skip_serializing_if = "Option::is_none")]
    pub max_timeout_seconds: Option<i64>,
    /// Blockchain network identifier in CAIP-2 format (e.g. "eip155:8453" for Base).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<String>,
    /// Recipient wallet address.
    #[serde(rename = "payTo", skip_serializing_if = "Option::is_none")]
    pub pay_to: Option<String>,
    /// Payment scheme (e.g. "exact").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheme: Option<String>,
}

/// Additional scheme-specific parameters including EIP-712 domain info and the facilitator URL.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct X402PaymentRequirementsAcceptsItemExtra {
    /// Undocumented by the spec.
    #[serde(rename = "facilitatorUrl", skip_serializing_if = "Option::is_none")]
    pub facilitator_url: Option<String>,
    /// EIP-712 domain name (e.g. "USD Coin").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "quoteId", skip_serializing_if = "Option::is_none")]
    pub quote_id: Option<String>,
    /// EIP-712 domain version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

/// The resource being paid for. Included in the payment signature.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct X402PaymentRequirementsResource {
    /// Human-readable description of the payment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// MIME type of the resource.
    #[serde(rename = "mimeType", skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// Canonical URL of the payment resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Generated from the OpenAPI schema for `X402QuoteRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct X402QuoteRequest {
    /// Amount in USD to fund (minimum 5.00, maximum 10000.00).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_usd: Option<String>,
}

/// Generated from the OpenAPI schema for `X402SettleRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct X402SettleRequest {
    /// The quote ID to settle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Base64-encoded signed payment authorization (x402 PaymentPayload). Can alternatively be provided via the PAYMENT-SIGNATURE header.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_signature: Option<String>,
}
