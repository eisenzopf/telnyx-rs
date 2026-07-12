//! `Email Suppressions` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Email Suppressions` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct EmailSuppressionsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> EmailSuppressionsApi<'a> {
    /// List suppressions
    ///
    /// `GET /email_blocks`
    pub fn list_email_blocks(
        &self,
        params: ListEmailBlocksParams,
    ) -> crate::ApiRequest<'a, serde_json::Value> {
        self.client
            .op_body(http::Method::GET, "/email_blocks")
            .query(&params)
    }

    /// Create a manual suppression
    ///
    /// `POST /email_blocks`
    pub fn create_email_block(
        &self,
        body: CreateEmailBlockRequest,
    ) -> crate::ApiRequest<'a, EmailBlock> {
        self.client
            .op_data(http::Method::POST, "/email_blocks")
            .json(&body)
    }

    /// Export suppressions as CSV
    ///
    /// `GET /email_blocks/export`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn export_email_blocks(
        &self,
        params: ExportEmailBlocksParams,
    ) -> crate::ApiRequest<'a, ()> {
        self.client
            .op_empty(http::Method::GET, "/email_blocks/export")
            .query(&params)
    }

    /// Retrieve a suppression
    ///
    /// `GET /email_blocks/{id}`
    pub fn show_email_block(&self, id: &str) -> crate::ApiRequest<'a, EmailBlock> {
        self.client.op_data(
            http::Method::GET,
            format!("/email_blocks/{}", crate::transport::pct(id)),
        )
    }

    /// Soft-delete a suppression
    ///
    /// `DELETE /email_blocks/{id}`
    pub fn delete_email_block(&self, id: &str) -> crate::ApiRequest<'a, EmailBlock> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/email_blocks/{}", crate::transport::pct(id)),
        )
    }

    /// List audit events for a suppression
    ///
    /// `GET /email_blocks/{id}/events`
    pub fn list_email_block_events(
        &self,
        id: &str,
        params: ListEmailBlockEventsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<EmailBlockEvent>> {
        self.client
            .op_body(
                http::Method::GET,
                format!("/email_blocks/{}/events", crate::transport::pct(id)),
            )
            .query(&params)
    }
}

/// `reason`/`source` are forced to `manual_block`/`manual` (ignored if supplied). `scope` is derived. `bounce_category`/`dsn_code`/`meta`/ `group_id` are not accepted on the public surface.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateEmailBlockRequest {
    /// `null` ⇒ account scope.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    /// Sender address (normalized). `null` ⇒ account/domain scope.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Recipient address (normalized: trim + lower-case).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

/// Suppression record. Schema fields hidden by the view: `account_id`, `bounce_category`, `dsn_code`, `meta`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailBlock {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// `null` ⇒ account scope. Stored on the row; exposed here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    /// `null` ⇒ not address-scope. (schema: from_address)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// `null` ⇒ global; set ⇒ group-scoped opt-out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<Reason>,
    /// View-only discriminator.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<EmailBlockRecordType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<Scope>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<Status>,
    /// Normalized recipient. (schema: to_address)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `EmailBlockEvent`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailBlockEvent {
    /// Free-text (`user_id`/`org_id`/`api_key`/`dev_bypass`/`system`/`manual`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_type: Option<EmailBlockEventEventType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// `null` when the schema field is nil (the context usually sets it to `{}`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occurred_at: Option<String>,
    /// Free-text snapshot of the block's reason at event time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// View-only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<EmailBlockEventRecordType>,
    /// Free-text snapshot of the block's source at event time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

crate::open_enum! {
    /// Values of `EmailBlockEventEventType` (open enum).
    pub enum EmailBlockEventEventType {
        /// `created`.
        Created => "created",
        /// `removed`.
        Removed => "removed",
        /// `expired`.
        Expired => "expired",
        /// `override_used`.
        OverrideUsed => "override_used",
    }
}

crate::open_enum! {
    /// View-only.
    pub enum EmailBlockEventRecordType {
        /// `email_block_event`.
        EmailBlockEvent => "email_block_event",
    }
}

