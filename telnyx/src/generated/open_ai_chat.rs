//! `OpenAI Chat` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `OpenAI Chat` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct OpenAiChatApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> OpenAiChatApi<'a> {
    /// Create a chat completion (OpenAI-compatible)
    ///
    /// `POST /ai/openai/chat/completions`
    pub fn create_openai_chat_completion(
        &self,
        body: ChatCompletionRequest,
    ) -> crate::ApiRequest<'a, std::collections::HashMap<String, serde_json::Value>> {
        self.client
            .op_body(http::Method::POST, "/ai/openai/chat/completions")
            .json(&body)
    }

    /// Get available models (OpenAI-compatible)
    ///
    /// `GET /ai/openai/models`
    pub fn list_openai_models(&self) -> crate::ApiRequest<'a, crate::ListResponse<ModelMetadata>> {
        self.client.op_body(http::Method::GET, "/ai/openai/models")
    }

    /// Create an OpenAI-compatible response
    ///
    /// `POST /ai/openai/responses`
    pub fn chat_public_openai_responses_completions_post(
        &self,
        body: ChatPublicOpenaiResponsesCompletionsPostBody,
    ) -> crate::ApiRequest<'a, std::collections::HashMap<String, serde_json::Value>> {
        self.client
            .op_body(http::Method::POST, "/ai/openai/responses")
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `ChatCompletionRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ChatCompletionRequest {
    /// If you are using an external inference provider like xAI or OpenAI, this field allows you to pass along a reference to your API key. After creating an integration secret (`https://developers.telnyx.com/api-reference/integration-secrets/create-a-secret`) for you API key, pass the secret's `identifier`…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_ref: Option<String>,
    /// This is used with `use_beam_search` to determine how many candidate beams to explore.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub best_of: Option<i64>,
    /// This is used with `use_beam_search`. If `true`, generation stops as soon as there are `best_of` complete candidates; if `false`, a heuristic is applied and the generation stops when is it very unlikely to find better candidates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub early_stopping: Option<bool>,
    /// Whether to enable the thinking/reasoning phase for models that support it (e.g., QwQ, Qwen3). When set to false, the model will skip the internal reasoning step and respond directly, which can reduce latency. Defaults to true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_thinking: Option<bool>,
    /// Higher values will penalize the model from repeating the same output tokens.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frequency_penalty: Option<f64>,
    /// If specified, the output will be exactly one of the choices.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guided_choice: Option<Vec<String>>,
    /// Must be a valid JSON schema. If specified, the output will follow the JSON schema.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guided_json: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// If specified, the output will follow the regex pattern.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guided_regex: Option<String>,
    /// This is used with `use_beam_search` to prefer shorter or longer completions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length_penalty: Option<f64>,
    /// Whether to return log probabilities of the output tokens or not. If true, returns the log probabilities of each output token returned in the `content` of `message`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logprobs: Option<bool>,
    /// Maximum number of completion tokens the model should generate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<i64>,
    /// A list of the previous chat messages for context.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messages: Option<Vec<ChatCompletionSystemMessageParam>>,
    /// This is an alternative to `top_p` that many prefer (`https://github.com/huggingface/transformers/issues/27670`). Must be in \[0, 1\].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_p: Option<f64>,
    /// The language model to chat with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// This will return multiple choices for you instead of a single chat completion.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n: Option<f64>,
    /// Higher values will penalize the model from repeating the same output tokens.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presence_penalty: Option<f64>,
    /// Use this is you want to guarantee a JSON output without defining a schema. For control over the schema, use `guided_json`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_format: Option<ChatCompletionResponseFormatParam>,
    /// If specified, the system will make a best effort to sample deterministically, such that repeated requests with the same `seed` and parameters should return the same result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<i64>,
    /// Up to 4 sequences where the API will stop generating further tokens. The returned text will not contain the stop sequence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop: Option<serde_json::Value>,
    /// Whether or not to stream data-only server-sent events as they become available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
    /// Adjusts the "creativity" of the model. Lower values make the model more deterministic and repetitive, while higher values make the model more random and creative.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_choice: Option<ChatCompletionRequestToolChoice>,
    /// The `function` tool type follows the same schema as the OpenAI Chat Completions API (`https://platform.openai.com/docs/api-reference/chat`). The `retrieval` tool type is unique to Telnyx. You may pass a list of embedded storage buckets (`https://developers.telnyx.com/api-reference/embeddings/embed-d`…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<serde_json::Value>>,
    /// This is used with `logprobs`. An integer between 0 and 20 specifying the number of most likely tokens to return at each token position, each with an associated log probability.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_logprobs: Option<i64>,
    /// An alternative or complement to `temperature`. This adjusts how many of the top possibilities to consider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f64>,
    /// Setting this to `true` will allow the model to explore more completion options (`https://huggingface.co/blog/how-to-generate#beam-search`). This is not supported by OpenAI.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_beam_search: Option<bool>,
}

crate::open_enum! {
    /// Values of `ChatCompletionRequestToolChoice` (open enum).
    pub enum ChatCompletionRequestToolChoice {
        /// `none`.
        None => "none",
        /// `auto`.
        Auto => "auto",
        /// `required`.
        Required => "required",
    }
}

