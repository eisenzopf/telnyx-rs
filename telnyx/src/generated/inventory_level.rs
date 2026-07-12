//! `Inventory Level` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Inventory Level` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct InventoryLevelApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> InventoryLevelApi<'a> {
    /// Create an inventory coverage request
    ///
    /// `GET /inventory_coverage`
    pub fn create_inventory_coverage(
        &self,
        params: CreateInventoryCoverageParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<InventoryCoverage>> {
        self.client
            .op_body(http::Method::GET, "/inventory_coverage")
            .query(&params)
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CreateInventoryCoverageParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[npa\], filter\[nxx\], filter\[administrative_area\], filter\[phone_number_type\], filter\[country_code\], filter\[count\], filter\[features\], filter\[groupBy\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<CreateInventoryCoverageParamsFilter>,
}

/// Generated from the OpenAPI schema for `CreateInventoryCoverageParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CreateInventoryCoverageParamsFilter {
    /// Filter by administrative area
    #[serde(skip_serializing_if = "Option::is_none")]
    pub administrative_area: Option<String>,
    /// Include count in the result
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<bool>,
    /// Filter by country. Defaults to US
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<CreateInventoryCoverageParamsFilterCountryCode>,
    /// Filter if the phone number should be used for voice, fax, mms, sms, emergency. Returns features in the response when used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<Vec<CreateInventoryCoverageParamsFilterFeaturesItem>>,
    /// Filter to group results
    #[serde(rename = "groupBy", skip_serializing_if = "Option::is_none")]
    pub group_by: Option<CreateInventoryCoverageParamsFilterGroupBy>,
    /// Filter by npa
    #[serde(skip_serializing_if = "Option::is_none")]
    pub npa: Option<i64>,
    /// Filter by nxx
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nxx: Option<i64>,
    /// Filter by phone number type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<CreateInventoryCoverageParamsFilterPhoneNumberType>,
}

crate::open_enum! {
    /// Filter by country. Defaults to US
    pub enum CreateInventoryCoverageParamsFilterCountryCode {
        /// `AT`.
        At => "AT",
        /// `AU`.
        Au => "AU",
        /// `BE`.
        Be => "BE",
        /// `BG`.
        Bg => "BG",
        /// `CA`.
        Ca => "CA",
        /// `CH`.
        Ch => "CH",
        /// `CN`.
        Cn => "CN",
        /// `CY`.
        Cy => "CY",
        /// `CZ`.
        Cz => "CZ",
        /// `DE`.
        De => "DE",
        /// `DK`.
        Dk => "DK",
        /// `EE`.
        Ee => "EE",
        /// `ES`.
        Es => "ES",
        /// `FI`.
        Fi => "FI",
        /// `FR`.
        Fr => "FR",
        /// `GB`.
        Gb => "GB",
        /// `GR`.
        Gr => "GR",
        /// `HU`.
        Hu => "HU",
        /// `HR`.
        Hr => "HR",
        /// `IE`.
        Ie => "IE",
        /// `IT`.
        It => "IT",
        /// `LT`.
        Lt => "LT",
        /// `LU`.
        Lu => "LU",
        /// `LV`.
        Lv => "LV",
        /// `NL`.
        Nl => "NL",
        /// `NZ`.
        Nz => "NZ",
        /// `MX`.
        Mx => "MX",
        /// `NO`.
        No => "NO",
        /// `PL`.
        Pl => "PL",
        /// `PT`.
        Pt => "PT",
        /// `RO`.
        Ro => "RO",
        /// `SE`.
        Se => "SE",
        /// `SG`.
        Sg => "SG",
        /// `SI`.
        Si => "SI",
        /// `SK`.
        Sk => "SK",
        /// `US`.
        Us => "US",
    }
}

crate::open_enum! {
    /// Values of `CreateInventoryCoverageParamsFilterFeaturesItem` (open enum).
    pub enum CreateInventoryCoverageParamsFilterFeaturesItem {
        /// `sms`.
        Sms => "sms",
        /// `mms`.
        Mms => "mms",
        /// `voice`.
        Voice => "voice",
        /// `fax`.
        Fax => "fax",
        /// `emergency`.
        Emergency => "emergency",
    }
}

crate::open_enum! {
    /// Filter to group results
    pub enum CreateInventoryCoverageParamsFilterGroupBy {
        /// `locality`.
        Locality => "locality",
        /// `npa`.
        Npa => "npa",
        /// `national_destination_code`.
        NationalDestinationCode => "national_destination_code",
    }
}

crate::open_enum! {
    /// Filter by phone number type
    pub enum CreateInventoryCoverageParamsFilterPhoneNumberType {
        /// `local`.
        Local => "local",
        /// `toll_free`.
        TollFree => "toll_free",
        /// `national`.
        National => "national",
        /// `mobile`.
        Mobile => "mobile",
        /// `landline`.
        Landline => "landline",
        /// `shared_cost`.
        SharedCost => "shared_cost",
    }
}

/// Generated from the OpenAPI schema for `InventoryCoverage`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InventoryCoverage {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub administrative_area: Option<String>,
    /// Indicates if the phone number requires advance requirements.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advance_requirements: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coverage_type: Option<InventoryCoverageCoverageType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_range: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_type: Option<InventoryCoverageNumberType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<InventoryCoveragePhoneNumberType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}

crate::open_enum! {
    /// Values of `InventoryCoverageCoverageType` (open enum).
    pub enum InventoryCoverageCoverageType {
        /// `number`.
        Number => "number",
        /// `block`.
        Block => "block",
    }
}

crate::open_enum! {
    /// Values of `InventoryCoverageNumberType` (open enum).
    pub enum InventoryCoverageNumberType {
        /// `did`.
        Did => "did",
        /// `toll-free`.
        TollFree => "toll-free",
    }
}

crate::open_enum! {
    /// Values of `InventoryCoveragePhoneNumberType` (open enum).
    pub enum InventoryCoveragePhoneNumberType {
        /// `local`.
        Local => "local",
        /// `toll_free`.
        TollFree => "toll_free",
        /// `national`.
        National => "national",
        /// `landline`.
        Landline => "landline",
        /// `shared_cost`.
        SharedCost => "shared_cost",
        /// `mobile`.
        Mobile => "mobile",
    }
}
