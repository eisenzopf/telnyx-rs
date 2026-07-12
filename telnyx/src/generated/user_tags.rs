//! `User Tags` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `User Tags` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct UserTagsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> UserTagsApi<'a> {
    /// List User Tags
    ///
    /// `GET /user_tags`
    pub fn get_user_tags(
        &self,
        params: GetUserTagsParams,
    ) -> crate::ApiRequest<'a, GetUserTagsResponseData> {
        self.client
            .op_data(http::Method::GET, "/user_tags")
            .query(&params)
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetUserTagsParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[starts_with\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<GetUserTagsParamsFilter>,
}

/// Generated from the OpenAPI schema for `GetUserTagsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetUserTagsParamsFilter {
    /// Filter tags by prefix
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starts_with: Option<String>,
}

/// Generated from the OpenAPI schema for `GetUserTagsResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GetUserTagsResponseData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_tags: Option<UserTagList>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_profile_tags: Option<UserTagList>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type UserTagList = serde_json::Value;