/// Generated from the OpenAPI schema for `ChatCompletionResponseFormatParam`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ChatCompletionResponseFormatParam {
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<ChatCompletionResponseFormatParamType>,
}

crate::open_enum! {
    /// Values of `ChatCompletionResponseFormatParamType` (open enum).
    pub enum ChatCompletionResponseFormatParamType {
        /// `text`.
        Text => "text",
        /// `json_object`.
        JsonObject => "json_object",
    }
}

/// Generated from the OpenAPI schema for `ChatCompletionSystemMessageParam`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ChatCompletionSystemMessageParam {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<serde_json::Value>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<ChatCompletionSystemMessageParamRole>,
}

crate::open_enum! {
    /// Values of `ChatCompletionSystemMessageParamRole` (open enum).
    pub enum ChatCompletionSystemMessageParamRole {
        /// `system`.
        System => "system",
        /// `user`.
        User => "user",
        /// `assistant`.
        Assistant => "assistant",
        /// `tool`.
        Tool => "tool",
    }
}

/// Generated from the OpenAPI schema for `ChatPublicOpenaiResponsesCompletionsPostBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ChatPublicOpenaiResponsesCompletionsPostBody {
    /// Optional Telnyx Conversation ID from `POST /ai/conversations`. When provided, Telnyx stores this turn on that conversation and uses the conversation's prior messages as context. Reuse the same ID for subsequent turns and tool-result followups. Omit it for a non-persisted, stateless response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation: Option<String>,
    /// The input items for this turn, using the OpenAI Responses API input format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<serde_json::Value>,
    /// Optional system/developer instructions for the model. When used with a persisted `conversation`, send these on the first request that creates the thread; subsequent turns can rely on the stored history.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// Model identifier to use for the response, for example `zai-org/GLM-5.1-FP8` or another model available from the Telnyx OpenAI-compatible models endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Set to `true` to stream Server-Sent Events, matching OpenAI's Responses streaming format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
}

/// Metadata for a model available on Telnyx Inference. Returned by `GET /v2/ai/openai/models` (and the deprecated `GET /v2/ai/models`). Open-source models live under their Hugging Face organization (e.g. `moonshotai/Kimi-K2.6`, `zai-org/GLM-5.1-FP8`, `MiniMaxAI/MiniMax-M2.7`); fine-tuned models are own…
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ModelMetadata {
    /// Base model the fine-tuned model was trained from. Only set for fine-tuned models.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_model: Option<String>,
    /// Maximum total tokens (prompt + completion) supported by the model in a single request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_length: Option<i64>,
    /// Timestamp at which the model was registered on Telnyx Inference (ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created: Option<String>,
    /// Short, human-readable summary of what the model is best suited for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Model identifier. For open-source models, follows the `{organization}/{model_name}` convention from Hugging Face (e.g. `moonshotai/Kimi-K2.6`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Whether the model can be used as a base for a fine-tuning job via `POST /v2/ai/fine_tuning/jobs`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_fine_tunable: Option<bool>,
    /// Whether the model accepts image inputs in chat completions (multimodal vision support).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_vision_supported: Option<bool>,
    /// ISO language codes the model supports (e.g. `en`, `es`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub languages: Option<Vec<String>>,
    /// License the model is distributed under, e.g. `Apache 2.0`, `MIT`, `Llama 3 Community License`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    /// Maximum number of completion (output) tokens the model will generate per request. `null` if unconstrained beyond `context_length`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_completion_tokens: Option<i64>,
    /// Object type. Always `model`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,
    /// Organization that originally published the model, matching the prefix of `id` for open-source models.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization: Option<String>,
    /// Owner of the model. `Telnyx` for Telnyx-hosted open-source models, the upstream provider name for proxied models, or the Telnyx organization id for fine-tuned models.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owned_by: Option<String>,
    /// Total parameter count of the model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<i64>,
    /// Human-readable parameter count, e.g. `1.0T`, `753.9B`, `8B`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters_str: Option<String>,
    /// Mapping of token kind to price, as strings to preserve precision. Typical keys are `prompt`, `cached_prompt`, and `completion`. When pricing is available the block also includes `currency` (ISO 4217 code matching the account's configured billing currency) and `unit` (the denomination the prices are …
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pricing: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Whether Telnyx currently recommends this model as the LLM powering a Telnyx AI Assistant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommended_for_assistants: Option<bool>,
    /// Public region names where the model is currently deployed (e.g. `us-central-1`, `eu-central-1`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regions: Option<Vec<String>>,
    /// Primary task the model is intended for, e.g. `text-generation`, `audio-text-to-text`, `feature-extraction` (embeddings).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
    /// Billing tier the model belongs to. Used together with `pricing` to determine cost per 1M tokens.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier: Option<ModelMetadataTier>,
}

crate::open_enum! {
    /// Billing tier the model belongs to. Used together with `pricing` to determine cost per 1M tokens.
    pub enum ModelMetadataTier {
        /// `small`.
        Small => "small",
        /// `medium`.
        Medium => "medium",
        /// `large`.
        Large => "large",
        /// `unlisted`.
        Unlisted => "unlisted",
    }
}
