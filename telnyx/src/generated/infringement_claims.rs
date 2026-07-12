//! `Infringement Claims` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Infringement Claims` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct InfringementClaimsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> InfringementClaimsApi<'a> {
    /// List infringement claims for a DIR
    ///
    /// `GET /dir/{dir_id}/infringement_claims`
    pub fn list_infringement_claims_for_dir(
        &self,
        dir_id: &str,
        params: ListInfringementClaimsForDirParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<InfringementClaim>> {
        self.client
            .op_body(
                http::Method::GET,
                format!("/dir/{}/infringement_claims", crate::transport::pct(dir_id)),
            )
            .query(&params)
    }

    /// Update a DIR to resolve an infringement concern
    ///
    /// `PUT /dir/{dir_id}/infringement_update`
    pub fn update_dir_infringement(
        &self,
        dir_id: &str,
        body: DirInfringementUpdateRequest,
    ) -> crate::ApiRequest<'a, Dir> {
        self.client
            .op_data(
                http::Method::PUT,
                format!("/dir/{}/infringement_update", crate::transport::pct(dir_id)),
            )
            .json(&body)
    }

    /// Get an infringement claim
    ///
    /// `GET /infringement_claims/{claim_id}`
    pub fn get_infringement_claim(
        &self,
        claim_id: &str,
    ) -> crate::ApiRequest<'a, InfringementClaim> {
        self.client.op_data(
            http::Method::GET,
            format!("/infringement_claims/{}", crate::transport::pct(claim_id)),
        )
    }

    /// Contest an infringement claim
    ///
    /// `POST /infringement_claims/{claim_id}/contest`
    pub fn contest_infringement_claim(
        &self,
        claim_id: &str,
        body: InfringementClaimContest,
    ) -> crate::ApiRequest<'a, InfringementClaim> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/infringement_claims/{}/contest",
                    crate::transport::pct(claim_id)
                ),
            )
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `CallReason`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CallReason {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// One round of customer contest evidence on an infringement claim. The aggregated documents across rounds live on the parent claim's `contest_documents`; this submission record carries only the per-round notes and document count.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ContestSubmission {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_count: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub submitted_at: Option<String>,
}

/// Generated from the OpenAPI schema for `Dir`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Dir {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorizer_email: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorizer_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_reasons: Option<Vec<CallReason>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certify_brand_is_accurate: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certify_ip_ownership: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certify_no_shaft_content: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents: Option<Vec<Document>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enterprise_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiring_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rejected_at: Option<String>,
    /// Populated when `status` is `rejected`; cleared on `/submit` or successful approval.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rejection_reasons: Option<Vec<RejectionReason>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reselling: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<DirStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub submitted_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verified_at: Option<String>,
}

/// Generated from the OpenAPI schema for `DirInfringementUpdateRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DirInfringementUpdateRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_reasons: Option<Vec<String>>,
    /// Must be `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certify_brand_is_accurate: Option<bool>,
    /// Must be `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certify_ip_ownership: Option<bool>,
    /// Must be `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certify_no_infringement: Option<bool>,
    /// Must be `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certify_no_shaft_content: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Append-only supporting documents to attach while resolving the claim (e.g. authorization or licensing proof).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents: Option<Vec<Document>>,
    /// Explanation of how the infringement concern was addressed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub infringement_resolution_notes: Option<String>,
    /// Publicly accessible HTTPS URL (max 128 chars) to a 256x256 BMP logo (max 1 MB).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_url: Option<String>,
}

crate::open_enum! {
    /// DIR lifecycle status. - `draft` - newly created; editable; not yet submitted. - `submitted` / `in_review` - Telnyx is reviewing. - `verified` - approved; phone numbers may be attached. - `rejected` - Telnyx rejected this submission; `rejection_reasons` is populated; customer can edit and resubmit. -…
    pub enum DirStatus {
        /// `draft`.
        Draft => "draft",
        /// `submitted`.
        Submitted => "submitted",
        /// `in_review`.
        InReview => "in_review",
        /// `verified`.
        Verified => "verified",
        /// `rejected`.
        Rejected => "rejected",
        /// `unsuccessful`.
        Unsuccessful => "unsuccessful",
        /// `suspended`.
        Suspended => "suspended",
        /// `expired`.
        Expired => "expired",
        /// `infringement_claimed`.
        InfringementClaimed => "infringement_claimed",
        /// `permanently_rejected`.
        PermanentlyRejected => "permanently_rejected",
    }
}

