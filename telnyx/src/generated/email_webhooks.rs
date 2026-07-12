//! `Email Webhooks` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Email Webhooks` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct EmailWebhooksApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> EmailWebhooksApi<'a> {
    /// List webhooks for an email domain
    ///
    /// `GET /email_domains/{domain_id}/webhooks`
    pub fn list_email_domain_webhooks(
        &self,
        domain_id: &str,
        params: ListEmailDomainWebhooksParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<EmailWebhook>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/email_domains/{}/webhooks",
                    crate::transport::pct(domain_id)
                ),
            )
            .query(&params)
    }

    /// Create a webhook for an email domain
    ///
    /// `POST /email_domains/{domain_id}/webhooks`
    pub fn create_email_domain_webhook(
        &self,
        domain_id: &str,
        body: CreateEmailWebhookRequest,
    ) -> crate::ApiRequest<'a, EmailWebhook> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/email_domains/{}/webhooks",
                    crate::transport::pct(domain_id)
                ),
            )
            .json(&body)
    }

    /// Retrieve a webhook
    ///
    /// `GET /email_domains/{domain_id}/webhooks/{id}`
    pub fn get_email_domain_webhook(
        &self,
        domain_id: &str,
        id: &str,
    ) -> crate::ApiRequest<'a, EmailWebhook> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/email_domains/{}/webhooks/{}",
                crate::transport::pct(domain_id),
                crate::transport::pct(id)
            ),
        )
    }

    /// Update a webhook
    ///
    /// `PATCH /email_domains/{domain_id}/webhooks/{id}`
    pub fn update_email_domain_webhook(
        &self,
        domain_id: &str,
        id: &str,
        body: UpdateEmailWebhookRequest,
    ) -> crate::ApiRequest<'a, EmailWebhook> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!(
                    "/email_domains/{}/webhooks/{}",
                    crate::transport::pct(domain_id),
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }

    /// Delete a webhook
    ///
    /// `DELETE /email_domains/{domain_id}/webhooks/{id}`
    pub fn delete_email_domain_webhook(
        &self,
        domain_id: &str,
        id: &str,
    ) -> crate::ApiRequest<'a, EmailWebhook> {
        self.client.op_data(
            http::Method::DELETE,
            format!(
                "/email_domains/{}/webhooks/{}",
                crate::transport::pct(domain_id),
                crate::transport::pct(id)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `CreateEmailWebhookRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateEmailWebhookRequest {
    /// At least one event type is required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<EmailWebhookEvent>>,
    /// HTTPS endpoint to deliver subscribed events to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Generated from the OpenAPI schema for `EmailWebhook`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailWebhook {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<String>,
    /// Allowlist of event types delivered to this webhook. At least one event is required — there is no default-to-all.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<EmailWebhookEvent>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<EmailWebhookRecordType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// HTTPS endpoint to deliver subscribed events to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

crate::open_enum! {
    /// Event types a webhook may subscribe to. The union of email.* events (published by email-api) and email_domain.* lifecycle events (published by this service). An event not listed here can never be subscribed to and is silently dropped.
    pub enum EmailWebhookEvent {
        /// `email.scheduled`.
        EmailScheduled => "email.scheduled",
        /// `email.sandbox`.
        EmailSandbox => "email.sandbox",
        /// `email.queued`.
        EmailQueued => "email.queued",
        /// `email.sending`.
        EmailSending => "email.sending",
        /// `email.sent`.
        EmailSent => "email.sent",
        /// `email.delivered`.
        EmailDelivered => "email.delivered",
        /// `email.deferred`.
        EmailDeferred => "email.deferred",
        /// `email.bounced`.
        EmailBounced => "email.bounced",
        /// `email.failed`.
        EmailFailed => "email.failed",
        /// `email.complained`.
        EmailComplained => "email.complained",
        /// `email.opened`.
        EmailOpened => "email.opened",
        /// `email.clicked`.
        EmailClicked => "email.clicked",
        /// `email.unsubscribed`.
        EmailUnsubscribed => "email.unsubscribed",
        /// `email.received`.
        EmailReceived => "email.received",
        /// `email_domain.created`.
        EmailDomainCreated => "email_domain.created",
        /// `email_domain.verified`.
        EmailDomainVerified => "email_domain.verified",
        /// `email_domain.degraded`.
        EmailDomainDegraded => "email_domain.degraded",
        /// `email_domain.suspended`.
        EmailDomainSuspended => "email_domain.suspended",
        /// `email_domain.deleted`.
        EmailDomainDeleted => "email_domain.deleted",
    }
}

crate::open_enum! {
    /// Values of `EmailWebhookRecordType` (open enum).
    pub enum EmailWebhookRecordType {
        /// `email_webhook`.
        EmailWebhook => "email_webhook",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListEmailDomainWebhooksParams {
    /// Page number to return (offset pagination)
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Number of records per page
    /// Server default: 25, maximum: 100.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Field to sort by. Prefix with `-` for descending order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListEmailDomainWebhooksParamsSort>,
}

crate::open_enum! {
    /// Values of `ListEmailDomainWebhooksParamsSort` (open enum).
    pub enum ListEmailDomainWebhooksParamsSort {
        /// `created_at`.
        CreatedAt => "created_at",
    }
}

/// Generated from the OpenAPI schema for `UpdateEmailWebhookRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateEmailWebhookRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<EmailWebhookEvent>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}
