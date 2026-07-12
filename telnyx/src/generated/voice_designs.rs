//! `Voice Designs` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Voice Designs` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct VoiceDesignsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> VoiceDesignsApi<'a> {
    /// List voice designs
    ///
    /// `GET /voice_designs`
    pub fn list_voice_designs(
        &self,
        params: ListVoiceDesignsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<VoiceDesignSummaryData>> {
        self.client
            .op_body(http::Method::GET, "/voice_designs")
            .query(&params)
    }

    /// Create or add a version to a voice design
    ///
    /// `POST /voice_designs`
    pub fn create_voice_design(
        &self,
        body: VoiceDesignRequest,
    ) -> crate::ApiRequest<'a, VoiceDesignData> {
        self.client
            .op_data(http::Method::POST, "/voice_designs")
            .json(&body)
    }

    /// Get a voice design
    ///
    /// `GET /voice_designs/{id}`
    pub fn get_voice_design(
        &self,
        id: &str,
        params: GetVoiceDesignParams,
    ) -> crate::ApiRequest<'a, VoiceDesignData> {
        self.client
            .op_data(
                http::Method::GET,
                format!("/voice_designs/{}", crate::transport::pct(id)),
            )
            .query(&params)
    }

    /// Rename a voice design
    ///
    /// `PATCH /voice_designs/{id}`
    pub fn update_voice_design(
        &self,
        id: &str,
        body: VoiceDesignUpdateRequest,
    ) -> crate::ApiRequest<'a, VoiceDesignSummaryData> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/voice_designs/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete a voice design
    ///
    /// `DELETE /voice_designs/{id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_voice_design(&self, id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!("/voice_designs/{}", crate::transport::pct(id)),
        )
    }

    /// Download voice design audio sample
    ///
    /// `GET /voice_designs/{id}/sample`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn get_voice_design_sample(
        &self,
        id: &str,
        params: GetVoiceDesignSampleParams,
    ) -> crate::ApiRequest<'a, ()> {
        self.client
            .op_empty(
                http::Method::GET,
                format!("/voice_designs/{}/sample", crate::transport::pct(id)),
            )
            .query(&params)
    }

    /// Delete a specific version of a voice design
    ///
    /// `DELETE /voice_designs/{id}/versions/{version}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_voice_design_version(
        &self,
        id: &str,
        version: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/voice_designs/{}/versions/{}",
                crate::transport::pct(id),
                crate::transport::pct(version)
            ),
        )
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetVoiceDesignParams {
    /// Specific version number to retrieve. Defaults to the latest version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetVoiceDesignSampleParams {
    /// Specific version number to download the sample for. Defaults to the latest version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListVoiceDesignsParams {
    /// Page number for pagination (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Number of results per page.
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Case-insensitive substring filter on the name field.
    #[serde(rename = "filter[name]", skip_serializing_if = "Option::is_none")]
    pub filter_name: Option<String>,
    /// Sort order. Prefix with `-` for descending. Defaults to `-created_at`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListVoiceDesignsParamsSort>,
}

crate::open_enum! {
    /// Values of `ListVoiceDesignsParamsSort` (open enum).
    pub enum ListVoiceDesignsParamsSort {
        /// `name`.
        Name => "name",
        /// `created_at`.
        CreatedAt => "created_at",
    }
}

/// A voice design object with full version detail.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VoiceDesignData {
    /// Timestamp when the voice design was first created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Unique identifier for the voice design.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Name of the voice design.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Natural language prompt used to define the voice style for this version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// Voice synthesis provider used for this design.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<VoiceDesignDataProvider>,
    /// List of TTS model identifiers supported by this design's provider (e.g. `Qwen3TTS`, `speech-02-turbo`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_supported_models: Option<Vec<String>>,
    /// Provider-specific voice identifier. For Telnyx designs this is the design version ID; for Minimax it is the Minimax-assigned voice ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_voice_id: Option<String>,
    /// Identifies the resource type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<VoiceDesignDataRecordType>,
    /// Sample text used to synthesize this version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Timestamp when the voice design was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Version number of this voice design.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
    /// Timestamp when this specific version was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_created_at: Option<String>,
    /// Size of the voice sample audio in bytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_sample_size: Option<i64>,
}

crate::open_enum! {
    /// Voice synthesis provider used for this design.
    pub enum VoiceDesignDataProvider {
        /// `telnyx`.
        Telnyx => "telnyx",
        /// `minimax`.
        Minimax => "minimax",
    }
}

crate::open_enum! {
    /// Identifies the resource type.
    pub enum VoiceDesignDataRecordType {
        /// `voice_design`.
        VoiceDesign => "voice_design",
    }
}

/// Request body for creating a new voice design or adding a version to an existing one. Omit `voice_design_id` to create a new design; include it to add a new version.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VoiceDesignRequest {
    /// Language for synthesis. Supported values: Auto, Chinese, English, Japanese, Korean, German, French, Russian, Portuguese, Spanish, Italian. Defaults to Auto.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Maximum number of tokens to generate. Default: 2048.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_new_tokens: Option<i64>,
    /// Name for the voice design. Required when creating a new design (`voice_design_id` is not provided); ignored when adding a version. Cannot be a UUID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Natural language description of the voice style, e.g. 'Speak in a warm, friendly tone with a slight British accent'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// Voice synthesis provider. `telnyx` uses the Qwen3TTS model; `minimax` uses the Minimax speech models. Case-insensitive. Defaults to `telnyx`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<VoiceDesignRequestProvider>,
    /// Repetition penalty to reduce repeated patterns in generated audio. Default: 1.05.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repetition_penalty: Option<f64>,
    /// Sampling temperature controlling randomness. Higher values produce more varied output. Default: 0.9.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    /// Sample text to synthesize for this voice design.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Top-k sampling parameter — limits the token vocabulary considered at each step. Default: 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_k: Option<i64>,
    /// Top-p (nucleus) sampling parameter — cumulative probability cutoff for token selection. Default: 1.0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f64>,
    /// ID of an existing voice design to add a new version to. When provided, a new version is created instead of a new design.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_design_id: Option<String>,
}

crate::open_enum! {
    /// Voice synthesis provider. `telnyx` uses the Qwen3TTS model; `minimax` uses the Minimax speech models. Case-insensitive. Defaults to `telnyx`.
    pub enum VoiceDesignRequestProvider {
        /// `telnyx`.
        Telnyx => "telnyx",
        /// `minimax`.
        Minimax => "minimax",
    }
}

/// A summarized voice design object (without version-specific fields).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VoiceDesignSummaryData {
    /// Timestamp when the voice design was first created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Unique identifier for the voice design.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Name of the voice design.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Voice synthesis provider used for this design.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<VoiceDesignSummaryDataProvider>,
    /// List of TTS model identifiers supported by this design's provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_supported_models: Option<Vec<String>>,
    /// Identifies the resource type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<VoiceDesignSummaryDataRecordType>,
    /// Timestamp when the voice design was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Voice synthesis provider used for this design.
    pub enum VoiceDesignSummaryDataProvider {
        /// `telnyx`.
        Telnyx => "telnyx",
        /// `minimax`.
        Minimax => "minimax",
    }
}

crate::open_enum! {
    /// Identifies the resource type.
    pub enum VoiceDesignSummaryDataRecordType {
        /// `voice_design`.
        VoiceDesign => "voice_design",
    }
}

/// Request body for renaming a voice design.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VoiceDesignUpdateRequest {
    /// New name for the voice design.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
