//! `Call Commands` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Call Commands` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct CallCommandsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> CallCommandsApi<'a> {
    /// Add messages to AI Assistant
    ///
    /// `POST /calls/{call_control_id}/actions/ai_assistant_add_messages`
    pub fn call_add_messages_to_ai_assistant(
        &self,
        call_control_id: &str,
        body: AiAssistantAddMessagesRequest,
    ) -> crate::ApiRequest<'a, CallControlCommandResult> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/calls/{}/actions/ai_assistant_add_messages",
                    crate::transport::pct(call_control_id)
                ),
            )
            .json(&body)
    }

    /// Join AI Assistant Conversation
    ///
    /// `POST /calls/{call_control_id}/actions/ai_assistant_join`
    pub fn call_join_ai_assistant(
        &self,
        call_control_id: &str,
        body: AiAssistantJoinRequest,
    ) -> crate::ApiRequest<'a, CallControlCommandResultWithConversationId> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/calls/{}/actions/ai_assistant_join",
                    crate::transport::pct(call_control_id)
                ),
            )
            .json(&body)
    }

    /// Start AI Assistant
    ///
    /// `POST /calls/{call_control_id}/actions/ai_assistant_start`
    pub fn call_start_ai_assistant(
        &self,
        call_control_id: &str,
        body: AiAssistantStartRequest,
    ) -> crate::ApiRequest<'a, CallControlCommandResultWithConversationId> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/calls/{}/actions/ai_assistant_start",
                    crate::transport::pct(call_control_id)
                ),
            )
            .json(&body)
    }

    /// Stop AI Assistant
    ///
    /// `POST /calls/{call_control_id}/actions/ai_assistant_stop`
    pub fn call_stop_ai_assistant(
        &self,
        call_control_id: &str,
        body: AiAssistantStopRequest,
    ) -> crate::ApiRequest<'a, CallControlCommandResult> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/calls/{}/actions/ai_assistant_stop",
                    crate::transport::pct(call_control_id)
                ),
            )
            .json(&body)
    }

    /// Start Conversation Relay
    ///
    /// `POST /calls/{call_control_id}/actions/conversation_relay_start`
    pub fn call_start_conversation_relay(
        &self,
        call_control_id: &str,
        body: ConversationRelayStartRequest,
    ) -> crate::ApiRequest<'a, CallControlCommandResultWithConversationRelayId> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/calls/{}/actions/conversation_relay_start",
                    crate::transport::pct(call_control_id)
                ),
            )
            .json(&body)
    }

    /// Stop Conversation Relay
    ///
    /// `POST /calls/{call_control_id}/actions/conversation_relay_stop`
    pub fn call_stop_conversation_relay(
        &self,
        call_control_id: &str,
        body: ConversationRelayStopRequest,
    ) -> crate::ApiRequest<'a, CallControlCommandResult> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/calls/{}/actions/conversation_relay_stop",
                    crate::transport::pct(call_control_id)
                ),
            )
            .json(&body)
    }

    /// Gather using AI
    ///
    /// `POST /calls/{call_control_id}/actions/gather_using_ai`
    pub fn call_gather_using_ai(
        &self,
        call_control_id: &str,
        body: GatherUsingAiRequest,
    ) -> crate::ApiRequest<'a, CallControlCommandResultWithConversationId> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/calls/{}/actions/gather_using_ai",
                    crate::transport::pct(call_control_id)
                ),
            )
            .json(&body)
    }

    /// Send SIP info
    ///
    /// `POST /calls/{call_control_id}/actions/send_sip_info`
    pub fn send_sip_info(
        &self,
        call_control_id: &str,
        body: SendSipInfoRequest,
    ) -> crate::ApiRequest<'a, CallControlCommandResult> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/calls/{}/actions/send_sip_info",
                    crate::transport::pct(call_control_id)
                ),
            )
            .json(&body)
    }

    /// SIPREC start
    ///
    /// `POST /calls/{call_control_id}/actions/siprec_start`
    pub fn start_siprec_session(
        &self,
        call_control_id: &str,
        body: StartSiprecRequest,
    ) -> crate::ApiRequest<'a, CallControlCommandResult> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/calls/{}/actions/siprec_start",
                    crate::transport::pct(call_control_id)
                ),
            )
            .json(&body)
    }

    /// SIPREC stop
    ///
    /// `POST /calls/{call_control_id}/actions/siprec_stop`
    pub fn stop_siprec_session(
        &self,
        call_control_id: &str,
        body: StopSiprecRequest,
    ) -> crate::ApiRequest<'a, CallControlCommandResult> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/calls/{}/actions/siprec_stop",
                    crate::transport::pct(call_control_id)
                ),
            )
            .json(&body)
    }

    /// Noise Suppression Start (BETA)
    ///
    /// `POST /calls/{call_control_id}/actions/suppression_start`
    pub fn noise_suppression_start(
        &self,
        call_control_id: &str,
        body: NoiseSuppressionStart,
    ) -> crate::ApiRequest<'a, CallControlCommandResult> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/calls/{}/actions/suppression_start",
                    crate::transport::pct(call_control_id)
                ),
            )
            .json(&body)
    }

    /// Noise Suppression Stop (BETA)
    ///
    /// `POST /calls/{call_control_id}/actions/suppression_stop`
    pub fn noise_suppression_stop(
        &self,
        call_control_id: &str,
        body: NoiseSuppressionStop,
    ) -> crate::ApiRequest<'a, CallControlCommandResult> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/calls/{}/actions/suppression_stop",
                    crate::transport::pct(call_control_id)
                ),
            )
            .json(&body)
    }

    /// Switch supervisor role
    ///
    /// `POST /calls/{call_control_id}/actions/switch_supervisor_role`
    pub fn switch_supervisor_role(
        &self,
        call_control_id: &str,
        body: SwitchSupervisorRoleRequest,
    ) -> crate::ApiRequest<'a, CallControlCommandResult> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/calls/{}/actions/switch_supervisor_role",
                    crate::transport::pct(call_control_id)
                ),
            )
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `AiAssistantAddMessagesRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AiAssistantAddMessagesRequest {
    /// Use this field to add state to every subsequent webhook. It must be a valid Base-64 encoded string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Use this field to avoid duplicate commands. Telnyx will ignore any command with the same `command_id` for the same `call_control_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
    /// The messages to add to the conversation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messages: Option<Vec<serde_json::Value>>,
}

