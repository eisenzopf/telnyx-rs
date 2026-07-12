//! `Billing Groups` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Billing Groups` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct BillingGroupsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> BillingGroupsApi<'a> {
    /// List all billing groups
    ///
    /// `GET /billing_groups`
    pub fn list_billing_groups(
        &self,
        params: ListBillingGroupsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<BillingGroup>> {
        self.client
            .op_body(http::Method::GET, "/billing_groups")
            .query(&params)
    }

    /// Create a billing group
    ///
    /// `POST /billing_groups`
    pub fn create_billing_group(
        &self,
        body: NewBillingGroup,
    ) -> crate::ApiRequest<'a, BillingGroup> {
        self.client
            .op_data(http::Method::POST, "/billing_groups")
            .json(&body)
    }

    /// Get a billing group
    ///
    /// `GET /billing_groups/{id}`
    pub fn get_billing_group(&self, id: &str) -> crate::ApiRequest<'a, BillingGroup> {
        self.client.op_data(
            http::Method::GET,
            format!("/billing_groups/{}", crate::transport::pct(id)),
        )
    }

    /// Update a billing group
    ///
    /// `PATCH /billing_groups/{id}`
    pub fn update_billing_group(
        &self,
        id: &str,
        body: UpdateBillingGroup,
    ) -> crate::ApiRequest<'a, BillingGroup> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/billing_groups/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete a billing group
    ///
    /// `DELETE /billing_groups/{id}`
    pub fn delete_billing_group(&self, id: &str) -> crate::ApiRequest<'a, BillingGroup> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/billing_groups/{}", crate::transport::pct(id)),
        )
    }
}

/// Generated from the OpenAPI schema for `BillingGroup`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BillingGroup {
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was removed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deleted_at: Option<String>,
    /// Identifies the type of resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// A user-specified name for the billing group
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Identifies the organization that owns the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<BillingGroupRecordType>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Identifies the type of the resource.
    pub enum BillingGroupRecordType {
        /// `billing_group`.
        BillingGroup => "billing_group",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListBillingGroupsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListBillingGroupsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListBillingGroupsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListBillingGroupsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `NewBillingGroup`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NewBillingGroup {
    /// A name for the billing group
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Generated from the OpenAPI schema for `UpdateBillingGroup`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateBillingGroup {
    /// A name for the billing group
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
