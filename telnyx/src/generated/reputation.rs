//! `Reputation` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Reputation` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct ReputationApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> ReputationApi<'a> {
    /// Get phone-number reputation settings for an enterprise
    ///
    /// `GET /enterprises/{enterprise_id}/reputation`
    pub fn get_reputation_settings(
        &self,
        enterprise_id: &str,
    ) -> crate::ApiRequest<'a, EnterpriseReputationPublic> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/enterprises/{}/reputation",
                crate::transport::pct(enterprise_id)
            ),
        )
    }

    /// Enable phone-number reputation for an enterprise
    ///
    /// `POST /enterprises/{enterprise_id}/reputation`
    pub fn enable_reputation_settings(
        &self,
        enterprise_id: &str,
        body: EnterpriseReputationCreate,
    ) -> crate::ApiRequest<'a, EnterpriseReputationPublic> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/enterprises/{}/reputation",
                    crate::transport::pct(enterprise_id)
                ),
            )
            .json(&body)
    }

    /// Disable phone-number reputation for an enterprise
    ///
    /// `DELETE /enterprises/{enterprise_id}/reputation`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn disable_reputation_settings(&self, enterprise_id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/enterprises/{}/reputation",
                crate::transport::pct(enterprise_id)
            ),
        )
    }

    /// Change the reputation refresh frequency
    ///
    /// `PATCH /enterprises/{enterprise_id}/reputation/frequency`
    pub fn update_reputation_frequency(
        &self,
        enterprise_id: &str,
        body: EnterpriseReputationUpdateFrequency,
    ) -> crate::ApiRequest<'a, EnterpriseReputationPublic> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!(
                    "/enterprises/{}/reputation/frequency",
                    crate::transport::pct(enterprise_id)
                ),
            )
            .json(&body)
    }

    /// Render a phone-number reputation Letter of Authorization
    ///
    /// `POST /enterprises/{enterprise_id}/reputation/loa`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn generate_reputation_loa(
        &self,
        enterprise_id: &str,
        body: EnterpriseReputationLoaRender,
    ) -> crate::ApiRequest<'a, ()> {
        self.client
            .op_empty(
                http::Method::POST,
                format!(
                    "/enterprises/{}/reputation/loa",
                    crate::transport::pct(enterprise_id)
                ),
            )
            .json(&body)
    }

    /// Replace the reputation Letter of Authorization document
    ///
    /// `PATCH /enterprises/{enterprise_id}/reputation/loa`
    pub fn replace_reputation_loa(
        &self,
        enterprise_id: &str,
        body: EnterpriseReputationLoaUpdate,
    ) -> crate::ApiRequest<'a, EnterpriseReputationPublic> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!(
                    "/enterprises/{}/reputation/loa",
                    crate::transport::pct(enterprise_id)
                ),
            )
            .json(&body)
    }

    /// List reputation-monitored phone numbers for an enterprise
    ///
    /// `GET /enterprises/{enterprise_id}/reputation/numbers`
    pub fn list_reputation_numbers(
        &self,
        enterprise_id: &str,
        params: ListReputationNumbersParams,
    ) -> crate::ApiRequest<'a, ReputationPhoneNumberListWithReputation> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/enterprises/{}/reputation/numbers",
                    crate::transport::pct(enterprise_id)
                ),
            )
            .query(&params)
    }

    /// Register phone numbers for reputation monitoring
    ///
    /// `POST /enterprises/{enterprise_id}/reputation/numbers`
    pub fn associate_reputation_numbers(
        &self,
        enterprise_id: &str,
        body: ReputationPhoneNumberCreate,
    ) -> crate::ApiRequest<'a, crate::ListResponse<ReputationPhoneNumber>> {
        self.client
            .op_body(
                http::Method::POST,
                format!(
                    "/enterprises/{}/reputation/numbers",
                    crate::transport::pct(enterprise_id)
                ),
            )
            .json(&body)
    }

    /// Force a reputation refresh
    ///
    /// `POST /enterprises/{enterprise_id}/reputation/numbers/refresh`
    pub fn refresh_reputation_numbers(
        &self,
        enterprise_id: &str,
        body: RefreshReputationRequest,
    ) -> crate::ApiRequest<'a, RefreshReputationNumbersResponseData> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/enterprises/{}/reputation/numbers/refresh",
                    crate::transport::pct(enterprise_id)
                ),
            )
            .json(&body)
    }

    /// Get a single reputation-monitored phone number
    ///
    /// `GET /enterprises/{enterprise_id}/reputation/numbers/{phone_number}`
    pub fn get_phone_number_reputation(
        &self,
        enterprise_id: &str,
        phone_number: &str,
        params: GetPhoneNumberReputationParams,
    ) -> crate::ApiRequest<'a, ReputationPhoneNumber> {
        self.client
            .op_data(
                http::Method::GET,
                format!(
                    "/enterprises/{}/reputation/numbers/{}",
                    crate::transport::pct(enterprise_id),
                    crate::transport::pct(phone_number)
                ),
            )
            .query(&params)
    }

    /// Remove a phone number from reputation monitoring
    ///
    /// `DELETE /enterprises/{enterprise_id}/reputation/numbers/{phone_number}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn disassociate_reputation_number(
        &self,
        enterprise_id: &str,
        phone_number: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/enterprises/{}/reputation/numbers/{}",
                crate::transport::pct(enterprise_id),
                crate::transport::pct(phone_number)
            ),
        )
    }

    /// List reputation remediation requests for an enterprise
    ///
    /// `GET /enterprises/{enterprise_id}/reputation/remediation`
    pub fn list_reputation_remediations(
        &self,
        enterprise_id: &str,
        params: ListReputationRemediationsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<RemediationRequestListItem>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/enterprises/{}/reputation/remediation",
                    crate::transport::pct(enterprise_id)
                ),
            )
            .query(&params)
    }

    /// Submit phone numbers for reputation remediation
    ///
    /// `POST /enterprises/{enterprise_id}/reputation/remediation`
    pub fn submit_reputation_remediation(
        &self,
        enterprise_id: &str,
        body: RemediationRequestCreate,
    ) -> crate::ApiRequest<'a, RemediationRequest> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/enterprises/{}/reputation/remediation",
                    crate::transport::pct(enterprise_id)
                ),
            )
            .json(&body)
    }

    /// Get a reputation remediation request
    ///
    /// `GET /enterprises/{enterprise_id}/reputation/remediation/{remediation_id}`
    pub fn get_reputation_remediation(
        &self,
        enterprise_id: &str,
        remediation_id: &str,
    ) -> crate::ApiRequest<'a, RemediationRequest> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/enterprises/{}/reputation/remediation/{}",
                crate::transport::pct(enterprise_id),
                crate::transport::pct(remediation_id)
            ),
        )
    }

    /// List reputation-monitored phone numbers across all enterprises
    ///
    /// `GET /reputation/numbers`
    pub fn list_reputation_numbers_simplified(
        &self,
        params: ListReputationNumbersSimplifiedParams,
    ) -> crate::ApiRequest<'a, ReputationPhoneNumberListWithReputation> {
        self.client
            .op_body(http::Method::GET, "/reputation/numbers")
            .query(&params)
    }

    /// Get a reputation-monitored number (no enterprise_id required)
    ///
    /// `GET /reputation/numbers/{phone_number}`
    pub fn get_phone_number_reputation_simplified(
        &self,
        phone_number: &str,
        params: GetPhoneNumberReputationSimplifiedParams,
    ) -> crate::ApiRequest<'a, ReputationPhoneNumber> {
        self.client
            .op_data(
                http::Method::GET,
                format!(
                    "/reputation/numbers/{}",
                    crate::transport::pct(phone_number)
                ),
            )
            .query(&params)
    }

    /// Remove a phone number from reputation monitoring (no enterprise_id required)
    ///
    /// `DELETE /reputation/numbers/{phone_number}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn disassociate_reputation_number_simplified(
        &self,
        phone_number: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/reputation/numbers/{}",
                crate::transport::pct(phone_number)
            ),
        )
    }
}