/// Generated from the OpenAPI schema for `AiAssistantJoinParticipant`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AiAssistantJoinParticipant {
    /// The call_control_id of the participant to add to the conversation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Display name for the participant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Determines what happens to the conversation when this participant hangs up.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_hangup: Option<AiAssistantJoinParticipantOnHangup>,
    /// The role of the participant in the conversation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<AiAssistantJoinParticipantRole>,
}

crate::open_enum! {
    /// Determines what happens to the conversation when this participant hangs up.
    pub enum AiAssistantJoinParticipantOnHangup {
        /// `continue_conversation`.
        ContinueConversation => "continue_conversation",
        /// `end_conversation`.
        EndConversation => "end_conversation",
    }
}

crate::open_enum! {
    /// The role of the participant in the conversation.
    pub enum AiAssistantJoinParticipantRole {
        /// `user`.
        User => "user",
    }
}

/// Generated from the OpenAPI schema for `AiAssistantJoinRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AiAssistantJoinRequest {
    /// Use this field to add state to every subsequent webhook. It must be a valid Base-64 encoded string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Use this field to avoid duplicate commands. Telnyx will ignore any command with the same `command_id` for the same `call_control_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
    /// The ID of the AI assistant conversation to join.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub participant: Option<AiAssistantJoinParticipant>,
}

/// Generated from the OpenAPI schema for `AiAssistantStartRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AiAssistantStartRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assistant: Option<CallAssistantRequest>,
    /// Use this field to add state to every subsequent webhook. It must be a valid Base-64 encoded string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Use this field to avoid duplicate commands. Telnyx will ignore any command with the same `command_id` for the same `call_control_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
    /// Text that will be played when the assistant starts, if none then nothing will be played when the assistant starts. The greeting can be text for any voice or SSML for `AWS.Polly.<voice_id>` voices. There is a 3,000 character limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub greeting: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interruption_settings: Option<InterruptionSettings>,
    /// A list of messages to seed the conversation history before the assistant starts. Follows the same message format as the `ai_assistant_add_messages` command.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_history: Option<Vec<serde_json::Value>>,
    /// A list of participants to add to the conversation when it starts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub participants: Option<Vec<AiAssistantJoinParticipant>>,
    /// When `true`, a webhook is sent each time the conversation message history is updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_message_history_updates: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription: Option<TranscriptionConfig>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<VoiceConfig>,
    /// The settings associated with the voice selected
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_settings: Option<serde_json::Value>,
}

/// Generated from the OpenAPI schema for `AiAssistantStopRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AiAssistantStopRequest {
    /// Use this field to add state to every subsequent webhook. It must be a valid Base-64 encoded string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Use this field to avoid duplicate commands. Telnyx will ignore any command with the same `command_id` for the same `call_control_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}

/// Assistant configuration including choice of LLM, custom instructions, and tools.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Assistant {
    /// The system instructions that the voice assistant uses during the gather command
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// The model to be used by the voice assistant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// This is necessary only if the model selected is from OpenAI. You would pass the `identifier` for an integration secret /v2/integration_secrets (`https://developers.telnyx.com/api/secrets-manager/integration-secrets/create-integration-secret`) that refers to your OpenAI API Key. Warning: Free plans a…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub openai_api_key_ref: Option<String>,
    /// The tools that the voice assistant can use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<serde_json::Value>>,
}

