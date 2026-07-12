//! `Email Verification` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Email Verification` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct EmailVerificationApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> EmailVerificationApi<'a> {
    /// Get email-ownership verification status
    ///
    /// `GET /dir/{dir_id}/verify_email`
    pub fn get_dir_email_verification_status(
        &self,
        dir_id: &str,
    ) -> crate::ApiRequest<'a, EmailVerificationStatus> {
        self.client.op_data(
            http::Method::GET,
            format!("/dir/{}/verify_email", crate::transport::pct(dir_id)),
        )
    }

    /// Send an email-ownership verification code
    ///
    /// `POST /dir/{dir_id}/verify_email`
    pub fn request_dir_email_verification(
        &self,
        dir_id: &str,
    ) -> crate::ApiRequest<'a, EmailVerificationStatus> {
        self.client.op_data(
            http::Method::POST,
            format!("/dir/{}/verify_email", crate::transport::pct(dir_id)),
        )
    }

    /// Confirm an email-ownership verification code
    ///
    /// `POST /dir/{dir_id}/verify_email/confirm`
    pub fn confirm_dir_email_verification(
        &self,
        dir_id: &str,
        body: EmailVerificationConfirmRequest,
    ) -> crate::ApiRequest<'a, EmailVerificationStatus> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/dir/{}/verify_email/confirm",
                    crate::transport::pct(dir_id)
                ),
            )
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `EmailVerificationConfirmRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailVerificationConfirmRequest {
    /// The 6-digit code sent to the authorizer email.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

/// Verification state for a DIR's authorizer email.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailVerificationStatus {
    /// Whether the DIR's authorizer email has been confirmed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_verified: Option<bool>,
    /// Always `email_verification`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<EmailVerificationStatusRecordType>,
    /// `sent` after a code is emailed; `verified` after a successful confirm; `unverified` when no verification is in progress.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<EmailVerificationStatusStatus>,
}

crate::open_enum! {
    /// Always `email_verification`.
    pub enum EmailVerificationStatusRecordType {
        /// `email_verification`.
        EmailVerification => "email_verification",
    }
}

crate::open_enum! {
    /// `sent` after a code is emailed; `verified` after a successful confirm; `unverified` when no verification is in progress.
    pub enum EmailVerificationStatusStatus {
        /// `sent`.
        Sent => "sent",
        /// `verified`.
        Verified => "verified",
        /// `unverified`.
        Unverified => "unverified",
    }
}
