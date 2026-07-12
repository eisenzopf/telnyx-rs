//! `Phone Number Porting` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Phone Number Porting` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct PhoneNumberPortingApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> PhoneNumberPortingApi<'a> {
    /// Run a portability check
    ///
    /// `POST /portability_checks`
    pub fn post_portability_check(
        &self,
        body: PostPortabilityCheckBody,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortabilityCheckDetails>> {
        self.client
            .op_body(http::Method::POST, "/portability_checks")
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `PortabilityCheckDetails`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortabilityCheckDetails {
    /// Indicates whether this phone number is FastPort eligible
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fast_portable: Option<bool>,
    /// If this phone number is not portable, explains why. Empty string if the number is portable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_portable_reason: Option<String>,
    /// The +E.164 formatted phone number this result is about
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Indicates whether this phone number is portable
    #[serde(skip_serializing_if = "Option::is_none")]
    pub portable: Option<bool>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}

/// Generated from the OpenAPI schema for `PostPortabilityCheckBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PostPortabilityCheckBody {
    /// The list of +E.164 formatted phone numbers to check for portability
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<String>>,
}
