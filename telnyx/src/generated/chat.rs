//! `Chat` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Chat` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct ChatApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> ChatApi<'a> {
    /// Create a response
    ///
    /// `POST /ai/responses`
    pub fn chat_public_responses_completions_post(
        &self,
        body: std::collections::HashMap<String, serde_json::Value>,
    ) -> crate::ApiRequest<'a, std::collections::HashMap<String, serde_json::Value>> {
        self.client
            .op_body(http::Method::POST, "/ai/responses")
            .json(&body)
    }

    /// Summarize file content
    ///
    /// `POST /ai/summarize`
    pub fn post_summary(&self, body: SummaryRequest) -> crate::ApiRequest<'a, SummaryResponse> {
        self.client
            .op_data(http::Method::POST, "/ai/summarize")
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `SummaryRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SummaryRequest {
    /// The name of the bucket that contains the file to be summarized.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bucket: Option<String>,
    /// The name of the file to be summarized.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    /// A system prompt to guide the summary generation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_prompt: Option<String>,
}

/// Generated from the OpenAPI schema for `SummaryResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SummaryResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
}
