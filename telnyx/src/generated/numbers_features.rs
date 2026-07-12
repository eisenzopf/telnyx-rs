//! `numbers features` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `numbers features` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct NumbersFeaturesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> NumbersFeaturesApi<'a> {
    /// Retrieve the features for a list of numbers
    ///
    /// `POST /numbers_features`
    pub fn post_numbers_features(
        &self,
        body: PostNumbersFeaturesBody,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PostNumbersFeaturesResponseItem>> {
        self.client
            .op_body(http::Method::POST, "/numbers_features")
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `PostNumbersFeaturesBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PostNumbersFeaturesBody {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<String>>,
}

/// Generated from the OpenAPI schema for `PostNumbersFeaturesResponseItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PostNumbersFeaturesResponseItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
}
