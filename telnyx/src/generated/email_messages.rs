//! `Email Messages` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Email Messages` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct EmailMessagesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> EmailMessagesApi<'a> {
    /// List email messages
    ///
    /// `GET /email_messages`
    pub fn list_email_messages(
        &self,
        params: ListEmailMessagesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<EmailMessage>> {
        self.client
            .op_body(http::Method::GET, "/email_messages")
            .query(&params)
    }

    /// Create or send an email message
    ///
    /// `POST /email_messages`
    pub fn create_email_message(
        &self,
        body: CreateEmailRequest,
    ) -> crate::ApiRequest<'a, EmailMessage> {
        self.client
            .op_data(http::Method::POST, "/email_messages")
            .json(&body)
    }

    /// Create a batch of email messages
    ///
    /// `POST /email_messages/batch`
    pub fn create_email_message_batch(
        &self,
        body: CreateEmailBatchRequest,
    ) -> crate::ApiRequest<'a, crate::ListResponse<EmailMessage>> {
        self.client
            .op_body(http::Method::POST, "/email_messages/batch")
            .json(&body)
    }

    /// List events for an email message
    ///
    /// `GET /email_messages/{email_id}/events`
    pub fn list_email_message_events(
        &self,
        email_id: &str,
        params: ListEmailMessageEventsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<MessageEvent>> {
        self.client
            .op_body(
                http::Method::GET,
                format!("/email_messages/{}/events", crate::transport::pct(email_id)),
            )
            .query(&params)
    }

    /// Cancel a scheduled email message
    ///
    /// `DELETE /email_messages/{email_id}/schedule`
    pub fn cancel_scheduled_email_message(
        &self,
        email_id: &str,
    ) -> crate::ApiRequest<'a, EmailMessage> {
        self.client.op_data(
            http::Method::DELETE,
            format!(
                "/email_messages/{}/schedule",
                crate::transport::pct(email_id)
            ),
        )
    }

    /// Get an email message
    ///
    /// `GET /email_messages/{id}`
    pub fn get_email_message(&self, id: &str) -> crate::ApiRequest<'a, EmailMessage> {
        self.client.op_data(
            http::Method::GET,
            format!("/email_messages/{}", crate::transport::pct(id)),
        )
    }
}

/// Generated from the OpenAPI schema for `AttachmentRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AttachmentRequest {
    /// Attachment content, typically Base64-encoded. Defaults to empty string when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// MIME content type. Defaults to "application/octet-stream" when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    /// Attachment filename. Defaults to "attachment" when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
}

/// Generated from the OpenAPI schema for `AttachmentResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AttachmentResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
}

/// Generated from the OpenAPI schema for `CreateEmailBatchRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateEmailBatchRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messages: Option<Vec<CreateEmailRequest>>,
    /// Applies sandbox mode to all messages in the batch. Overrides any per-message sandbox_mode in the messages array.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sandbox_mode: Option<bool>,
}

/// Generated from the OpenAPI schema for `CreateEmailRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateEmailRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<AttachmentRequest>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bcc: Option<Vec<EmailAddressInput>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cc: Option<Vec<EmailAddressInput>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<EmailAddressInput>,
    /// Optional display name for string `from`; overrides `from.name` when provided.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_name: Option<String>,
    /// Optional unsubscribe group ID. Associates the message with an unsubscribe group for group-scoped suppression handling.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    /// Custom email headers. Write-only; not returned in responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// HTML email body. Write-only; not returned in responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html_body: Option<String>,
    /// Client-provided key for idempotent create semantics.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// When true, bypasses suppression checks for overridable blocks. Requires the `email:override` API key scope. Overrides are audited. Non-overridable suppressions (hard bounces, spam complaints, invalid addresses) cannot be bypassed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignore_suppression: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline_css: Option<bool>,
    /// Custom metadata. Write-only; not returned in responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Reply-to address. If provided as an object with a name, only the email is stored; the name is ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<EmailAddressInput>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sandbox_mode: Option<bool>,
    /// Future ISO 8601 time to schedule sending. Invalid or past timestamps are silently ignored and the email is sent immediately.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_at: Option<String>,
    /// Required unless `template_id` is supplied. When using a template, the template's subject is rendered; if the template has no subject or renders empty, the request returns 400.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Tags for categorization. Write-only; not returned in responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    /// Variables for Liquid template rendering. Non-object values may cause a 422 validation error on message creation, but are silently treated as an empty object for template rendering.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_variables: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Plain text email body. Write-only; not returned in responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_body: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<EmailAddressArrayInput>,
}

