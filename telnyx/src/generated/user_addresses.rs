//! `UserAddresses` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `UserAddresses` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct UserAddressesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> UserAddressesApi<'a> {
    /// List all user addresses
    ///
    /// `GET /user_addresses`
    pub fn find_user_address(
        &self,
        params: FindUserAddressParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<UserAddress>> {
        self.client
            .op_body(http::Method::GET, "/user_addresses")
            .query(&params)
    }

    /// Creates a user address
    ///
    /// `POST /user_addresses`
    pub fn create_user_address(
        &self,
        body: UserAddressCreate,
    ) -> crate::ApiRequest<'a, UserAddress> {
        self.client
            .op_data(http::Method::POST, "/user_addresses")
            .json(&body)
    }

    /// Retrieve a user address
    ///
    /// `GET /user_addresses/{id}`
    pub fn get_user_address(&self, id: &str) -> crate::ApiRequest<'a, UserAddress> {
        self.client.op_data(
            http::Method::GET,
            format!("/user_addresses/{}", crate::transport::pct(id)),
        )
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type CustomerReference = serde_json::Value;

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindUserAddressParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<FindUserAddressParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[customer_reference\]\[eq\], filter\[customer_reference\]\[contains\], filter\[street_address\]\[contains\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<FindUserAddressParamsFilter>,
    /// Specifies the sort order for results. By default sorting direction is ascending. To have the results sorted in descending order add the \<code\> -\</code\> prefix.\<br/\>\<br/\> That is: \<ul\> \<li\> \<code\>street_address\</code\>: sorts the result by the \<code\>street_address\</code\> field in a…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<FindUserAddressParamsSort>,
}

/// Generated from the OpenAPI schema for `FindUserAddressParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindUserAddressParamsFilter {
    /// Filter user addresses via the customer reference. Supports both exact matching (eq) and partial matching (contains). Matching is not case-sensitive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<FindUserAddressParamsFilterCustomerReference>,
    /// Filter user addresses via street address. Supports partial matching (contains). Matching is not case-sensitive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_address: Option<FindUserAddressParamsFilterStreetAddress>,
}

/// Filter user addresses via the customer reference. Supports both exact matching (eq) and partial matching (contains). Matching is not case-sensitive.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindUserAddressParamsFilterCustomerReference {
    /// If present, user addresses with \<code\>customer_reference\</code\> containing the given value will be returned. Matching is not case-sensitive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
    /// Filter user addresses via exact customer reference match. Matching is not case-sensitive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Filter user addresses via street address. Supports partial matching (contains). Matching is not case-sensitive.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindUserAddressParamsFilterStreetAddress {
    /// If present, user addresses with \<code\>street_address\</code\> containing the given value will be returned. Matching is not case-sensitive. Requires at least three characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
}

/// Generated from the OpenAPI schema for `FindUserAddressParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindUserAddressParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

crate::open_enum! {
    /// Values of `FindUserAddressParamsSort` (open enum).
    pub enum FindUserAddressParamsSort {
        /// `created_at`.
        CreatedAt => "created_at",
        /// `first_name`.
        FirstName => "first_name",
        /// `last_name`.
        LastName => "last_name",
        /// `business_name`.
        BusinessName => "business_name",
        /// `street_address`.
        StreetAddress => "street_address",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type SkipAddressVerification = serde_json::Value;

/// Generated from the OpenAPI schema for `UserAddress`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UserAddress {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub administrative_area: Option<UserAddressesAdministrativeArea>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub borough: Option<UserAddressesBorough>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_name: Option<UserAddressesBusinessName>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<UserAddressesCountryCode>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<CustomerReference>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_address: Option<UserAddressesExtendedAddress>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<UserAddressesFirstName>,
    /// Uniquely identifies the user address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<UserAddressesLastName>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locality: Option<UserAddressesLocality>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub neighborhood: Option<UserAddressesNeighborhood>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<UserAddressesPhoneNumber>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<UserAddressesPostalCode>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_address: Option<UserAddressesStreetAddress>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `UserAddressCreate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UserAddressCreate {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub administrative_area: Option<UserAddressesAdministrativeArea>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub borough: Option<UserAddressesBorough>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_name: Option<UserAddressesBusinessName>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<UserAddressesCountryCode>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<CustomerReference>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_address: Option<UserAddressesExtendedAddress>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<UserAddressesFirstName>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<UserAddressesLastName>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locality: Option<UserAddressesLocality>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub neighborhood: Option<UserAddressesNeighborhood>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<UserAddressesPhoneNumber>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<UserAddressesPostalCode>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_address_verification: Option<SkipAddressVerification>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_address: Option<UserAddressesStreetAddress>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type UserAddressesAdministrativeArea = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type UserAddressesBorough = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type UserAddressesBusinessName = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type UserAddressesCountryCode = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type UserAddressesExtendedAddress = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type UserAddressesFirstName = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type UserAddressesLastName = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type UserAddressesLocality = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type UserAddressesNeighborhood = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type UserAddressesPhoneNumber = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type UserAddressesPostalCode = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type UserAddressesStreetAddress = serde_json::Value;