/// AI Assistant configuration. All fields except `id` are optional — the assistant's stored configuration will be used as fallback for any omitted fields.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CallAssistantRequest {
    /// Map of dynamic variables and their default values. Dynamic variables can be referenced in instructions, greeting, and tool definitions using the `{{variable_name}}` syntax. Call-control-agent automatically merges in `telnyx_call_*` variables (telnyx_call_to, telnyx_call_from, telnyx_conversation_cha…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_variables: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// External LLM configuration for bringing your own LLM endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_llm: Option<CallAssistantRequestExternalLlm>,
    /// Fallback LLM configuration used when the primary LLM provider is unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_config: Option<CallAssistantRequestFallbackConfig>,
    /// Initial greeting text spoken when the assistant starts. Can be plain text for any voice or SSML for `AWS.Polly.<voice_id>` voices. There is a 3,000 character limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub greeting: Option<String>,
    /// The identifier of the AI assistant to use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// System instructions for the voice assistant. Can be templated with dynamic variables (`https://developers.telnyx.com/docs/inference/ai-assistants/dynamic-variables`). This will overwrite the instructions set in the assistant configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// Integration secret identifier for the LLM provider API key. Use this field to reference an integration secret (`https://developers.telnyx.com/api/secrets-manager/integration-secrets/create-integration-secret`) containing your LLM provider API key. Supports any LLM provider (OpenAI, Anthropic, etc.).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm_api_key_ref: Option<String>,
    /// MCP (Model Context Protocol) server configurations for extending the assistant's capabilities with external tools and data sources.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp_servers: Option<Vec<CallAssistantRequestMcpServersItem>>,
    /// LLM model override for this call. If omitted, the assistant's configured model is used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Assistant name override for this call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Observability configuration for the assistant session, including Langfuse integration for tracing and monitoring.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observability_settings: Option<CallAssistantRequestObservabilitySettings>,
    /// Deprecated — use `llm_api_key_ref` instead. Integration secret identifier for the OpenAI API key. This field is maintained for backward compatibility; `llm_api_key_ref` is the canonical field name and supports all LLM providers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub openai_api_key_ref: Option<String>,
    /// Inline tool definitions available to the assistant (webhook, retrieval, transfer, hangup, etc.). Overrides the assistant's stored tools if provided.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<serde_json::Value>>,
}

/// External LLM configuration for bringing your own LLM endpoint.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CallAssistantRequestExternalLlm {
    /// Authentication method used when connecting to the external LLM endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authentication_method: Option<CallAssistantRequestExternalLlmAuthenticationMethod>,
    /// Base URL for the external LLM endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    /// Integration secret identifier for the client certificate used with certificate authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate_ref: Option<String>,
    /// When enabled, Telnyx forwards the assistant's dynamic variables to the external LLM endpoint. Defaults to false. The chat completion request includes a top-level `extra_metadata` object when dynamic variables are available. For example: `{"extra_metadata":{"customer_name":"Jane","account_id":"acct_7`…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forward_metadata: Option<bool>,
    /// Integration secret identifier for the external LLM API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm_api_key_ref: Option<String>,
    /// Model identifier to use with the external LLM endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// URL used to retrieve an access token when certificate authentication is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_retrieval_url: Option<String>,
}

crate::open_enum! {
    /// Authentication method used when connecting to the external LLM endpoint.
    pub enum CallAssistantRequestExternalLlmAuthenticationMethod {
        /// `token`.
        Token => "token",
        /// `certificate`.
        Certificate => "certificate",
    }
}

/// Fallback LLM configuration used when the primary LLM provider is unavailable.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CallAssistantRequestFallbackConfig {
    /// External LLM fallback configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_llm: Option<CallAssistantRequestFallbackConfigExternalLlm>,
    /// Integration secret identifier for the fallback model API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm_api_key_ref: Option<String>,
    /// Fallback Telnyx-hosted model to use when the primary LLM provider is unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// External LLM fallback configuration.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CallAssistantRequestFallbackConfigExternalLlm {
    /// Authentication method used when connecting to the external LLM endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authentication_method:
        Option<CallAssistantRequestFallbackConfigExternalLlmAuthenticationMethod>,
    /// Base URL for the external LLM endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    /// Integration secret identifier for the client certificate used with certificate authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate_ref: Option<String>,
    /// When enabled, Telnyx forwards the assistant's dynamic variables to the external LLM endpoint. Defaults to false. The chat completion request includes a top-level `extra_metadata` object when dynamic variables are available. For example: `{"extra_metadata":{"customer_name":"Jane","account_id":"acct_7`…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forward_metadata: Option<bool>,
    /// Integration secret identifier for the external LLM API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm_api_key_ref: Option<String>,
    /// Model identifier to use with the external LLM endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// URL used to retrieve an access token when certificate authentication is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_retrieval_url: Option<String>,
}

