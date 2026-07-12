//! `Inexplicit Number Orders` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Inexplicit Number Orders` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct InexplicitNumberOrdersApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> InexplicitNumberOrdersApi<'a> {
    /// List inexplicit number orders
    ///
    /// `GET /inexplicit_number_orders`
    pub fn list_inexplicit_number_orders(
        &self,
        params: ListInexplicitNumberOrdersParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<InexplicitNumberOrderResponse>> {
        self.client
            .op_body(http::Method::GET, "/inexplicit_number_orders")
            .query(&params)
    }

    /// Create an inexplicit number order
    ///
    /// `POST /inexplicit_number_orders`
    pub fn create_inexplicit_number_order(
        &self,
        body: InexplicitNumberOrderRequest,
    ) -> crate::ApiRequest<'a, InexplicitNumberOrderResponse> {
        self.client
            .op_data(http::Method::POST, "/inexplicit_number_orders")
            .json(&body)
    }

    /// Retrieve an inexplicit number order
    ///
    /// `GET /inexplicit_number_orders/{id}`
    pub fn retrieve_inexplicit_number_order(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, InexplicitNumberOrderResponse> {
        self.client.op_data(
            http::Method::GET,
            format!("/inexplicit_number_orders/{}", crate::transport::pct(id)),
        )
    }
}

/// Generated from the OpenAPI schema for `InexplicitNumberOrderRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InexplicitNumberOrderRequest {
    /// Billing group id to apply to phone numbers that are purchased
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_group_id: Option<String>,
    /// Connection id to apply to phone numbers that are purchased
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// Reference label for the customer
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Messaging profile id to apply to phone numbers that are purchased
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// Group(s) of numbers to order. You can have multiple ordering_groups objects added to a single request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ordering_groups: Option<Vec<InexplicitNumberOrderRequestOrderingGroupsItem>>,
}

/// Generated from the OpenAPI schema for `InexplicitNumberOrderRequestOrderingGroupsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InexplicitNumberOrderRequestOrderingGroupsItem {
    /// Filter for phone numbers in a given state / province
    #[serde(skip_serializing_if = "Option::is_none")]
    pub administrative_area: Option<String>,
    /// Quantity of phone numbers to order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count_requested: Option<String>,
    /// Country where you would like to purchase phone numbers. Allowable values: US, CA
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_iso: Option<InexplicitNumberOrderRequestOrderingGroupsItemCountryIso>,
    /// Filter to exclude phone numbers that are currently on hold/reserved for your account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_held_numbers: Option<bool>,
    /// Filter for phone numbers that have the features to satisfy your use case (e.g., \["voice"\])
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<Vec<String>>,
    /// Filter for phone numbers in a given city / region / rate center
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locality: Option<String>,
    /// Filter by area code
    #[serde(skip_serializing_if = "Option::is_none")]
    pub national_destination_code: Option<String>,
    /// Phone number search criteria
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<InexplicitNumberOrderRequestOrderingGroupsItemPhoneNumber>,
    /// Number type (local, toll-free, etc.)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<String>,
    /// Filter to exclude phone numbers that need additional time after to purchase to activate. Only applicable for +1 toll_free numbers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quickship: Option<bool>,
    /// Ordering strategy. Define what action should be taken if we don't have enough phone numbers to fulfill your request. Allowable values are: always = proceed with ordering phone numbers, regardless of current inventory levels; never = do not place any orders unless there are enough phone numbers to sa…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strategy: Option<InexplicitNumberOrderRequestOrderingGroupsItemStrategy>,
}

crate::open_enum! {
    /// Country where you would like to purchase phone numbers. Allowable values: US, CA
    pub enum InexplicitNumberOrderRequestOrderingGroupsItemCountryIso {
        /// `US`.
        Us => "US",
        /// `CA`.
        Ca => "CA",
    }
}

/// Phone number search criteria
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InexplicitNumberOrderRequestOrderingGroupsItemPhoneNumber {
    /// Filter for phone numbers that contain the digits specified
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
    /// Filter by the ending digits of the phone number
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_with: Option<String>,
    /// Filter by the starting digits of the phone number
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starts_with: Option<String>,
}

