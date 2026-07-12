//! `Requirement Groups` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Requirement Groups` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct RequirementGroupsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> RequirementGroupsApi<'a> {
    /// Update requirement group for a phone number order
    ///
    /// `POST /number_order_phone_numbers/{id}/requirement_group`
    pub fn update_number_order_phone_number_requirement_group(
        &self,
        id: &str,
        body: UpdateNumberOrderPhoneNumberRequirementGroupBody,
    ) -> crate::ApiRequest<'a, NumberOrderPhoneNumberRequirementGroupResponse> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/number_order_phone_numbers/{}/requirement_group",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }

    /// List requirement groups
    ///
    /// `GET /requirement_groups`
    pub fn get_requirement_groups(
        &self,
        params: GetRequirementGroupsParams,
    ) -> crate::ApiRequest<'a, Vec<RequirementGroup>> {
        self.client
            .op_body(http::Method::GET, "/requirement_groups")
            .query(&params)
    }

    /// Create a new requirement group
    ///
    /// `POST /requirement_groups`
    pub fn create_requirement_group(
        &self,
        body: CreateRequirementGroupBody,
    ) -> crate::ApiRequest<'a, RequirementGroup> {
        self.client
            .op_body(http::Method::POST, "/requirement_groups")
            .json(&body)
    }

    /// Get a single requirement group by ID
    ///
    /// `GET /requirement_groups/{id}`
    pub fn get_requirement_group(&self, id: &str) -> crate::ApiRequest<'a, RequirementGroup> {
        self.client.op_body(
            http::Method::GET,
            format!("/requirement_groups/{}", crate::transport::pct(id)),
        )
    }

    /// Update requirement values in requirement group
    ///
    /// `PATCH /requirement_groups/{id}`
    pub fn update_requirement_group(
        &self,
        id: &str,
        body: UpdateRequirementGroupBody,
    ) -> crate::ApiRequest<'a, RequirementGroup> {
        self.client
            .op_body(
                http::Method::PATCH,
                format!("/requirement_groups/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete a requirement group by ID
    ///
    /// `DELETE /requirement_groups/{id}`
    pub fn delete_requirement_group(&self, id: &str) -> crate::ApiRequest<'a, RequirementGroup> {
        self.client.op_body(
            http::Method::DELETE,
            format!("/requirement_groups/{}", crate::transport::pct(id)),
        )
    }

    /// Submit a Requirement Group for Approval
    ///
    /// `POST /requirement_groups/{id}/submit_for_approval`
    pub fn submit_requirement_group(&self, id: &str) -> crate::ApiRequest<'a, RequirementGroup> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/requirement_groups/{}/submit_for_approval",
                crate::transport::pct(id)
            ),
        )
    }

    /// Update requirement group for a sub number order
    ///
    /// `POST /sub_number_orders/{id}/requirement_group`
    pub fn update_sub_number_order_requirement_group(
        &self,
        id: &str,
        body: UpdateSubNumberOrderRequirementGroupBody,
    ) -> crate::ApiRequest<'a, UpdateSubNumberOrderRequirementGroupResponseData> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/sub_number_orders/{}/requirement_group",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `CreateRequirementGroupBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateRequirementGroupBody {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<CreateRequirementGroupBodyAction>,
    /// ISO alpha 2 country code
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<CreateRequirementGroupBodyPhoneNumberType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regulatory_requirements: Option<Vec<CreateRequirementGroupBodyRegulatoryRequirementsItem>>,
}

crate::open_enum! {
    /// Values of `CreateRequirementGroupBodyAction` (open enum).
    pub enum CreateRequirementGroupBodyAction {
        /// `ordering`.
        Ordering => "ordering",
        /// `porting`.
        Porting => "porting",
    }
}

crate::open_enum! {
    /// Values of `CreateRequirementGroupBodyPhoneNumberType` (open enum).
    pub enum CreateRequirementGroupBodyPhoneNumberType {
        /// `local`.
        Local => "local",
        /// `toll_free`.
        TollFree => "toll_free",
        /// `mobile`.
        Mobile => "mobile",
        /// `national`.
        National => "national",
        /// `shared_cost`.
        SharedCost => "shared_cost",
    }
}

/// Generated from the OpenAPI schema for `CreateRequirementGroupBodyRegulatoryRequirementsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateRequirementGroupBodyRegulatoryRequirementsItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_value: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement_id: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetRequirementGroupsParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[country_code\], filter\[phone_number_type\], filter\[action\], filter\[status\], filter\[customer_reference\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<GetRequirementGroupsParamsFilter>,
}

/// Generated from the OpenAPI schema for `GetRequirementGroupsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetRequirementGroupsParamsFilter {
    /// Filter requirement groups by action type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<GetRequirementGroupsParamsFilterAction>,
    /// Filter requirement groups by country code (iso alpha 2)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Filter requirement groups by customer reference
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Filter requirement groups by phone number type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<GetRequirementGroupsParamsFilterPhoneNumberType>,
    /// Filter requirement groups by status
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<GetRequirementGroupsParamsFilterStatus>,
}

