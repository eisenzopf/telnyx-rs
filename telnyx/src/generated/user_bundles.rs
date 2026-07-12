//! `User Bundles` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `User Bundles` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct UserBundlesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> UserBundlesApi<'a> {
    /// Get User Bundles
    ///
    /// `GET /bundle_pricing/user_bundles`
    pub fn get_user_bundles(
        &self,
        params: GetUserBundlesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<UserBundle>> {
        self.client
            .op_body(http::Method::GET, "/bundle_pricing/user_bundles")
            .query(&params)
    }

    /// Create User Bundles
    ///
    /// `POST /bundle_pricing/user_bundles/bulk`
    pub fn create_user_bundles_bulk(
        &self,
        body: CreateUserBundlesBulkRequest,
    ) -> crate::ApiRequest<'a, crate::ListResponse<UserBundle>> {
        self.client
            .op_body(http::Method::POST, "/bundle_pricing/user_bundles/bulk")
            .json(&body)
    }

    /// Get Unused User Bundles
    ///
    /// `GET /bundle_pricing/user_bundles/unused`
    pub fn get_unused_user_bundles(
        &self,
        params: GetUnusedUserBundlesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<UnusedUserBundlesSchema>> {
        self.client
            .op_body(http::Method::GET, "/bundle_pricing/user_bundles/unused")
            .query(&params)
    }

    /// Get User Bundle by Id
    ///
    /// `GET /bundle_pricing/user_bundles/{user_bundle_id}`
    pub fn get_user_bundle_by_id(&self, user_bundle_id: &str) -> crate::ApiRequest<'a, UserBundle> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/bundle_pricing/user_bundles/{}",
                crate::transport::pct(user_bundle_id)
            ),
        )
    }

    /// Deactivate User Bundle
    ///
    /// `DELETE /bundle_pricing/user_bundles/{user_bundle_id}`
    pub fn deactivate_user_bundle(
        &self,
        user_bundle_id: &str,
    ) -> crate::ApiRequest<'a, UserBundle> {
        self.client.op_data(
            http::Method::DELETE,
            format!(
                "/bundle_pricing/user_bundles/{}",
                crate::transport::pct(user_bundle_id)
            ),
        )
    }

    /// Get User Bundle Resources
    ///
    /// `GET /bundle_pricing/user_bundles/{user_bundle_id}/resources`
    pub fn get_user_bundle_resources(
        &self,
        user_bundle_id: &str,
    ) -> crate::ApiRequest<'a, crate::ListResponse<UserBundleResourceSchema>> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/bundle_pricing/user_bundles/{}/resources",
                crate::transport::pct(user_bundle_id)
            ),
        )
    }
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

/// Generated from the OpenAPI schema for `CreateUserBundlesBulkRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateUserBundlesBulkRequest {
    /// Idempotency key for the request. Can be any UUID, but should always be unique for each request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<CreateUserBundlesBulkRequestItemsItem>>,
}

/// Generated from the OpenAPI schema for `CreateUserBundlesBulkRequestItemsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateUserBundlesBulkRequestItemsItem {
    /// Quantity of user bundles to order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_bundle_id: Option<String>,
    /// Quantity of user bundles to order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetUnusedUserBundlesParams {
    /// Consolidated filter parameter (deepObject style). Supports filtering by country_iso and resource. Examples: filter\[country_iso\]=US or filter\[resource\]=+15617819942
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<GetUnusedUserBundlesParamsFilter>,
}

/// Generated from the OpenAPI schema for `GetUnusedUserBundlesParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetUnusedUserBundlesParamsFilter {
    /// Filter by country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_iso: Option<Vec<String>>,
    /// Filter by resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource: Option<Vec<String>>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetUserBundlesParams {
    /// Consolidated filter parameter (deepObject style). Supports filtering by country_iso and resource. Examples: filter\[country_iso\]=US or filter\[resource\]=+15617819942
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<GetUserBundlesParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<GetUserBundlesParamsPage>,
}

/// Generated from the OpenAPI schema for `GetUserBundlesParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetUserBundlesParamsFilter {
    /// Filter by country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_iso: Option<Vec<String>>,
    /// Filter by resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource: Option<Vec<String>>,
}

/// Generated from the OpenAPI schema for `GetUserBundlesParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetUserBundlesParamsPage {
    /// The page number to load.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `UnusedUserBundlesSchema`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UnusedUserBundlesSchema {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_bundle: Option<BillingBundleSummary>,
    /// List of user bundle IDs for given bundle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_bundle_ids: Option<Vec<String>>,
}

/// Generated from the OpenAPI schema for `UserBundle`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UserBundle {
    /// Status of the user bundle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_bundle: Option<BillingBundleSummary>,
    /// Date the user bundle was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// User bundle's ID, this is used to identify the user bundle in the API.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resources: Option<Vec<UserBundleResourceSchema>>,
    /// Date the user bundle was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// The customer's ID that owns this user bundle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

/// Generated from the OpenAPI schema for `UserBundleResourceSchema`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UserBundleResourceSchema {
    /// Date the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Resource's ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The resource itself (usually a phone number).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
    /// The type of the resource (usually 'number').
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_type: Option<String>,
    /// Date the resource was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}
