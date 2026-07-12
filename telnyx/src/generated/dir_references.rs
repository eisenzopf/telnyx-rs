//! `DIR References` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `DIR References` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct DirReferencesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> DirReferencesApi<'a> {
    /// List a DIR's references
    ///
    /// `GET /dir/{dir_id}/references`
    pub fn list_dir_references(
        &self,
        dir_id: &str,
    ) -> crate::ApiRequest<'a, crate::ListResponse<Reference>> {
        self.client.op_body(
            http::Method::GET,
            format!("/dir/{}/references", crate::transport::pct(dir_id)),
        )
    }

    /// Submit a DIR's references
    ///
    /// `POST /dir/{dir_id}/references`
    pub fn submit_dir_references(
        &self,
        dir_id: &str,
        body: ReferenceSubmissionRequest,
    ) -> crate::ApiRequest<'a, crate::ListResponse<Reference>> {
        self.client
            .op_body(
                http::Method::POST,
                format!("/dir/{}/references", crate::transport::pct(dir_id)),
            )
            .json(&body)
    }

    /// Update a DIR reference
    ///
    /// `PATCH /dir/{dir_id}/references/{ref_type}/{slot}`
    pub fn update_dir_reference(
        &self,
        dir_id: &str,
        ref_type: &str,
        slot: &str,
        body: ReferenceUpdateRequest,
    ) -> crate::ApiRequest<'a, Reference> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!(
                    "/dir/{}/references/{}/{}",
                    crate::transport::pct(dir_id),
                    crate::transport::pct(ref_type),
                    crate::transport::pct(slot)
                ),
            )
            .json(&body)
    }
}

/// A reference (business or financial) on a DIR, in the customer-facing shape. No internal identifiers are exposed.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Reference {
    /// Reference contact email address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Full name of the reference contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
    /// Job title of the reference contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job_title: Option<String>,
    /// Organization the reference contact belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization: Option<String>,
    /// Reference phone number in E.164 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_e164: Option<String>,
    /// Always `dir_reference`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<ReferenceRecordType>,
    /// Whether this is a business reference or the financial reference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ref_type: Option<ReferenceRefType>,
    /// How the reference contact is related to the registering business.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relationship_to_registrant: Option<String>,
    /// Position within the reference type. Business references occupy slots 0 and 1; the financial reference occupies slot 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slot: Option<i64>,
    /// IANA timezone id for the reference. Calls are only placed within the reference's local 8am-9pm window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
}

/// One reference supplied at submit. The reference type is implied by the field that carries it (business_references vs financial_reference).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ReferenceInput {
    /// Reference contact email address. Required: the reference is emailed scheduling and dial-in notices.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Full name of the reference contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
    /// Job title of the reference contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job_title: Option<String>,
    /// Organization the reference contact belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization: Option<String>,
    /// Reference phone number in E.164 format, e.g. +14155550123.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_e164: Option<String>,
    /// How the reference contact is related to the registering business.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relationship_to_registrant: Option<String>,
    /// IANA timezone id for the reference (e.g. America/New_York). Required: calls are only placed within the reference's local 8am-9pm window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
}

crate::open_enum! {
    /// Always `dir_reference`.
    pub enum ReferenceRecordType {
        /// `dir_reference`.
        DirReference => "dir_reference",
    }
}

crate::open_enum! {
    /// Whether this is a business reference or the financial reference.
    pub enum ReferenceRefType {
        /// `business`.
        Business => "business",
        /// `financial`.
        Financial => "financial",
    }
}

/// Exactly two business references plus one financial reference. The DIR's authorizer email must be verified before this is accepted.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ReferenceSubmissionRequest {
    /// Exactly two business references.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_references: Option<Vec<ReferenceInput>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub financial_reference: Option<ReferenceInput>,
}

/// Partial update for a single reference; supply at least one field. Cosmetic fields are always editable. phone_e164 and timezone may only be changed while a scheduled call has not yet been dialed.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ReferenceUpdateRequest {
    /// Reference contact email address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Full name of the reference contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
    /// Job title of the reference contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job_title: Option<String>,
    /// Organization the reference contact belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization: Option<String>,
    /// Reference phone number in E.164 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_e164: Option<String>,
    /// How the reference contact is related to the registering business.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relationship_to_registrant: Option<String>,
    /// IANA timezone id for the reference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
}
