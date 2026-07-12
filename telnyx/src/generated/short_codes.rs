//! `Short Codes` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Short Codes` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct ShortCodesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> ShortCodesApi<'a> {
    /// List short codes
    ///
    /// `GET /short_codes`
    pub fn list_short_codes(
        &self,
        params: ListShortCodesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<ShortCode>> {
        self.client
            .op_body(http::Method::GET, "/short_codes")
            .query(&params)
    }

    /// Retrieve a short code
    ///
    /// `GET /short_codes/{id}`
    pub fn retrieve_short_code(&self, id: &str) -> crate::ApiRequest<'a, ShortCode> {
        self.client.op_data(
            http::Method::GET,
            format!("/short_codes/{}", crate::transport::pct(id)),
        )
    }

    /// Update short code
    ///
    /// `PATCH /short_codes/{id}`
    pub fn update_short_code(
        &self,
        id: &str,
        body: UpdateShortCodeRequest,
    ) -> crate::ApiRequest<'a, ShortCode> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/short_codes/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListShortCodesParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[messaging_profile_id\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListShortCodesParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListShortCodesParamsPage>,
}

/// Generated from the OpenAPI schema for `ListShortCodesParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListShortCodesParamsFilter {
    /// Filter by Messaging Profile ID. Use the string `null` for phone numbers without assigned profiles. A synonym for the `/messaging_profiles/{id}/short_codes` endpoint when querying about an extant profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
}

/// Generated from the OpenAPI schema for `ListShortCodesParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListShortCodesParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `ShortCode`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ShortCode {
    /// ISO 3166-1 alpha-2 country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the type of resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Unique identifier for a messaging profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<ShortCodeRecordType>,
    /// Short digit sequence used to address messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Identifies the type of the resource.
    pub enum ShortCodeRecordType {
        /// `short_code`.
        ShortCode => "short_code",
    }
}

/// Generated from the OpenAPI schema for `UpdateShortCodeRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateShortCodeRequest {
    /// Unique identifier for a messaging profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}
