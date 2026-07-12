//! `Email Validations` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Email Validations` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct EmailValidationsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> EmailValidationsApi<'a> {
    /// Validate a single email address
    ///
    /// `POST /email_validations`
    pub fn create_email_validation(
        &self,
        body: CreateEmailValidationRequest,
    ) -> crate::ApiRequest<'a, EmailValidation> {
        self.client
            .op_data(http::Method::POST, "/email_validations")
            .json(&body)
    }

    /// Create a batch email validation job
    ///
    /// `POST /email_validations/batch`
    pub fn create_email_validation_batch(
        &self,
        body: CreateEmailValidationBatchRequest,
    ) -> crate::ApiRequest<'a, EmailValidationBatch> {
        self.client
            .op_data(http::Method::POST, "/email_validations/batch")
            .json(&body)
    }

    /// Get a batch email validation job
    ///
    /// `GET /email_validations/batch/{id}`
    pub fn get_email_validation_batch(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, EmailValidationBatchDetail> {
        self.client.op_data(
            http::Method::GET,
            format!("/email_validations/batch/{}", crate::transport::pct(id)),
        )
    }
}

/// Generated from the OpenAPI schema for `CreateEmailValidationBatchRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateEmailValidationBatchRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emails: Option<Vec<String>>,
    /// URL for batch completion webhook. Empty string is treated as omitted. SSRF-protected; private/reserved IPs and internal hostnames are rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// Generated from the OpenAPI schema for `CreateEmailValidationRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateEmailValidationRequest {
    /// Email address to validate. Any non-empty string is accepted; invalid syntax returns valid=false rather than a request error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

/// Generated from the OpenAPI schema for `EmailValidation`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailValidation {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checks: Option<EmailValidationChecks>,
    /// Suggested correction for typo. Omitted when nil.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub did_you_mean: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<EmailValidationRecordType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub risk_score: Option<f64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid: Option<bool>,
}

/// Shape returned by the create endpoint. Includes duplicates_removed.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailValidationBatch {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duplicates_removed: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<EmailValidationBatchRecordType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<EmailValidationBatchStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<i64>,
    /// Omitted from the response entirely (not null) when unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// Shape returned by the GET endpoint. Does not include duplicates_removed.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailValidationBatchDetail {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<EmailValidationBatchDetailRecordType>,
    /// Map keyed by original email address. Present only when the batch is completed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<EmailValidationBatchStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<i64>,
    /// Omitted from the response entirely (not null) when unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

crate::open_enum! {
    /// Values of `EmailValidationBatchDetailRecordType` (open enum).
    pub enum EmailValidationBatchDetailRecordType {
        /// `email_validation_batch`.
        EmailValidationBatch => "email_validation_batch",
    }
}

crate::open_enum! {
    /// Values of `EmailValidationBatchRecordType` (open enum).
    pub enum EmailValidationBatchRecordType {
        /// `email_validation_batch`.
        EmailValidationBatch => "email_validation_batch",
    }
}

crate::open_enum! {
    /// Values of `EmailValidationBatchStatus` (open enum).
    pub enum EmailValidationBatchStatus {
        /// `pending`.
        Pending => "pending",
        /// `processing`.
        Processing => "processing",
        /// `completed`.
        Completed => "completed",
        /// `failed`.
        Failed => "failed",
    }
}

/// Generated from the OpenAPI schema for `EmailValidationCheck`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailValidationCheck {
    /// Human-readable check detail. Omitted when nil.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pass: Option<bool>,
}

/// Generated from the OpenAPI schema for `EmailValidationChecks`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailValidationChecks {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disposable: Option<EmailValidationCheck>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mx: Option<EmailValidationCheck>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_based: Option<EmailValidationCheck>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub syntax: Option<EmailValidationCheck>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub typo: Option<EmailValidationTypoCheck>,
}

crate::open_enum! {
    /// Values of `EmailValidationRecordType` (open enum).
    pub enum EmailValidationRecordType {
        /// `email_validation`.
        EmailValidation => "email_validation",
    }
}

/// Generated from the OpenAPI schema for `EmailValidationTypoCheck`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailValidationTypoCheck {
    /// Human-readable check detail. Omitted when nil.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pass: Option<bool>,
    /// Suggested correction for common typos. Omitted when nil.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggestion: Option<String>,
}