crate::open_enum! {
    /// Authentication method used when connecting to the external LLM endpoint.
    pub enum CallAssistantRequestFallbackConfigExternalLlmAuthenticationMethod {
        /// `token`.
        Token => "token",
        /// `certificate`.
        Certificate => "certificate",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type CallAssistantRequestMcpServersItem = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type CallAssistantRequestObservabilitySettings = serde_json::Value;

/// Generated from the OpenAPI schema for `CallControlCommandResult`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CallControlCommandResult {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

/// Generated from the OpenAPI schema for `CallControlCommandResultWithConversationId`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CallControlCommandResultWithConversationId {
    /// The ID of the conversation created by the command.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

/// Generated from the OpenAPI schema for `CallControlCommandResultWithConversationRelayId`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CallControlCommandResultWithConversationRelayId {
    /// The ID of the Conversation Relay session created by the command.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_relay_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

/// Custom parameters for the Conversation Relay session. Pass key-value data as `assistant.dynamic_variables` to make it available to the relay session.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConversationRelayAssistant {
    /// Custom key-value parameters forwarded to the Conversation Relay session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_variables: Option<std::collections::HashMap<String, serde_json::Value>>,
}

crate::open_enum! {
    /// Controls when caller input can interrupt assistant speech. `any` allows speech or DTMF interruptions; `none` disables interruptions; `speech` allows speech only; `dtmf` allows DTMF only.
    pub enum ConversationRelayInterruptible {
        /// `none`.
        None => "none",
        /// `any`.
        Any => "any",
        /// `speech`.
        Speech => "speech",
        /// `dtmf`.
        Dtmf => "dtmf",
    }
}

/// Settings for handling caller interruptions during Conversation Relay speech.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConversationRelayInterruptionSettings {
    /// Legacy boolean form. `true` is equivalent to `interruptible=any`; `false` is equivalent to `interruptible=none`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interruptible: Option<ConversationRelayInterruptible>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interruptible_greeting: Option<ConversationRelayInterruptible>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub welcome_greeting_interruptible: Option<ConversationRelayInterruptible>,
}

/// Language-specific TTS and transcription settings for Conversation Relay.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConversationRelayLanguage {
    /// BCP 47 language tag for this language configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Conversation Relay speech model. Prefer `transcription_engine_config.transcription_model` when configuring speech-to-text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speech_model: Option<String>,
    /// Engine to use for speech recognition. Legacy values `A` - `Google`, `B` - `Telnyx` are supported for backward compatibility. When provided in a Conversation Relay language entry, Telnyx derives `transcription_provider` and `speech_model` for that language.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription_engine: Option<ConversationRelayLanguageTranscriptionEngine>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription_engine_config: Option<ConversationRelayTranscriptionEngineConfig>,
    /// Conversation Relay transcription provider name. Prefer `transcription_engine` when configuring speech-to-text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription_provider: Option<String>,
    /// Text-to-speech provider for this language. If omitted and `voice` is provided, Telnyx derives the provider from the voice identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tts_provider: Option<String>,
    /// Voice identifier for this language.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    /// The settings associated with the voice selected
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_settings: Option<serde_json::Value>,
}

crate::open_enum! {
    /// Engine to use for speech recognition. Legacy values `A` - `Google`, `B` - `Telnyx` are supported for backward compatibility. When provided in a Conversation Relay language entry, Telnyx derives `transcription_provider` and `speech_model` for that language.
    pub enum ConversationRelayLanguageTranscriptionEngine {
        /// `Google`.
        Google => "Google",
        /// `Telnyx`.
        Telnyx => "Telnyx",
        /// `Deepgram`.
        Deepgram => "Deepgram",
        /// `Azure`.
        Azure => "Azure",
        /// `xAI`.
        XAi => "xAI",
        /// `AssemblyAI`.
        AssemblyAi => "AssemblyAI",
        /// `Speechmatics`.
        Speechmatics => "Speechmatics",
        /// `Soniox`.
        Soniox => "Soniox",
        /// `A`.
        A => "A",
        /// `B`.
        B => "B",
    }
}

/// Conversation Relay connection settings. This object can provide `url`, `dtmf_detection`, `interruptible`, `interruptible_greeting`, and `languages`. Top-level aliases override nested values when both are present.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConversationRelaySettings {
    /// Whether to enable DTMF detection during the relay session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dtmf_detection: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interruptible: Option<ConversationRelayInterruptible>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interruptible_greeting: Option<ConversationRelayInterruptible>,
    /// Language-specific TTS and transcription settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub languages: Option<Vec<ConversationRelayLanguage>>,
    /// WebSocket URL for your Conversation Relay server. Must start with `ws://` or `wss://`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Start a Conversation Relay session. You may provide the WebSocket URL as `url`, `conversation_relay_url`, or `conversation_relay_settings.url`; top-level values take precedence over nested settings. Use `transcription_engine` and `transcription_engine_config` for speech-to-text configuration; the `t`…
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConversationRelayStartRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assistant: Option<ConversationRelayAssistant>,
    /// Use this field to add state to subsequent webhooks. It must be a valid Base-64 encoded string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Use this field to avoid duplicate commands. Telnyx will ignore any command with the same `command_id` for the same `call_control_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
    /// Enable DTMF detection for the relay session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_relay_dtmf_detection: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_relay_settings: Option<ConversationRelaySettings>,
    /// WebSocket URL for your Conversation Relay server. Must start with `ws://` or `wss://`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_relay_url: Option<String>,
    /// Custom key-value parameters forwarded to the relay session as `assistant.dynamic_variables`. If `assistant.dynamic_variables` is also present, these values are merged in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_parameters: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Public alias for `conversation_relay_dtmf_detection`. If both are present, this value wins.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dtmf_detection: Option<bool>,
    /// Text played when the relay session starts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub greeting: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interruptible: Option<ConversationRelayInterruptible>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interruptible_greeting: Option<ConversationRelayInterruptible>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interruption_settings: Option<ConversationRelayInterruptionSettings>,
    /// Default language for the relay session. This value is used for both text-to-speech and speech recognition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Per-language TTS and transcription settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub languages: Option<Vec<ConversationRelayLanguage>>,
    /// Structured voice provider. Must be supplied together with `structured_provider`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub structured_provider: Option<ConversationRelayStructuredProvider>,
    /// Not supported for Conversation Relay start requests. Use `transcription_engine` and `transcription_engine_config` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Engine to use for speech recognition. Legacy values `A` - `Google`, `B` - `Telnyx` are supported for backward compatibility. For Conversation Relay, use this field with `transcription_engine_config`; the `transcription` object is not supported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription_engine: Option<ConversationRelayStartRequestTranscriptionEngine>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription_engine_config: Option<ConversationRelayTranscriptionEngineConfig>,
    /// Text-to-speech provider. If omitted, Telnyx derives it from `voice` or `provider`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tts_provider: Option<String>,
    /// Public alias for `conversation_relay_url`. Must start with `ws://` or `wss://`. If both are present, this value wins.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<VoiceConfig>,
    /// The settings associated with the voice selected
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_settings: Option<serde_json::Value>,
}

