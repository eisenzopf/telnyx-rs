//! `Comments` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Comments` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct CommentsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> CommentsApi<'a> {
    /// List comments on a DIR
    ///
    /// `GET /dir/{dir_id}/comments`
    pub fn list_comments_simple(
        &self,
        dir_id: &str,
        params: ListCommentsSimpleParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<DirComment>> {
        self.client
            .op_body(
                http::Method::GET,
                format!("/dir/{}/comments", crate::transport::pct(dir_id)),
            )
            .query(&params)
    }

    /// Post a comment on a DIR
    ///
    /// `POST /dir/{dir_id}/comments`
    pub fn create_comment_simple(
        &self,
        dir_id: &str,
        body: DirCommentCreateRequest,
    ) -> crate::ApiRequest<'a, DirComment> {
        self.client
            .op_data(
                http::Method::POST,
                format!("/dir/{}/comments", crate::transport::pct(dir_id)),
            )
            .json(&body)
    }
}

crate::open_enum! {
    /// Comment categorisation. Customers post `customer_inquiry`. The Telnyx team posts `vetting_comment`, `rejection_reason`, `notification`, `status_update`, or `admin_response`. `internal_note` is filtered out of customer-visible responses.
    pub enum CommentType {
        /// `vetting_comment`.
        VettingComment => "vetting_comment",
        /// `rejection_reason`.
        RejectionReason => "rejection_reason",
        /// `internal_note`.
        InternalNote => "internal_note",
        /// `notification`.
        Notification => "notification",
        /// `status_update`.
        StatusUpdate => "status_update",
        /// `customer_inquiry`.
        CustomerInquiry => "customer_inquiry",
        /// `admin_response`.
        AdminResponse => "admin_response",
    }
}

/// Generated from the OpenAPI schema for `DirComment`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DirComment {
    /// Display name of the author. May be `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_name: Option<String>,
    /// Who wrote the comment. `admin` covers the Telnyx vetting team.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_role: Option<DirCommentAuthorRole>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment_type: Option<CommentType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Resource the comment is attached to. Always `dir` on this endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_type: Option<DirCommentEntityType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Always `customer` on this endpoint - internal-only comments are filtered out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<DirCommentVisibility>,
}

crate::open_enum! {
    /// Who wrote the comment. `admin` covers the Telnyx vetting team.
    pub enum DirCommentAuthorRole {
        /// `customer`.
        Customer => "customer",
        /// `admin`.
        Admin => "admin",
    }
}

/// Customer-facing comment body. The server forces `comment_type=customer_inquiry`, `visibility=customer`, and `author_role=customer`; clients cannot override these. `author_name` is dropped to prevent admin-impersonation.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DirCommentCreateRequest {
    /// Comment body. 1–5000 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// Optional parent comment id to thread this reply under.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_comment_id: Option<String>,
}

crate::open_enum! {
    /// Resource the comment is attached to. Always `dir` on this endpoint.
    pub enum DirCommentEntityType {
        /// `dir`.
        Dir => "dir",
    }
}

crate::open_enum! {
    /// Always `customer` on this endpoint - internal-only comments are filtered out.
    pub enum DirCommentVisibility {
        /// `customer`.
        Customer => "customer",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCommentsSimpleParams {
    /// 1-based page number. Out-of-range values return an empty page with correct meta.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Items per page. Maximum 250; values above are clamped to 250.
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Restrict to comments of this category. Customer-visible categories only: internal-only comments are filtered out regardless of this filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment_type: Option<CommentType>,
}
