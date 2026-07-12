//! `Embeddings` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Embeddings` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct EmbeddingsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> EmbeddingsApi<'a> {
    /// Get Tasks by Status
    ///
    /// `GET /ai/embeddings`
    pub fn get_tasks_by_status(
        &self,
        params: GetTasksByStatusParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<BackgroundTasksQueryResponse>> {
        self.client
            .op_body(http::Method::GET, "/ai/embeddings")
            .query(&params)
    }

    /// Embed documents
    ///
    /// `POST /ai/embeddings`
    pub fn post_embedding(
        &self,
        body: EmbeddingBucketRequest,
    ) -> crate::ApiRequest<'a, PostEmbeddingResponseData> {
        self.client
            .op_data(http::Method::POST, "/ai/embeddings")
            .json(&body)
    }

    /// List embedded buckets
    ///
    /// `GET /ai/embeddings/buckets`
    pub fn get_embedding_buckets(&self) -> crate::ApiRequest<'a, UserEmbeddedBuckets> {
        self.client
            .op_data(http::Method::GET, "/ai/embeddings/buckets")
    }

    /// Get file-level embedding statuses for a bucket
    ///
    /// `GET /ai/embeddings/buckets/{bucket_name}`
    pub fn get_bucket_name(
        &self,
        bucket_name: &str,
    ) -> crate::ApiRequest<'a, crate::ListResponse<EmbeddingsBucketFiles>> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/ai/embeddings/buckets/{}",
                crate::transport::pct(bucket_name)
            ),
        )
    }

    /// Disable AI for an Embedded Bucket
    ///
    /// `DELETE /ai/embeddings/buckets/{bucket_name}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn embedding_bucket_files_public_embedding_buckets_bucket_name_delete(
        &self,
        bucket_name: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/ai/embeddings/buckets/{}",
                crate::transport::pct(bucket_name)
            ),
        )
    }

    /// Search for documents
    ///
    /// `POST /ai/embeddings/similarity-search`
    pub fn post_embedding_similarity_search(
        &self,
        body: EmbeddingSimilaritySearchRequest,
    ) -> crate::ApiRequest<'a, crate::ListResponse<EmbeddingSimilaritySearchDocument>> {
        self.client
            .op_body(http::Method::POST, "/ai/embeddings/similarity-search")
            .json(&body)
    }

    /// Embed URL content
    ///
    /// `POST /ai/embeddings/url`
    pub fn post_embedding_url(
        &self,
        body: EmbeddingUrlRequest,
    ) -> crate::ApiRequest<'a, PostEmbeddingUrlResponseData> {
        self.client
            .op_data(http::Method::POST, "/ai/embeddings/url")
            .json(&body)
    }

    /// Get an embedding task's status
    ///
    /// `GET /ai/embeddings/{task_id}`
    pub fn get_embedding_task(
        &self,
        task_id: &str,
    ) -> crate::ApiRequest<'a, GetEmbeddingTaskResponseData> {
        self.client.op_data(
            http::Method::GET,
            format!("/ai/embeddings/{}", crate::transport::pct(task_id)),
        )
    }
}

crate::open_enum! {
    /// Status of an embeddings task.
    pub enum BackgroundTaskStatus {
        /// `queued`.
        Queued => "queued",
        /// `processing`.
        Processing => "processing",
        /// `success`.
        Success => "success",
        /// `failure`.
        Failure => "failure",
        /// `partial_success`.
        PartialSuccess => "partial_success",
    }
}

/// Generated from the OpenAPI schema for `BackgroundTasksQueryResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BackgroundTasksQueryResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bucket: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<BackgroundTaskStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

/// Generated from the OpenAPI schema for `EmbeddingBucketRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmbeddingBucketRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bucket_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_chunk_overlap_size: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_chunk_size: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embedding_model: Option<EmbeddingBucketRequestEmbeddingModel>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loader: Option<EmbeddingBucketRequestLoader>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type EmbeddingBucketRequestEmbeddingModel = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type EmbeddingBucketRequestLoader = serde_json::Value;

/// Generated from the OpenAPI schema for `EmbeddingMetadata`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmbeddingMetadata {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certainty: Option<f64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checksum: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embedding: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loader_metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// Example document response from embedding service { "document_chunk": "your status? This is Vanessa Bloome...", "distance": 0.18607724, "metadata": { "source": `"https://us-central-1.telnyxstorage.com/scripts/bee_movie_script.txt",` "checksum": "343054dd19bab39bbf6761a3d20f1daa", "embedding": "openai…
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmbeddingSimilaritySearchDocument {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance: Option<f64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_chunk: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<EmbeddingMetadata>,
}

/// Generated from the OpenAPI schema for `EmbeddingSimilaritySearchRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmbeddingSimilaritySearchRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bucket_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_of_docs: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
}

/// Generated from the OpenAPI schema for `EmbeddingUrlRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmbeddingUrlRequest {
    /// Name of the bucket to store the embeddings. This bucket must already exist.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bucket_name: Option<String>,
    /// The URL of the webpage to embed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Generated from the OpenAPI schema for `EmbeddingsBucketFiles`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmbeddingsBucketFiles {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_reason: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_embedded_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `GetEmbeddingTaskResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GetEmbeddingTaskResponseData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<BackgroundTaskStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_name: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetTasksByStatusParams {
    /// List of task statuses i.e. `status=queued&status=processing`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<Vec<String>>,
}

/// Generated from the OpenAPI schema for `PostEmbeddingResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PostEmbeddingResponseData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

/// Generated from the OpenAPI schema for `PostEmbeddingUrlResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PostEmbeddingUrlResponseData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

/// Generated from the OpenAPI schema for `UserEmbeddedBuckets`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UserEmbeddedBuckets {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buckets: Option<Vec<String>>,
}