crate::open_enum! {
    /// Engine to use for speech recognition. Legacy values `A` - `Google`, `B` - `Telnyx` are supported for backward compatibility. For Conversation Relay, use this field with `transcription_engine_config`; the `transcription` object is not supported.
    pub enum ConversationRelayStartRequestTranscriptionEngine {
        /// `Google`.
        Google => "Google",
        /// `Telnyx`.
        Telnyx => "Telnyx",
        /// `Deepgram`.
        Deepgram => "Deepgram",
        /// `Azure`.
        Azure => "Azure",
        /// `xAI`.
        XAi => "xAI",
        /// `AssemblyAI`.
        AssemblyAi => "AssemblyAI",
        /// `Speechmatics`.
        Speechmatics => "Speechmatics",
        /// `Soniox`.
        Soniox => "Soniox",
        /// `A`.
        A => "A",
        /// `B`.
        B => "B",
    }
}

/// Generated from the OpenAPI schema for `ConversationRelayStopRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConversationRelayStopRequest {
    /// Use this field to add state to subsequent webhooks. It must be a valid Base-64 encoded string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Use this field to avoid duplicate commands. Telnyx will ignore any command with the same `command_id` for the same `call_control_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type ConversationRelayStructuredProvider = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type ConversationRelayTranscriptionEngineConfig = serde_json::Value;

/// Generated from the OpenAPI schema for `GatherUsingAiRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GatherUsingAiRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assistant: Option<Assistant>,
    /// Use this field to add state to every subsequent webhook. It must be a valid Base-64 encoded string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Use this field to avoid duplicate commands. Telnyx will ignore any command with the same `command_id` for the same `call_control_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
    /// Text that will be played when the gathering has finished. There is a 3,000 character limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gather_ended_speech: Option<String>,
    /// Text that will be played when the gathering starts, if none then nothing will be played when the gathering starts. The greeting can be text for any voice or SSML for `AWS.Polly.<voice_id>` voices. There is a 3,000 character limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub greeting: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interruption_settings: Option<InterruptionSettings>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<GoogleTranscriptionLanguage>,
    /// The message history you want the voice assistant to be aware of, this can be useful to keep the context of the conversation, or to pass additional information to the voice assistant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_history: Option<Vec<GatherUsingAiRequestMessageHistoryItem>>,
    /// The parameters described as a JSON Schema object that needs to be gathered by the voice assistant. See the JSON Schema reference (`https://json-schema.org/understanding-json-schema`) for documentation about the format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Default is `false`. If set to `true`, the voice assistant will send updates to the message history via the `call.ai_gather.message_history_updated` callback in real time as the message history is updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_message_history_updates: Option<bool>,
    /// Default is `false`. If set to `true`, the voice assistant will send partial results via the `call.ai_gather.partial_results` callback in real time as individual fields are gathered. If set to `false`, the voice assistant will only send the final result via the `call.ai_gather.ended` callback.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_partial_results: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription: Option<TranscriptionConfig>,
    /// The maximum time in milliseconds to wait for user response before timing out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_response_timeout_ms: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<VoiceConfig>,
    /// The settings associated with the voice selected
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_settings: Option<serde_json::Value>,
}

/// Generated from the OpenAPI schema for `GatherUsingAiRequestMessageHistoryItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GatherUsingAiRequestMessageHistoryItem {
    /// The content of the message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// The role of the message sender
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<GatherUsingAiRequestMessageHistoryItemRole>,
}

crate::open_enum! {
    /// The role of the message sender
    pub enum GatherUsingAiRequestMessageHistoryItemRole {
        /// `assistant`.
        Assistant => "assistant",
        /// `user`.
        User => "user",
    }
}

