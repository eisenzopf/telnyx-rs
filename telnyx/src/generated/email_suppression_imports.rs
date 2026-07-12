//! `Email Suppression Imports` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Email Suppression Imports` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct EmailSuppressionImportsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> EmailSuppressionImportsApi<'a> {
    /// Create an async CSV import job
    ///
    /// `POST /email_blocks/import`
    pub fn create_email_block_import(&self) -> crate::ApiRequest<'a, EmailBlockImport> {
        self.client
            .op_data(http::Method::POST, "/email_blocks/import")
    }

    /// Poll an import job
    ///
    /// `GET /email_blocks/import/{id}`
    pub fn show_email_block_import(&self, id: &str) -> crate::ApiRequest<'a, EmailBlockImport> {
        self.client.op_data(
            http::Method::GET,
            format!("/email_blocks/import/{}", crate::transport::pct(id)),
        )
    }
}

/// Import job. Schema fields hidden: `account_id`, `csv_content`, `block_ttl_days`. Nullable fields use the omit-nullable pattern.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailBlockImport {
    /// Omitted until terminal success.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Only when `status == completed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_count: Option<i64>,
    /// Only when `status == completed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_count: Option<i64>,
    /// `{row_number: reason}`; only rendered when non-empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Only when `status == completed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub existing_count: Option<i64>,
    /// Only on terminal failure.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure_reason: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Only when `status == completed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub processed_rows: Option<i64>,
    /// Omitted when nil.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<EmailBlockImportProvider>,
    /// View-only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<EmailBlockImportRecordType>,
    /// Only when `status == completed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skipped_count: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<EmailBlockImportStatus>,
    /// Data-row count at upload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Omitted when nil.
    pub enum EmailBlockImportProvider {
        /// `sendgrid`.
        Sendgrid => "sendgrid",
        /// `mailgun`.
        Mailgun => "mailgun",
        /// `ses`.
        Ses => "ses",
        /// `generic`.
        Generic => "generic",
    }
}

crate::open_enum! {
    /// View-only.
    pub enum EmailBlockImportRecordType {
        /// `email_block_import`.
        EmailBlockImport => "email_block_import",
    }
}

crate::open_enum! {
    /// Values of `EmailBlockImportStatus` (open enum).
    pub enum EmailBlockImportStatus {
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