/// Third-party reseller / partner managing the enterprise's phone numbers. Omit when the enterprise works directly with Telnyx.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AgentInput {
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

/// Generated from the OpenAPI schema for `EnterpriseReputationCreate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EnterpriseReputationCreate {
    /// Refresh cadence. Defaults to `business_daily` if omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_frequency: Option<EnterpriseReputationCreateCheckFrequency>,
    /// Id of the signed Letter of Authorization document, returned by the Telnyx Documents API after upload (upload via `POST /v2/documents`; see `https://developers.telnyx.com/api/documents).`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loa_document_id: Option<String>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type EnterpriseReputationCreateCheckFrequency = serde_json::Value;

/// All fields optional. The enterprise identity, address, and authorized-representative contact are read from the enterprise record keyed by the path parameter.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EnterpriseReputationLoaRender {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<AgentInput>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<LoaSignaturePayload>,
}

/// Generated from the OpenAPI schema for `EnterpriseReputationLoaUpdate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EnterpriseReputationLoaUpdate {
    /// Id of the new signed LOA document (from the Telnyx Documents API). Changing it resets LOA approval; the new document must be approved before more numbers can be added.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loa_document_id: Option<String>,
}

/// Generated from the OpenAPI schema for `EnterpriseReputationPublic`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EnterpriseReputationPublic {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_frequency: Option<ReputationCheckFrequency>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enterprise_id: Option<String>,
    /// Id of the signed LOA document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loa_document_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loa_status: Option<ReputationLoaStatusPublic>,
    /// Populated when `status` is `rejected`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rejection_reasons: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ReputationStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `EnterpriseReputationUpdateFrequency`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EnterpriseReputationUpdateFrequency {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_frequency: Option<ReputationCheckFrequency>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetPhoneNumberReputationParams {
    /// When true, fetches fresh reputation data (incurs API cost). When false (default), returns cached data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fresh: Option<bool>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetPhoneNumberReputationSimplifiedParams {
    /// When true, fetches fresh reputation data (incurs API cost). When false (default), returns cached data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fresh: Option<bool>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListReputationNumbersParams {
    /// 1-based page number. Out-of-range values return an empty page with correct meta.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Items per page. Default 10. Maximum 250; values above are clamped to 250.
    /// Server default: 10, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Partial match on phone number. Must contain at least 5 digits.
    #[serde(
        rename = "filter[phone_number][contains]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_phone_number_contains: Option<String>,
    /// Exact phone-number match (E.164).
    #[serde(
        rename = "filter[phone_number][eq]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_phone_number_eq: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListReputationNumbersSimplifiedParams {
    /// 1-based page number. Out-of-range values return an empty page with correct meta.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Items per page. Maximum 250; values above are clamped to 250.
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Partial match on phone number. Must contain at least 5 digits.
    #[serde(
        rename = "filter[phone_number][contains]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_phone_number_contains: Option<String>,
    /// Filter by enterprise ID.
    #[serde(
        rename = "filter[enterprise_id]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_enterprise_id: Option<String>,
    /// Exact phone-number match (E.164).
    #[serde(
        rename = "filter[phone_number][eq]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_phone_number_eq: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListReputationRemediationsParams {
    /// 1-based page number. Out-of-range values return an empty page with correct meta.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Items per page. Maximum 250; values above are clamped to 250.
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Filter by customer-facing status.
    #[serde(rename = "filter[status]", skip_serializing_if = "Option::is_none")]
    pub filter_status: Option<RemediationStatus>,
    /// Only requests created on or after this timestamp (ISO 8601).
    #[serde(
        rename = "filter[created_at][gte]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_created_at_gte: Option<chrono::DateTime<chrono::Utc>>,
    /// Only requests created on or before this timestamp (ISO 8601).
    #[serde(
        rename = "filter[created_at][lte]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_created_at_lte: Option<chrono::DateTime<chrono::Utc>>,
}

