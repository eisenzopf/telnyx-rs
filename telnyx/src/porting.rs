//! Number porting: bring numbers to Telnyx (porting orders) and track
//! numbers leaving (port-outs).
//!
//! Entry points: [`Client::porting_orders`](crate::Client::porting_orders)
//! and [`Client::portouts`](crate::Client::portouts). Porting is a
//! document-heavy workflow — after creating an order, complete the end-user,
//! document, and activation details (via [`update`](PortingOrders::update)
//! or the portal), then [`confirm`](PortingOrders::confirm) it. Status
//! changes arrive as `porting_order.*` webhooks.

use crate::pagination::{ListResponse, stream_pages};
use crate::transport::{ApiRequest, pct};
use crate::{Client, Error, impl_page_params};
use futures_util::Stream;
use std::future::IntoFuture;

/// A porting order (numbers moving **to** Telnyx).
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct PortingOrder {
    /// Identifies the order.
    pub id: Option<String>,
    /// Always `"porting_order"`.
    pub record_type: Option<String>,
    /// Order status: `{value, details}` (e.g. `draft`, `in-process`,
    /// `ported`, `cancelled`, `exception`).
    pub status: Option<serde_json::Value>,
    /// Support identifier to reference in tickets.
    pub support_key: Option<String>,
    /// The numbers being ported.
    pub phone_numbers: Option<Vec<serde_json::Value>>,
    /// How many numbers the order contains.
    pub porting_phone_numbers_count: Option<i64>,
    /// The kind of numbers (`local`, `toll_free`, `mobile`, …).
    pub phone_number_type: Option<String>,
    /// Losing carrier's OCN.
    pub old_service_provider_ocn: Option<String>,
    /// Account details at the losing carrier (see API docs for shape).
    pub end_user: Option<serde_json::Value>,
    /// Uploaded documents (LOA, bill).
    pub documents: Option<serde_json::Value>,
    /// Activation scheduling (FOC date, activation type).
    pub activation_settings: Option<serde_json::Value>,
    /// Post-port number configuration (connection, messaging profile, …).
    pub phone_number_configuration: Option<serde_json::Value>,
    /// Messaging capability porting state.
    pub messaging: Option<serde_json::Value>,
    /// Miscellaneous port details (type, remaining numbers action).
    pub misc: Option<serde_json::Value>,
    /// Regulatory requirements for this port.
    pub requirements: Option<serde_json::Value>,
    /// Whether all requirements are satisfied.
    pub requirements_met: Option<bool>,
    /// Steps you still need to complete.
    pub additional_steps: Option<serde_json::Value>,
    /// Your reference string.
    pub customer_reference: Option<String>,
    /// Your grouping reference.
    pub customer_group_reference: Option<String>,
    /// Description of the order.
    pub description: Option<String>,
    /// Parent order support key, when split.
    pub parent_support_key: Option<String>,
    /// Webhook URL for this order's events.
    pub webhook_url: Option<String>,
    /// Structured user feedback, when left.
    pub user_feedback: Option<serde_json::Value>,
    /// Creation time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Body for [`PortingOrders::create`](PortingOrders::create)
/// (`POST /porting_orders`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CreatePortingOrderParams {
    /// The numbers to port (E.164). Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<String>>,
    /// Your reference string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Your grouping reference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_group_reference: Option<String>,
}

impl CreatePortingOrderParams {
    /// Port the given E.164 numbers.
    pub fn for_numbers<S: Into<String>>(numbers: impl IntoIterator<Item = S>) -> Self {
        Self {
            phone_numbers: Some(numbers.into_iter().map(Into::into).collect()),
            ..Default::default()
        }
    }
}

