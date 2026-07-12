//! `Documents` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Documents` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct DocumentsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> DocumentsApi<'a> {
    /// List all document links
    ///
    /// `GET /document_links`
    pub fn list_document_links(
        &self,
        params: ListDocumentLinksParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<DocServiceDocumentLink>> {
        self.client
            .op_body(http::Method::GET, "/document_links")
            .query(&params)
    }

    /// List all documents
    ///
    /// `GET /documents`
    pub fn list_documents(
        &self,
        params: ListDocumentsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<DocServiceDocument>> {
        self.client
            .op_body(http::Method::GET, "/documents")
            .query(&params)
    }

    /// Upload a document
    ///
    /// `POST /documents`
    pub fn create_document(
        &self,
        body: CreateDocServiceDocumentRequest,
    ) -> crate::ApiRequest<'a, DocServiceDocument> {
        self.client
            .op_data(http::Method::POST, "/documents")
            .json(&body)
    }

    /// Retrieve a document
    ///
    /// `GET /documents/{id}`
    pub fn retrieve_document(&self, id: &str) -> crate::ApiRequest<'a, DocServiceDocument> {
        self.client.op_data(
            http::Method::GET,
            format!("/documents/{}", crate::transport::pct(id)),
        )
    }

    /// Update a document
    ///
    /// `PATCH /documents/{id}`
    pub fn update_document(
        &self,
        id: &str,
        body: DocServiceDocument,
    ) -> crate::ApiRequest<'a, DocServiceDocument> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/documents/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete a document
    ///
    /// `DELETE /documents/{id}`
    pub fn delete_document(&self, id: &str) -> crate::ApiRequest<'a, DocServiceDocument> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/documents/{}", crate::transport::pct(id)),
        )
    }

    /// Download a document
    ///
    /// `GET /documents/{id}/download`
    pub fn download_document(&self, id: &str) -> crate::ApiRequest<'a, DocumentsErrors> {
        self.client.op_body(
            http::Method::GET,
            format!("/documents/{}/download", crate::transport::pct(id)),
        )
    }

    /// Generate a temporary download link for a document
    ///
    /// `GET /documents/{id}/download_link`
    pub fn get_document_download_link(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, GetDocumentDownloadLinkResponseData> {
        self.client.op_data(
            http::Method::GET,
            format!("/documents/{}/download_link", crate::transport::pct(id)),
        )
    }
}

/// Generated from the OpenAPI schema for `CreateDocServiceDocumentRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateDocServiceDocumentRequest {
    /// A customer reference string for customer look ups.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Alternatively, instead of the URL you can provide the Base64 encoded contents of the file you are uploading.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// The filename of the document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    /// If the file is already hosted publicly, you can provide a URL and have the documents service fetch it for you.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Generated from the OpenAPI schema for `DocServiceDocument`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DocServiceDocument {
    /// The antivirus scan status of the document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub av_scan_status: Option<DocServiceDocumentAvScanStatus>,
    /// The document's content_type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Optional reference string for customer tracking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// The filename of the document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The document's SHA256 hash provided for optional verification purposes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// Indicates the document's filesize
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<DocServiceDocumentSize>,
    /// Indicates the current document reviewing status
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<DocServiceDocumentStatus>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// The antivirus scan status of the document.
    pub enum DocServiceDocumentAvScanStatus {
        /// `scanned`.
        Scanned => "scanned",
        /// `infected`.
        Infected => "infected",
        /// `pending_scan`.
        PendingScan => "pending_scan",
        /// `not_scanned`.
        NotScanned => "not_scanned",
    }
}

/// Generated from the OpenAPI schema for `DocServiceDocumentLink`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DocServiceDocumentLink {
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the associated document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_id: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The linked resource's record type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linked_record_type: Option<String>,
    /// Identifies the linked resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linked_resource_id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date-time indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Indicates the document's filesize
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DocServiceDocumentSize {
    /// The number of bytes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
    /// Identifies the unit
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

crate::open_enum! {
    /// Indicates the current document reviewing status
    pub enum DocServiceDocumentStatus {
        /// `pending`.
        Pending => "pending",
        /// `verified`.
        Verified => "verified",
        /// `denied`.
        Denied => "denied",
    }
}

/// Generated from the OpenAPI schema for `DocumentsError`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DocumentsError {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<DocumentsErrorSource>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Generated from the OpenAPI schema for `DocumentsErrorSource`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DocumentsErrorSource {
    /// Indicates which query parameter caused the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameter: Option<String>,
    /// JSON pointer (RFC6901) to the offending entity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pointer: Option<String>,
}

/// Generated from the OpenAPI schema for `DocumentsErrors`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DocumentsErrors {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<DocumentsError>>,
}

/// Generated from the OpenAPI schema for `GetDocumentDownloadLinkResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GetDocumentDownloadLinkResponseData {
    /// Pre-signed temporary URL for downloading the document
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListDocumentLinksParams {
    /// Consolidated filter parameter for document links (deepObject style). Originally: filter\[linked_record_type\], filter\[linked_resource_id\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListDocumentLinksParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListDocumentLinksParamsPage>,
}

/// Generated from the OpenAPI schema for `ListDocumentLinksParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListDocumentLinksParamsFilter {
    /// The linked_record_type of the document to filter on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linked_record_type: Option<String>,
    /// The linked_resource_id of the document to filter on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linked_resource_id: Option<String>,
}

/// Generated from the OpenAPI schema for `ListDocumentLinksParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListDocumentLinksParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListDocumentsParams {
    /// Consolidated filter parameter for documents (deepObject style). Originally: filter\[filename\]\[contains\], filter\[customer_reference\]\[eq\], filter\[customer_reference\]\[in\]\[\], filter\[created_at\]\[gt\], filter\[created_at\]\[lt\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListDocumentsParamsFilter>,
    /// Consolidated sort parameter for documents (deepObject style). Originally: sort\[\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<Vec<ListDocumentsParamsSortItem>>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListDocumentsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListDocumentsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListDocumentsParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<ListDocumentsParamsFilterCreatedAt>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<ListDocumentsParamsFilterCustomerReference>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<ListDocumentsParamsFilterFilename>,
}

/// Generated from the OpenAPI schema for `ListDocumentsParamsFilterCreatedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListDocumentsParamsFilterCreatedAt {
    /// Filter by created at greater than provided value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gt: Option<chrono::DateTime<chrono::Utc>>,
    /// Filter by created at less than provided value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lt: Option<chrono::DateTime<chrono::Utc>>,
}

/// Generated from the OpenAPI schema for `ListDocumentsParamsFilterCustomerReference`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListDocumentsParamsFilterCustomerReference {
    /// Filter documents by a customer reference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
    /// Filter documents by a list of customer references.
    #[serde(rename = "in", skip_serializing_if = "Option::is_none")]
    pub in_: Option<Vec<String>>,
}

/// Generated from the OpenAPI schema for `ListDocumentsParamsFilterFilename`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListDocumentsParamsFilterFilename {
    /// Filter by string matching part of filename.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
}

/// Generated from the OpenAPI schema for `ListDocumentsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListDocumentsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

crate::open_enum! {
    /// Values of `ListDocumentsParamsSortItem` (open enum).
    pub enum ListDocumentsParamsSortItem {
        /// `filename`.
        Filename => "filename",
        /// `created_at`.
        CreatedAt => "created_at",
        /// `updated_at`.
        UpdatedAt => "updated_at",
    }
}