crate::open_enum! {
    /// Language to use for speech recognition
    pub enum GoogleTranscriptionLanguage {
        /// `af`.
        Af => "af",
        /// `sq`.
        Sq => "sq",
        /// `am`.
        Am => "am",
        /// `ar`.
        Ar => "ar",
        /// `hy`.
        Hy => "hy",
        /// `az`.
        Az => "az",
        /// `eu`.
        Eu => "eu",
        /// `bn`.
        Bn => "bn",
        /// `bs`.
        Bs => "bs",
        /// `bg`.
        Bg => "bg",
        /// `my`.
        My => "my",
        /// `ca`.
        Ca => "ca",
        /// `yue`.
        Yue => "yue",
        /// `zh`.
        Zh => "zh",
        /// `hr`.
        Hr => "hr",
        /// `cs`.
        Cs => "cs",
        /// `da`.
        Da => "da",
        /// `nl`.
        Nl => "nl",
        /// `en`.
        En => "en",
        /// `et`.
        Et => "et",
        /// `fil`.
        Fil => "fil",
        /// `fi`.
        Fi => "fi",
        /// `fr`.
        Fr => "fr",
        /// `gl`.
        Gl => "gl",
        /// `ka`.
        Ka => "ka",
        /// `de`.
        De => "de",
        /// `el`.
        El => "el",
        /// `gu`.
        Gu => "gu",
        /// `iw`.
        Iw => "iw",
        /// `hi`.
        Hi => "hi",
        /// `hu`.
        Hu => "hu",
        /// `is`.
        Is => "is",
        /// `id`.
        Id => "id",
        /// `it`.
        It => "it",
        /// `ja`.
        Ja => "ja",
        /// `jv`.
        Jv => "jv",
        /// `kn`.
        Kn => "kn",
        /// `kk`.
        Kk => "kk",
        /// `km`.
        Km => "km",
        /// `ko`.
        Ko => "ko",
        /// `lo`.
        Lo => "lo",
        /// `lv`.
        Lv => "lv",
        /// `lt`.
        Lt => "lt",
        /// `mk`.
        Mk => "mk",
        /// `ms`.
        Ms => "ms",
        /// `ml`.
        Ml => "ml",
        /// `mr`.
        Mr => "mr",
        /// `mn`.
        Mn => "mn",
        /// `ne`.
        Ne => "ne",
        /// `no`.
        No => "no",
        /// `fa`.
        Fa => "fa",
        /// `pl`.
        Pl => "pl",
        /// `pt`.
        Pt => "pt",
        /// `pa`.
        Pa => "pa",
        /// `ro`.
        Ro => "ro",
        /// `ru`.
        Ru => "ru",
        /// `rw`.
        Rw => "rw",
        /// `sr`.
        Sr => "sr",
        /// `si`.
        Si => "si",
        /// `sk`.
        Sk => "sk",
        /// `sl`.
        Sl => "sl",
        /// `ss`.
        Ss => "ss",
        /// `st`.
        St => "st",
        /// `es`.
        Es => "es",
        /// `su`.
        Su => "su",
        /// `sw`.
        Sw => "sw",
        /// `sv`.
        Sv => "sv",
        /// `ta`.
        Ta => "ta",
        /// `te`.
        Te => "te",
        /// `th`.
        Th => "th",
        /// `tn`.
        Tn => "tn",
        /// `tr`.
        Tr => "tr",
        /// `ts`.
        Ts => "ts",
        /// `uk`.
        Uk => "uk",
        /// `ur`.
        Ur => "ur",
        /// `uz`.
        Uz => "uz",
        /// `ve`.
        Ve => "ve",
        /// `vi`.
        Vi => "vi",
        /// `xh`.
        Xh => "xh",
        /// `zu`.
        Zu => "zu",
    }
}

/// Settings for handling user interruptions during assistant speech
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InterruptionSettings {
    /// When true, allows users to interrupt the assistant while speaking
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable: Option<bool>,
}

crate::open_enum! {
    /// The direction of the audio stream to be noise suppressed.
    pub enum NoiseSuppressionDirection {
        /// `inbound`.
        Inbound => "inbound",
        /// `outbound`.
        Outbound => "outbound",
        /// `both`.
        Both => "both",
    }
}

crate::open_enum! {
    /// The engine to use for noise suppression. For backward compatibility, engines A, B, C, and D are also supported, but are deprecated: A - Denoiser B - DeepFilterNet C - Krisp D - AiCoustics
    pub enum NoiseSuppressionEngine {
        /// `Denoiser`.
        Denoiser => "Denoiser",
        /// `DeepFilterNet`.
        DeepFilterNet => "DeepFilterNet",
        /// `Krisp`.
        Krisp => "Krisp",
        /// `AiCoustics`.
        AiCoustics => "AiCoustics",
        /// `aic_l_quail`.
        AicLQuail => "aic_l_quail",
        /// `aic_l_rook`.
        AicLRook => "aic_l_rook",
        /// `aic_s_quail`.
        AicSQuail => "aic_s_quail",
        /// `aic_s_rook`.
        AicSRook => "aic_s_rook",
        /// `quail_voice_focus_s`.
        QuailVoiceFocusS => "quail_voice_focus_s",
        /// `quail_voice_focus_xs`.
        QuailVoiceFocusXs => "quail_voice_focus_xs",
    }
}

