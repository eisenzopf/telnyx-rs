//! `Reference Data` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Reference Data` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct ReferenceDataApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> ReferenceDataApi<'a> {
    /// List standard call reasons
    ///
    /// `GET /call_reasons`
    pub fn list_call_reasons(
        &self,
        params: ListCallReasonsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<CallReasonReference>> {
        self.client
            .op_body(http::Method::GET, "/call_reasons")
            .query(&params)
    }

    /// Validate a list of call reasons
    ///
    /// `POST /call_reasons/validate`
    pub fn validate_call_reasons(
        &self,
        body: ValidateCallReasonsRequest,
    ) -> crate::ApiRequest<'a, ValidateCallReasonsResponseData> {
        self.client
            .op_data(http::Method::POST, "/call_reasons/validate")
            .json(&body)
    }

    /// List supported DIR document types
    ///
    /// `GET /dir/document_types`
    pub fn list_document_types(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<DocumentTypeReference>> {
        self.client
            .op_body(http::Method::GET, "/dir/document_types")
    }
}

/// Pre-vetted call-reason library entry.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CallReasonReference {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// Single supported document type.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DocumentTypeReference {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Stable identifier passed to `Document.document_type`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_name: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCallReasonsParams {
    /// 1-based page number. Out-of-range values return an empty page with correct meta.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Items per page. Default `100` for this endpoint (the call-reason library is small and most callers want the whole list in one call). Maximum 250; values above are clamped to 250.
    /// Server default: 100, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type ValidateCallReasonsRequest = serde_json::Value;

/// Generated from the OpenAPI schema for `ValidateCallReasonsResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ValidateCallReasonsResponseData {
    /// `true` when every supplied reason matches a pre-vetted entry in the call-reason library. When `true`, the DIR will sail through the call-reasons portion of vetting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all_pre_approved: Option<bool>,
    /// Subset of the input that does NOT match the pre-vetted library. The DIR can still be submitted with these - they will go through manual review.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub non_approved_reasons: Option<Vec<String>>,
    /// `true` when at least one supplied reason is in `non_approved_reasons`. Equivalent to `non_approved_reasons.length \> 0` and the inverse of `all_pre_approved`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requires_manual_vetting: Option<bool>,
}