/// Optional signature embedded in the rendered PDF. When omitted the PDF is returned unsigned for the customer to sign and upload.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LoaSignaturePayload {
    /// Base64-encoded signature image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_base64: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signer_name: Option<String>,
}

/// JSON:API pagination metadata returned with every paginated list response. Page numbering is 1-based. `page_size` reports the number of items actually returned in `data` for this page; the requested size is taken from the `page[size]` query parameter.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NumberReputationPaginationMeta {
    /// 1-based index of this page. Echoes the `page[number]` query parameter (default `1`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Number of items returned in this page's `data` array. Capped at 250.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Total number of pages available given the current `page_size`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_pages: Option<i64>,
    /// Total number of items across all pages (excludes soft-deleted rows).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_results: Option<i64>,
}

/// Generated from the OpenAPI schema for `RefreshReputationNumbersResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RefreshReputationNumbersResponseData {
    /// Per-number outcome of the refresh.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results: Option<Vec<RefreshReputationNumbersResponseDataResultsItem>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_failed: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_requested: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_successful: Option<i64>,
}

/// Generated from the OpenAPI schema for `RefreshReputationNumbersResponseDataResultsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RefreshReputationNumbersResponseDataResultsItem {
    /// `null` when `success` is `true`; carries an error message otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success: Option<bool>,
}

/// Generated from the OpenAPI schema for `RefreshReputationRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RefreshReputationRequest {
    /// Phone numbers to refresh reputation data for. 1–100 numbers per request, each in E.164 format. Reputation refreshes are subject to per-enterprise rate limits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<String>>,
}

