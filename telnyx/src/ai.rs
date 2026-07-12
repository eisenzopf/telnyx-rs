//! Telnyx AI inference: OpenAI-compatible chat completions and the model
//! catalog.
//!
//! Entry point: [`Client::ai`](crate::Client::ai).
//!
//! ```no_run
//! # async fn demo() -> Result<(), telnyx::Error> {
//! use telnyx::ai::{ChatCompletionParams, ChatMessage};
//!
//! let client = telnyx::Client::from_env()?;
//! let completion = client
//!     .ai()
//!     .chat_completion(ChatCompletionParams::new(
//!         "meta-llama/Meta-Llama-3.1-8B-Instruct",
//!         [ChatMessage::user("Say hi in five words.")],
//!     ))
//!     .await?;
//! println!("{}", completion.first_content().unwrap_or_default());
//! # Ok(())
//! # }
//! ```
//!
//! Streaming (`stream: true`, server-sent events) is not yet supported —
//! responses arrive complete. The wider AI platform (assistants, embeddings,
//! clusters, …) is reachable via the escape hatch under `/ai/*`.

use crate::Client;
use crate::transport::{ApiRequest, Extract};

/// One message in a chat conversation.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ChatMessage {
    /// `system`, `user`, `assistant`, or `tool`.
    pub role: String,
    /// The message text.
    pub content: String,
}

impl ChatMessage {
    /// A `system` message.
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system".into(),
            content: content.into(),
        }
    }

    /// A `user` message.
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".into(),
            content: content.into(),
        }
    }

    /// An `assistant` message.
    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: "assistant".into(),
            content: content.into(),
        }
    }
}

/// Body for [`Ai::chat_completion`](Ai::chat_completion)
/// (`POST /ai/chat/completions`). OpenAI-compatible.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ChatCompletionParams {
    /// The model to run (see [`Ai::models`](Ai::models)). Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// The conversation so far. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messages: Option<Vec<ChatMessage>>,
    /// Sampling temperature (0.0–2.0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    /// Nucleus sampling cutoff.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f64>,
    /// Cap on generated tokens.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<i64>,
    /// Frequency penalty (−2.0–2.0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frequency_penalty: Option<f64>,
    /// Presence penalty (−2.0–2.0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presence_penalty: Option<f64>,
    /// Stop sequences.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop: Option<Vec<String>>,
    /// Deterministic sampling seed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<i64>,
    /// Tools the model may call (OpenAI tool schema).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<serde_json::Value>,
    /// Tool-choice directive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_choice: Option<serde_json::Value>,
    /// Response-format directive (e.g. JSON mode).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_format: Option<serde_json::Value>,
    /// Constrain output to one of these strings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guided_choice: Option<Vec<String>>,
    /// Constrain output to a JSON schema.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guided_json: Option<serde_json::Value>,
    /// Constrain output to a regex.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guided_regex: Option<String>,
    /// Reference to a stored provider API key (`api_key_ref`) for
    /// bring-your-own-model providers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_ref: Option<String>,
}

impl ChatCompletionParams {
    /// The two fields the API requires.
    pub fn new(model: impl Into<String>, messages: impl IntoIterator<Item = ChatMessage>) -> Self {
        Self {
            model: Some(model.into()),
            messages: Some(messages.into_iter().collect()),
            ..Default::default()
        }
    }
}

/// An OpenAI-compatible chat completion.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatCompletion {
    /// Identifies the completion.
    pub id: Option<String>,
    /// The model that ran.
    pub model: Option<String>,
    /// When the completion was created — the raw wire value, which Telnyx
    /// emits as a unix integer or an ISO 8601 string depending on surface.
    #[serde(default, deserialize_with = "crate::error::de_opt_string_or_int")]
    pub created: Option<String>,
    /// The generated choices.
    pub choices: Option<Vec<ChatChoice>>,
    /// Token accounting.
    pub usage: Option<ChatUsage>,
}

impl ChatCompletion {
    /// The first choice's message content, if any.
    pub fn first_content(&self) -> Option<String> {
        self.choices
            .as_ref()?
            .first()?
            .message
            .as_ref()
            .map(|m| m.content.clone())
    }
}

/// One generated choice.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatChoice {
    /// Position in the choices array.
    pub index: Option<i64>,
    /// The generated message.
    pub message: Option<ChatMessage>,
    /// Why generation stopped (`stop`, `length`, `tool_calls`, …).
    pub finish_reason: Option<String>,
}

/// Token accounting for a completion.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatUsage {
    /// Tokens in the prompt.
    pub prompt_tokens: Option<i64>,
    /// Tokens generated.
    pub completion_tokens: Option<i64>,
    /// Total tokens billed.
    pub total_tokens: Option<i64>,
}

/// An available model. Fields beyond the OpenAI-compatible trio come from
/// Telnyx's richer catalog (shapes confirmed against a production response).
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct AiModel {
    /// The model id to pass to [`chat_completion`](Ai::chat_completion).
    pub id: Option<String>,
    /// When the model was added — the raw wire value. Production currently
    /// sends a *naive* ISO 8601 string (no timezone); older shapes used a
    /// unix integer. Both parse.
    #[serde(default, deserialize_with = "crate::error::de_opt_string_or_int")]
    pub created: Option<String>,
    /// Who serves the model.
    pub owned_by: Option<String>,
    /// The upstream organization (e.g. `google`, `meta-llama`).
    pub organization: Option<String>,
    /// The base model this was fine-tuned from, when any.
    pub base_model: Option<String>,
    /// The model's task (e.g. `text-generation`).
    pub task: Option<String>,
    /// Context window in tokens.
    pub context_length: Option<i64>,
    /// Cap on generated tokens, when the model enforces one.
    pub max_completion_tokens: Option<i64>,
    /// Supported languages (ISO codes).
    pub languages: Option<Vec<String>>,
    /// Parameter count.
    pub parameters: Option<i64>,
    /// Human-readable parameter count (e.g. `2.5B`).
    pub parameters_str: Option<String>,
    /// Telnyx's size tier (e.g. `small`).
    pub tier: Option<String>,
    /// The model's license (e.g. `gemma`, `llama3`).
    pub license: Option<String>,
    /// Whether Telnyx supports fine-tuning it.
    pub is_fine_tunable: Option<bool>,
    /// Whether Telnyx recommends it for voice assistants.
    pub recommended_for_assistants: Option<bool>,
}

/// The model catalog (OpenAI-style list).
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct AiModels {
    /// The models.
    #[serde(default)]
    pub data: Vec<AiModel>,
}

/// Telnyx AI inference. Obtained from [`Client::ai`](crate::Client::ai).
#[derive(Clone, Copy, Debug)]
pub struct Ai<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> Ai<'a> {
    /// Run a chat completion.
    ///
    /// `POST /ai/chat/completions`
    pub fn chat_completion(&self, params: ChatCompletionParams) -> ApiRequest<'a, ChatCompletion> {
        self.client
            .op(http::Method::POST, "/ai/chat/completions", Extract::Body)
            .json(&params)
    }

    /// List available models.
    ///
    /// `GET /ai/models`
    pub fn models(&self) -> ApiRequest<'a, AiModels> {
        self.client
            .op(http::Method::GET, "/ai/models", Extract::Body)
    }
}
