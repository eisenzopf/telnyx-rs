//! `Voice Clones` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Voice Clones` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct VoiceClonesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> VoiceClonesApi<'a> {
    /// List voice clones
    ///
    /// `GET /voice_clones`
    pub fn list_voice_clones(
        &self,
        params: ListVoiceClonesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<VoiceCloneData>> {
        self.client
            .op_body(http::Method::GET, "/voice_clones")
            .query(&params)
    }

    /// Create a voice clone from a voice design
    ///
    /// `POST /voice_clones`
    pub fn create_voice_clone(
        &self,
        body: VoiceCloneRequest,
    ) -> crate::ApiRequest<'a, VoiceCloneData> {
        self.client
            .op_data(http::Method::POST, "/voice_clones")
            .json(&body)
    }

    /// Create a voice clone from an audio file upload
    ///
    /// `POST /voice_clones/from_upload`
    pub fn create_voice_clone_from_upload(&self) -> crate::ApiRequest<'a, VoiceCloneData> {
        self.client
            .op_data(http::Method::POST, "/voice_clones/from_upload")
    }

    /// Update a voice clone
    ///
    /// `PATCH /voice_clones/{id}`
    pub fn update_voice_clone(
        &self,
        id: &str,
        body: VoiceCloneUpdateRequest,
    ) -> crate::ApiRequest<'a, VoiceCloneData> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/voice_clones/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete a voice clone
    ///
    /// `DELETE /voice_clones/{id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_voice_clone(&self, id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!("/voice_clones/{}", crate::transport::pct(id)),
        )
    }

    /// Download voice clone audio sample
    ///
    /// `GET /voice_clones/{id}/sample`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn get_voice_clone_sample(&self, id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::GET,
            format!("/voice_clones/{}/sample", crate::transport::pct(id)),
        )
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListVoiceClonesParams {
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
    /// Filter by voice synthesis provider. Case-insensitive.
    #[serde(rename = "filter[provider]", skip_serializing_if = "Option::is_none")]
    pub filter_provider: Option<ListVoiceClonesParamsFilterProvider>,
    /// Sort order. Prefix with `-` for descending. Defaults to `-created_at`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListVoiceClonesParamsSort>,
}

crate::open_enum! {
    /// Values of `ListVoiceClonesParamsFilterProvider` (open enum).
    pub enum ListVoiceClonesParamsFilterProvider {
        /// `telnyx`.
        Telnyx => "telnyx",
        /// `minimax`.
        Minimax => "minimax",
    }
}

crate::open_enum! {
    /// Values of `ListVoiceClonesParamsSort` (open enum).
    pub enum ListVoiceClonesParamsSort {
        /// `name`.
        Name => "name",
        /// `created_at`.
        CreatedAt => "created_at",
    }
}

/// A voice clone object.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VoiceCloneData {
    /// Timestamp when the voice clone was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Gender of the voice clone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<VoiceCloneDataGender>,
    /// Unique identifier for the voice clone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Voice style description. If not explicitly set on upload, falls back to the source design's prompt text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// ISO 639-1 language code of the voice clone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// TTS model identifier for the voice clone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_id: Option<VoiceCloneDataModelId>,
    /// Name of the voice clone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Voice synthesis provider used for this clone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<VoiceCloneDataProvider>,
    /// List of TTS model identifiers supported by this clone's provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_supported_models: Option<Vec<String>>,
    /// Provider-specific voice identifier used for TTS synthesis. May differ from the clone UUID depending on the provider and model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_voice_id: Option<String>,
    /// Identifies the resource type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<VoiceCloneDataRecordType>,
    /// UUID of the source voice design. `null` for upload-based clones.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_voice_design_id: Option<String>,
    /// Version of the source voice design used. `null` for upload-based clones.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_voice_design_version: Option<i64>,
    /// Clone status. pending for Ultra clones while on-prem import is in progress, active once ready, failed if verification timed out, expired if not kept alive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<VoiceCloneDataStatus>,
    /// Timestamp when the voice clone was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Gender of the voice clone.
    pub enum VoiceCloneDataGender {
        /// `male`.
        Male => "male",
        /// `female`.
        Female => "female",
        /// `neutral`.
        Neutral => "neutral",
    }
}

crate::open_enum! {
    /// TTS model identifier for the voice clone.
    pub enum VoiceCloneDataModelId {
        /// `Qwen3TTS`.
        Qwen3Tts => "Qwen3TTS",
        /// `Ultra`.
        Ultra => "Ultra",
        /// `speech-2.8-turbo`.
        Speech28Turbo => "speech-2.8-turbo",
    }
}

crate::open_enum! {
    /// Voice synthesis provider used for this clone.
    pub enum VoiceCloneDataProvider {
        /// `telnyx`.
        Telnyx => "telnyx",
        /// `minimax`.
        Minimax => "minimax",
    }
}

crate::open_enum! {
    /// Identifies the resource type.
    pub enum VoiceCloneDataRecordType {
        /// `voice_clone`.
        VoiceClone => "voice_clone",
    }
}

crate::open_enum! {
    /// Clone status. pending for Ultra clones while on-prem import is in progress, active once ready, failed if verification timed out, expired if not kept alive.
    pub enum VoiceCloneDataStatus {
        /// `active`.
        Active => "active",
        /// `pending`.
        Pending => "pending",
        /// `failed`.
        Failed => "failed",
        /// `expired`.
        Expired => "expired",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type VoiceCloneRequest = serde_json::Value;

/// Request body for updating a voice clone.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VoiceCloneUpdateRequest {
    /// Updated gender for the voice clone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<VoiceCloneUpdateRequestGender>,
    /// Updated ISO 639-1 language code or `auto`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// New name for the voice clone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

crate::open_enum! {
    /// Updated gender for the voice clone.
    pub enum VoiceCloneUpdateRequestGender {
        /// `male`.
        Male => "male",
        /// `female`.
        Female => "female",
        /// `neutral`.
        Neutral => "neutral",
    }
}
