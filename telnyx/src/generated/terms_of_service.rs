//! `Terms of Service` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Terms of Service` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct TermsOfServiceApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> TermsOfServiceApi<'a> {
    /// List the calling user's Terms of Service agreements
    ///
    /// `GET /terms_of_service/agreements`
    pub fn list_terms_of_service_agreements(
        &self,
        params: ListTermsOfServiceAgreementsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<TosAgreement>> {
        self.client
            .op_body(http::Method::GET, "/terms_of_service/agreements")
            .query(&params)
    }

    /// Get a Terms of Service agreement by id
    ///
    /// `GET /terms_of_service/agreements/{agreement_id}`
    pub fn get_terms_of_service_agreement(
        &self,
        agreement_id: &str,
    ) -> crate::ApiRequest<'a, TosAgreement> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/terms_of_service/agreements/{}",
                crate::transport::pct(agreement_id)
            ),
        )
    }

    /// Agree to the Branded Calling Terms of Service
    ///
    /// `POST /terms_of_service/branded_calling/agree`
    pub fn agree_to_branded_calling_tos(&self) -> crate::ApiRequest<'a, TosAgreement> {
        self.client.op_data(
            http::Method::POST,
            "/terms_of_service/branded_calling/agree",
        )
    }

    /// Get Terms of Service information
    ///
    /// `GET /terms_of_service/info`
    pub fn get_terms_of_service_info(
        &self,
        params: GetTermsOfServiceInfoParams,
    ) -> crate::ApiRequest<'a, TermsOfServiceInfo> {
        self.client
            .op_body(http::Method::GET, "/terms_of_service/info")
            .query(&params)
    }

    /// Agree to the Phone Number Reputation Terms of Service
    ///
    /// `POST /terms_of_service/number_reputation/agree`
    pub fn agree_number_reputation_terms_of_service(&self) -> crate::ApiRequest<'a, TosAgreement> {
        self.client.op_data(
            http::Method::POST,
            "/terms_of_service/number_reputation/agree",
        )
    }

    /// Get the calling user's Terms of Service status
    ///
    /// `GET /terms_of_service/status`
    pub fn get_terms_of_service_status(
        &self,
        params: GetTermsOfServiceStatusParams,
    ) -> crate::ApiRequest<'a, TosStatus> {
        self.client
            .op_data(http::Method::GET, "/terms_of_service/status")
            .query(&params)
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetTermsOfServiceInfoParams {
    /// Optional product filter. Omit to return info for all products.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_type: Option<TosProductType>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetTermsOfServiceStatusParams {
    /// Which product's ToS to check. Defaults to `branded_calling`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_type: Option<TosProductType>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListTermsOfServiceAgreementsParams {
    /// Optional filter. Omit to list the user's agreements for **every** product (branded_calling and number_reputation); pass a value to return only that product's agreements.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_type: Option<TosProductType>,
    /// 1-based page number. Out-of-range values return an empty page with correct meta.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Items per page. Maximum 250; values above are clamped to 250.
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

/// Generated from the OpenAPI schema for `TermsOfServiceInfo`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TermsOfServiceInfo {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agreements: Option<Vec<TermsOfServiceInfoItem>>,
}

/// Generated from the OpenAPI schema for `TermsOfServiceInfoItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TermsOfServiceInfoItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_version: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_date: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_type: Option<TosProductType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terms_url: Option<String>,
}

/// A recorded user agreement to a product's Terms of Service. The `user_id` is intentionally NOT echoed back on this public surface - the caller already knows their own identity.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TosAgreement {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agreed_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_type: Option<TosProductType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terms_version: Option<String>,
    /// Convenience alias of `terms_version`. Both keys are present on every response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

crate::open_enum! {
    /// Telnyx product the Terms of Service apply to.
    pub enum TosProductType {
        /// `branded_calling`.
        BrandedCalling => "branded_calling",
        /// `number_reputation`.
        NumberReputation => "number_reputation",
    }
}

/// Whether the calling user has agreed to a product's current Terms of Service. The `user_id` is intentionally omitted on this public surface.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TosStatus {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agreed_at: Option<String>,
    /// Version the user previously agreed to (may be older than `current_terms_version`). `null` if the user has never agreed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agreed_version: Option<String>,
    /// `true` when the user must agree to the latest version before using the product. Equivalent to `!has_agreed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agreement_required: Option<bool>,
    /// Latest published version of the ToS for this product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_terms_version: Option<String>,
    /// `true` if the user has agreed to the latest version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_agreed: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_type: Option<TosProductType>,
}
