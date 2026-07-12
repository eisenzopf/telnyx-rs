//! `Speech To Text Capabilities` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Speech To Text Capabilities` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct SpeechToTextCapabilitiesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> SpeechToTextCapabilitiesApi<'a> {
    /// List supported STT providers
    ///
    /// `GET /speech-to-text/providers`
    pub fn list_stt_providers(
        &self,
        params: ListSttProvidersParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<SttProvider>> {
        self.client
            .op_body(http::Method::GET, "/speech-to-text/providers")
            .query(&params)
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListSttProvidersParams {
    /// Filter to entries that support the given service type. For backward compatibility with the values that briefly shipped before the product-aligned rename, the legacy aliases `file_transcription`, `in_call_transcription`, and `ai_assistant_transcription` are silently accepted and normalized to `file_b`…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_type: Option<SttServiceType>,
    /// Filter to entries for a specific STT provider. The enum mirrors the providers advertised across the speech-to-text spec (including `google` and `telnyx`, which are accepted as WebSocket transcription engines). A provider that has no models currently registered for any service type will return an emp…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<ListSttProvidersParamsProvider>,
}

crate::open_enum! {
    /// Values of `ListSttProvidersParamsProvider` (open enum).
    pub enum ListSttProvidersParamsProvider {
        /// `deepgram`.
        Deepgram => "deepgram",
        /// `speechmatics`.
        Speechmatics => "speechmatics",
        /// `assemblyai`.
        Assemblyai => "assemblyai",
        /// `xai`.
        Xai => "xai",
        /// `soniox`.
        Soniox => "soniox",
        /// `parakeet`.
        Parakeet => "parakeet",
        /// `azure`.
        Azure => "azure",
        /// `openai`.
        Openai => "openai",
        /// `google`.
        Google => "google",
        /// `telnyx`.
        Telnyx => "telnyx",
    }
}

/// A (provider, model) tuple along with the service surfaces it supports. Each entry in `service_types` describes one surface and the languages accepted on it.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SttProvider {
    /// Provider-scoped model name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// STT provider name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// Service surfaces this (provider, model) supports. When the request filters by `service_type`, only the matching nested entry is returned for each matching model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_types: Option<Vec<SttProviderServiceType>>,
}

/// A supported service surface for a given (provider, model), along with the language codes accepted on that surface. Language support can differ per surface — for example, a model may accept a narrower language set for streaming than for file transcription.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SttProviderServiceType {
    /// Languages accepted on this service surface, in the provider's native code format. `auto` indicates the provider performs language detection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub languages: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<SttServiceType>,
}

crate::open_enum! {
    /// Service surface a model is available on. `ai_assistant` is the STT surface configured via Call Control voice-assistant transcription; it covers both live-streaming and non-streaming/batch models (matching the `TranscriptionConfig.model` enum on `call-control` voice assistants).
    pub enum SttServiceType {
        /// `streaming`.
        Streaming => "streaming",
        /// `file_based`.
        FileBased => "file_based",
        /// `in_call`.
        InCall => "in_call",
        /// `ai_assistant`.
        AiAssistant => "ai_assistant",
    }
}
