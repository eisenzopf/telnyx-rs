//! `OpenAI Embeddings` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `OpenAI Embeddings` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct OpenAiEmbeddingsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> OpenAiEmbeddingsApi<'a> {
    /// Create embeddings
    ///
    /// `POST /ai/openai/embeddings`
    pub fn create_openai_embeddings(
        &self,
        body: OpenAiEmbeddingRequest,
    ) -> crate::ApiRequest<'a, crate::ListResponse<OpenAiEmbeddingData>> {
        self.client
            .op_body(http::Method::POST, "/ai/openai/embeddings")
            .json(&body)
    }

    /// List embedding models
    ///
    /// `GET /ai/openai/embeddings/models`
    pub fn list_openai_embedding_models(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<OpenAiEmbeddingModelMetadata>> {
        self.client
            .op_body(http::Method::GET, "/ai/openai/embeddings/models")
    }
}

/// Generated from the OpenAPI schema for `OpenAiEmbeddingData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OpenAiEmbeddingData {
    /// The embedding vector
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embedding: Option<Vec<f64>>,
    /// The index of the embedding in the list of embeddings
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index: Option<i64>,
    /// The object type, always 'embedding'
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,
}

/// Generated from the OpenAPI schema for `OpenAiEmbeddingModelMetadata`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OpenAiEmbeddingModelMetadata {
    /// Unix timestamp of when the model was created
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created: Option<i64>,
    /// The model identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The object type, always 'model'
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,
    /// The organization that owns the model
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owned_by: Option<String>,
}

/// Generated from the OpenAPI schema for `OpenAiEmbeddingRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OpenAiEmbeddingRequest {
    /// The number of dimensions the resulting output embeddings should have. Only supported in some models.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimensions: Option<i64>,
    /// The format to return the embeddings in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encoding_format: Option<OpenAiEmbeddingRequestEncodingFormat>,
    /// Input text to embed. Can be a string or array of strings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<serde_json::Value>,
    /// ID of the model to use. Use the List embedding models endpoint to see available models.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// A unique identifier representing your end-user for monitoring and abuse detection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
}

crate::open_enum! {
    /// The format to return the embeddings in.
    pub enum OpenAiEmbeddingRequestEncodingFormat {
        /// `float`.
        Float => "float",
        /// `base64`.
        Base64 => "base64",
    }
}
