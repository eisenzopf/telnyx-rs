//! `Bucket SSL Certificate` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Bucket SSL Certificate` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct BucketSslCertificateApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> BucketSslCertificateApi<'a> {
    /// Get Bucket SSL Certificate
    ///
    /// `GET /storage/buckets/{bucketName}/ssl_certificate`
    pub fn get_storage_ssl_certificates(
        &self,
        bucket_name: &str,
    ) -> crate::ApiRequest<'a, SslCertificate> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/storage/buckets/{}/ssl_certificate",
                crate::transport::pct(bucket_name)
            ),
        )
    }

    /// Add SSL Certificate
    ///
    /// `PUT /storage/buckets/{bucketName}/ssl_certificate`
    pub fn add_storage_ssl_certificate(
        &self,
        bucket_name: &str,
    ) -> crate::ApiRequest<'a, SslCertificate> {
        self.client.op_data(
            http::Method::PUT,
            format!(
                "/storage/buckets/{}/ssl_certificate",
                crate::transport::pct(bucket_name)
            ),
        )
    }

    /// Remove SSL Certificate
    ///
    /// `DELETE /storage/buckets/{bucketName}/ssl_certificate`
    pub fn remove_storage_ssl_certificate(
        &self,
        bucket_name: &str,
    ) -> crate::ApiRequest<'a, SslCertificate> {
        self.client.op_data(
            http::Method::DELETE,
            format!(
                "/storage/buckets/{}/ssl_certificate",
                crate::transport::pct(bucket_name)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `SslCertificate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SslCertificate {
    /// Time when SSL certificate was uploaded
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Unique identifier for the SSL certificate
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issued_by: Option<SslCertificateIssuedBy>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issued_to: Option<SslCertificateIssuedTo>,
    /// The time the certificate is valid from
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_from: Option<String>,
    /// The time the certificate is valid to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_to: Option<String>,
}

/// Generated from the OpenAPI schema for `SslCertificateIssuedBy`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SslCertificateIssuedBy {
    /// The common name of the entity the certificate was issued by
    #[serde(skip_serializing_if = "Option::is_none")]
    pub common_name: Option<String>,
    /// The organization the certificate was issued by
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization: Option<String>,
    /// The organizational unit the certificate was issued by
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_unit: Option<String>,
}

/// Generated from the OpenAPI schema for `SslCertificateIssuedTo`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SslCertificateIssuedTo {
    /// The common name of the entity the certificate was issued to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub common_name: Option<String>,
    /// The organization the certificate was issued to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization: Option<String>,
    /// The organizational unit the certificate was issued to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_unit: Option<String>,
}