crate::open_enum! {
    /// Filter requirement groups by action type
    pub enum GetRequirementGroupsParamsFilterAction {
        /// `ordering`.
        Ordering => "ordering",
        /// `porting`.
        Porting => "porting",
        /// `action`.
        Action => "action",
    }
}

crate::open_enum! {
    /// Filter requirement groups by phone number type.
    pub enum GetRequirementGroupsParamsFilterPhoneNumberType {
        /// `local`.
        Local => "local",
        /// `toll_free`.
        TollFree => "toll_free",
        /// `mobile`.
        Mobile => "mobile",
        /// `national`.
        National => "national",
        /// `shared_cost`.
        SharedCost => "shared_cost",
    }
}

crate::open_enum! {
    /// Filter requirement groups by status
    pub enum GetRequirementGroupsParamsFilterStatus {
        /// `approved`.
        Approved => "approved",
        /// `unapproved`.
        Unapproved => "unapproved",
        /// `pending-approval`.
        PendingApproval => "pending-approval",
        /// `declined`.
        Declined => "declined",
        /// `expired`.
        Expired => "expired",
    }
}

/// Generated from the OpenAPI schema for `NumberOrderPhoneNumberRequirementGroupResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NumberOrderPhoneNumberRequirementGroupResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bundle_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deadline: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_block_number: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locality: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_request_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regulatory_requirements:
        Option<Vec<NumberOrderPhoneNumberRequirementGroupResponseRegulatoryRequirementsItem>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirements_met: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirements_status: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_number_order_id: Option<String>,
}

/// Generated from the OpenAPI schema for `NumberOrderPhoneNumberRequirementGroupResponseRegulatoryRequirementsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NumberOrderPhoneNumberRequirementGroupResponseRegulatoryRequirementsItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_value: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// Generated from the OpenAPI schema for `RegulatoryRequirement`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RegulatoryRequirement {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement_id: Option<String>,
}

/// Generated from the OpenAPI schema for `RequirementGroup`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RequirementGroup {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regulatory_requirements: Option<Vec<UserRequirement>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<RequirementGroupStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Values of `RequirementGroupStatus` (open enum).
    pub enum RequirementGroupStatus {
        /// `approved`.
        Approved => "approved",
        /// `unapproved`.
        Unapproved => "unapproved",
        /// `pending-approval`.
        PendingApproval => "pending-approval",
        /// `declined`.
        Declined => "declined",
        /// `expired`.
        Expired => "expired",
    }
}

/// Generated from the OpenAPI schema for `SubNumberOrderPhoneNumber`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SubNumberOrderPhoneNumber {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bundle_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regulatory_requirements: Option<Vec<SubNumberOrderPhoneNumberRegulatoryRequirementsItem>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirements_met: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirements_status: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// Generated from the OpenAPI schema for `SubNumberOrderPhoneNumberRegulatoryRequirementsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SubNumberOrderPhoneNumberRegulatoryRequirementsItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_value: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// Generated from the OpenAPI schema for `UpdateNumberOrderPhoneNumberRequirementGroupBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateNumberOrderPhoneNumberRequirementGroupBody {
    /// The ID of the requirement group to associate
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement_group_id: Option<String>,
}

/// Generated from the OpenAPI schema for `UpdateRequirementGroupBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateRequirementGroupBody {
    /// Reference for the customer
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regulatory_requirements: Option<Vec<UpdateRequirementGroupBodyRegulatoryRequirementsItem>>,
}

/// Generated from the OpenAPI schema for `UpdateRequirementGroupBodyRegulatoryRequirementsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateRequirementGroupBodyRegulatoryRequirementsItem {
    /// New value for the regulatory requirement
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_value: Option<String>,
    /// Unique identifier for the regulatory requirement
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement_id: Option<String>,
}

/// Generated from the OpenAPI schema for `UpdateSubNumberOrderRequirementGroupBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateSubNumberOrderRequirementGroupBody {
    /// The ID of the requirement group to associate
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement_group_id: Option<String>,
}

/// Generated from the OpenAPI schema for `UpdateSubNumberOrderRequirementGroupResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateSubNumberOrderRequirementGroupResponseData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_block_sub_number_order: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_request_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<SubNumberOrderPhoneNumber>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers_count: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regulatory_requirements: Option<Vec<RegulatoryRequirement>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirements_met: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `UserRequirement`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UserRequirement {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_value: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<UserRequirementStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Values of `UserRequirementStatus` (open enum).
    pub enum UserRequirementStatus {
        /// `approved`.
        Approved => "approved",
        /// `unapproved`.
        Unapproved => "unapproved",
        /// `pending-approval`.
        PendingApproval => "pending-approval",
        /// `declined`.
        Declined => "declined",
        /// `expired`.
        Expired => "expired",
    }
}
