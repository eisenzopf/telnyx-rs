//! `Enum` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Enum` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct EnumApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> EnumApi<'a> {
    /// Get Enum
    ///
    /// `GET /10dlc/enum/{endpoint}`
    pub fn get_enum_endpoint(&self, endpoint: &str) -> crate::ApiRequest<'a, serde_json::Value> {
        self.client.op_body(
            http::Method::GET,
            format!("/10dlc/enum/{}", crate::transport::pct(endpoint)),
        )
    }
}
