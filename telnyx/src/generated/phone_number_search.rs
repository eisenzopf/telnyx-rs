//! `Phone Number Search` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Phone Number Search` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct PhoneNumberSearchApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> PhoneNumberSearchApi<'a> {
    /// List available phone number blocks
    ///
    /// `GET /available_phone_number_blocks`
    pub fn list_available_phone_number_blocks(
        &self,
        params: ListAvailablePhoneNumberBlocksParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<AvailablePhoneNumberBlock>> {
        self.client
            .op_body(http::Method::GET, "/available_phone_number_blocks")
            .query(&params)
    }
}

/// Generated from the OpenAPI schema for `AvailablePhoneNumberBlock`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AvailablePhoneNumberBlock {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_information: Option<CostInformation>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<Vec<Feature>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<AvailablePhoneNumberBlockRecordType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_information: Option<Vec<RegionInformation>>,
}

crate::open_enum! {
    /// Values of `AvailablePhoneNumberBlockRecordType` (open enum).
    pub enum AvailablePhoneNumberBlockRecordType {
        /// `available_phone_number_block`.
        AvailablePhoneNumberBlock => "available_phone_number_block",
    }
}

/// Generated from the OpenAPI schema for `CostInformation`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CostInformation {
    /// The ISO 4217 code for the currency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub monthly_cost: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upfront_cost: Option<String>,
}

/// Generated from the OpenAPI schema for `Feature`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Feature {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListAvailablePhoneNumberBlocksParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[locality\], filter\[country_code\], filter\[national_destination_code\], filter\[phone_number_type\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListAvailablePhoneNumberBlocksParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListAvailablePhoneNumberBlocksParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListAvailablePhoneNumberBlocksParamsFilter {
    /// Filter phone numbers by country.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Filter phone numbers by city.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locality: Option<String>,
    /// Filter by the national destination code of the number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub national_destination_code: Option<String>,
    /// Filter phone numbers by number type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<ListAvailablePhoneNumberBlocksParamsFilterPhoneNumberType>,
}

crate::open_enum! {
    /// Filter phone numbers by number type.
    pub enum ListAvailablePhoneNumberBlocksParamsFilterPhoneNumberType {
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

/// Generated from the OpenAPI schema for `RegionInformation`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RegionInformation {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_type: Option<RegionInformationRegionType>,
}

crate::open_enum! {
    /// Values of `RegionInformationRegionType` (open enum).
    pub enum RegionInformationRegionType {
        /// `country_code`.
        CountryCode => "country_code",
        /// `rate_center`.
        RateCenter => "rate_center",
        /// `state`.
        State => "state",
        /// `location`.
        Location => "location",
    }
}