/// Generated from the OpenAPI schema for `Document`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Document {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Id returned by the Telnyx Documents API after you upload the file (upload via `POST /v2/documents`; see `https://developers.telnyx.com/api/documents).`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_id: Option<String>,
    /// Type of supporting document. Pick the closest match to what the file actually contains; `other` triggers manual vetting and may slow approval. The matching short_name reference list is at `GET /v2/dir/document_types`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_type: Option<DocumentDocumentType>,
}

crate::open_enum! {
    /// Type of supporting document. Pick the closest match to what the file actually contains; `other` triggers manual vetting and may slow approval. The matching short_name reference list is at `GET /v2/dir/document_types`.
    pub enum DocumentDocumentType {
        /// `letter_of_authorization`.
        LetterOfAuthorization => "letter_of_authorization",
        /// `business_registration`.
        BusinessRegistration => "business_registration",
        /// `articles_of_incorporation`.
        ArticlesOfIncorporation => "articles_of_incorporation",
        /// `tax_document`.
        TaxDocument => "tax_document",
        /// `ein_letter`.
        EinLetter => "ein_letter",
        /// `trademark_registration`.
        TrademarkRegistration => "trademark_registration",
        /// `website_ownership`.
        WebsiteOwnership => "website_ownership",
        /// `business_license`.
        BusinessLicense => "business_license",
        /// `professional_license`.
        ProfessionalLicense => "professional_license",
        /// `government_id`.
        GovernmentId => "government_id",
        /// `utility_bill`.
        UtilityBill => "utility_bill",
        /// `bank_statement`.
        BankStatement => "bank_statement",
        /// `other`.
        Other => "other",
    }
}

/// Generated from the OpenAPI schema for `InfringementClaim`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InfringementClaim {
    /// When the claim was filed (set by the claimant's representative at file time).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claim_date: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claim_description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claim_type: Option<InfringementClaimType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claimant_contact: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claimant_name: Option<String>,
    /// Aggregated across all customer contest submissions on this claim.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contest_documents: Option<Vec<Document>>,
    /// Per-round submission audit trail. Each entry records one `POST /infringement_claims/{id}/contest` call (notes, timestamp, document count). Aggregated documents live on `contest_documents`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contest_history: Option<Vec<ContestSubmission>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dir: Option<InfringementClaimDirRef>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dir_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enterprise_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Set only when `status` is `resolved`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<InfringementClaimResolution>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution_date: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution_notes: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<InfringementClaimStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `InfringementClaimContest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InfringementClaimContest {
    /// Customer's response to the claim. 10–2000 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contest_notes: Option<String>,
    /// Up to 20 supporting documents per submission. `document_id` must be unique within this submission. Documents are aggregated into the claim's `contest_documents` across all submissions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents: Option<Vec<Document>>,
}

/// Snapshot of the DIR the claim is filed against, embedded for convenience.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InfringementClaimDirRef {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enterprise_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<DirStatus>,
}

crate::open_enum! {
    /// Set only when `status` is `resolved`.
    pub enum InfringementClaimResolution {
        /// `upheld`.
        Upheld => "upheld",
        /// `rejected`.
        Rejected => "rejected",
        /// `modified`.
        Modified => "modified",
    }
}

crate::open_enum! {
    /// Lifecycle status. `pending` - newly filed; the DIR is auto-suspended. `contested` - you have submitted contest evidence; awaiting Telnyx review. `resolved` - final.
    pub enum InfringementClaimStatus {
        /// `pending`.
        Pending => "pending",
        /// `contested`.
        Contested => "contested",
        /// `resolved`.
        Resolved => "resolved",
    }
}

crate::open_enum! {
    /// Category of infringement being claimed.
    pub enum InfringementClaimType {
        /// `trademark`.
        Trademark => "trademark",
        /// `copyright`.
        Copyright => "copyright",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListInfringementClaimsForDirParams {
    /// 1-based page number. Out-of-range values return an empty page with correct meta.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Items per page. Maximum 250; values above are clamped to 250.
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

/// Generated from the OpenAPI schema for `RejectionReason`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RejectionReason {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// Customer-visible free-text comment from the Telnyx vetting team. Only the first entry of `rejection_reasons` carries this; the rest are `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}
