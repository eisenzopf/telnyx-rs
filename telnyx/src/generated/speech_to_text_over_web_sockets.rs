//! `Speech To Text over WebSockets` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Speech To Text over WebSockets` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct SpeechToTextOverWebSocketsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> SpeechToTextOverWebSocketsApi<'a> {
    /// Speech to text over WebSocket
    ///
    /// `GET /speech-to-text/transcription`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn transcription_over_ws(
        &self,
        params: TranscriptionOverWsParams,
    ) -> crate::ApiRequest<'a, ()> {
        self.client
            .op_empty(http::Method::GET, "/speech-to-text/transcription")
            .query(&params)
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct TranscriptionOverWsParams {
    /// The transcription engine to use for processing the audio stream.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription_engine: Option<TranscriptionOverWsParamsTranscriptionEngine>,
    /// The format of input audio stream.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_format: Option<TranscriptionOverWsParamsInputFormat>,
    /// The language spoken in the audio stream.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Whether to receive interim transcription results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interim_results: Option<bool>,
    /// The specific model to use within the selected transcription engine.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<serde_json::Value>,
    /// Silence duration (in milliseconds) that triggers end-of-speech detection. When set, the engine uses this value to determine when a speaker has stopped talking. Supported by `xAI`, `Deepgram`, `Google`, `Speechmatics`, and `Soniox`. `Soniox` accepts values between 500 and 3000. Other engines may not …
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpointing: Option<i64>,
    /// Enable redaction of sensitive information (e.g., PCI data, SSN) from transcription results. Supported values depend on the transcription engine.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redact: Option<String>,
    /// A key term to boost in the transcription. The engine will be more likely to recognize this term. Can be specified multiple times for multiple terms.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyterm: Option<String>,
    /// Comma-separated list of keywords to boost in the transcription. The engine will prioritize recognition of these words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keywords: Option<String>,
}

crate::open_enum! {
    /// Values of `TranscriptionOverWsParamsInputFormat` (open enum).
    pub enum TranscriptionOverWsParamsInputFormat {
        /// `mp3`.
        Mp3 => "mp3",
        /// `wav`.
        Wav => "wav",
    }
}

crate::open_enum! {
    /// Values of `TranscriptionOverWsParamsTranscriptionEngine` (open enum).
    pub enum TranscriptionOverWsParamsTranscriptionEngine {
        /// `Azure`.
        Azure => "Azure",
        /// `Deepgram`.
        Deepgram => "Deepgram",
        /// `Google`.
        Google => "Google",
        /// `Telnyx`.
        Telnyx => "Telnyx",
        /// `xAI`.
        XAi => "xAI",
        /// `Speechmatics`.
        Speechmatics => "Speechmatics",
        /// `Soniox`.
        Soniox => "Soniox",
        /// `Parakeet`.
        Parakeet => "Parakeet",
    }
}
