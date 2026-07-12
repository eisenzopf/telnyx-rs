//! `Pronunciation Dictionaries` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Pronunciation Dictionaries` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct PronunciationDictionariesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> PronunciationDictionariesApi<'a> {
    /// List pronunciation dictionaries
    ///
    /// `GET /pronunciation_dicts`
    pub fn list_pronunciation_dicts(
        &self,
        params: ListPronunciationDictsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PronunciationDictData>> {
        self.client
            .op_body(http::Method::GET, "/pronunciation_dicts")
            .query(&params)
    }

    /// Create a pronunciation dictionary
    ///
    /// `POST /pronunciation_dicts`
    pub fn create_pronunciation_dict(
        &self,
        body: CreatePronunciationDictRequest,
    ) -> crate::ApiRequest<'a, PronunciationDictData> {
        self.client
            .op_data(http::Method::POST, "/pronunciation_dicts")
            .json(&body)
    }

    /// Get a pronunciation dictionary
    ///
    /// `GET /pronunciation_dicts/{id}`
    pub fn get_pronunciation_dict(&self, id: &str) -> crate::ApiRequest<'a, PronunciationDictData> {
        self.client.op_data(
            http::Method::GET,
            format!("/pronunciation_dicts/{}", crate::transport::pct(id)),
        )
    }

    /// Update a pronunciation dictionary
    ///
    /// `PATCH /pronunciation_dicts/{id}`
    pub fn update_pronunciation_dict(
        &self,
        id: &str,
        body: UpdatePronunciationDictRequest,
    ) -> crate::ApiRequest<'a, PronunciationDictData> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/pronunciation_dicts/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete a pronunciation dictionary
    ///
    /// `DELETE /pronunciation_dicts/{id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_pronunciation_dict(&self, id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!("/pronunciation_dicts/{}", crate::transport::pct(id)),
        )
    }
}

/// Request body for creating a pronunciation dictionary.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreatePronunciationDictRequest {
    /// List of pronunciation items (alias or phoneme type). At least one item is required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<PronunciationDictItem>>,
    /// Human-readable name. Must be unique within the organization.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPronunciationDictsParams {
    /// Page number (1-based). Defaults to 1.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Number of results per page. Defaults to 20, maximum 250.
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

/// A pronunciation dictionary record.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PronunciationDictData {
    /// ISO 8601 timestamp with millisecond precision.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Unique identifier for the pronunciation dictionary.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// List of pronunciation items (alias or phoneme type).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<PronunciationDictItem>>,
    /// Human-readable name for the dictionary. Must be unique within the organization.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Identifies the resource type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<PronunciationDictDataRecordType>,
    /// ISO 8601 timestamp with millisecond precision.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Auto-incrementing version number. Increases by 1 on each update. Used for optimistic concurrency control and cache invalidation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
}

crate::open_enum! {
    /// Identifies the resource type.
    pub enum PronunciationDictDataRecordType {
        /// `pronunciation_dict`.
        PronunciationDict => "pronunciation_dict",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type PronunciationDictItem = serde_json::Value;

/// Request body for updating a pronunciation dictionary. At least one field must be provided.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdatePronunciationDictRequest {
    /// Updated list of pronunciation items (alias or phoneme type).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<PronunciationDictItem>>,
    /// Updated dictionary name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
