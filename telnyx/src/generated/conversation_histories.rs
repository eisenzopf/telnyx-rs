//! `Conversation Histories` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Conversation Histories` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct ConversationHistoriesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> ConversationHistoriesApi<'a> {
    /// Search conversation histories
    ///
    /// `GET /ai/conversation_histories`
    pub fn search_conversation_histories(
        &self,
        params: SearchConversationHistoriesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<ConversationHistoryRecord>> {
        self.client
            .op_body(http::Method::GET, "/ai/conversation_histories")
            .query(&params)
    }
}

/// A single search result representing one chunk of a conversation history record. Records are split into chunks of up to 480 tokens with 64-token overlap at ingestion time.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConversationHistoryRecord {
    /// Zero-based index of this chunk within the parent record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chunk_index: Option<i64>,
    /// Total number of chunks the parent record was split into.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chunk_total: Option<i64>,
    /// Unique chunk identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// When the record was chunked, embedded, and indexed (ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ingested_at: Option<String>,
    /// Arbitrary metadata attached to the record at ingestion time. Filterable via filter\[field\]=value query parameters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Identifier of the organization that owns this record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_id: Option<String>,
    /// When the original record was created (ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_created_at: Option<String>,
    /// Identifier of the parent record. Multiple chunks from the same record share this ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_id: Option<String>,
    /// The region where this record is stored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<ConversationHistoryRecordRegion>,
    /// Cosine similarity score between the query vector and this chunk's vector. Higher values indicate greater semantic relevance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<f64>,
    /// The text content of this chunk (up to 480 tokens).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Identifier of the user who owns this record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

crate::open_enum! {
    /// The region where this record is stored.
    pub enum ConversationHistoryRecordRegion {
        /// `USA`.
        Usa => "USA",
        /// `DEU`.
        Deu => "DEU",
        /// `AUS`.
        Aus => "AUS",
        /// `UAE`.
        Uae => "UAE",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct SearchConversationHistoriesParams {
    /// Natural language search query. The text is embedded into a 1024-dimensional vector and compared against indexed record chunks using semantic similarity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    /// Restrict search to a specific region. When omitted, all regions are queried in parallel (fan-out) and results are merged by similarity score.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<SearchConversationHistoriesParamsRegion>,
    /// Page number to return (1-based). Defaults to 1.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Number of results per page. Defaults to 20, maximum 100.
    /// Server default: 20, maximum: 100.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Minimum cosine similarity score threshold (0.0 to 1.0). Results below this threshold are excluded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_score: Option<f64>,
    /// Filter to records owned by a specific user (exact match).
    #[serde(rename = "filter[user_id]", skip_serializing_if = "Option::is_none")]
    pub filter_user_id: Option<String>,
    /// Filter to chunks belonging to a specific parent record (exact match).
    #[serde(rename = "filter[record_id]", skip_serializing_if = "Option::is_none")]
    pub filter_record_id: Option<String>,
    /// Filter by the region stored on the record. Comma-separated to match multiple regions (USA, DEU, AUS, UAE). Distinct from the `region` parameter, which selects which cluster(s) are queried.
    #[serde(rename = "filter[region][in]", skip_serializing_if = "Option::is_none")]
    pub filter_region_in: Option<String>,
    /// Only include records whose original creation time is on or after this ISO 8601 timestamp.
    #[serde(
        rename = "filter[record_created_at][gte]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_record_created_at_gte: Option<chrono::DateTime<chrono::Utc>>,
    /// Only include records whose original creation time is on or before this ISO 8601 timestamp.
    #[serde(
        rename = "filter[record_created_at][lte]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_record_created_at_lte: Option<chrono::DateTime<chrono::Utc>>,
    /// Only include records ingested (chunked, embedded, and indexed) on or after this ISO 8601 timestamp.
    #[serde(
        rename = "filter[ingested_at][gte]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_ingested_at_gte: Option<chrono::DateTime<chrono::Utc>>,
    /// Only include records ingested (chunked, embedded, and indexed) on or before this ISO 8601 timestamp.
    #[serde(
        rename = "filter[ingested_at][lte]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_ingested_at_lte: Option<chrono::DateTime<chrono::Utc>>,
    /// Filter by retention policy (exact match). Filter-only: not returned in the response body.
    #[serde(rename = "filter[retention]", skip_serializing_if = "Option::is_none")]
    pub filter_retention: Option<String>,
}

crate::open_enum! {
    /// Values of `SearchConversationHistoriesParamsRegion` (open enum).
    pub enum SearchConversationHistoriesParamsRegion {
        /// `USA`.
        Usa => "USA",
        /// `DEU`.
        Deu => "DEU",
        /// `AUS`.
        Aus => "AUS",
        /// `UAE`.
        Uae => "UAE",
    }
}
