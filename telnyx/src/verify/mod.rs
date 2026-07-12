//! Verify (2FA): trigger verifications over SMS/call/flashcall/WhatsApp and
//! check the codes users enter.
//!
//! Entry points: [`Client::verifications`](crate::Client::verifications) and
//! [`Client::verify_profiles`](crate::Client::verify_profiles). You need a
//! verify profile (created once, here or in the portal) to trigger
//! verifications.
//!
//! ```no_run
//! # async fn demo() -> Result<(), telnyx::Error> {
//! use telnyx::verify::{CreateVerificationParams, VerifyCodeParams};
//!
//! let client = telnyx::Client::from_env()?;
//!
//! // 1. Send the code:
//! client
//!     .verifications()
//!     .trigger_sms(CreateVerificationParams::new(
//!         "+13125550101",
//!         "verify-profile-id",
//!     ))
//!     .await?;
//!
//! // 2. Later, check what the user typed:
//! let result = client
//!     .verifications()
//!     .verify_code(
//!         "+13125550101",
//!         VerifyCodeParams::new("17686", "verify-profile-id"),
//!     )
//!     .await?;
//! println!("verification {}", result.response_code);
//! # Ok(())
//! # }
//! ```

use crate::open_enum;
use crate::pagination::ListResponse;
use crate::transport::{ApiRequest, pct};
use crate::{Client, impl_page_params};

open_enum! {
    /// The channel a verification was sent over.
    pub enum VerifyChannel {
        /// SMS code.
        Sms => "sms",
        /// Voice call reading the code.
        Call => "call",
        /// Missed-call verification (code = caller-id suffix).
        Flashcall => "flashcall",
        /// WhatsApp message.
        Whatsapp => "whatsapp",
    }
}

open_enum! {
    /// Lifecycle state of a verification.
    pub enum VerificationStatus {
        /// Awaiting the user's code.
        Pending => "pending",
        /// Correct code was submitted.
        Accepted => "accepted",
        /// Wrong code was submitted.
        Invalid => "invalid",
        /// Timed out before a correct code arrived.
        Expired => "expired",
        /// Verification errored.
        Error => "error",
    }
}

open_enum! {
    /// Outcome of a code check.
    pub enum VerifyResponseCode {
        /// The code matched.
        Accepted => "accepted",
        /// The code did not match.
        Rejected => "rejected",
    }
}

/// A triggered verification.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct Verification {
    /// Identifies the verification.
    pub id: Option<String>,
    /// Always `"verification"`.
    pub record_type: Option<String>,
    /// The number being verified (E.164).
    pub phone_number: Option<String>,
    /// Delivery channel.
    #[serde(rename = "type")]
    pub channel: Option<VerifyChannel>,
    /// Current state.
    pub status: Option<VerificationStatus>,
    /// The verify profile used.
    pub verify_profile_id: Option<String>,
    /// Seconds the code stays valid.
    pub timeout_secs: Option<i64>,
    /// The custom code, when one was supplied.
    pub custom_code: Option<String>,
    /// Creation time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Result of a code check.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct VerifyCodeResult {
    /// The number that was checked (E.164).
    pub phone_number: String,
    /// `accepted` or `rejected`.
    pub response_code: VerifyResponseCode,
}

impl VerifyCodeResult {
    /// True when the code matched.
    pub fn is_accepted(&self) -> bool {
        self.response_code == VerifyResponseCode::Accepted
    }
}

/// Configuration for triggering verifications.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct VerifyProfile {
    /// Identifies the profile.
    pub id: Option<String>,
    /// Always `"verification_profile"`.
    pub record_type: Option<String>,
    /// Display name.
    pub name: Option<String>,
    /// Message language (e.g. `en-US`).
    pub language: Option<String>,
    /// SMS channel configuration (see API docs for shape).
    pub sms: Option<serde_json::Value>,
    /// Call channel configuration.
    pub call: Option<serde_json::Value>,
    /// Flashcall channel configuration.
    pub flashcall: Option<serde_json::Value>,
    /// WhatsApp channel configuration.
    pub whatsapp: Option<serde_json::Value>,
    /// Webhook URL for verification events.
    pub webhook_url: Option<String>,
    /// Failover webhook URL.
    pub webhook_failover_url: Option<String>,
    /// Daily spend cap (decimal string).
    pub daily_spend_limit: Option<String>,
    /// Whether the daily cap is enforced.
    pub daily_spend_limit_enabled: Option<bool>,
    /// Creation time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Body for the trigger endpoints (`POST /verifications/{sms,call,flashcall,whatsapp}`).
