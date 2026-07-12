//! `Addresses` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Addresses` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct AddressesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> AddressesApi<'a> {
    /// List all addresses
    ///
    /// `GET /addresses`
    pub fn find_addresses(
        &self,
        params: FindAddressesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<Address>> {
        self.client
            .op_body(http::Method::GET, "/addresses")
            .query(&params)
    }

    /// Creates an address
    ///
    /// `POST /addresses`
    pub fn create_address(&self, body: AddressCreate) -> crate::ApiRequest<'a, Address> {
        self.client
            .op_data(http::Method::POST, "/addresses")
            .json(&body)
    }

    /// Validate an address
    ///
    /// `POST /addresses/actions/validate`
    pub fn validate_address(
        &self,
        body: ValidateAddressRequest,
    ) -> crate::ApiRequest<'a, ValidateAddressResult> {
        self.client
            .op_data(http::Method::POST, "/addresses/actions/validate")
            .json(&body)
    }

    /// Retrieve an address
    ///
    /// `GET /addresses/{id}`
    pub fn get_address(&self, id: &str) -> crate::ApiRequest<'a, Address> {
        self.client.op_data(
            http::Method::GET,
            format!("/addresses/{}", crate::transport::pct(id)),
        )
    }

    /// Deletes an address
    ///
    /// `DELETE /addresses/{id}`
    pub fn delete_address(&self, id: &str) -> crate::ApiRequest<'a, Address> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/addresses/{}", crate::transport::pct(id)),
        )
    }

    /// Accepts this address suggestion as a new emergency address for Operator Connect and finishes the uploads of the numbers associated with it to Microsoft.
    ///
    /// `POST /addresses/{id}/actions/accept_suggestions`
    pub fn accept_address_suggestions(
        &self,
        id: &str,
        body: AcceptSuggestionsRequest,
    ) -> crate::ApiRequest<'a, AcceptAddressSuggestionsResponseData> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/addresses/{}/actions/accept_suggestions",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `AcceptAddressSuggestionsResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AcceptAddressSuggestionsResponseData {
    /// Indicates if the address suggestions are accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accepted: Option<bool>,
    /// The UUID of the location.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<AcceptAddressSuggestionsResponseDataRecordType>,
}

crate::open_enum! {
    /// Values of `AcceptAddressSuggestionsResponseDataRecordType` (open enum).
    pub enum AcceptAddressSuggestionsResponseDataRecordType {
        /// `address_suggestion`.
        AddressSuggestion => "address_suggestion",
    }
}

/// Generated from the OpenAPI schema for `AcceptSuggestionsRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AcceptSuggestionsRequest {
    /// The ID of the address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

/// Generated from the OpenAPI schema for `Address`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Address {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_book: Option<AddressBook>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub administrative_area: Option<AdministrativeArea>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub borough: Option<Borough>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_name: Option<BusinessName>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<CountryCode>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<CustomerReference>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_address: Option<ExtendedAddress>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<FirstName>,
    /// Uniquely identifies the address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<LastName>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locality: Option<Locality>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub neighborhood: Option<Neighborhood>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<PhoneNumber>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<PostalCode>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_address: Option<StreetAddress>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validate_address: Option<ValidateAddress>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type AddressBook = serde_json::Value;

/// Generated from the OpenAPI schema for `AddressCreate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AddressCreate {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_book: Option<AddressBook>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub administrative_area: Option<AdministrativeArea>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub borough: Option<Borough>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_name: Option<BusinessName>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<CountryCode>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<CustomerReference>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_address: Option<ExtendedAddress>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<FirstName>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<LastName>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locality: Option<Locality>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub neighborhood: Option<Neighborhood>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<PhoneNumber>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<PostalCode>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_address: Option<StreetAddress>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validate_address: Option<ValidateAddress>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type AdministrativeArea = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type Borough = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type BusinessName = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type CountryCode = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type CustomerReference = serde_json::Value;

/// Generated from the OpenAPI schema for `ErrorSchema`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ErrorSchema {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<ErrorSchemaSource>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Generated from the OpenAPI schema for `ErrorSchemaSource`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ErrorSchemaSource {
    /// Indicates which query parameter caused the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameter: Option<String>,
    /// JSON pointer (RFC6901) to the offending entity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pointer: Option<String>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type ExtendedAddress = serde_json::Value;

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindAddressesParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<FindAddressesParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[customer_reference\]\[eq\], filter\[customer_reference\]\[contains\], filter\[used_as_emergency\], filter\[street_address\]\[contains\], filter\[address_book\]\[eq\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<FindAddressesParamsFilter>,
    /// Specifies the sort order for results. By default sorting direction is ascending. To have the results sorted in descending order add the \<code\> -\</code\> prefix.\<br/\>\<br/\> That is: \<ul\> \<li\> \<code\>street_address\</code\>: sorts the result by the \<code\>street_address\</code\> field in a…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<FindAddressesParamsSort>,
}

/// Generated from the OpenAPI schema for `FindAddressesParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindAddressesParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_book: Option<FindAddressesParamsFilterAddressBook>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<serde_json::Value>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_address: Option<FindAddressesParamsFilterStreetAddress>,
    /// If set as 'true', only addresses used as the emergency address for at least one active phone-number will be returned. When set to 'false', the opposite happens: only addresses not used as the emergency address from phone-numbers will be returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used_as_emergency: Option<String>,
}

/// Generated from the OpenAPI schema for `FindAddressesParamsFilterAddressBook`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindAddressesParamsFilterAddressBook {
    /// If present, only returns results with the \<code\>address_book\</code\> flag equal to the given value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Generated from the OpenAPI schema for `FindAddressesParamsFilterStreetAddress`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindAddressesParamsFilterStreetAddress {
    /// If present, addresses with \<code\>street_address\</code\> containing the given value will be returned. Matching is not case-sensitive. Requires at least three characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
}

/// Generated from the OpenAPI schema for `FindAddressesParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FindAddressesParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

crate::open_enum! {
    /// Values of `FindAddressesParamsSort` (open enum).
    pub enum FindAddressesParamsSort {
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
pub type FirstName = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type LastName = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type Locality = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type Neighborhood = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type PhoneNumber = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type PostalCode = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type StreetAddress = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type ValidateAddress = serde_json::Value;

/// Generated from the OpenAPI schema for `ValidateAddressField`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ValidateAddressField {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub administrative_area: Option<AdministrativeArea>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<CountryCode>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_address: Option<ExtendedAddress>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locality: Option<Locality>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<PostalCode>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_address: Option<StreetAddress>,
}

/// Generated from the OpenAPI schema for `ValidateAddressRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ValidateAddressRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub administrative_area: Option<AdministrativeArea>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<CountryCode>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_address: Option<ExtendedAddress>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locality: Option<Locality>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<PostalCode>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_address: Option<StreetAddress>,
}

/// Generated from the OpenAPI schema for `ValidateAddressResult`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ValidateAddressResult {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<ErrorSchema>>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Indicates whether an address is valid or invalid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<ValidateAddressResultResult>,
    /// Provides normalized address when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested: Option<ValidateAddressField>,
}

crate::open_enum! {
    /// Indicates whether an address is valid or invalid.
    pub enum ValidateAddressResultResult {
        /// `valid`.
        Valid => "valid",
        /// `invalid`.
        Invalid => "invalid",
    }
}
