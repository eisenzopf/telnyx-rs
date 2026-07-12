//! `Text To Speech Commands` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Text To Speech Commands` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct TextToSpeechCommandsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> TextToSpeechCommandsApi<'a> {
    /// Stream text to speech over WebSocket
    ///
    /// `GET /text-to-speech/speech`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn text_to_speech_over_ws(
        &self,
        params: TextToSpeechOverWsParams,
    ) -> crate::ApiRequest<'a, ()> {
        self.client
            .op_empty(http::Method::GET, "/text-to-speech/speech")
            .query(&params)
    }

    /// Generate speech from text
    ///
    /// `POST /text-to-speech/speech`
    pub fn generate_speech(
        &self,
        body: GenerateSpeechRequest,
    ) -> crate::ApiRequest<'a, Base64AudioResponse> {
        self.client
            .op_body(http::Method::POST, "/text-to-speech/speech")
            .json(&body)
    }

    /// List available voices
    ///
    /// `GET /text-to-speech/voices`
    pub fn list_voices(&self, params: ListVoicesParams) -> crate::ApiRequest<'a, VoicesResponse> {
        self.client
            .op_body(http::Method::GET, "/text-to-speech/voices")
            .query(&params)
    }
}

/// AWS Polly provider-specific parameters.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AwsProviderParams {
    /// Language code (e.g. `en-US`, `es-ES`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
    /// List of lexicon names to apply.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lexicon_names: Option<Vec<String>>,
    /// Audio output format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_format: Option<String>,
    /// Audio sample rate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample_rate: Option<String>,
    /// Input text type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_type: Option<AwsProviderParamsTextType>,
}

crate::open_enum! {
    /// Input text type.
    pub enum AwsProviderParamsTextType {
        /// `text`.
        Text => "text",
        /// `ssml`.
        Ssml => "ssml",
    }
}

/// Azure Cognitive Services provider-specific parameters.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AzureProviderParams {
    /// Custom Azure API key. If not provided, the default Telnyx key is used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    /// Custom Azure deployment ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deployment_id: Option<String>,
    /// Azure audio effect to apply.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect: Option<String>,
    /// Voice gender preference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<String>,
    /// Language code (e.g. `en-US`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
    /// Azure audio output format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_format: Option<String>,
    /// Azure region (e.g. `eastus`, `westeurope`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// Input text type. Use `ssml` for SSML-formatted input.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_type: Option<AzureProviderParamsTextType>,
}

crate::open_enum! {
    /// Input text type. Use `ssml` for SSML-formatted input.
    pub enum AzureProviderParamsTextType {
        /// `text`.
        Text => "text",
        /// `ssml`.
        Ssml => "ssml",
    }
}

/// Response when `output_type` is `base64_output`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Base64AudioResponse {
    /// Base64-encoded audio data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base64_audio: Option<String>,
}

/// ElevenLabs provider-specific parameters.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ElevenLabsProviderParams {
    /// Custom ElevenLabs API key. If not provided, the default Telnyx key is used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    /// Language code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
    /// ElevenLabs voice settings (stability, similarity_boost, etc.).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_settings: Option<std::collections::HashMap<String, serde_json::Value>>,
}

/// Request body for generating speech from text.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GenerateSpeechRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aws: Option<AwsProviderParams>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub azure: Option<AzureProviderParams>,
    /// When `true`, bypass the audio cache and generate fresh audio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_cache: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub elevenlabs: Option<ElevenLabsProviderParams>,
    /// Language code (e.g. `en-US`). Usage varies by provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimax: Option<MinimaxProviderParams>,
    /// Determines the response format. `binary_output` returns raw audio bytes, `base64_output` returns base64-encoded audio in JSON.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_type: Option<GenerateSpeechRequestOutputType>,
    /// TTS provider. Required unless `voice` is provided.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<GenerateSpeechRequestProvider>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resemble: Option<ResembleProviderParams>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rime: Option<RimeProviderParams>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telnyx: Option<TelnyxProviderParams>,
    /// The text to convert to speech.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Text type. Use `ssml` for SSML-formatted input (supported by AWS and Azure).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_type: Option<GenerateSpeechRequestTextType>,
    /// Voice identifier in the format `provider.model_id.voice_id` or `provider.voice_id`. Examples: `telnyx.NaturalHD.Alloy`, `Telnyx.Ultra.<voice_id>`, `Telnyx.Bayan.Ahmed`, `Telnyx.Sukhan.urdu-professor`, `azure.en-US-AvaMultilingualNeural`, `aws.Polly.Generative.Lucia`. When provided, `provider`, `mode`…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    /// Provider-specific voice settings. Contents vary by provider — see provider-specific parameter objects below.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_settings: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub xai: Option<XaiProviderParams>,
}

