//! `Phone Numbers` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Phone Numbers` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct PhoneNumbersApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> PhoneNumbersApi<'a> {
    /// List phone numbers attached to a DIR
    ///
    /// `GET /dir/{dir_id}/phone_numbers`
    pub fn list_dir_phone_numbers_simplified(
        &self,
        dir_id: &str,
        params: ListDirPhoneNumbersSimplifiedParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<DirPhoneNumber>> {
        self.client
            .op_body(
                http::Method::GET,
                format!("/dir/{}/phone_numbers", crate::transport::pct(dir_id)),
            )
            .query(&params)
    }

    /// Add phone numbers to a DIR
    ///
    /// `POST /dir/{dir_id}/phone_numbers`
    pub fn add_dir_phone_numbers_simplified(
        &self,
        dir_id: &str,
        body: BulkAddPhoneNumbersRequest,
    ) -> crate::ApiRequest<'a, crate::ListResponse<DirPhoneNumber>> {
        self.client
            .op_body(
                http::Method::POST,
                format!("/dir/{}/phone_numbers", crate::transport::pct(dir_id)),
            )
            .json(&body)
    }

    /// Remove phone numbers from a DIR
    ///
    /// `DELETE /dir/{dir_id}/phone_numbers`
    pub fn delete_dir_phone_numbers_simplified(
        &self,
        dir_id: &str,
        body: BulkDeletePhoneNumbersRequest,
    ) -> crate::ApiRequest<'a, crate::ListResponse<String>> {
        self.client
            .op_body(
                http::Method::DELETE,
                format!("/dir/{}/phone_numbers", crate::transport::pct(dir_id)),
            )
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `BulkAddPhoneNumbersRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BulkAddPhoneNumbersRequest {
    /// Supporting documents covering this batch. At least one entry with `document_type: letter_of_authorization` is required - the LOA authorises Telnyx to register these numbers under the DIR. Each `document_id` must come from the Telnyx Documents API. Additional document types (e.g. business registratio…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents: Option<Vec<Document>>,
    /// 1–15 phone numbers in E.164 format. 10-digit US numbers are auto-prefixed with `1`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<String>>,
}

/// Generated from the OpenAPI schema for `BulkDeletePhoneNumbersRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BulkDeletePhoneNumbersRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<String>>,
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
pub struct ListDirPhoneNumbersSimplifiedParams {
    /// 1-based page number. Out-of-range values return an empty page with correct meta.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Items per page. Maximum 250; values above are clamped to 250.
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Filter by phone-number status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<PhoneNumberStatus>,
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
