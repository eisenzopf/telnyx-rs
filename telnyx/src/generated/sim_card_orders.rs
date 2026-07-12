//! `SIM Card Orders` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `SIM Card Orders` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct SimCardOrdersApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> SimCardOrdersApi<'a> {
    /// Preview SIM card orders
    ///
    /// `POST /sim_card_order_preview`
    pub fn preview_sim_card_orders(
        &self,
        body: PreviewSimCardOrdersBody,
    ) -> crate::ApiRequest<'a, SimCardOrderPreview> {
        self.client
            .op_data(http::Method::POST, "/sim_card_order_preview")
            .json(&body)
    }

    /// Get all SIM card orders
    ///
    /// `GET /sim_card_orders`
    pub fn get_sim_card_orders(
        &self,
        params: GetSimCardOrdersParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<SimCardOrder>> {
        self.client
            .op_body(http::Method::GET, "/sim_card_orders")
            .query(&params)
    }

    /// Create a SIM card order
    ///
    /// `POST /sim_card_orders`
    pub fn create_sim_card_order(
        &self,
        body: SimCardOrderCreate,
    ) -> crate::ApiRequest<'a, SimCardOrder> {
        self.client
            .op_data(http::Method::POST, "/sim_card_orders")
            .json(&body)
    }

    /// Get a single SIM card order
    ///
    /// `GET /sim_card_orders/{id}`
    pub fn get_sim_card_order(&self, id: &str) -> crate::ApiRequest<'a, SimCardOrder> {
        self.client.op_data(
            http::Method::GET,
            format!("/sim_card_orders/{}", crate::transport::pct(id)),
        )
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetSimCardOrdersParams {
    /// Consolidated filter parameter for SIM card orders (deepObject style). Originally: filter\[created_at\], filter\[updated_at\], filter\[quantity\], filter\[cost.amount\], filter\[cost.currency\], filter\[address.id\], filter\[address.street_address\], filter\[address.extended_address\], filter\[addres…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<GetSimCardOrdersParamsFilter>,
    /// Consolidated pagination parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<GetSimCardOrdersParamsPage>,
}

/// Generated from the OpenAPI schema for `GetSimCardOrdersParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetSimCardOrdersParamsFilter {
    /// Filter by state or province where the address is located.
    #[serde(
        rename = "address.administrative_area",
        skip_serializing_if = "Option::is_none"
    )]
    pub address_administrative_area: Option<String>,
    /// Filter by the mobile operator two-character (ISO 3166-1 alpha-2) origin country code.
    #[serde(
        rename = "address.country_code",
        skip_serializing_if = "Option::is_none"
    )]
    pub address_country_code: Option<String>,
    /// Returns entries with matching name of the supplemental field for address information.
    #[serde(
        rename = "address.extended_address",
        skip_serializing_if = "Option::is_none"
    )]
    pub address_extended_address: Option<String>,
    /// Uniquely identifies the address for the order.
    #[serde(rename = "address.id", skip_serializing_if = "Option::is_none")]
    pub address_id: Option<String>,
    /// Filter by the name of the city where the address is located.
    #[serde(rename = "address.locality", skip_serializing_if = "Option::is_none")]
    pub address_locality: Option<String>,
    /// Filter by postal code for the address.
    #[serde(
        rename = "address.postal_code",
        skip_serializing_if = "Option::is_none"
    )]
    pub address_postal_code: Option<String>,
    /// Returns entries with matching name of the street where the address is located.
    #[serde(
        rename = "address.street_address",
        skip_serializing_if = "Option::is_none"
    )]
    pub address_street_address: Option<String>,
    /// The total monetary amount of the order.
    #[serde(rename = "cost.amount", skip_serializing_if = "Option::is_none")]
    pub cost_amount: Option<String>,
    /// Filter by ISO 4217 currency string.
    #[serde(rename = "cost.currency", skip_serializing_if = "Option::is_none")]
    pub cost_currency: Option<String>,
    /// Filter by ISO 8601 formatted date-time string matching resource creation date-time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Filter orders by how many SIM cards were ordered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Filter by ISO 8601 formatted date-time string matching resource last update date-time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Generated from the OpenAPI schema for `GetSimCardOrdersParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetSimCardOrdersParamsPage {
    /// The page number to load.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `PreviewSimCardOrdersBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PreviewSimCardOrdersBody {
    /// Uniquely identifies the address for the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_id: Option<String>,
    /// The amount of SIM cards that the user would like to purchase in the SIM card order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
}

