//! Hosted messaging: enable Telnyx messaging on numbers whose voice service
//! stays with another carrier.
//!
//! Entry point:
//! [`Client::messaging_hosted_number_orders`](crate::Client::messaging_hosted_number_orders).
//! After creating an order you must upload ownership documents (LOA + bill)
//! in the portal or via the (not yet typed) file-upload action.

use crate::pagination::{ListResponse, stream_pages};
use crate::transport::{ApiRequest, pct};
use crate::{Client, Error, impl_page_params};
use futures_util::Stream;
use std::future::IntoFuture;

/// A hosted-messaging order.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct HostedNumberOrder {
    /// Identifies the order.
    pub id: Option<String>,
    /// Always `"messaging_hosted_number_order"`.
    pub record_type: Option<String>,
    /// Order status (`pending`, `verification_pending`, `successful`,
    /// `failed`, …).
    pub status: Option<String>,
    /// The messaging profile the numbers attach to.
    pub messaging_profile_id: Option<String>,
    /// The numbers being hosted, with per-number status.
    pub phone_numbers: Option<Vec<HostedPhoneNumber>>,
}

/// One number in a [`HostedNumberOrder`].
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct HostedPhoneNumber {
    /// Identifies the hosted number record.
    pub id: Option<String>,
    /// Always `"messaging_hosted_number"`.
    pub record_type: Option<String>,
    /// The number (E.164).
    pub phone_number: Option<String>,
    /// Hosting status for this number.
    pub status: Option<String>,
}

/// Body for
/// [`MessagingHostedNumberOrders::create`](MessagingHostedNumberOrders::create)
/// (`POST /messaging_hosted_number_orders`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CreateHostedNumberOrderParams {
    /// The numbers to host (E.164). Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<String>>,
    /// The messaging profile to attach them to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
}

impl CreateHostedNumberOrderParams {
    /// Host the given E.164 numbers.
    pub fn for_numbers<S: Into<String>>(numbers: impl IntoIterator<Item = S>) -> Self {
        Self {
            phone_numbers: Some(numbers.into_iter().map(Into::into).collect()),
            ..Default::default()
        }
    }
}

/// Query for
/// [`MessagingHostedNumberOrders::list`](MessagingHostedNumberOrders::list).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListHostedNumberOrdersParams {
    /// Page number (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<u32>,
    /// Page size.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
}
impl_page_params!(ListHostedNumberOrdersParams);

/// Manage hosted-messaging orders. Obtained from
/// [`Client::messaging_hosted_number_orders`](crate::Client::messaging_hosted_number_orders).
#[derive(Clone, Copy, Debug)]
pub struct MessagingHostedNumberOrders<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> MessagingHostedNumberOrders<'a> {
    /// List hosted-number orders — one page.
    ///
    /// `GET /messaging_hosted_number_orders`
    pub fn list(
        &self,
        params: ListHostedNumberOrdersParams,
    ) -> ApiRequest<'a, ListResponse<HostedNumberOrder>> {
        self.client
            .op_body(http::Method::GET, "/messaging_hosted_number_orders")
            .query(&params)
    }

    /// All hosted-number orders across every page, as a stream.
    pub fn list_stream(
        &self,
        params: ListHostedNumberOrdersParams,
    ) -> impl Stream<Item = Result<HostedNumberOrder, Error>> + 'a {
        let this = *self;
        stream_pages(params, move |p| this.list(p).into_future())
    }

    /// Create a hosted-number order.
    ///
    /// `POST /messaging_hosted_number_orders`
    pub fn create(
        &self,
        params: CreateHostedNumberOrderParams,
    ) -> ApiRequest<'a, HostedNumberOrder> {
        self.client
            .op_data(http::Method::POST, "/messaging_hosted_number_orders")
            .json(&params)
    }

    /// Retrieve a hosted-number order.
    ///
    /// `GET /messaging_hosted_number_orders/{id}`
    pub fn get(&self, id: &str) -> ApiRequest<'a, HostedNumberOrder> {
        self.client.op_data(
            http::Method::GET,
            format!("/messaging_hosted_number_orders/{}", pct(id)),
        )
    }
}