crate::open_enum! {
    /// Determines the response format. `binary_output` returns raw audio bytes, `base64_output` returns base64-encoded audio in JSON.
    pub enum GenerateSpeechRequestOutputType {
        /// `binary_output`.
        BinaryOutput => "binary_output",
        /// `base64_output`.
        Base64Output => "base64_output",
    }
}

crate::open_enum! {
    /// TTS provider. Required unless `voice` is provided.
    pub enum GenerateSpeechRequestProvider {
        /// `aws`.
        Aws => "aws",
        /// `telnyx`.
        Telnyx => "telnyx",
        /// `azure`.
        Azure => "azure",
        /// `elevenlabs`.
        Elevenlabs => "elevenlabs",
        /// `minimax`.
        Minimax => "minimax",
        /// `rime`.
        Rime => "rime",
        /// `resemble`.
        Resemble => "resemble",
        /// `xai`.
        Xai => "xai",
    }
}

crate::open_enum! {
    /// Text type. Use `ssml` for SSML-formatted input (supported by AWS and Azure).
    pub enum GenerateSpeechRequestTextType {
        /// `text`.
        Text => "text",
        /// `ssml`.
        Ssml => "ssml",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListVoicesParams {
    /// Filter voices by provider. If omitted, voices from all providers are returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<ListVoicesParamsProvider>,
    /// API key for providers that require one to list voices (e.g. ElevenLabs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
}

crate::open_enum! {
    /// Values of `ListVoicesParamsProvider` (open enum).
    pub enum ListVoicesParamsProvider {
        /// `aws`.
        Aws => "aws",
        /// `telnyx`.
        Telnyx => "telnyx",
        /// `azure`.
        Azure => "azure",
        /// `elevenlabs`.
        Elevenlabs => "elevenlabs",
        /// `minimax`.
        Minimax => "minimax",
        /// `rime`.
        Rime => "rime",
        /// `resemble`.
        Resemble => "resemble",
        /// `xai`.
        Xai => "xai",
    }
}

/// Minimax provider-specific parameters.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MinimaxProviderParams {
    /// Language code to boost pronunciation for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_boost: Option<String>,
    /// Pitch adjustment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pitch: Option<i64>,
    /// Audio output format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_format: Option<String>,
    /// Speech speed multiplier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
    /// Volume level.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vol: Option<f64>,
}

/// Resemble AI provider-specific parameters.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ResembleProviderParams {
    /// Custom Resemble API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    /// Audio output format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    /// Synthesis precision.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precision: Option<String>,
    /// Audio sample rate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample_rate: Option<String>,
}

/// Rime provider-specific parameters.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RimeProviderParams {
    /// Audio output format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_format: Option<String>,
    /// Audio sampling rate in Hz.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampling_rate: Option<i64>,
    /// Voice speed multiplier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_speed: Option<f64>,
}

/// Telnyx provider-specific parameters. Use `voice_speed` and `temperature` for `Natural` and `NaturalHD` models. For the `Ultra` model, use `voice_speed`, `volume`, and `emotion`. `Bayan` and `Sukhan` don't use `temperature`, `volume`, or `emotion`, and don't support `voice_speed`. `Sukhan`'s `respons`…
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TelnyxProviderParams {
    /// Emotion control for the Ultra model. Adjusts the emotional tone of the synthesized speech.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emotion: Option<TelnyxProviderParamsEmotion>,
    /// Audio response format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_format: Option<String>,
    /// Audio sampling rate in Hz.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampling_rate: Option<i64>,
    /// Sampling temperature. Applies to `Natural` and `NaturalHD` models only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    /// Voice speed multiplier. Applies to all models except `Bayan` and `Sukhan`, which don't support it. Range: 0.5 to 2.0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_speed: Option<f64>,
    /// Volume level for the Ultra model. Range: 0.0 to 2.0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<f64>,
}