/// Body for [`PortingOrders::update`](PortingOrders::update)
/// (`PATCH /porting_orders/{id}`) — the nested groups follow the API docs'
/// shapes and are passed through as JSON.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct UpdatePortingOrderParams {
    /// Account details at the losing carrier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_user: Option<serde_json::Value>,
    /// Activation scheduling.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activation_settings: Option<serde_json::Value>,
    /// Post-port number configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_configuration: Option<serde_json::Value>,
    /// Document references (LOA, bill).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents: Option<serde_json::Value>,
    /// Messaging porting options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging: Option<serde_json::Value>,
    /// Miscellaneous port details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub misc: Option<serde_json::Value>,
    /// Your reference string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Your grouping reference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_group_reference: Option<String>,
    /// Webhook URL for this order's events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// Query for [`PortingOrders::list`](PortingOrders::list)
/// (`GET /porting_orders`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingOrdersParams {
    /// Page number (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<u32>,
    /// Page size.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// Filter by status.
    #[serde(rename = "filter[status]", skip_serializing_if = "Option::is_none")]
    pub filter_status: Option<String>,
    /// Filter by your reference string.
    #[serde(
        rename = "filter[customer_reference]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_customer_reference: Option<String>,
    /// Orders containing this number.
    #[serde(
        rename = "filter[phone_numbers.phone_number][contains]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_phone_number_contains: Option<String>,
    /// Include the first 50 numbers in list results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_phone_numbers: Option<bool>,
}
impl_page_params!(ListPortingOrdersParams);

/// Manage porting orders. Obtained from
/// [`Client::porting_orders`](crate::Client::porting_orders).
#[derive(Clone, Copy, Debug)]
pub struct PortingOrders<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> PortingOrders<'a> {
    /// List porting orders — one page.
    ///
    /// `GET /porting_orders`
    pub fn list(
        &self,
        params: ListPortingOrdersParams,
    ) -> ApiRequest<'a, ListResponse<PortingOrder>> {
        self.client
            .op_body(http::Method::GET, "/porting_orders")
            .query(&params)
    }

    /// All porting orders across every page, as a stream.
    pub fn list_stream(
        &self,
        params: ListPortingOrdersParams,
    ) -> impl Stream<Item = Result<PortingOrder, Error>> + 'a {
        let this = *self;
        stream_pages(params, move |p| this.list(p).into_future())
    }

    /// Create a draft porting order. Returns the created order(s) — Telnyx
    /// may split by carrier/number-type.
    ///
    /// `POST /porting_orders`
    pub fn create(
        &self,
        params: CreatePortingOrderParams,
    ) -> ApiRequest<'a, ListResponse<PortingOrder>> {
        self.client
            .op_body(http::Method::POST, "/porting_orders")
            .json(&params)
    }

    /// Retrieve a porting order.
    ///
    /// `GET /porting_orders/{id}`
    pub fn get(&self, id: &str) -> ApiRequest<'a, PortingOrder> {
        self.client
            .op_data(http::Method::GET, format!("/porting_orders/{}", pct(id)))
    }

    /// Update a draft porting order's details.
    ///
    /// `PATCH /porting_orders/{id}`
    pub fn update(
        &self,
        id: &str,
        params: UpdatePortingOrderParams,
    ) -> ApiRequest<'a, PortingOrder> {
        self.client
            .op_data(http::Method::PATCH, format!("/porting_orders/{}", pct(id)))
            .json(&params)
    }

    /// Delete a draft porting order.
    ///
    /// `DELETE /porting_orders/{id}`
    pub fn delete(&self, id: &str) -> ApiRequest<'a, ()> {
        self.client
            .op_empty(http::Method::DELETE, format!("/porting_orders/{}", pct(id)))
    }

    /// Submit the order to the losing carrier (out of draft).
    ///
    /// `POST /porting_orders/{id}/actions/confirm`
    pub fn confirm(&self, id: &str) -> ApiRequest<'a, PortingOrder> {
        self.client.op_data(
            http::Method::POST,
            format!("/porting_orders/{}/actions/confirm", pct(id)),
        )
    }

    /// Cancel an in-flight porting order.
    ///
    /// `POST /porting_orders/{id}/actions/cancel`
    pub fn cancel(&self, id: &str) -> ApiRequest<'a, PortingOrder> {
        self.client.op_data(
            http::Method::POST,
            format!("/porting_orders/{}/actions/cancel", pct(id)),
        )
    }

    /// Activate a ported order on its FOC date (when manual activation was
    /// chosen).
    ///
    /// `POST /porting_orders/{id}/actions/activate`
    pub fn activate(&self, id: &str) -> ApiRequest<'a, serde_json::Value> {
        self.client.op_data(
            http::Method::POST,
            format!("/porting_orders/{}/actions/activate", pct(id)),
        )
    }
}