/// The API requires `phone_number` and `verify_profile_id` — see
/// [`CreateVerificationParams::new`].
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CreateVerificationParams {
    /// The number to verify (E.164). Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// The verify profile to use. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verify_profile_id: Option<String>,
    /// Override the profile's code validity window (seconds).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_secs: Option<i64>,
    /// Send a code you generated instead of an auto-generated one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_code: Option<String>,
}

impl CreateVerificationParams {
    /// The two fields the API requires.
    pub fn new(phone_number: impl Into<String>, verify_profile_id: impl Into<String>) -> Self {
        Self {
            phone_number: Some(phone_number.into()),
            verify_profile_id: Some(verify_profile_id.into()),
            ..Default::default()
        }
    }
}

/// Body for [`Verifications::verify_code`](Verifications::verify_code)
/// (`POST /verifications/by_phone_number/{phone_number}/actions/verify`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct VerifyCodeParams {
    /// The code the user entered. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// The verify profile the verification was sent with. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verify_profile_id: Option<String>,
}

impl VerifyCodeParams {
    /// The two fields the API requires.
    pub fn new(code: impl Into<String>, verify_profile_id: impl Into<String>) -> Self {
        Self {
            code: Some(code.into()),
            verify_profile_id: Some(verify_profile_id.into()),
        }
    }
}

/// Body for verify-profile create/update (`POST /verify_profiles`,
/// `PATCH /verify_profiles/{id}`).
///
/// Create requires `name` **and at least one channel configuration**
/// (`sms`, `call`, `flashcall`, or `whatsapp`) — the API rejects a
/// channel-less profile with error 10015 even though its spec marks every
/// field optional (confirmed against production). A minimal SMS channel:
///
/// ```
/// # use telnyx::verify::VerifyProfileParams;
/// let params = VerifyProfileParams {
///     sms: Some(serde_json::json!({
///         "whitelisted_destinations": ["US"],
///         "default_verification_timeout_secs": 300
///     })),
///     ..VerifyProfileParams::new("login-2fa")
/// };
/// ```
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct VerifyProfileParams {
    /// Display name. Required on create.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Message language (e.g. `en-US`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// SMS channel configuration (see API docs for shape; e.g.
    /// `{"messaging_template_id": …, "default_verification_timeout_secs": 300}`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sms: Option<serde_json::Value>,
    /// Call channel configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call: Option<serde_json::Value>,
    /// Flashcall channel configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flashcall: Option<serde_json::Value>,
    /// WhatsApp channel configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whatsapp: Option<serde_json::Value>,
    /// Webhook URL for verification events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    /// Failover webhook URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_failover_url: Option<String>,
}

impl VerifyProfileParams {
    /// A profile with `name` set. Add at least one channel configuration
    /// before creating (see the struct docs).
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: Some(name.into()),
            ..Default::default()
        }
    }
}

/// Query for [`VerifyProfiles::list`](VerifyProfiles::list)
/// (`GET /verify_profiles`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListVerifyProfilesParams {
    /// Page number (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<u32>,
    /// Page size.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// Exact-match filter on the profile name.
    #[serde(rename = "filter[name]", skip_serializing_if = "Option::is_none")]
    pub filter_name: Option<String>,
}
impl_page_params!(ListVerifyProfilesParams);

