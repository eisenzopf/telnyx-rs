//! `Requirements` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Requirements` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct RequirementsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> RequirementsApi<'a> {
    /// List all requirements
    ///
    /// `GET /requirements`
    pub fn list_requirements(
        &self,
        params: ListRequirementsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<DocReqsRequirement>> {
        self.client
            .op_body(http::Method::GET, "/requirements")
            .query(&params)
    }

    /// Retrieve a document requirement
    ///
    /// `GET /requirements/{id}`
    pub fn retrieve_document_requirements(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, DocReqsRequirement> {
        self.client.op_data(
            http::Method::GET,
            format!("/requirements/{}", crate::transport::pct(id)),
        )
    }
}

/// Generated from the OpenAPI schema for `DocReqsRequirement`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DocReqsRequirement {
    /// Indicates whether this requirement applies to branded_calling, ordering, porting, or both ordering and porting
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<DocReqsRequirementAction>,
    /// The 2-character (ISO 3166-1 alpha-2) country code where this requirement applies
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// ISO 8601 formatted date-time indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the associated document
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The locality where this requirement applies
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locality: Option<String>,
    /// Indicates the phone_number_type this requirement applies to. Leave blank if this requirement applies to all number_types.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<DocReqsRequirementPhoneNumberType>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Lists the requirement types necessary to fulfill this requirement
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirements_types: Option<Vec<DocReqsRequirementType>>,
    /// ISO 8601 formatted date-time indicating when the resource was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Indicates whether this requirement applies to branded_calling, ordering, porting, or both ordering and porting
    pub enum DocReqsRequirementAction {
        /// `both`.
        Both => "both",
        /// `branded_calling`.
        BrandedCalling => "branded_calling",
        /// `ordering`.
        Ordering => "ordering",
        /// `porting`.
        Porting => "porting",
    }
}

crate::open_enum! {
    /// Indicates the phone_number_type this requirement applies to. Leave blank if this requirement applies to all number_types.
    pub enum DocReqsRequirementPhoneNumberType {
        /// `local`.
        Local => "local",
        /// `national`.
        National => "national",
        /// `toll_free`.
        TollFree => "toll_free",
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
pub struct ListRequirementsParams {
    /// Consolidated filter parameter for requirements (deepObject style). Originally: filter\[country_code\], filter\[phone_number_type\], filter\[action\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListRequirementsParamsFilter>,
    /// Consolidated sort parameter for requirements (deepObject style). Originally: sort\[\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<Vec<ListRequirementsParamsSortItem>>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListRequirementsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListRequirementsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRequirementsParamsFilter {
    /// Filters requirements to those applying to a specific action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<ListRequirementsParamsFilterAction>,
    /// Filters results to those applying to a 2-character (ISO 3166-1 alpha-2) country code
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Filters results to those applying to a specific phone_number_type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<ListRequirementsParamsFilterPhoneNumberType>,
}

crate::open_enum! {
    /// Filters requirements to those applying to a specific action.
    pub enum ListRequirementsParamsFilterAction {
        /// `branded_calling`.
        BrandedCalling => "branded_calling",
        /// `ordering`.
        Ordering => "ordering",
        /// `porting`.
        Porting => "porting",
    }
}

crate::open_enum! {
    /// Filters results to those applying to a specific phone_number_type
    pub enum ListRequirementsParamsFilterPhoneNumberType {
        /// `local`.
        Local => "local",
        /// `national`.
        National => "national",
        /// `toll_free`.
        TollFree => "toll_free",
    }
}

/// Generated from the OpenAPI schema for `ListRequirementsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListRequirementsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

crate::open_enum! {
    /// Values of `ListRequirementsParamsSortItem` (open enum).
    pub enum ListRequirementsParamsSortItem {
        /// `created_at`.
        CreatedAt => "created_at",
        /// `updated_at`.
        UpdatedAt => "updated_at",
        /// `country_code`.
        CountryCode => "country_code",
        /// `phone_number_type`.
        PhoneNumberType => "phone_number_type",
    }
}
