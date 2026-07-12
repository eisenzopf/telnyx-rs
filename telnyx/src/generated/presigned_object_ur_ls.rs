//! `Presigned Object URLs` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Presigned Object URLs` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct PresignedObjectUrLsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> PresignedObjectUrLsApi<'a> {
    /// Create Presigned Object URL
    ///
    /// `POST /storage/buckets/{bucketName}/{objectName}/presigned_url`
    pub fn create_presigned_object_url(
        &self,
        bucket_name: &str,
        object_name: &str,
        body: PresignedObjectUrlParams,
    ) -> crate::ApiRequest<'a, PresignedObjectUrl> {
        self.client
            .op_body(
                http::Method::POST,
                format!(
                    "/storage/buckets/{}/{}/presigned_url",
                    crate::transport::pct(bucket_name),
                    crate::transport::pct(object_name)
                ),
            )
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `PresignedObjectUrl`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PresignedObjectUrl {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<PresignedObjectUrlContent>,
}

/// Generated from the OpenAPI schema for `PresignedObjectUrlContent`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PresignedObjectUrlContent {
    /// The expiration time of the token
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    /// The presigned URL for the object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presigned_url: Option<String>,
    /// The token for the object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

/// Generated from the OpenAPI schema for `PresignedObjectUrlParams`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PresignedObjectUrlParams {
    /// The time to live of the token in seconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttl: Option<i64>,
}
