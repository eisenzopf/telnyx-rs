//! `Bucket Usage` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Bucket Usage` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct BucketUsageApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> BucketUsageApi<'a> {
    /// Get API Usage
    ///
    /// `GET /storage/buckets/{bucketName}/usage/api`
    pub fn get_storage_api_usage(
        &self,
        bucket_name: &str,
        params: GetStorageApiUsageParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<BucketApiUsageResponse>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/storage/buckets/{}/usage/api",
                    crate::transport::pct(bucket_name)
                ),
            )
            .query(&params)
    }

    /// Get Bucket Usage
    ///
    /// `GET /storage/buckets/{bucketName}/usage/storage`
    pub fn get_bucket_usage(
        &self,
        bucket_name: &str,
    ) -> crate::ApiRequest<'a, crate::ListResponse<BucketUsage>> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/storage/buckets/{}/usage/storage",
                crate::transport::pct(bucket_name)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `BucketApiUsageResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BucketApiUsageResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub categories: Option<Vec<BucketOps>>,
    /// The time the usage was recorded
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<BucketOpsTotal>,
}

/// Generated from the OpenAPI schema for `BucketOps`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BucketOps {
    /// The number of bytes received
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes_received: Option<i64>,
    /// The number of bytes sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes_sent: Option<i64>,
    /// The category of the bucket operation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<BucketOpsCategory>,
    /// The number of operations
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ops: Option<i64>,
    /// The number of successful operations
    #[serde(skip_serializing_if = "Option::is_none")]
    pub successful_ops: Option<i64>,
}

crate::open_enum! {
    /// The category of the bucket operation
    pub enum BucketOpsCategory {
        /// `list_bucket`.
        ListBucket => "list_bucket",
        /// `list_buckets`.
        ListBuckets => "list_buckets",
        /// `get-bucket_location`.
        GetBucketLocation => "get-bucket_location",
        /// `create_bucket`.
        CreateBucket => "create_bucket",
        /// `stat_bucket`.
        StatBucket => "stat_bucket",
        /// `get_bucket_versioning`.
        GetBucketVersioning => "get_bucket_versioning",
        /// `set_bucket_versioning`.
        SetBucketVersioning => "set_bucket_versioning",
        /// `get_obj`.
        GetObj => "get_obj",
        /// `put_obj`.
        PutObj => "put_obj",
        /// `delete_obj`.
        DeleteObj => "delete_obj",
    }
}

/// Generated from the OpenAPI schema for `BucketOpsTotal`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BucketOpsTotal {
    /// The number of bytes received
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes_received: Option<i64>,
    /// The number of bytes sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes_sent: Option<i64>,
    /// The number of operations
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ops: Option<i64>,
    /// The number of successful operations
    #[serde(skip_serializing_if = "Option::is_none")]
    pub successful_ops: Option<i64>,
}

/// Generated from the OpenAPI schema for `BucketUsage`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BucketUsage {
    /// The number of objects in the bucket
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_objects: Option<i64>,
    /// The size of the bucket in bytes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
    /// The size of the bucket in kilobytes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_kb: Option<i64>,
    /// The time the snapshot was taken
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetStorageApiUsageParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[start_time\], filter\[end_time\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<GetStorageApiUsageParamsFilter>,
}

/// Generated from the OpenAPI schema for `GetStorageApiUsageParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetStorageApiUsageParamsFilter {
    /// The end time of the period to filter the usage (ISO microsecond format)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The start time of the period to filter the usage (ISO microsecond format)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<chrono::DateTime<chrono::Utc>>,
}