/// Configuration parameters for noise suppression engines. Different engines support different parameters.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NoiseSuppressionEngineConfig {
    /// The attenuation limit for noise suppression (0-100). Only applicable for DeepFilterNet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attenuation_limit: Option<i64>,
    /// Enhancement intensity (0.0-1.0). Only applicable for AiCoustics.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enhancement_level: Option<f64>,
    /// AiCoustics model family. 'sparrow' optimized for human-to-human calls, 'quail' optimized for Voice AI/STT. Only applicable for AiCoustics.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub family: Option<NoiseSuppressionEngineConfigFamily>,
    /// Processing mode. Only applicable for DeepFilterNet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<NoiseSuppressionEngineConfigMode>,
    /// The Krisp model to use. Only applicable for Krisp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<NoiseSuppressionEngineConfigModel>,
    /// AiCoustics model size. 's' and 'l' work with both families. 'xs' and 'xxs' are sparrow-only. 'vf_l' and 'vf_1_1_l' are quail-only. Only applicable for AiCoustics.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<NoiseSuppressionEngineConfigSize>,
    /// Suppression level (0.0-100.0). Only applicable for Krisp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suppression_level: Option<f64>,
    /// Voice gain multiplier (0.1-4.0). Only applicable for AiCoustics.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_gain: Option<f64>,
}

crate::open_enum! {
    /// AiCoustics model family. 'sparrow' optimized for human-to-human calls, 'quail' optimized for Voice AI/STT. Only applicable for AiCoustics.
    pub enum NoiseSuppressionEngineConfigFamily {
        /// `sparrow`.
        Sparrow => "sparrow",
        /// `quail`.
        Quail => "quail",
    }
}

crate::open_enum! {
    /// Processing mode. Only applicable for DeepFilterNet.
    pub enum NoiseSuppressionEngineConfigMode {
        /// `standard`.
        Standard => "standard",
        /// `advanced`.
        Advanced => "advanced",
    }
}

crate::open_enum! {
    /// The Krisp model to use. Only applicable for Krisp.
    pub enum NoiseSuppressionEngineConfigModel {
        /// `krisp-viva-tel-v2.kef`.
        KrispVivaTelV2Kef => "krisp-viva-tel-v2.kef",
        /// `krisp-viva-tel-lite-v1.kef`.
        KrispVivaTelLiteV1Kef => "krisp-viva-tel-lite-v1.kef",
        /// `krisp-viva-pro-v1.kef`.
        KrispVivaProV1Kef => "krisp-viva-pro-v1.kef",
        /// `krisp-viva-ss-v1.kef`.
        KrispVivaSsV1Kef => "krisp-viva-ss-v1.kef",
    }
}

crate::open_enum! {
    /// AiCoustics model size. 's' and 'l' work with both families. 'xs' and 'xxs' are sparrow-only. 'vf_l' and 'vf_1_1_l' are quail-only. Only applicable for AiCoustics.
    pub enum NoiseSuppressionEngineConfigSize {
        /// `s`.
        S => "s",
        /// `l`.
        L => "l",
        /// `xs`.
        Xs => "xs",
        /// `xxs`.
        Xxs => "xxs",
        /// `vf_l`.
        VfL => "vf_l",
        /// `vf_1_1_l`.
        Vf11L => "vf_1_1_l",
    }
}

/// Generated from the OpenAPI schema for `NoiseSuppressionStart`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NoiseSuppressionStart {
    /// Use this field to add state to every subsequent webhook. It must be a valid Base-64 encoded string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Use this field to avoid duplicate commands. Telnyx will ignore any command with the same `command_id` for the same `call_control_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<NoiseSuppressionDirection>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_suppression_engine: Option<NoiseSuppressionEngine>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_suppression_engine_config: Option<NoiseSuppressionEngineConfig>,
}

/// Generated from the OpenAPI schema for `NoiseSuppressionStop`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NoiseSuppressionStop {
    /// Use this field to add state to every subsequent webhook. It must be a valid Base-64 encoded string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Use this field to avoid duplicate commands. Telnyx will ignore any command with the same `command_id` for the same `call_control_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}

/// Generated from the OpenAPI schema for `SendSipInfoRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SendSipInfoRequest {
    /// Content of the SIP INFO
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// Use this field to add state to every subsequent webhook. It must be a valid Base-64 encoded string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Use this field to avoid duplicate commands. Telnyx will ignore any command with the same `command_id` for the same `call_control_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
    /// Content type of the INFO body. Must be MIME type compliant. There is a 1,400 bytes limit
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
}