crate::open_enum! {
    /// Ordering strategy. Define what action should be taken if we don't have enough phone numbers to fulfill your request. Allowable values are: always = proceed with ordering phone numbers, regardless of current inventory levels; never = do not place any orders unless there are enough phone numbers to sa…
    pub enum InexplicitNumberOrderRequestOrderingGroupsItemStrategy {
        /// `always`.
        Always => "always",
        /// `never`.
        Never => "never",
    }
}

/// Generated from the OpenAPI schema for `InexplicitNumberOrderResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InexplicitNumberOrderResponse {
    /// Billing group id to apply to phone numbers that are purchased
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_group_id: Option<String>,
    /// Connection id to apply to phone numbers that are purchased
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was created
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Reference label for the customer
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Unique identifier for the inexplicit number order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Messaging profile id to apply to phone numbers that are purchased
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ordering_groups: Option<Vec<InexplicitNumberOrderResponseOrderingGroupsItem>>,
    /// ISO 8601 formatted date indicating when the resource was updated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `InexplicitNumberOrderResponseOrderingGroupsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InexplicitNumberOrderResponseOrderingGroupsItem {
    /// Filter for phone numbers in a given state / province
    #[serde(skip_serializing_if = "Option::is_none")]
    pub administrative_area: Option<String>,
    /// Quantity of phone numbers allocated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count_allocated: Option<i64>,
    /// Quantity of phone numbers requested
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count_requested: Option<i64>,
    /// Country where you would like to purchase phone numbers
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_iso: Option<String>,
    /// ISO 8601 formatted date indicating when the ordering group was created
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Error reason if applicable
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_reason: Option<String>,
    /// Filter to exclude phone numbers that are currently on hold/reserved for your account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_held_numbers: Option<bool>,
    /// Filter by area code
    #[serde(skip_serializing_if = "Option::is_none")]
    pub national_destination_code: Option<String>,
    /// Array of orders created to fulfill the inexplicit order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orders: Option<Vec<InexplicitNumberOrderResponseOrderingGroupsItemOrdersItem>>,
    /// Filter for phone numbers that contain the digits specified
    #[serde(
        rename = "phone_number[contains]",
        skip_serializing_if = "Option::is_none"
    )]
    pub phone_number_contains: Option<String>,
    /// Filter by the ending digits of the phone number
    #[serde(
        rename = "phone_number[ends_with]",
        skip_serializing_if = "Option::is_none"
    )]
    pub phone_number_ends_with: Option<String>,
    /// Filter by the starting digits of the phone number
    #[serde(
        rename = "phone_number[starts_with]",
        skip_serializing_if = "Option::is_none"
    )]
    pub phone_number_starts_with: Option<String>,
    /// Number type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<String>,
    /// Filter to exclude phone numbers that need additional time after to purchase to activate. Only applicable for +1 toll_free numbers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quickship: Option<bool>,
    /// Status of the ordering group
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<InexplicitNumberOrderResponseOrderingGroupsItemStatus>,
    /// Ordering strategy used
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strategy: Option<InexplicitNumberOrderResponseOrderingGroupsItemStrategy>,
    /// ISO 8601 formatted date indicating when the ordering group was updated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `InexplicitNumberOrderResponseOrderingGroupsItemOrdersItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InexplicitNumberOrderResponseOrderingGroupsItemOrdersItem {
    /// ID of the main number order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_order_id: Option<String>,
    /// Array of sub number order IDs
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_number_order_ids: Option<Vec<String>>,
}

crate::open_enum! {
    /// Status of the ordering group
    pub enum InexplicitNumberOrderResponseOrderingGroupsItemStatus {
        /// `pending`.
        Pending => "pending",
        /// `processing`.
        Processing => "processing",
        /// `failed`.
        Failed => "failed",
        /// `success`.
        Success => "success",
        /// `partial_success`.
        PartialSuccess => "partial_success",
    }
}

crate::open_enum! {
    /// Ordering strategy used
    pub enum InexplicitNumberOrderResponseOrderingGroupsItemStrategy {
        /// `always`.
        Always => "always",
        /// `never`.
        Never => "never",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListInexplicitNumberOrdersParams {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}
