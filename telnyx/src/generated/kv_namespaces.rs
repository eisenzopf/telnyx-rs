//! `kv namespaces` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `kv namespaces` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct KvNamespacesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> KvNamespacesApi<'a> {
    /// List KV namespaces
    ///
    /// `GET /storage/kvs`
    pub fn list_kv_namespaces(
        &self,
        params: ListKvNamespacesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<KvNamespace>> {
        self.client
            .op_body(http::Method::GET, "/storage/kvs")
            .query(&params)
    }

    /// Create a KV namespace
    ///
    /// `POST /storage/kvs`
    pub fn create_kv_namespace(
        &self,
        body: CreateKvNamespaceRequest,
    ) -> crate::ApiRequest<'a, KvNamespace> {
        self.client
            .op_data(http::Method::POST, "/storage/kvs")
            .json(&body)
    }

    /// Get a KV namespace
    ///
    /// `GET /storage/kvs/{id}`
    pub fn get_kv_namespace(&self, id: &str) -> crate::ApiRequest<'a, KvNamespace> {
        self.client.op_data(
            http::Method::GET,
            format!("/storage/kvs/{}", crate::transport::pct(id)),
        )
    }

    /// Delete a KV namespace
    ///
    /// `DELETE /storage/kvs/{id}`
    pub fn delete_kv_namespace(&self, id: &str) -> crate::ApiRequest<'a, KvNamespace> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/storage/kvs/{}", crate::transport::pct(id)),
        )
    }
}

/// Generated from the OpenAPI schema for `CreateKvNamespaceRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateKvNamespaceRequest {
    /// Namespace name. May contain lowercase letters, numbers, and hyphens only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Generated from the OpenAPI schema for `KvNamespace`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct KvNamespace {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Provisioning status. A namespace is usable once `status` is `provision_ok`. Once deletion completes, the namespace no longer appears in the API.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<KvNamespaceStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Provisioning status. A namespace is usable once `status` is `provision_ok`. Once deletion completes, the namespace no longer appears in the API.
    pub enum KvNamespaceStatus {
        /// `pending`.
        Pending => "pending",
        /// `provision_ok`.
        ProvisionOk => "provision_ok",
        /// `provision_failed`.
        ProvisionFailed => "provision_failed",
        /// `deleting`.
        Deleting => "deleting",
        /// `delete_failed`.
        DeleteFailed => "delete_failed",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListKvNamespacesParams {
    /// The page number to load.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// The size of the page. Values above 250 are treated as 250.
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}
