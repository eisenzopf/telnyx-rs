//! `Session Analysis` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Session Analysis` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct SessionAnalysisApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> SessionAnalysisApi<'a> {
    /// Get metadata overview
    ///
    /// `GET /session_analysis/metadata`
    pub fn get_session_analysis_metadata(&self) -> crate::ApiRequest<'a, MetadataOverviewResponse> {
        self.client
            .op_body(http::Method::GET, "/session_analysis/metadata")
    }

    /// Get record type metadata
    ///
    /// `GET /session_analysis/metadata/{record_type}`
    pub fn get_session_analysis_record_type_metadata(
        &self,
        record_type: &str,
    ) -> crate::ApiRequest<'a, RecordTypeMetadataResponse> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/session_analysis/metadata/{}",
                crate::transport::pct(record_type)
            ),
        )
    }

    /// Get session analysis
    ///
    /// `GET /session_analysis/{record_type}/{event_id}`
    pub fn get_session_analysis(
        &self,
        record_type: &str,
        event_id: &str,
        params: GetSessionAnalysisParams,
    ) -> crate::ApiRequest<'a, SessionAnalysisResponse> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/session_analysis/{}/{}",
                    crate::transport::pct(record_type),
                    crate::transport::pct(event_id)
                ),
            )
            .query(&params)
    }
}

/// Generated from the OpenAPI schema for `ChildRelationshipInfo`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ChildRelationshipInfo {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub child_event: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub child_product: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub child_record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_rollup: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relationship_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub traversal_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub via: Option<MetadataFieldMapping>,
}

/// Generated from the OpenAPI schema for `CostInfo`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CostInfo {
    /// Cumulative cost including all descendants.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cumulative_cost: Option<String>,
    /// ISO 4217 currency code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Cost of this individual event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_cost: Option<String>,
}

/// Generated from the OpenAPI schema for `CostSummary`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CostSummary {
    /// ISO 4217 currency code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Total session cost as a decimal string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<String>,
}

/// Generated from the OpenAPI schema for `EventNode`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EventNode {
    /// Child events in the session tree.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<EventNode>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<CostInfo>,
    /// Name of the event type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_name: Option<String>,
    /// Event identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Links>,
    /// Product that generated this event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// The underlying detail record data. Contents vary by record type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Relationship to the parent node, null for root.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relationship: Option<RelationshipInfo>,
}

/// Generated from the OpenAPI schema for `FieldMapping`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct FieldMapping {
    /// Field name on the child record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_field: Option<String>,
    /// Field name on the parent record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_field: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetSessionAnalysisParams {
    /// Whether to include child events in the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_children: Option<bool>,
    /// Maximum traversal depth for the event tree.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_depth: Option<i64>,
    /// Controls what data to expand on each event node.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expand: Option<GetSessionAnalysisParamsExpand>,
    /// ISO 8601 timestamp or date to narrow index selection for faster lookups. Accepts full datetime (e.g., 2026-03-17T10:00:00Z) or date-only format (e.g., 2026-03-17).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_time: Option<chrono::DateTime<chrono::Utc>>,
}

crate::open_enum! {
    /// Values of `GetSessionAnalysisParamsExpand` (open enum).
    pub enum GetSessionAnalysisParamsExpand {
        /// `record`.
        Record => "record",
        /// `none`.
        None => "none",
    }
}

/// Generated from the OpenAPI schema for `Links`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Links {
    /// Link to the underlying detail records.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub records: Option<String>,
    /// Link to this session analysis node.
    #[serde(rename = "self", skip_serializing_if = "Option::is_none")]
    pub self_: Option<String>,
}

/// Generated from the OpenAPI schema for `MetadataFieldMapping`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MetadataFieldMapping {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_field: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_field: Option<String>,
}

/// Generated from the OpenAPI schema for `MetadataInfo`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MetadataInfo {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_updated: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_record_types: Option<i64>,
}

/// Generated from the OpenAPI schema for `MetadataOverviewResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MetadataOverviewResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<MetadataInfo>,
    /// Map of supported query parameter names to their definitions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query_parameters: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_types: Option<Vec<RecordTypeInfo>>,
}

/// Generated from the OpenAPI schema for `ParentRelationshipInfo`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ParentRelationshipInfo {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_rollup: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_event: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_product: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relationship_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub traversal_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub via: Option<MetadataFieldMapping>,
}

/// Generated from the OpenAPI schema for `RecordTypeInfo`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RecordTypeInfo {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aliases: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub child_relationships: Option<Vec<ChildRelationshipInfo>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_relationships: Option<Vec<ParentRelationshipInfo>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}

/// Generated from the OpenAPI schema for `RecordTypeMetadataResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RecordTypeMetadataResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aliases: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub child_relationships: Option<Vec<ChildRelationshipInfo>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
    /// Example queries and responses for this record type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub examples: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<RelationshipMetadata>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_relationships: Option<Vec<ParentRelationshipInfo>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}

/// Generated from the OpenAPI schema for `RelationshipInfo`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RelationshipInfo {
    /// Identifier of the parent event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    /// Relationship type identifier.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub via: Option<FieldMapping>,
}

/// Generated from the OpenAPI schema for `RelationshipMetadata`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RelationshipMetadata {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_recommended_depth: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_children: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_parents: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_siblings: Option<i64>,
}

/// Generated from the OpenAPI schema for `ResponseMeta`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ResponseMeta {
    /// Total number of events in the session tree.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_count: Option<i64>,
    /// List of distinct products involved in the session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<String>>,
}

/// Generated from the OpenAPI schema for `SessionAnalysisResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SessionAnalysisResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<CostSummary>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<ResponseMeta>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root: Option<EventNode>,
    /// Identifier for the analyzed session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}