/// Per-category buckets of phone numbers, populated once results are available. Empty lists are kept (not omitted) so consumers can iterate without null-checking each key.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RemediationPerNumberResults {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ineligible: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_flagged: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refused: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remediated: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requires_review: Option<Vec<String>>,
}

/// Full detail of a remediation request, returned on submit and GET by id.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RemediationRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_purpose: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_email: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Total phone numbers in this batch, including any later cancelled. May exceed the sum of the per-category result buckets, which omit cancelled numbers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers_count: Option<i64>,
    /// Numbers rejected before submission (e.g. cooldown).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers_ineligible: Option<i64>,
    /// Numbers accepted for remediation, i.e. not rejected as ineligible. Counts numbers still queued (pending) as well as processed ones.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers_submitted: Option<i64>,
    /// Per-category buckets. Populated once results are available. Null while the request is still pending.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results: Option<RemediationPerNumberResults>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<RemediationStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier1_completed_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier2_completed_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// Generated from the OpenAPI schema for `RemediationRequestCreate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RemediationRequestCreate {
    /// How the numbers are used (free text).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_purpose: Option<String>,
    /// Optional contact email for this remediation request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_email: Option<String>,
    /// Phone numbers in E.164 format. Each must belong to this enterprise. Maximum 2,000 per request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<String>>,
    /// Optional `https://` URL for status notifications.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// Slim list-endpoint shape. Omits per-number results and webhook URLs to keep responses small.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RemediationRequestListItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_purpose: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers_count: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<RemediationStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier1_completed_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier2_completed_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Customer-facing status of a remediation request.
    pub enum RemediationStatus {
        /// `pending`.
        Pending => "pending",
        /// `in_progress`.
        InProgress => "in_progress",
        /// `completed`.
        Completed => "completed",
        /// `failed`.
        Failed => "failed",
        /// `cancelled`.
        Cancelled => "cancelled",
    }
}

crate::open_enum! {
    /// How often Telnyx refreshes the stored reputation data for this enterprise's registered numbers.
    pub enum ReputationCheckFrequency {
        /// `business_daily`.
        BusinessDaily => "business_daily",
        /// `daily`.
        Daily => "daily",
        /// `weekly`.
        Weekly => "weekly",
        /// `biweekly`.
        Biweekly => "biweekly",
        /// `monthly`.
        Monthly => "monthly",
        /// `never`.
        Never => "never",
    }
}

/// Reputation snapshot for a phone number. Each metric is a 0–100 score; `spam_risk` is a coarse bucket. Field set may grow over time - read by key.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ReputationData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_score: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub engagement_score: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_refreshed_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maturity_score: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sentiment_score: Option<i64>,
    /// Category label from the reputation feed when the number is flagged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spam_category: Option<String>,
    /// Overall spam-risk classification.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spam_risk: Option<ReputationDataSpamRisk>,
}

crate::open_enum! {
    /// Overall spam-risk classification.
    pub enum ReputationDataSpamRisk {
        /// `low`.
        Low => "low",
        /// `medium`.
        Medium => "medium",
        /// `high`.
        High => "high",
    }
}

crate::open_enum! {
    /// Customer-facing Letter-of-Authorization verification state. `approved` is required (alongside reputation status) before phone numbers can be added.
    pub enum ReputationLoaStatusPublic {
        /// `pending`.
        Pending => "pending",
        /// `approved`.
        Approved => "approved",
        /// `rejected`.
        Rejected => "rejected",
    }
}

/// Generated from the OpenAPI schema for `ReputationPhoneNumber`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ReputationPhoneNumber {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enterprise_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// E.164 with leading `+`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// `null` until the first refresh has been collected for this number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reputation_data: Option<ReputationData>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `ReputationPhoneNumberCreate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ReputationPhoneNumberCreate {
    /// 1–100 phone numbers in E.164 format with a leading `+`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<String>>,
}

/// List of reputation-monitored phone numbers, each carrying its current reputation data.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ReputationPhoneNumberListWithReputation {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Vec<ReputationPhoneNumber>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<NumberReputationPaginationMeta>,
}

crate::open_enum! {
    /// Lifecycle status of the enterprise's Phone Number Reputation activation.
    pub enum ReputationStatus {
        /// `pending`.
        Pending => "pending",
        /// `approved`.
        Approved => "approved",
        /// `deleted`.
        Deleted => "deleted",
        /// `rejected`.
        Rejected => "rejected",
    }
}
