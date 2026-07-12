//! `Clusters` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Clusters` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct ClustersApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> ClustersApi<'a> {
    /// List all clusters
    ///
    /// `GET /ai/clusters`
    pub fn list_all_requested_clusters_public_text_clusters_get(
        &self,
        params: ListAllRequestedClustersPublicTextClustersGetParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<ClusteringRequestInfo>> {
        self.client
            .op_body(http::Method::GET, "/ai/clusters")
            .query(&params)
    }

    /// Compute new clusters
    ///
    /// `POST /ai/clusters`
    pub fn compute_new_cluster_public_text_clusters_post(
        &self,
        body: PublicTextClusteringRequest,
    ) -> crate::ApiRequest<'a, TextClusteringResponse> {
        self.client
            .op_data(http::Method::POST, "/ai/clusters")
            .json(&body)
    }

    /// Fetch a cluster
    ///
    /// `GET /ai/clusters/{task_id}`
    pub fn fetch_cluster_by_task_id_public_text_clusters_task_id_get(
        &self,
        task_id: &str,
        params: FetchClusterByTaskIdPublicTextClustersTaskIdGetParams,
    ) -> crate::ApiRequest<'a, ClusteringStatusResponse> {
        self.client
            .op_data(
                http::Method::GET,
                format!("/ai/clusters/{}", crate::transport::pct(task_id)),
            )
            .query(&params)
    }

    /// Delete a cluster
    ///
    /// `DELETE /ai/clusters/{task_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_cluster_by_task_id_public_text_clusters_task_id_delete(
        &self,
        task_id: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!("/ai/clusters/{}", crate::transport::pct(task_id)),
        )
    }

    /// Fetch a cluster visualization
    ///
    /// `GET /ai/clusters/{task_id}/graph`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn fetch_cluster_image_by_task_id_public_text_clusters_task_id_image_get(
        &self,
        task_id: &str,
        params: FetchClusterImageByTaskIdPublicTextClustersTaskIdImageGetParams,
    ) -> crate::ApiRequest<'a, ()> {
        self.client
            .op_empty(
                http::Method::GET,
                format!("/ai/clusters/{}/graph", crate::transport::pct(task_id)),
            )
            .query(&params)
    }
}

/// Generated from the OpenAPI schema for `ClusterNode`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ClusterNode {
    /// The corresponding source file of your embedded storage bucket that the node is from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    /// The text of the node.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Generated from the OpenAPI schema for `ClusteringRequestInfo`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ClusteringRequestInfo {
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
    pub min_cluster_size: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_subcluster_size: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<TaskStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_id: Option<String>,
}

/// Generated from the OpenAPI schema for `ClusteringStatusResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ClusteringStatusResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bucket: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clusters: Option<Vec<RecursiveCluster>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<TaskStatus>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FetchClusterByTaskIdPublicTextClustersTaskIdGetParams {
    /// The number of nodes in the cluster to return in the response. Nodes will be sorted by their centrality within the cluster.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_n_nodes: Option<i64>,
    /// Whether or not to include subclusters and their nodes in the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_subclusters: Option<bool>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FetchClusterImageByTaskIdPublicTextClustersTaskIdImageGetParams {
    /// Filter results by cluster id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cluster_id: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListAllRequestedClustersPublicTextClustersGetParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListAllRequestedClustersPublicTextClustersGetParamsPage>,
}

/// Generated from the OpenAPI schema for `ListAllRequestedClustersPublicTextClustersGetParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListAllRequestedClustersPublicTextClustersGetParamsPage {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `PublicTextClusteringRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PublicTextClusteringRequest {
    /// The embedded storage bucket to compute the clusters from. The bucket must already be embedded (`https://developers.telnyx.com/api-reference/embeddings/embed-documents`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bucket: Option<String>,
    /// Array of files to filter which are included.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<String>>,
    /// Smallest number of related text chunks to qualify as a cluster. Top-level clusters should be thought of as identifying broad themes in your data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_cluster_size: Option<i64>,
    /// Smallest number of related text chunks to qualify as a sub-cluster. Sub-clusters should be thought of as identifying more specific topics within a broader theme.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_subcluster_size: Option<i64>,
    /// Prefix to filter whcih files in the buckets are included.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
}

/// Generated from the OpenAPI schema for `RecursiveCluster`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RecursiveCluster {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cluster_header: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cluster_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cluster_summary: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nodes: Option<Vec<ClusterNode>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subclusters: Option<Vec<RecursiveCluster>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_number_of_nodes: Option<i64>,
}

crate::open_enum! {
    /// Values of `TaskStatus` (open enum).
    pub enum TaskStatus {
        /// `pending`.
        Pending => "pending",
        /// `starting`.
        Starting => "starting",
        /// `running`.
        Running => "running",
        /// `completed`.
        Completed => "completed",
        /// `failed`.
        Failed => "failed",
    }
}

/// Generated from the OpenAPI schema for `TextClusteringResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TextClusteringResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_id: Option<String>,
}
