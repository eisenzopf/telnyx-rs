//! `Advanced Number Orders` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Advanced Number Orders` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct AdvancedNumberOrdersApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> AdvancedNumberOrdersApi<'a> {
    /// List Advanced Orders
    ///
    /// `GET /advanced_orders`
    pub fn list_advanced_orders_v2(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<AdvancedOrder>> {
        self.client.op_body(http::Method::GET, "/advanced_orders")
    }

    /// Create Advanced Order
    ///
    /// `POST /advanced_orders`
    pub fn create_advanced_order_v2(
        &self,
        body: AdvancedOrderRequest,
    ) -> crate::ApiRequest<'a, AdvancedOrder> {
        self.client
            .op_body(http::Method::POST, "/advanced_orders")
            .json(&body)
    }

    /// Update Advanced Order
    ///
    /// `PATCH /advanced_orders/{advanced-order-id}/requirement_group`
    pub fn update_advanced_order_v2(
        &self,
        advanced_order_id: &str,
        body: AdvancedOrderRequest,
    ) -> crate::ApiRequest<'a, AdvancedOrder> {
        self.client
            .op_body(
                http::Method::PATCH,
                format!(
                    "/advanced_orders/{}/requirement_group",
                    crate::transport::pct(advanced_order_id)
                ),
            )
            .json(&body)
    }

    /// Get Advanced Order
    ///
    /// `GET /advanced_orders/{order_id}`
    pub fn get_advanced_order_v2(&self, order_id: &str) -> crate::ApiRequest<'a, AdvancedOrder> {
        self.client.op_body(
            http::Method::GET,
            format!("/advanced_orders/{}", crate::transport::pct(order_id)),
        )
    }
}

/// Generated from the OpenAPI schema for `AdvancedOrder`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AdvancedOrder {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub area_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comments: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<Vec<AdvancedOrderFeaturesItem>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orders: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<serde_json::Value>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// The ID of the requirement group associated with this advanced order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement_group_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<serde_json::Value>,
}

crate::open_enum! {
    /// Values of `AdvancedOrderFeaturesItem` (open enum).
    pub enum AdvancedOrderFeaturesItem {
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

/// Generated from the OpenAPI schema for `AdvancedOrderRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AdvancedOrderRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub area_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comments: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<Vec<AdvancedOrderRequestFeaturesItem>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<AdvancedOrderRequestPhoneNumberType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// The ID of the requirement group to associate with this advanced order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement_group_id: Option<String>,
}

crate::open_enum! {
    /// Values of `AdvancedOrderRequestFeaturesItem` (open enum).
    pub enum AdvancedOrderRequestFeaturesItem {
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
    /// Values of `AdvancedOrderRequestPhoneNumberType` (open enum).
    pub enum AdvancedOrderRequestPhoneNumberType {
        /// `local`.
        Local => "local",
        /// `mobile`.
        Mobile => "mobile",
        /// `toll_free`.
        TollFree => "toll_free",
        /// `shared_cost`.
        SharedCost => "shared_cost",
        /// `national`.
        National => "national",
        /// `landline`.
        Landline => "landline",
    }
}