/// Trigger and check verifications. Obtained from
/// [`Client::verifications`](crate::Client::verifications).
#[derive(Clone, Copy, Debug)]
pub struct Verifications<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> Verifications<'a> {
    /// Send a verification code by SMS.
    ///
    /// `POST /verifications/sms`
    pub fn trigger_sms(&self, params: CreateVerificationParams) -> ApiRequest<'a, Verification> {
        self.client
            .op_data(http::Method::POST, "/verifications/sms")
            .json(&params)
    }

    /// Speak a verification code over a phone call.
    ///
    /// `POST /verifications/call`
    pub fn trigger_call(&self, params: CreateVerificationParams) -> ApiRequest<'a, Verification> {
        self.client
            .op_data(http::Method::POST, "/verifications/call")
            .json(&params)
    }

    /// Verify via missed call (the code is the caller-id suffix).
    ///
    /// `POST /verifications/flashcall`
    pub fn trigger_flashcall(
        &self,
        params: CreateVerificationParams,
    ) -> ApiRequest<'a, Verification> {
        self.client
            .op_data(http::Method::POST, "/verifications/flashcall")
            .json(&params)
    }

    /// Send a verification code over WhatsApp.
    ///
    /// `POST /verifications/whatsapp`
    pub fn trigger_whatsapp(
        &self,
        params: CreateVerificationParams,
    ) -> ApiRequest<'a, Verification> {
        self.client
            .op_data(http::Method::POST, "/verifications/whatsapp")
            .json(&params)
    }

    /// Retrieve a verification by id.
    ///
    /// `GET /verifications/{verification_id}`
    pub fn get(&self, verification_id: &str) -> ApiRequest<'a, Verification> {
        self.client.op_data(
            http::Method::GET,
            format!("/verifications/{}", pct(verification_id)),
        )
    }

    /// List verifications for a phone number.
    ///
    /// `GET /verifications/by_phone_number/{phone_number}`
    pub fn by_phone_number(
        &self,
        phone_number: &str,
    ) -> ApiRequest<'a, ListResponse<Verification>> {
        self.client.op_body(
            http::Method::GET,
            format!("/verifications/by_phone_number/{}", pct(phone_number)),
        )
    }

    /// Check a code the user entered against the number's active
    /// verification.
    ///
    /// `POST /verifications/by_phone_number/{phone_number}/actions/verify`
    pub fn verify_code(
        &self,
        phone_number: &str,
        params: VerifyCodeParams,
    ) -> ApiRequest<'a, VerifyCodeResult> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/verifications/by_phone_number/{}/actions/verify",
                    pct(phone_number)
                ),
            )
            .json(&params)
    }

    /// Check a code against a specific verification id.
    ///
    /// `POST /verifications/{verification_id}/actions/verify`
    pub fn verify_code_by_id(
        &self,
        verification_id: &str,
        code: impl Into<String>,
    ) -> ApiRequest<'a, VerifyCodeResult> {
        #[derive(serde::Serialize)]
        struct Body {
            code: String,
        }
        self.client
            .op_data(
                http::Method::POST,
                format!("/verifications/{}/actions/verify", pct(verification_id)),
            )
            .json(&Body { code: code.into() })
    }
}

/// Manage verify profiles. Obtained from
/// [`Client::verify_profiles`](crate::Client::verify_profiles).
#[derive(Clone, Copy, Debug)]
pub struct VerifyProfiles<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> VerifyProfiles<'a> {
    /// List verify profiles — one page.
    ///
    /// `GET /verify_profiles`
    pub fn list(
        &self,
        params: ListVerifyProfilesParams,
    ) -> ApiRequest<'a, ListResponse<VerifyProfile>> {
        self.client
            .op_body(http::Method::GET, "/verify_profiles")
            .query(&params)
    }

    /// Create a verify profile.
    ///
    /// `POST /verify_profiles`
    pub fn create(&self, params: VerifyProfileParams) -> ApiRequest<'a, VerifyProfile> {
        self.client
            .op_data(http::Method::POST, "/verify_profiles")
            .json(&params)
    }

    /// Retrieve a verify profile.
    ///
    /// `GET /verify_profiles/{verify_profile_id}`
    pub fn get(&self, verify_profile_id: &str) -> ApiRequest<'a, VerifyProfile> {
        self.client.op_data(
            http::Method::GET,
            format!("/verify_profiles/{}", pct(verify_profile_id)),
        )
    }

    /// Update a verify profile.
    ///
    /// `PATCH /verify_profiles/{verify_profile_id}`
    pub fn update(
        &self,
        verify_profile_id: &str,
        params: VerifyProfileParams,
    ) -> ApiRequest<'a, VerifyProfile> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/verify_profiles/{}", pct(verify_profile_id)),
            )
            .json(&params)
    }

    /// Delete a verify profile; returns the deleted profile.
    ///
    /// `DELETE /verify_profiles/{verify_profile_id}`
    pub fn delete(&self, verify_profile_id: &str) -> ApiRequest<'a, VerifyProfile> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/verify_profiles/{}", pct(verify_profile_id)),
        )
    }
}