/// A port-out request (numbers moving **away from** Telnyx).
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct Portout {
    /// Identifies the port-out.
    pub id: Option<String>,
    /// Always `"portout"`.
    pub record_type: Option<String>,
    /// Port-out status (`pending`, `authorized`, `ported`, `rejected`, …).
    pub status: Option<String>,
    /// The numbers leaving.
    pub phone_numbers: Option<Vec<String>>,
    /// The gaining carrier.
    pub carrier_name: Option<String>,
    /// The gaining carrier's SPID.
    pub spid: Option<String>,
    /// Name on the winning port request.
    pub authorized_name: Option<String>,
    /// End-user name on the request.
    pub end_user_name: Option<String>,
    /// Requested firm-order-commitment date.
    pub requested_foc_date: Option<String>,
    /// Confirmed FOC date.
    pub foc_date: Option<String>,
    /// Rejection code, when rejected.
    pub rejection_code: Option<i64>,
    /// Rejection/status reason.
    pub reason: Option<String>,
    /// Support identifier to reference in tickets.
    pub support_key: Option<String>,
    /// Whether the numbers already ported.
    pub already_ported: Option<bool>,
    /// Whether messaging is hosted elsewhere.
    pub host_messaging: Option<bool>,
    /// Service address on the request (city).
    pub city: Option<String>,
    /// Service address state.
    pub state: Option<String>,
    /// Service address ZIP.
    pub zip: Option<String>,
    /// The losing service address.
    pub service_address: Option<String>,
    /// The current carrier name.
    pub current_carrier: Option<String>,
    /// LSR reference.
    pub lsr: Option<Vec<String>>,
    /// PON reference.
    pub pon: Option<String>,
    /// The processing vendor.
    pub vendor: Option<String>,
    /// Creation time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Record insertion time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub inserted_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Query for [`Portouts::list`](Portouts::list) (`GET /portouts`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortoutsParams {
    /// Page number (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<u32>,
    /// Page size.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// Filter by status.
    #[serde(rename = "filter[status]", skip_serializing_if = "Option::is_none")]
    pub filter_status: Option<String>,
    /// Port-outs containing this number.
    #[serde(
        rename = "filter[phone_number]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_phone_number: Option<String>,
    /// Filter by gaining carrier SPID.
    #[serde(rename = "filter[spid]", skip_serializing_if = "Option::is_none")]
    pub filter_spid: Option<String>,
}
impl_page_params!(ListPortoutsParams);

/// Track port-out requests. Obtained from
/// [`Client::portouts`](crate::Client::portouts).
#[derive(Clone, Copy, Debug)]
pub struct Portouts<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> Portouts<'a> {
    /// List port-out requests — one page.
    ///
    /// `GET /portouts`
    pub fn list(&self, params: ListPortoutsParams) -> ApiRequest<'a, ListResponse<Portout>> {
        self.client
            .op_body(http::Method::GET, "/portouts")
            .query(&params)
    }

    /// All port-outs across every page, as a stream.
    pub fn list_stream(
        &self,
        params: ListPortoutsParams,
    ) -> impl Stream<Item = Result<Portout, Error>> + 'a {
        let this = *self;
        stream_pages(params, move |p| this.list(p).into_future())
    }

    /// Retrieve a port-out request.
    ///
    /// `GET /portouts/{id}`
    pub fn get(&self, id: &str) -> ApiRequest<'a, Portout> {
        self.client
            .op_data(http::Method::GET, format!("/portouts/{}", pct(id)))
    }
}