/// Generated from the OpenAPI schema for `SimCardOrder`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimCardOrder {
    /// An object representing the total cost of the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<SimCardOrderCost>,
    /// ISO 8601 formatted date-time indicating when the resource was last created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// An object representing the address information from when the order was submitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_address: Option<SimCardOrderOrderAddress>,
    /// The amount of SIM cards requested in the SIM card order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The current status of the SIM Card order.\<ul\> \<li\>\<code\>pending\</code\> - the order is waiting to be processed.\</li\> \<li\>\<code\>processing\</code\> - the order is currently being processed.\</li\> \<li\>\<code\>ready_to_ship\</code\> - the order is ready to be shipped to the specified \<…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<SimCardOrderStatus>,
    /// The URL used to get tracking information about the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking_url: Option<String>,
    /// ISO 8601 formatted date-time indicating when the resource was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// An object representing the total cost of the order.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimCardOrderCost {
    /// A string representing the cost amount.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    /// Filter by ISO 4217 currency string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
}

/// Generated from the OpenAPI schema for `SimCardOrderCreate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimCardOrderCreate {
    /// Uniquely identifies the address for the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_id: Option<String>,
    /// The amount of SIM cards to order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
}

/// An object representing the address information from when the order was submitted.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimCardOrderOrderAddress {
    /// State or province where the address is located.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub administrative_area: Option<String>,
    /// The name of the business where the address is located.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_name: Option<String>,
    /// The mobile operator two-character (ISO 3166-1 alpha-2) origin country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Supplemental field for address information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_address: Option<String>,
    /// The first name of the shipping recipient.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Uniquely identifies the address for the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The last name of the shipping recipient.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// The name of the city where the address is located.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locality: Option<String>,
    /// Postal code for the address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /// The name of the street where the address is located.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_address: Option<String>,
}

/// Generated from the OpenAPI schema for `SimCardOrderPreview`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimCardOrderPreview {
    /// The amount of SIM cards requested in the SIM card order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_cost: Option<SimCardOrderPreviewShippingCost>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sim_cards_cost: Option<SimCardOrderPreviewSimCardsCost>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_cost: Option<SimCardOrderPreviewTotalCost>,
}

/// Generated from the OpenAPI schema for `SimCardOrderPreviewShippingCost`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimCardOrderPreviewShippingCost {
    /// A string representing the cost amount.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    /// ISO 4217 currency string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
}

/// Generated from the OpenAPI schema for `SimCardOrderPreviewSimCardsCost`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimCardOrderPreviewSimCardsCost {
    /// A string representing the cost amount.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    /// ISO 4217 currency string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
}

/// Generated from the OpenAPI schema for `SimCardOrderPreviewTotalCost`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SimCardOrderPreviewTotalCost {
    /// A string representing the cost amount.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    /// ISO 4217 currency string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
}

crate::open_enum! {
    /// The current status of the SIM Card order.\<ul\> \<li\>\<code\>pending\</code\> - the order is waiting to be processed.\</li\> \<li\>\<code\>processing\</code\> - the order is currently being processed.\</li\> \<li\>\<code\>ready_to_ship\</code\> - the order is ready to be shipped to the specified \<…
    pub enum SimCardOrderStatus {
        /// `pending`.
        Pending => "pending",
        /// `processing`.
        Processing => "processing",
        /// `ready_to_ship`.
        ReadyToShip => "ready_to_ship",
        /// `shipped`.
        Shipped => "shipped",
        /// `delivered`.
        Delivered => "delivered",
        /// `canceled`.
        Canceled => "canceled",
    }
}
