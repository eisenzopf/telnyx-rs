//! `Customer Service Record` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Customer Service Record` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct CustomerServiceRecordApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> CustomerServiceRecordApi<'a> {
    /// List customer service records
    ///
    /// `GET /customer_service_records`
    pub fn list_customer_service_records(
        &self,
        params: ListCustomerServiceRecordsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<CustomerServiceRecord>> {
        self.client
            .op_body(http::Method::GET, "/customer_service_records")
            .query(&params)
    }

    /// Create a customer service record
    ///
    /// `POST /customer_service_records`
    pub fn create_customer_service_record(&self) -> crate::ApiRequest<'a, CustomerServiceRecord> {
        self.client
            .op_data(http::Method::POST, "/customer_service_records")
    }

    /// Verify CSR phone number coverage
    ///
    /// `POST /customer_service_records/phone_number_coverages`
    pub fn verify_phone_number_coverage(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<CustomerServiceRecordPhoneNumberCoverage>> {
        self.client.op_body(
            http::Method::POST,
            "/customer_service_records/phone_number_coverages",
        )
    }

    /// Get a customer service record
    ///
    /// `GET /customer_service_records/{customer_service_record_id}`
    pub fn get_customer_service_record(
        &self,
        customer_service_record_id: &str,
    ) -> crate::ApiRequest<'a, CustomerServiceRecord> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/customer_service_records/{}",
                crate::transport::pct(customer_service_record_id)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `CustomerServiceRecord`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CustomerServiceRecord {
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// The error message in case status is `failed`. This field would be null in case of `pending` or `completed` status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    /// Uniquely identifies this customer service record
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The phone number of the customer service record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The result of the CSR request. This field would be null in case of `pending` or `failed` status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<CustomerServiceRecordResult>,
    /// The status of the customer service record
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<CustomerServiceRecordStatus>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Callback URL to receive webhook notifications.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// Generated from the OpenAPI schema for `CustomerServiceRecordPhoneNumberCoverage`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CustomerServiceRecordPhoneNumberCoverage {
    /// Additional data required to perform CSR for the phone number. Only returned if `has_csr_coverage` is true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_data_required:
        Option<Vec<CustomerServiceRecordPhoneNumberCoverageAdditionalDataRequiredItem>>,
    /// Indicates whether the phone number is covered or not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_csr_coverage: Option<bool>,
    /// The phone number that is being verified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// The reason why the phone number is not covered. Only returned if `has_csr_coverage` is false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}

crate::open_enum! {
    /// Values of `CustomerServiceRecordPhoneNumberCoverageAdditionalDataRequiredItem` (open enum).
    pub enum CustomerServiceRecordPhoneNumberCoverageAdditionalDataRequiredItem {
        /// `name`.
        Name => "name",
        /// `authorized_person_name`.
        AuthorizedPersonName => "authorized_person_name",
        /// `account_number`.
        AccountNumber => "account_number",
        /// `customer_code`.
        CustomerCode => "customer_code",
        /// `pin`.
        Pin => "pin",
        /// `address_line_1`.
        AddressLine1 => "address_line_1",
        /// `city`.
        City => "city",
        /// `state`.
        State => "state",
        /// `zip_code`.
        ZipCode => "zip_code",
        /// `billing_phone_number`.
        BillingPhoneNumber => "billing_phone_number",
    }
}

/// The result of the CSR request. This field would be null in case of `pending` or `failed` status.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CustomerServiceRecordResult {
    /// The address of the customer service record
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<CustomerServiceRecordResultAddress>,
    /// The admin of the customer service record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub admin: Option<CustomerServiceRecordResultAdmin>,
    /// The associated phone numbers of the customer service record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated_phone_numbers: Option<Vec<String>>,
    /// The name of the carrier that the customer service record is for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub carrier_name: Option<String>,
}

/// The address of the customer service record
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CustomerServiceRecordResultAddress {
    /// The state of the address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub administrative_area: Option<String>,
    /// The full address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_address: Option<String>,
    /// The city of the address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locality: Option<String>,
    /// The zip code of the address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /// The street address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_address: Option<String>,
}

/// The admin of the customer service record.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CustomerServiceRecordResultAdmin {
    /// The account number of the customer service record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_number: Option<String>,
    /// The authorized person name of the customer service record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorized_person_name: Option<String>,
    /// The billing phone number of the customer service record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_phone_number: Option<String>,
    /// The name of the customer service record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

crate::open_enum! {
    /// The status of the customer service record
    pub enum CustomerServiceRecordStatus {
        /// `pending`.
        Pending => "pending",
        /// `completed`.
        Completed => "completed",
        /// `failed`.
        Failed => "failed",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCustomerServiceRecordsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListCustomerServiceRecordsParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[phone_number\]\[eq\], filter\[phone_number\]\[in\]\[\], filter\[status\]\[eq\], filter\[status\]\[in\]\[\], filter\[created_at\]\[lt\], filter\[created_at\]\[gt\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListCustomerServiceRecordsParamsFilter>,
    /// Consolidated sort parameter (deepObject style). Originally: sort\[value\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListCustomerServiceRecordsParamsSort>,
}

/// Generated from the OpenAPI schema for `ListCustomerServiceRecordsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCustomerServiceRecordsParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<ListCustomerServiceRecordsParamsFilterCreatedAt>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<ListCustomerServiceRecordsParamsFilterPhoneNumber>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListCustomerServiceRecordsParamsFilterStatus>,
}

/// Generated from the OpenAPI schema for `ListCustomerServiceRecordsParamsFilterCreatedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCustomerServiceRecordsParamsFilterCreatedAt {
    /// Filters records to those created after a specific date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gt: Option<chrono::DateTime<chrono::Utc>>,
    /// Filters records to those created before a specific date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lt: Option<chrono::DateTime<chrono::Utc>>,
}

/// Generated from the OpenAPI schema for `ListCustomerServiceRecordsParamsFilterPhoneNumber`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCustomerServiceRecordsParamsFilterPhoneNumber {
    /// Filters records to those with a specified number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
    /// Filters records to those with at least one number in the list.
    #[serde(rename = "in", skip_serializing_if = "Option::is_none")]
    pub in_: Option<Vec<String>>,
}

