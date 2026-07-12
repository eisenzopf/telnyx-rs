//! `Display Identity Records` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Display Identity Records` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct DisplayIdentityRecordsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> DisplayIdentityRecordsApi<'a> {
    /// List all DIRs across your enterprises
    ///
    /// `GET /dir`
    pub fn list_all_dirs(
        &self,
        params: ListAllDirsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<Dir>> {
        self.client
            .op_body(http::Method::GET, "/dir")
            .query(&params)
    }

    /// Get a DIR by id
    ///
    /// `GET /dir/{dir_id}`
    pub fn get_dir_by_id_simple(&self, dir_id: &str) -> crate::ApiRequest<'a, Dir> {
        self.client.op_data(
            http::Method::GET,
            format!("/dir/{}", crate::transport::pct(dir_id)),
        )
    }

    /// Update a DIR
    ///
    /// `PATCH /dir/{dir_id}`
    pub fn update_dir_simple(
        &self,
        dir_id: &str,
        body: DirUpdateRequest,
    ) -> crate::ApiRequest<'a, Dir> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/dir/{}", crate::transport::pct(dir_id)),
            )
            .json(&body)
    }

    /// Delete a DIR
    ///
    /// `DELETE /dir/{dir_id}`
    pub fn delete_dir_simple(&self, dir_id: &str) -> crate::ApiRequest<'a, BrandedCallingErrors> {
        self.client.op_body(
            http::Method::DELETE,
            format!("/dir/{}", crate::transport::pct(dir_id)),
        )
    }

    /// Render the Branded Calling LOA for a DIR
    ///
    /// `POST /dir/{dir_id}/loa`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn render_dir_loa(
        &self,
        dir_id: &str,
        body: BrandLoaRenderRequest,
    ) -> crate::ApiRequest<'a, ()> {
        self.client
            .op_empty(
                http::Method::POST,
                format!("/dir/{}/loa", crate::transport::pct(dir_id)),
            )
            .json(&body)
    }

    /// Submit a DIR for vetting
    ///
    /// `POST /dir/{dir_id}/submit`
    pub fn submit_dir_simple(&self, dir_id: &str) -> crate::ApiRequest<'a, Dir> {
        self.client.op_data(
            http::Method::POST,
            format!("/dir/{}/submit", crate::transport::pct(dir_id)),
        )
    }

    /// List DIRs in an enterprise
    ///
    /// `GET /enterprises/{enterprise_id}/dir`
    pub fn list_dirs_for_enterprise(
        &self,
        enterprise_id: &str,
        params: ListDirsForEnterpriseParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<Dir>> {
        self.client
            .op_body(
                http::Method::GET,
                format!("/enterprises/{}/dir", crate::transport::pct(enterprise_id)),
            )
            .query(&params)
    }

    /// Create a Display Identity Record (DIR)
    ///
    /// `POST /enterprises/{enterprise_id}/dir`
    pub fn create_dir(
        &self,
        enterprise_id: &str,
        body: DirCreateRequest,
    ) -> crate::ApiRequest<'a, Dir> {
        self.client
            .op_data(
                http::Method::POST,
                format!("/enterprises/{}/dir", crate::transport::pct(enterprise_id)),
            )
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `BrandLoaRenderRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BrandLoaRenderRequest {
    /// Optional. The third-party reseller / partner managing the enterprise's phone numbers. Omit when working directly with Telnyx; the LOA marks the Authorized Agent block as N/A.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<BrandLoaRenderRequestAgent>,
    /// Telephone numbers to authorize on the DIR, in `+E164` format (`+` followed by 10-15 digits). Max 15 per request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<String>>,
    /// Optional. When provided the rendered PDF embeds the signature image, printed name, and signed-at date. When absent the PDF is returned unsigned so the customer can sign externally and upload it via the Documents API.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<BrandLoaRenderRequestSignature>,
}

/// Optional. The third-party reseller / partner managing the enterprise's phone numbers. Omit when working directly with Telnyx; the LOA marks the Authorized Agent block as N/A.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BrandLoaRenderRequestAgent {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub administrative_area: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_email: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_phone: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_title: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dba: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_address: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legal_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_address: Option<String>,
}

/// Optional. When provided the rendered PDF embeds the signature image, printed name, and signed-at date. When absent the PDF is returned unsigned so the customer can sign externally and upload it via the Documents API.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BrandLoaRenderRequestSignature {
    /// PNG image, base64-encoded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_base64: Option<String>,
    /// Optional. When absent the rendered PDF falls back to the enterprise contact's legal name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signer_name: Option<String>,
}

/// A single entry in the canonical Telnyx error envelope. `code` is the stable Telnyx error catalog id; the human-readable explanation lives at `meta.url`. `detail` is a context-specific message; `source.pointer` (when present) names the offending field of the request.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BrandedCallingError {
    /// Stable numeric Telnyx error catalog id. See `meta.url` for the full catalog entry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Context-specific message describing what went wrong on this particular request. May embed offending values; do not rely on it for programmatic matching - branch on `code`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// Carries `url` linking to the Telnyx error catalog entry for this `code`. Useful for forwarding the user to documentation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<BrandedCallingErrorMeta>,
    /// Optional pointer at the offending field of the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<BrandedCallingErrorSource>,
    /// Short human-readable category, e.g. `Bad Request`, `Duplicate resource`, `Not Found`, `Forbidden`. Treat as advisory only - the stable identifier is `code`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Carries `url` linking to the Telnyx error catalog entry for this `code`. Useful for forwarding the user to documentation.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BrandedCallingErrorMeta {
    /// Codes of the pending vetting checks (e.g. `loa_signature_valid`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_check_codes: Option<Vec<String>>,
    /// Set on `422 vetting_checks_incomplete` responses from `/admin/dir/{id}/approve` and `/admin/phone-number-batches/approve`. Lists the still-pending vetting check ids.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_check_ids: Option<Vec<String>>,
    /// Human-readable labels of the pending vetting checks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_check_labels: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Optional pointer at the offending field of the request.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BrandedCallingErrorSource {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameter: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pointer: Option<String>,
}

/// Canonical Telnyx error envelope. Returned on every 4xx and 5xx response from this service. `errors` is non-empty; multiple entries indicate multiple distinct problems with the same request (e.g. one entry per invalid phone number on a bulk operation).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BrandedCallingErrors {
    /// List of one or more error entries. Order is not significant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<BrandedCallingError>>,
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

/// Generated from the OpenAPI schema for `DirCreateRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DirCreateRequest {
    /// Contact email of the authorizer. Telnyx may send verification or infringement-notice email here; use a monitored mailbox.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorizer_email: Option<String>,
    /// Name of the person at your enterprise who is authorizing this DIR registration. Must be a real individual (used for audit and trademark-claim contests).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorizer_name: Option<String>,
    /// 1–10 reasons your business calls customers. Validate phrasing against `POST /call_reasons/validate`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_reasons: Option<Vec<String>>,
    /// Must be `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certify_brand_is_accurate: Option<bool>,
    /// Must be `true`. Confirms ownership of any logos/trademarks shown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certify_ip_ownership: Option<bool>,
    /// Must be `true`. Confirms this DIR is not used for SHAFT content (Sex, Hate, Alcohol, Firearms, Tobacco) where prohibited.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certify_no_shaft_content: Option<bool>,
    /// Name shown to call recipients. No emoji; not whitespace-only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Supporting documents. Each `document_id` may appear at most once on a DIR.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents: Option<Vec<Document>>,
    /// Publicly accessible HTTPS URL (max 128 chars) to a 256x256 BMP logo (max 1 MB).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_url: Option<String>,
    /// Set to true if your organization places calls on behalf of other enterprises (BPO/reseller).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reselling: Option<bool>,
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

/// All fields are optional; only those supplied are updated. Same per-field rules as `DirCreateRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DirUpdateRequest {
    /// Contact email of the authorizer. Telnyx may send verification or infringement notices here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorizer_email: Option<String>,
    /// Name of the person at your enterprise authorizing this DIR. Must be a real individual.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorizer_name: Option<String>,
    /// 1–10 reasons your business calls customers. Validate phrasing against `POST /call_reasons/validate`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_reasons: Option<Vec<String>>,
    /// Certification that the DIR information is accurate. Must be `true` for the DIR to be submitted for vetting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certify_brand_is_accurate: Option<bool>,
    /// Certification of ownership of any logos/trademarks shown. Must be `true` for the DIR to be submitted for vetting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certify_ip_ownership: Option<bool>,
    /// Certification that this DIR is not used for SHAFT content (Sex, Hate, Alcohol, Firearms, Tobacco) where prohibited. Must be `true` for the DIR to be submitted for vetting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certify_no_shaft_content: Option<bool>,
    /// Name shown to call recipients. 1–35 characters, no emoji, not whitespace-only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Additional supporting documents to attach. Append-only: existing documents are never removed or replaced, and an empty or omitted list is a no-op. Each `document_id` may appear at most once on a DIR.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents: Option<Vec<Document>>,
    /// Publicly accessible HTTPS URL (max 128 chars) to a 256x256 BMP logo (max 1 MB).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_url: Option<String>,
    /// Set to true if your organization places calls on behalf of other enterprises (BPO/reseller). Updating this triggers re-vetting on next submit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reselling: Option<bool>,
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
pub struct ListAllDirsParams {
    /// 1-based page number. Out-of-range values return an empty page with correct meta.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Items per page. Maximum 250; values above are clamped to 250.
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Sort field. Allowed values: `created_at`, `updated_at`, `display_name`, `status`. Prefix with `-` for descending. Default `-created_at`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListAllDirsParamsSort>,
    /// Return only DIRs whose `expiring_at` is at or after this ISO-8601 timestamp. Pairs with the `[lte]` variant to build renewal-window dashboards.
    #[serde(
        rename = "filter[expiring_at][gte]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_expiring_at_gte: Option<chrono::DateTime<chrono::Utc>>,
    /// Return only DIRs whose `expiring_at` is at or before this ISO-8601 timestamp.
    #[serde(
        rename = "filter[expiring_at][lte]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_expiring_at_lte: Option<chrono::DateTime<chrono::Utc>>,
    /// Filter by enterprise ID.
    #[serde(
        rename = "filter[enterprise_id]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_enterprise_id: Option<String>,
    /// Filter by DIR status.
    #[serde(rename = "filter[status]", skip_serializing_if = "Option::is_none")]
    pub filter_status: Option<DirStatus>,
    /// Case-insensitive partial match on display name.
    #[serde(
        rename = "filter[display_name][contains]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_display_name_contains: Option<String>,
    /// Case-insensitive partial match on call reason.
    #[serde(
        rename = "filter[call_reason][contains]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_call_reason_contains: Option<String>,
}

crate::open_enum! {
    /// Values of `ListAllDirsParamsSort` (open enum).
    pub enum ListAllDirsParamsSort {
        /// `created_at`.
        CreatedAt => "created_at",
        /// `updated_at`.
        UpdatedAt => "updated_at",
        /// `display_name`.
        DisplayName => "display_name",
        /// `status`.
        Status => "status",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListDirsForEnterpriseParams {
    /// 1-based page number. Out-of-range values return an empty page with correct meta.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Items per page. Maximum 250; values above are clamped to 250.
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Sort field. Allowed: `created_at`, `updated_at`, `display_name`, `status`, `submitted_at`, `verified_at`, `expiring_at`. Prefix with `-` for descending. Default `-created_at`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListDirsForEnterpriseParamsSort>,
    /// Return only DIRs whose `expiring_at` is at or after this ISO-8601 timestamp.
    #[serde(
        rename = "filter[expiring_at][gte]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_expiring_at_gte: Option<chrono::DateTime<chrono::Utc>>,
    /// Return only DIRs whose `expiring_at` is at or before this ISO-8601 timestamp.
    #[serde(
        rename = "filter[expiring_at][lte]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_expiring_at_lte: Option<chrono::DateTime<chrono::Utc>>,
    /// Convenience: returns DIRs whose `expiring_at` falls within the next N days (1–365). Equivalent to setting `filter[expiring_at][gte]=<now>` + `filter[expiring_at][lte]=<now+N>`. Mutually exclusive with the explicit `[gte]`/`[lte]` filters - combining returns 400.
    #[serde(
        rename = "filter[expiring_within_days]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_expiring_within_days: Option<i64>,
    /// Filter by DIR status.
    #[serde(rename = "filter[status]", skip_serializing_if = "Option::is_none")]
    pub filter_status: Option<DirStatus>,
    /// Case-insensitive partial match on display name.
    #[serde(
        rename = "filter[display_name][contains]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_display_name_contains: Option<String>,
    /// Case-insensitive partial match on call reason.
    #[serde(
        rename = "filter[call_reason][contains]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_call_reason_contains: Option<String>,
}

crate::open_enum! {
    /// Values of `ListDirsForEnterpriseParamsSort` (open enum).
    pub enum ListDirsForEnterpriseParamsSort {
        /// `created_at`.
        CreatedAt => "created_at",
        /// `updated_at`.
        UpdatedAt => "updated_at",
        /// `display_name`.
        DisplayName => "display_name",
        /// `status`.
        Status => "status",
        /// `submitted_at`.
        SubmittedAt => "submitted_at",
        /// `verified_at`.
        VerifiedAt => "verified_at",
        /// `expiring_at`.
        ExpiringAt => "expiring_at",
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