crate::open_enum! {
    /// View-only discriminator.
    pub enum EmailBlockRecordType {
        /// `email_block`.
        EmailBlock => "email_block",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ExportEmailBlocksParams {
    /// Sort field. Leading `-` = desc; only `created_at` is sortable. Default `-created_at`. `--` is an error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ExportEmailBlocksParamsSort>,
    /// Offset page number (≥1, default 1).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Page size (1–100, default 25).
    /// Server default: 25, maximum: 100.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Exact-match filter on reason.
    #[serde(rename = "filter[reason]", skip_serializing_if = "Option::is_none")]
    pub filter_reason: Option<Reason>,
    /// Exact-match filter on domain_id (UUID).
    #[serde(rename = "filter[domain_id]", skip_serializing_if = "Option::is_none")]
    pub filter_domain_id: Option<String>,
    /// `created_at \> value` (ISO 8601).
    #[serde(
        rename = "filter[created_after]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_created_after: Option<chrono::DateTime<chrono::Utc>>,
    /// `created_at \< value` (ISO 8601).
    #[serde(
        rename = "filter[created_before]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_created_before: Option<chrono::DateTime<chrono::Utc>>,
}

crate::open_enum! {
    /// Values of `ExportEmailBlocksParamsSort` (open enum).
    pub enum ExportEmailBlocksParamsSort {
        /// `created_at`.
        CreatedAt => "created_at",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListEmailBlockEventsParams {
    /// Offset page number (≥1, default 1).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Page size (default 50, max 100).
    /// Server default: 50, maximum: 100.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListEmailBlocksParams {
    /// Offset page number (≥1, default 1).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Page size (1–100, default 25).
    /// Server default: 25, maximum: 100.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Opaque cursor (`Base.url_encode64` of `{"created_at","id"}`). Cursor mode; mutually exclusive with `page[number]` and `page[before]`.
    #[serde(rename = "page[after]", skip_serializing_if = "Option::is_none")]
    pub page_after: Option<String>,
    /// Opaque cursor (see `page[after]`). Mutually exclusive with `page[after]` and `page[number]`.
    #[serde(rename = "page[before]", skip_serializing_if = "Option::is_none")]
    pub page_before: Option<String>,
    /// Sort field. Leading `-` = desc; only `created_at` is sortable. Default `-created_at`. `--` is an error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListEmailBlocksParamsSort>,
    /// Exact-match filter on reason.
    #[serde(rename = "filter[reason]", skip_serializing_if = "Option::is_none")]
    pub filter_reason: Option<Reason>,
    /// Exact-match filter on domain_id (UUID).
    #[serde(rename = "filter[domain_id]", skip_serializing_if = "Option::is_none")]
    pub filter_domain_id: Option<String>,
    /// `created_at \> value` (ISO 8601).
    #[serde(
        rename = "filter[created_after]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_created_after: Option<chrono::DateTime<chrono::Utc>>,
    /// `created_at \< value` (ISO 8601).
    #[serde(
        rename = "filter[created_before]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_created_before: Option<chrono::DateTime<chrono::Utc>>,
}

crate::open_enum! {
    /// Values of `ListEmailBlocksParamsSort` (open enum).
    pub enum ListEmailBlocksParamsSort {
        /// `created_at`.
        CreatedAt => "created_at",
    }
}

crate::open_enum! {
    /// Values of `Reason` (open enum).
    pub enum Reason {
        /// `hard_bounce`.
        HardBounce => "hard_bounce",
        /// `spam_complaint`.
        SpamComplaint => "spam_complaint",
        /// `unsubscribe`.
        Unsubscribe => "unsubscribe",
        /// `invalid`.
        Invalid => "invalid",
        /// `manual_block`.
        ManualBlock => "manual_block",
    }
}

crate::open_enum! {
    /// Derived server-side from `domain_id`/`from`; never trusted from the caller.
    pub enum Scope {
        /// `account`.
        Account => "account",
        /// `domain`.
        Domain => "domain",
        /// `address`.
        Address => "address",
    }
}

crate::open_enum! {
    /// Values of `Source` (open enum).
    pub enum Source {
        /// `feedback`.
        Feedback => "feedback",
        /// `manual`.
        Manual => "manual",
        /// `import`.
        Import => "import",
        /// `system`.
        System => "system",
    }
}

crate::open_enum! {
    /// Values of `Status` (open enum).
    pub enum Status {
        /// `active`.
        Active => "active",
        /// `expired`.
        Expired => "expired",
        /// `removed`.
        Removed => "removed",
    }
}