/// Generated from the OpenAPI schema for `EmailAddress`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailAddress {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type EmailAddressArrayInput = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type EmailAddressInput = serde_json::Value;

crate::open_enum! {
    /// Values of `EmailEventType` (open enum).
    pub enum EmailEventType {
        /// `queued`.
        Queued => "queued",
        /// `deferred`.
        Deferred => "deferred",
        /// `scheduled`.
        Scheduled => "scheduled",
        /// `cancelled`.
        Cancelled => "cancelled",
        /// `sandbox`.
        Sandbox => "sandbox",
        /// `sending`.
        Sending => "sending",
        /// `sent`.
        Sent => "sent",
        /// `failed`.
        Failed => "failed",
        /// `delivered`.
        Delivered => "delivered",
        /// `bounced`.
        Bounced => "bounced",
        /// `complained`.
        Complained => "complained",
        /// `rejected`.
        Rejected => "rejected",
        /// `opened`.
        Opened => "opened",
        /// `clicked`.
        Clicked => "clicked",
        /// `unsubscribed`.
        Unsubscribed => "unsubscribed",
    }
}

/// Generated from the OpenAPI schema for `EmailMessage`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailMessage {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<AttachmentResponse>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bcc: Option<Vec<EmailAddress>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cc: Option<Vec<EmailAddress>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<MessageEvent>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<EmailAddress>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// Present when true in the immediate create response. Not persisted; absent on subsequent GET requests.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline_css: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inserted_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<EmailMessageRecordType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
    /// Present when sandbox mode was used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sandbox: Option<bool>,
    /// Present when a send_at value was stored. Persists even after the scheduled send has been processed or cancelled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<EmailMessageStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Present when one or more recipients were suppressed at send time. Each entry lists the suppressed recipient, reason, scope, and whether the block was overridable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suppressed: Option<Vec<EmailMessageSuppressedItem>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_variables: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<Vec<EmailAddress>>,
}

crate::open_enum! {
    /// Values of `EmailMessageRecordType` (open enum).
    pub enum EmailMessageRecordType {
        /// `email_message`.
        EmailMessage => "email_message",
    }
}

crate::open_enum! {
    /// Current status of an email message. Lifecycle statuses (queued, scheduled, etc.) are set on creation. Delivery statuses (delivered, bounced, etc.) are updated by delivery event consumers.
    pub enum EmailMessageStatus {
        /// `queued`.
        Queued => "queued",
        /// `scheduled`.
        Scheduled => "scheduled",
        /// `cancelled`.
        Cancelled => "cancelled",
        /// `sandbox`.
        Sandbox => "sandbox",
        /// `sending`.
        Sending => "sending",
        /// `sent`.
        Sent => "sent",
        /// `failed`.
        Failed => "failed",
        /// `deferred`.
        Deferred => "deferred",
        /// `delivered`.
        Delivered => "delivered",
        /// `bounced`.
        Bounced => "bounced",
        /// `complained`.
        Complained => "complained",
        /// `rejected`.
        Rejected => "rejected",
        /// `opened`.
        Opened => "opened",
        /// `clicked`.
        Clicked => "clicked",
        /// `unsubscribed`.
        Unsubscribed => "unsubscribed",
    }
}

/// Generated from the OpenAPI schema for `EmailMessageSuppressedItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailMessageSuppressedItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub override_allowed: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListEmailMessageEventsParams {
    /// Number of results to return. Defaults to 25; maximum is 100. Invalid values are clamped to the valid range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Opaque URL-safe Base64 cursor returned by a previous list response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_cursor: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListEmailMessagesParams {
    /// Number of results to return. Defaults to 25; maximum is 100. Invalid values are clamped to the valid range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Opaque URL-safe Base64 cursor returned by a previous list response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_cursor: Option<String>,
}

/// Generated from the OpenAPI schema for `MessageEvent`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MessageEvent {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occurred_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<EmailEventType>,
}
