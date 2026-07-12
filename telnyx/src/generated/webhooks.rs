//! `Webhooks` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Webhooks` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct WebhooksApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> WebhooksApi<'a> {
    /// List webhook deliveries
    ///
    /// `GET /webhook_deliveries`
    pub fn get_webhook_deliveries(
        &self,
        params: GetWebhookDeliveriesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<WebhookDelivery>> {
        self.client
            .op_body(http::Method::GET, "/webhook_deliveries")
            .query(&params)
    }

    /// Find webhook_delivery details by ID
    ///
    /// `GET /webhook_deliveries/{id}`
    pub fn get_webhook_delivery(&self, id: &str) -> crate::ApiRequest<'a, WebhookDelivery> {
        self.client.op_data(
            http::Method::GET,
            format!("/webhook_deliveries/{}", crate::transport::pct(id)),
        )
    }
}

/// Webhook delivery attempt details.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Attempt {
    /// Webhook delivery error codes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<i64>>,
    /// ISO 8601 timestamp indicating when the attempt has finished.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http: Option<Http>,
    /// ISO 8601 timestamp indicating when the attempt was initiated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<AttemptStatus>,
}

crate::open_enum! {
    /// Values of `AttemptStatus` (open enum).
    pub enum AttemptStatus {
        /// `delivered`.
        Delivered => "delivered",
        /// `failed`.
        Failed => "failed",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetWebhookDeliveriesParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<GetWebhookDeliveriesParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[status\]\[eq\], filter\[event_type\], filter\[webhook\]\[contains\], filter\[attempts\]\[contains\], filter\[started_at\]\[gte\], filter\[started_at\]\[lte\], filter\[finished_at\]\[gte\], filter\[finished_at\]\[lte\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<GetWebhookDeliveriesParamsFilter>,
}

/// Generated from the OpenAPI schema for `GetWebhookDeliveriesParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetWebhookDeliveriesParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attempts: Option<GetWebhookDeliveriesParamsFilterAttempts>,
    /// Return only webhook_deliveries matching the given value of `event_type`. Accepts multiple values separated by a `,`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<GetWebhookDeliveriesParamsFilterFinishedAt>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<GetWebhookDeliveriesParamsFilterStartedAt>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<GetWebhookDeliveriesParamsFilterStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<GetWebhookDeliveriesParamsFilterWebhook>,
}

/// Generated from the OpenAPI schema for `GetWebhookDeliveriesParamsFilterAttempts`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetWebhookDeliveriesParamsFilterAttempts {
    /// Return only webhook_deliveries whose `attempts` component contains the given text
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
}

/// Generated from the OpenAPI schema for `GetWebhookDeliveriesParamsFilterFinishedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetWebhookDeliveriesParamsFilterFinishedAt {
    /// Return only webhook_deliveries whose delivery finished later than or at given ISO 8601 datetime
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// Return only webhook_deliveries whose delivery finished earlier than or at given ISO 8601 datetime
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

/// Generated from the OpenAPI schema for `GetWebhookDeliveriesParamsFilterStartedAt`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetWebhookDeliveriesParamsFilterStartedAt {
    /// Return only webhook_deliveries whose delivery started later than or at given ISO 8601 datetime
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<String>,
    /// Return only webhook_deliveries whose delivery started earlier than or at given ISO 8601 datetime
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<String>,
}

/// Generated from the OpenAPI schema for `GetWebhookDeliveriesParamsFilterStatus`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetWebhookDeliveriesParamsFilterStatus {
    /// Return only webhook_deliveries matching the given `status`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<GetWebhookDeliveriesParamsFilterStatusEq>,
}

crate::open_enum! {
    /// Return only webhook_deliveries matching the given `status`
    pub enum GetWebhookDeliveriesParamsFilterStatusEq {
        /// `delivered`.
        Delivered => "delivered",
        /// `failed`.
        Failed => "failed",
    }
}

/// Generated from the OpenAPI schema for `GetWebhookDeliveriesParamsFilterWebhook`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetWebhookDeliveriesParamsFilterWebhook {
    /// Return only webhook deliveries whose `webhook` component contains the given text
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
}

/// Generated from the OpenAPI schema for `GetWebhookDeliveriesParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetWebhookDeliveriesParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// HTTP request and response information.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Http {
    /// Request details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<HttpRequest>,
    /// Response details, optional.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response: Option<HttpResponse>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type HttpHeaders = serde_json::Value;

/// Request details.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct HttpRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<HttpHeaders>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Response details, optional.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct HttpResponse {
    /// Raw response body, limited to 10kB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<HttpHeaders>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<i64>,
}

/// Record of all attempts to deliver a webhook.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WebhookDelivery {
    /// Detailed delivery attempts, ordered by most recent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attempts: Option<Vec<Attempt>>,
    /// ISO 8601 timestamp indicating when the last webhook response has been received.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<String>,
    /// Uniquely identifies the webhook_delivery record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 timestamp indicating when the first request attempt was initiated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
    /// Delivery status: 'delivered' when successfuly delivered or 'failed' if all attempts have failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<WebhookDeliveryStatus>,
    /// Uniquely identifies the user that owns the webhook_delivery record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// Original webhook JSON data. Payload fields vary according to event type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<WebhookDeliveryWebhook>,
}

crate::open_enum! {
    /// Delivery status: 'delivered' when successfuly delivered or 'failed' if all attempts have failed.
    pub enum WebhookDeliveryStatus {
        /// `delivered`.
        Delivered => "delivered",
        /// `failed`.
        Failed => "failed",
    }
}

/// Original webhook JSON data. Payload fields vary according to event type.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WebhookDeliveryWebhook {
    /// The type of event being delivered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_type: Option<String>,
    /// Identifies the type of resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// ISO 8601 datetime of when the event occurred.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occurred_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<WebhookDeliveryWebhookRecordType>,
}

crate::open_enum! {
    /// Identifies the type of the resource.
    pub enum WebhookDeliveryWebhookRecordType {
        /// `event`.
        Event => "event",
    }
}
