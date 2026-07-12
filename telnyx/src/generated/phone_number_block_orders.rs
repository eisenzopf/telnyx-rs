//! `Phone Number Block Orders` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Phone Number Block Orders` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct PhoneNumberBlockOrdersApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> PhoneNumberBlockOrdersApi<'a> {
    /// List number block orders
    ///
    /// `GET /number_block_orders`
    pub fn list_number_block_orders(
        &self,
        params: ListNumberBlockOrdersParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<NumberBlockOrder>> {
        self.client
            .op_body(http::Method::GET, "/number_block_orders")
            .query(&params)
    }

    /// Create a number block order
    ///
    /// `POST /number_block_orders`
    pub fn create_number_block_order(
        &self,
        body: CreateNumberBlockOrderRequest,
    ) -> crate::ApiRequest<'a, NumberBlockOrder> {
        self.client
            .op_data(http::Method::POST, "/number_block_orders")
            .json(&body)
    }

    /// Retrieve a number block order
    ///
    /// `GET /number_block_orders/{number_block_order_id}`
    pub fn retrieve_number_block_order(
        &self,
        number_block_order_id: &str,
    ) -> crate::ApiRequest<'a, NumberBlockOrder> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/number_block_orders/{}",
                crate::transport::pct(number_block_order_id)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `CreateNumberBlockOrderRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateNumberBlockOrderRequest {
    /// Identifies the connection associated with this phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// An ISO 8901 datetime string denoting when the number order was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// A customer reference string for customer look ups.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Errors the reservation could happen upon
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Identifies the messaging profile associated with the phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// The count of phone numbers in the number order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers_count: Option<i64>,
    /// The phone number range included in the block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// True if all requirements are met for every phone number, false otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirements_met: Option<bool>,
    /// Starting phone number block
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starting_number: Option<String>,
    /// The status of the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<CreateNumberBlockOrderRequestStatus>,
    /// An ISO 8901 datetime string for when the number order was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// The status of the order.
    pub enum CreateNumberBlockOrderRequestStatus {
        /// `pending`.
        Pending => "pending",
        /// `success`.
        Success => "success",
        /// `failure`.
        Failure => "failure",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNumberBlockOrdersParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListNumberBlockOrdersParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[status\], filter\[created_at\], filter\[phone_numbers.starting_number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListNumberBlockOrdersParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListNumberBlockOrdersParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNumberBlockOrdersParamsFilter {
    /// Filter number block orders by date range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<ListNumberBlockOrdersParamsFilterCreatedAt>,
    /// Filter number block orders having these phone numbers.
    #[serde(
        rename = "phone_numbers.starting_number",
        skip_serializing_if = "Option::is_none"
    )]
    pub phone_numbers_starting_number: Option<String>,
    /// Filter number block orders by status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// Filter number block orders by date range.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNumberBlockOrdersParamsFilterCreatedAt {
    /// Filter number block orders later than this value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gt: Option<String>,
    /// Filter number block orders earlier than this value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lt: Option<String>,
}

/// Generated from the OpenAPI schema for `ListNumberBlockOrdersParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNumberBlockOrdersParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `NumberBlockOrder`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NumberBlockOrder {
    /// Identifies the connection associated to all numbers in the phone number block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// An ISO 8901 datetime string denoting when the number order was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// A customer reference string for customer look ups.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Identifies the messaging profile associated to all numbers in the phone number block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// The count of phone numbers in the number order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers_count: Option<i64>,
    /// The phone number range included in the block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// True if all requirements are met for every phone number, false otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirements_met: Option<bool>,
    /// Starting phone number block
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starting_number: Option<String>,
    /// The status of the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<NumberBlockOrderStatus>,
    /// An ISO 8901 datetime string for when the number order was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// The status of the order.
    pub enum NumberBlockOrderStatus {
        /// `pending`.
        Pending => "pending",
        /// `success`.
        Success => "success",
        /// `failure`.
        Failure => "failure",
    }
}
