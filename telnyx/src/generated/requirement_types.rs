//! `Requirement Types` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Requirement Types` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct RequirementTypesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> RequirementTypesApi<'a> {
    /// List all requirement types
    ///
    /// `GET /requirement_types`
    pub fn list_requirement_types(
        &self,
        params: ListRequirementTypesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<DocReqsRequirementType>> {
        self.client
            .op_body(http::Method::GET, "/requirement_types")
            .query(&params)
    }

    /// Retrieve a requirement types
    ///
    /// `GET /requirement_types/{id}`
    pub fn retrieve_requirement_type(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, DocReqsRequirementType> {
        self.client.op_data(
            http::Method::GET,
            format!("/requirement_types/{}", crate::transport::pct(id)),
        )
    }
}

/// Generated from the OpenAPI schema for `DocReqsRequirementType`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DocReqsRequirementType {
    /// Specifies objective criteria for acceptance
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acceptance_criteria: Option<DocReqsRequirementTypeAcceptanceCriteria>,
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Describes the requirement type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Provides one or more examples of acceptable documents
    #[serde(skip_serializing_if = "Option::is_none")]
    pub example: Option<String>,
    /// Identifies the associated document
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// A short descriptive name for this requirement_type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Identifies the type of the resource
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Defines the type of this requirement type
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<DocReqsRequirementTypeType>,
    /// ISO 8601 formatted date-time indicating when the resource was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Specifies objective criteria for acceptance
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DocReqsRequirementTypeAcceptanceCriteria {
    /// Specifies the allowed characters as a string
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acceptable_characters: Option<String>,
    /// Specifies the list of strictly possible values for the requirement. Ignored when empty
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acceptable_values: Option<Vec<String>>,
    /// Specifies geography-based acceptance criteria
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locality_limit: Option<String>,
    /// Maximum length allowed for the value
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_length: Option<i64>,
    /// Minimum length allowed for the value
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_length: Option<i64>,
    /// Specifies time-based acceptance criteria
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_limit: Option<String>,
}

crate::open_enum! {
    /// Defines the type of this requirement type
    pub enum DocReqsRequirementTypeType {
        /// `document`.
        Document => "document",
        /// `address`.
        Address => "address",
        /// `textual`.
        Textual => "textual",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRequirementTypesParams {
    /// Consolidated filter parameter for requirement types (deepObject style). Originally: filter\[name\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListRequirementTypesParamsFilter>,
    /// Consolidated sort parameter for requirement types (deepObject style). Originally: sort\[\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<Vec<ListRequirementTypesParamsSortItem>>,
}

/// Generated from the OpenAPI schema for `ListRequirementTypesParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRequirementTypesParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<ListRequirementTypesParamsFilterName>,
}

/// Generated from the OpenAPI schema for `ListRequirementTypesParamsFilterName`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRequirementTypesParamsFilterName {
    /// Filters requirement types to those whose name contains a certain string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
}

crate::open_enum! {
    /// Values of `ListRequirementTypesParamsSortItem` (open enum).
    pub enum ListRequirementTypesParamsSortItem {
        /// `name`.
        Name => "name",
        /// `created_at`.
        CreatedAt => "created_at",
        /// `updated_at`.
        UpdatedAt => "updated_at",
    }
}
