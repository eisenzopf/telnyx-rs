//! `Phone Number Batches` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Phone Number Batches` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct PhoneNumberBatchesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> PhoneNumberBatchesApi<'a> {
    /// List phone-number batches for a DIR
    ///
    /// `GET /dir/{dir_id}/phone_number_batches`
    pub fn list_dir_phone_number_batches_simplified(
        &self,
        dir_id: &str,
        params: ListDirPhoneNumberBatchesSimplifiedParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PhoneNumberBatch>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/dir/{}/phone_number_batches",
                    crate::transport::pct(dir_id)
                ),
            )
            .query(&params)
    }

    /// Get a phone-number batch
    ///
    /// `GET /dir/{dir_id}/phone_number_batches/{batch_id}`
    pub fn get_dir_phone_number_batch_simplified(
        &self,
        dir_id: &str,
        batch_id: &str,
    ) -> crate::ApiRequest<'a, PhoneNumberBatch> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/dir/{}/phone_number_batches/{}",
                crate::transport::pct(dir_id),
                crate::transport::pct(batch_id)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `DirPhoneNumber`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DirPhoneNumber {
    /// Id of the batch this number was vetted as part of.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub batch_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dir_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enterprise_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Id of the Letter of Authorization document attached to this number's batch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loa_document_id: Option<String>,
    /// E.164 with leading `+`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Populated when `status` is `unsuccessful` or `permanently_rejected`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rejection_reason: Option<RejectionReason>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<PhoneNumberStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verified_at: Option<String>,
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

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListDirPhoneNumberBatchesSimplifiedParams {
    /// 1-based page number. Out-of-range values return an empty page with correct meta.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Items per page. Maximum 250; values above are clamped to 250.
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Restrict to batches whose aggregate status equals this value.
    #[serde(rename = "filter[status]", skip_serializing_if = "Option::is_none")]
    pub filter_status: Option<PhoneNumberStatus>,
}

/// A phone-number batch groups all numbers added in a single bulk-add request. Telnyx vets the batch as a unit. The response embeds the full `phone_numbers` array so you can read per-number status without a separate call, plus a batch-level `status` summarising the unit's progress.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumberBatch {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub batch_id: Option<String>,
    /// The DIR's display name at the time the batch was read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dir_display_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dir_id: Option<String>,
    /// Documents attached to this batch (e.g. a Letter of Authorization). Empty when none were supplied at add time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents: Option<Vec<Document>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enterprise_id: Option<String>,
    /// All phone numbers in this batch, with per-number status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<DirPhoneNumber>>,
    /// Aggregate batch status. Mirrors the values used on individual phone numbers (`submitted`, `in_review`, `verified`, `unsuccessful`, `permanently_rejected`, etc.).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<PhoneNumberStatus>,
    /// When the batch was created (and implicitly submitted for vetting).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub submitted_at: Option<String>,
    /// Number of phone numbers in this batch (length of `phone_numbers`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
}

crate::open_enum! {
    /// Phone-number lifecycle status. - `submitted` / `in_review` - Telnyx is reviewing the batch this number belongs to. - `verified` - approved; the DIR's display identity will be shown on outbound calls from this number. - `unsuccessful` - Telnyx rejected this submission; the customer may re-add to retr…
    pub enum PhoneNumberStatus {
        /// `submitted`.
        Submitted => "submitted",
        /// `in_review`.
        InReview => "in_review",
        /// `verified`.
        Verified => "verified",
        /// `unsuccessful`.
        Unsuccessful => "unsuccessful",
        /// `suspended`.
        Suspended => "suspended",
        /// `expired`.
        Expired => "expired",
        /// `permanently_rejected`.
        PermanentlyRejected => "permanently_rejected",
    }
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
