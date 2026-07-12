//! `kv keys` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `kv keys` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct KvKeysApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> KvKeysApi<'a> {
    /// List keys
    ///
    /// `GET /storage/kvs/{id}/keys`
    pub fn list_kv_keys(
        &self,
        id: &str,
        params: ListKvKeysParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<KvKey>> {
        self.client
            .op_body(
                http::Method::GET,
                format!("/storage/kvs/{}/keys", crate::transport::pct(id)),
            )
            .query(&params)
    }

    /// Get a key's value
    ///
    /// `GET /storage/kvs/{id}/keys/{key}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn get_kv_key(&self, id: &str, key: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::GET,
            format!(
                "/storage/kvs/{}/keys/{}",
                crate::transport::pct(id),
                crate::transport::pct(key)
            ),
        )
    }

    /// Set a key's value
    ///
    /// `PUT /storage/kvs/{id}/keys/{key}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn put_kv_key(
        &self,
        id: &str,
        key: &str,
        params: PutKvKeyParams,
    ) -> crate::ApiRequest<'a, ()> {
        self.client
            .op_empty(
                http::Method::PUT,
                format!(
                    "/storage/kvs/{}/keys/{}",
                    crate::transport::pct(id),
                    crate::transport::pct(key)
                ),
            )
            .query(&params)
    }

    /// Delete a key
    ///
    /// `DELETE /storage/kvs/{id}/keys/{key}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_kv_key(&self, id: &str, key: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/storage/kvs/{}/keys/{}",
                crate::transport::pct(id),
                crate::transport::pct(key)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `KvKey`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct KvKey {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Size of the stored value in bytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListKvKeysParams {
    /// Return only keys that start with this prefix.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// Maximum number of keys to return. Values above 1000 are treated as 1000.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Opaque pagination cursor from a previous response's `meta.cursor`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct PutKvKeyParams {
    /// Time-to-live in seconds. When set, the key expires and is deleted after this duration. Requires a namespace provisioned with TTL support; namespaces without it return a `409`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttl_secs: Option<i64>,
}