crate::open_enum! {
    /// Emotion control for the Ultra model. Adjusts the emotional tone of the synthesized speech.
    pub enum TelnyxProviderParamsEmotion {
        /// `neutral`.
        Neutral => "neutral",
        /// `happy`.
        Happy => "happy",
        /// `sad`.
        Sad => "sad",
        /// `angry`.
        Angry => "angry",
        /// `fearful`.
        Fearful => "fearful",
        /// `disgusted`.
        Disgusted => "disgusted",
        /// `surprised`.
        Surprised => "surprised",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct TextToSpeechOverWsParams {
    /// Voice identifier in the format `provider.model_id.voice_id` or `provider.voice_id` (e.g. `telnyx.NaturalHD.Telnyx_Alloy`, `Telnyx.Ultra.<voice_id>`, `Telnyx.Bayan.Ahmed`, `Telnyx.Sukhan.urdu-professor`, or `azure.en-US-AvaMultilingualNeural`). When provided, the `provider`, `model_id`, and `voice_id`…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    /// TTS provider. Defaults to `telnyx` if not specified. Ignored when `voice` is provided.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<TextToSpeechOverWsParamsProvider>,
    /// Model identifier for the chosen provider. Examples: `Natural`, `NaturalHD`, `Ultra` (Telnyx); `Polly.Generative` (AWS).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_id: Option<String>,
    /// Voice identifier for the chosen provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_id: Option<String>,
    /// When `true`, bypass the audio cache and generate fresh audio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_cache: Option<bool>,
    /// Audio output format override. Supported for Telnyx models. `pcm` and `wav` are available for `Natural`/`NaturalHD` models. The `Ultra` model outputs PCM at 24kHz s16le or MP3 at 128kbps 24kHz.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_format: Option<TextToSpeechOverWsParamsAudioFormat>,
    /// Client-provided socket identifier for tracking. If not provided, one is generated server-side.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub socket_id: Option<String>,
}

crate::open_enum! {
    /// Values of `TextToSpeechOverWsParamsAudioFormat` (open enum).
    pub enum TextToSpeechOverWsParamsAudioFormat {
        /// `pcm`.
        Pcm => "pcm",
        /// `wav`.
        Wav => "wav",
        /// `mp3`.
        Mp3 => "mp3",
    }
}

crate::open_enum! {
    /// Values of `TextToSpeechOverWsParamsProvider` (open enum).
    pub enum TextToSpeechOverWsParamsProvider {
        /// `aws`.
        Aws => "aws",
        /// `telnyx`.
        Telnyx => "telnyx",
        /// `azure`.
        Azure => "azure",
        /// `elevenlabs`.
        Elevenlabs => "elevenlabs",
        /// `minimax`.
        Minimax => "minimax",
        /// `murfai`.
        Murfai => "murfai",
        /// `rime`.
        Rime => "rime",
        /// `resemble`.
        Resemble => "resemble",
        /// `xai`.
        Xai => "xai",
    }
}

/// A voice available for text-to-speech synthesis.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Voice {
    /// Voice gender.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<String>,
    /// Language code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Voice name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The TTS provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// Voice identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_id: Option<String>,
}

/// List of available voices.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VoicesResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voices: Option<Vec<Voice>>,
}

/// xAI provider-specific parameters.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct XaiProviderParams {
    /// Language code, or `auto` to detect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Audio output format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_format: Option<XaiProviderParamsOutputFormat>,
    /// Audio sample rate in Hz.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample_rate: Option<i64>,
    /// xAI voice identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_id: Option<XaiProviderParamsVoiceId>,
}

crate::open_enum! {
    /// Audio output format.
    pub enum XaiProviderParamsOutputFormat {
        /// `mp3`.
        Mp3 => "mp3",
        /// `wav`.
        Wav => "wav",
        /// `pcm`.
        Pcm => "pcm",
        /// `mulaw`.
        Mulaw => "mulaw",
        /// `alaw`.
        Alaw => "alaw",
    }
}

crate::open_enum! {
    /// xAI voice identifier.
    pub enum XaiProviderParamsVoiceId {
        /// `eve`.
        Eve => "eve",
        /// `ara`.
        Ara => "ara",
        /// `rex`.
        Rex => "rex",
        /// `sal`.
        Sal => "sal",
        /// `leo`.
        Leo => "leo",
    }
}
