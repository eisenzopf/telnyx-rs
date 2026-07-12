//! `Audio` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Audio` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct AudioApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> AudioApi<'a> {
    /// Transcribe speech to text
    ///
    /// `POST /ai/audio/transcriptions`
    pub fn audio_public_audio_transcriptions_post(
        &self,
    ) -> crate::ApiRequest<'a, AudioTranscriptionResponse> {
        self.client
            .op_body(http::Method::POST, "/ai/audio/transcriptions")
    }
}

/// Response fields vary by model. `distil-whisper/distil-large-v2` returns `text`, `duration`, and `segments` in `verbose_json` mode. `openai/whisper-large-v3-turbo` returns `text` only. `deepgram/nova-3` returns `text` and, depending on `model_config`, may include `words` with per-word timestamps and …
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AudioTranscriptionResponse {
    /// The duration of the audio file in seconds. Returned by `distil-whisper/distil-large-v2` and `deepgram/nova-3` when `response_format` is `verbose_json`. Not returned by `openai/whisper-large-v3-turbo`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    /// Segments of the transcribed text and their corresponding details. Returned by `distil-whisper/distil-large-v2` when `response_format` is `verbose_json`. Not returned by `openai/whisper-large-v3-turbo`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segments: Option<Vec<AudioTranscriptionResponseSegments>>,
    /// The transcribed text for the audio file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Word-level timestamps and optional speaker labels. Only returned by `deepgram/nova-3` when word-level output is enabled via `model_config`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub words: Option<Vec<AudioTranscriptionResponseWord>>,
}

/// Generated from the OpenAPI schema for `AudioTranscriptionResponseSegments`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AudioTranscriptionResponseSegments {
    /// End time of the segment in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<f64>,
    /// Unique identifier of the segment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<f64>,
    /// Start time of the segment in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<f64>,
    /// Text content of the segment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Word-level timing detail. Only present when using `deepgram/nova-3` with `model_config` options that enable word timestamps.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AudioTranscriptionResponseWord {
    /// Confidence score for the word (0.0 to 1.0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f64>,
    /// End time of the word in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<f64>,
    /// Speaker index. Only present when diarization is enabled via `model_config`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speaker: Option<i64>,
    /// Start time of the word in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<f64>,
    /// The transcribed word.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub word: Option<String>,
}
