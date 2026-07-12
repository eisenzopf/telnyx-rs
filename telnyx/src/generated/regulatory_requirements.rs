//! `Regulatory Requirements` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Regulatory Requirements` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct RegulatoryRequirementsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> RegulatoryRequirementsApi<'a> {
    /// Retrieve regulatory requirements for a list of phone numbers
    ///
    /// `GET /phone_numbers_regulatory_requirements`
    pub fn list_regulatory_requirements_phone_numbers(
        &self,
        params: ListRegulatoryRequirementsPhoneNumbersParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<RegulatoryRequirementsPhoneNumbers>> {
        self.client
            .op_body(http::Method::GET, "/phone_numbers_regulatory_requirements")
            .query(&params)
    }

    /// Retrieve regulatory requirements
    ///
    /// `GET /regulatory_requirements`
    pub fn list_regulatory_requirements(
        &self,
        params: ListRegulatoryRequirementsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<RegulatoryRequirements>> {
        self.client
            .op_body(http::Method::GET, "/regulatory_requirements")
            .query(&params)
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRegulatoryRequirementsParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[phone_number\], filter\[requirement_group_id\], filter\[country_code\], filter\[phone_number_type\], filter\[action\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListRegulatoryRequirementsParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListRegulatoryRequirementsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRegulatoryRequirementsParamsFilter {
    /// Action to check requirements for
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<ListRegulatoryRequirementsParamsFilterAction>,
    /// Country code(iso2) to check requirements for
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Phone number to check requirements for
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Phone number type to check requirements for
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<ListRegulatoryRequirementsParamsFilterPhoneNumberType>,
    /// ID of requirement group to check requirements for
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement_group_id: Option<String>,
}

crate::open_enum! {
    /// Action to check requirements for
    pub enum ListRegulatoryRequirementsParamsFilterAction {
        /// `ordering`.
        Ordering => "ordering",
        /// `porting`.
        Porting => "porting",
        /// `action`.
        Action => "action",
    }
}

crate::open_enum! {
    /// Phone number type to check requirements for
    pub enum ListRegulatoryRequirementsParamsFilterPhoneNumberType {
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

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRegulatoryRequirementsPhoneNumbersParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[phone_number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListRegulatoryRequirementsPhoneNumbersParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListRegulatoryRequirementsPhoneNumbersParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRegulatoryRequirementsPhoneNumbersParamsFilter {
    /// Record type phone number/ phone numbers
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
}

/// Generated from the OpenAPI schema for `RegulatoryRequirements`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RegulatoryRequirements {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regulatory_requirements: Option<Vec<RegulatoryRequirementsRegulatoryRequirementsItem>>,
}

/// Generated from the OpenAPI schema for `RegulatoryRequirementsPhoneNumbers`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RegulatoryRequirementsPhoneNumbers {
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
    pub region_information: Option<Vec<RegulatoryRequirementsPhoneNumbersRegionInformationItem>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regulatory_requirements:
        Option<Vec<RegulatoryRequirementsPhoneNumbersRegulatoryRequirementsItem>>,
}

/// Generated from the OpenAPI schema for `RegulatoryRequirementsPhoneNumbersRegionInformationItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RegulatoryRequirementsPhoneNumbersRegionInformationItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_type: Option<String>,
}

/// Generated from the OpenAPI schema for `RegulatoryRequirementsPhoneNumbersRegulatoryRequirementsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RegulatoryRequirementsPhoneNumbersRegulatoryRequirementsItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acceptance_criteria:
        Option<RegulatoryRequirementsPhoneNumbersRegulatoryRequirementsItemAcceptanceCriteria>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub example: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}

/// Generated from the OpenAPI schema for `RegulatoryRequirementsPhoneNumbersRegulatoryRequirementsItemAcceptanceCriteria`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RegulatoryRequirementsPhoneNumbersRegulatoryRequirementsItemAcceptanceCriteria {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_value: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locality_limit: Option<String>,
}

/// Generated from the OpenAPI schema for `RegulatoryRequirementsRegulatoryRequirementsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RegulatoryRequirementsRegulatoryRequirementsItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acceptance_criteria:
        Option<RegulatoryRequirementsRegulatoryRequirementsItemAcceptanceCriteria>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub example: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Generated from the OpenAPI schema for `RegulatoryRequirementsRegulatoryRequirementsItemAcceptanceCriteria`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RegulatoryRequirementsRegulatoryRequirementsItemAcceptanceCriteria {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acceptable_characters: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acceptable_values: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub case_sensitive: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locality_limit: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_length: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_length: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regex: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_limit: Option<String>,
}