/// Generated from the OpenAPI schema for `StartSiprecRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct StartSiprecRequest {
    /// Use this field to add state to every subsequent webhook. It must be a valid Base-64 encoded string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Name of configured SIPREC connector to be used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connector_name: Option<String>,
    /// When set, custom parameters will be added as metadata (recording.session.ExtensionParameters). Otherwise, they’ll be added to sip headers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_metadata_custom_headers: Option<bool>,
    /// Controls whether to encrypt media sent to your SRS using SRTP and TLS. When set you need to configure SRS port in your connector to 5061.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secure: Option<bool>,
    /// Sets `Session-Expires` header to the INVITE. A reinvite is sent every half the value set. Usefull for session keep alive. Minimum value is 90, set to 0 to disable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_timeout_secs: Option<i64>,
    /// Specifies SIP transport protocol.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_transport: Option<StartSiprecRequestSipTransport>,
    /// Specifies which track should be sent on siprec session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub siprec_track: Option<StartSiprecRequestSiprecTrack>,
}

crate::open_enum! {
    /// Specifies SIP transport protocol.
    pub enum StartSiprecRequestSipTransport {
        /// `udp`.
        Udp => "udp",
        /// `tcp`.
        Tcp => "tcp",
        /// `tls`.
        Tls => "tls",
    }
}

crate::open_enum! {
    /// Specifies which track should be sent on siprec session.
    pub enum StartSiprecRequestSiprecTrack {
        /// `inbound_track`.
        InboundTrack => "inbound_track",
        /// `outbound_track`.
        OutboundTrack => "outbound_track",
        /// `both_tracks`.
        BothTracks => "both_tracks",
    }
}

/// Generated from the OpenAPI schema for `StopSiprecRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct StopSiprecRequest {
    /// Use this field to add state to every subsequent webhook. It must be a valid Base-64 encoded string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_state: Option<String>,
    /// Use this field to avoid duplicate commands. Telnyx will ignore any command with the same `command_id` for the same `call_control_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}

/// Generated from the OpenAPI schema for `SwitchSupervisorRoleRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SwitchSupervisorRoleRequest {
    /// The supervisor role to switch to. 'barge' allows speaking to both parties, 'whisper' allows speaking to caller only, 'monitor' allows listening only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<SwitchSupervisorRoleRequestRole>,
}

crate::open_enum! {
    /// The supervisor role to switch to. 'barge' allows speaking to both parties, 'whisper' allows speaking to caller only, 'monitor' allows listening only.
    pub enum SwitchSupervisorRoleRequestRole {
        /// `barge`.
        Barge => "barge",
        /// `whisper`.
        Whisper => "whisper",
        /// `monitor`.
        Monitor => "monitor",
    }
}

/// The settings associated with speech to text for the voice assistant. This is only relevant if the assistant uses a text-to-text language model. Any assistant using a model with native audio support (e.g. `fixie-ai/ultravox-v0_4`) will ignore this field.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TranscriptionConfig {
    /// The language of the audio to be transcribed. If not set, or if set to `auto`, supported models will automatically detect the language. Supported and meaningful values depend on the selected transcription `model`. For `deepgram/flux`, supported values are: `auto` (Telnyx language detection controls t…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// The speech to text model to be used by the voice assistant. Supported models include: - `deepgram/flux` (or `flux`) for live streaming turn-taking. - `deepgram/nova-3` and `deepgram/nova-2` for live streaming transcription. - `speechmatics/standard` and `speechmatics/enhanced` for live streaming tra…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<TranscriptionConfigModel>,
}

crate::open_enum! {
    /// The speech to text model to be used by the voice assistant. Supported models include: - `deepgram/flux` (or `flux`) for live streaming turn-taking. - `deepgram/nova-3` and `deepgram/nova-2` for live streaming transcription. - `speechmatics/standard` and `speechmatics/enhanced` for live streaming tra…
    pub enum TranscriptionConfigModel {
        /// `deepgram/flux`.
        DeepgramFlux => "deepgram/flux",
        /// `flux`.
        Flux => "flux",
        /// `deepgram/nova-3`.
        DeepgramNova3 => "deepgram/nova-3",
        /// `deepgram/nova-2`.
        DeepgramNova2 => "deepgram/nova-2",
        /// `speechmatics/standard`.
        SpeechmaticsStandard => "speechmatics/standard",
        /// `speechmatics/enhanced`.
        SpeechmaticsEnhanced => "speechmatics/enhanced",
        /// `assemblyai/universal-streaming`.
        AssemblyaiUniversalStreaming => "assemblyai/universal-streaming",
        /// `xai/grok-stt`.
        XaiGrokStt => "xai/grok-stt",
        /// `soniox/stt-rt-v4`.
        SonioxSttRtV4 => "soniox/stt-rt-v4",
        /// `parakeet/tdt-0.6b-v3`.
        ParakeetTdt06bV3 => "parakeet/tdt-0.6b-v3",
        /// `azure/fast`.
        AzureFast => "azure/fast",
        /// `azure/realtime`.
        AzureRealtime => "azure/realtime",
        /// `google/latest_long`.
        GoogleLatestLong => "google/latest_long",
        /// `distil-whisper/distil-large-v2`.
        DistilWhisperDistilLargeV2 => "distil-whisper/distil-large-v2",
        /// `openai/whisper-large-v3-turbo`.
        OpenaiWhisperLargeV3Turbo => "openai/whisper-large-v3-turbo",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type VoiceConfig = serde_json::Value;
