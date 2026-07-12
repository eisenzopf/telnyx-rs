//! `Bundles` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Bundles` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct BundlesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> BundlesApi<'a> {
    /// Retrieve Bundles
    ///
    /// `GET /bundle_pricing/billing_bundles`
    pub fn get_user_billing_bundles(
        &self,
        params: GetUserBillingBundlesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<BillingBundleSummary>> {
        self.client
            .op_body(http::Method::GET, "/bundle_pricing/billing_bundles")
            .query(&params)
    }

    /// Get Bundle By Id
    ///
    /// `GET /bundle_pricing/billing_bundles/{bundle_id}`
    pub fn get_billing_bundle_by_id(
        &self,
        bundle_id: &str,
    ) -> crate::ApiRequest<'a, BillingBundleSchema> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/bundle_pricing/billing_bundles/{}",
                crate::transport::pct(bundle_id)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `BillingBundleSchema`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BillingBundleSchema {
    /// If that bundle is active or not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bundle_limits: Option<Vec<BundleLimitSchema>>,
    /// Bundle's cost code, this is used to identify the bundle in the billing system.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_code: Option<String>,
    /// Date the bundle was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Bundle's ID, this is used to identify the bundle in the API.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Available to all customers or only to specific customers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_public: Option<bool>,
    /// Bundle's name, this is used to identify the bundle in the UI.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Slugified version of the bundle's name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}

/// Generated from the OpenAPI schema for `BillingBundleSummary`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BillingBundleSummary {
    /// Bundle's cost code, this is used to identify the bundle in the billing system.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_code: Option<String>,
    /// Date the bundle was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Bundle's currency code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Bundle's ID, this is used to identify the bundle in the API.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Available to all customers or only to specific customers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_public: Option<bool>,
    /// Monthly recurring charge price.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mrc_price: Option<f64>,
    /// Bundle's name, this is used to identify the bundle in the UI.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Slugified version of the bundle's name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub specs: Option<Vec<String>>,
}

crate::open_enum! {
    /// An enumeration.
    pub enum BundleLimitDirection {
        /// `inbound`.
        Inbound => "inbound",
        /// `outbound`.
        Outbound => "outbound",
    }
}

/// Generated from the OpenAPI schema for `BundleLimitSchema`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BundleLimitSchema {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_service: Option<String>,
    /// Use country_iso instead
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_iso: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<BundleLimitDirection>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub types: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetUserBillingBundlesParams {
    /// Consolidated filter parameter (deepObject style). Supports filtering by country_iso and resource. Examples: filter\[country_iso\]=US or filter\[resource\]=+15617819942
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<GetUserBillingBundlesParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<GetUserBillingBundlesParamsPage>,
}

/// Generated from the OpenAPI schema for `GetUserBillingBundlesParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetUserBillingBundlesParamsFilter {
    /// Filter by country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_iso: Option<Vec<String>>,
    /// Filter by resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource: Option<Vec<String>>,
}

/// Generated from the OpenAPI schema for `GetUserBillingBundlesParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetUserBillingBundlesParamsPage {
    /// The page number to load.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}