/// Generated from the OpenAPI schema for `ListCustomerServiceRecordsParamsFilterStatus`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCustomerServiceRecordsParamsFilterStatus {
    /// Filters records to those with a specific status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<ListCustomerServiceRecordsParamsFilterStatusEq>,
    /// Filters records to those with a least one status in the list.
    #[serde(rename = "in", skip_serializing_if = "Option::is_none")]
    pub in_: Option<Vec<ListCustomerServiceRecordsParamsFilterStatusInItem>>,
}

crate::open_enum! {
    /// Filters records to those with a specific status.
    pub enum ListCustomerServiceRecordsParamsFilterStatusEq {
        /// `pending`.
        Pending => "pending",
        /// `completed`.
        Completed => "completed",
        /// `failed`.
        Failed => "failed",
    }
}

crate::open_enum! {
    /// Values of `ListCustomerServiceRecordsParamsFilterStatusInItem` (open enum).
    pub enum ListCustomerServiceRecordsParamsFilterStatusInItem {
        /// `pending`.
        Pending => "pending",
        /// `completed`.
        Completed => "completed",
        /// `failed`.
        Failed => "failed",
    }
}

/// Generated from the OpenAPI schema for `ListCustomerServiceRecordsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCustomerServiceRecordsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `ListCustomerServiceRecordsParamsSort`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCustomerServiceRecordsParamsSort {
    /// Specifies the sort order for results. If not given, results are sorted by created_at in descending order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<ListCustomerServiceRecordsParamsSortValue>,
}

crate::open_enum! {
    /// Specifies the sort order for results. If not given, results are sorted by created_at in descending order.
    pub enum ListCustomerServiceRecordsParamsSortValue {
        /// `created_at`.
        CreatedAt => "created_at",
    }
}
