//! `Anthropic Messages` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Anthropic Messages` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct AnthropicMessagesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> AnthropicMessagesApi<'a> {
    /// Create a message (Anthropic-compatible)
    ///
    /// `POST /ai/anthropic/v1/messages`
    pub fn create_anthropic_message(
        &self,
        body: AnthropicMessageRequest,
    ) -> crate::ApiRequest<'a, std::collections::HashMap<String, serde_json::Value>> {
        self.client
            .op_body(http::Method::POST, "/ai/anthropic/v1/messages")
            .json(&body)
    }
}

/// Anthropic Messages-compatible request with Telnyx extensions.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AnthropicMessageRequest {
    /// If you are using an external inference provider, this field allows you to pass along a reference to your API key. After creating an integration secret (`https://developers.telnyx.com/api-reference/integration-secrets/create-a-secret`) for your API key, pass the secret's `identifier` in this field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_ref: Option<String>,
    /// The billing group ID to associate with this request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_group_id: Option<String>,
    /// Configuration for model fallback behavior when the primary model is unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_config: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Maximum number of retries for the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_retries: Option<i64>,
    /// The maximum number of tokens to generate in the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<i64>,
    /// List of MCP (Model Context Protocol) servers to make available to the model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp_servers: Option<Vec<std::collections::HashMap<String, serde_json::Value>>>,
    /// The messages to send to the model, following the Anthropic Messages API (`https://docs.anthropic.com/en/api/messages`) format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messages: Option<Vec<std::collections::HashMap<String, serde_json::Value>>>,
    /// An object describing metadata about the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// The model to use for generating the response, for example `zai-org/GLM-5.2` or another model available from the Telnyx models endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Service tier for the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_tier: Option<String>,
    /// Custom sequences that will cause the model to stop generating.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_sequences: Option<Vec<String>>,
    /// Whether to stream the response as Anthropic-format Server-Sent Events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
    /// System prompt. Can be a string or an array of content blocks following the Anthropic API format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system: Option<serde_json::Value>,
    /// Amount of randomness injected into the response. Ranges from 0 to 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    /// Extended thinking configuration for models that support it. Set `type` to `enabled` to turn on extended thinking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thinking: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Request timeout in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<f64>,
    /// Controls how the model uses tools, following the Anthropic API format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_choice: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Definitions of tools that the model may use, following the Anthropic API format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<std::collections::HashMap<String, serde_json::Value>>>,
    /// Top-k sampling parameter. Only sample from the top K options for each subsequent token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_k: Option<i64>,
    /// Nucleus sampling parameter. Use temperature or top_p, but not both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f64>,
}
