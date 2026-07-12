//! `Email Unsubscribe Groups` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Email Unsubscribe Groups` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct EmailUnsubscribeGroupsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> EmailUnsubscribeGroupsApi<'a> {
    /// List unsubscribe groups
    ///
    /// `GET /email_unsubscribe_groups`
    pub fn list_unsubscribe_groups(
        &self,
        params: ListUnsubscribeGroupsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<UnsubscribeGroup>> {
        self.client
            .op_body(http::Method::GET, "/email_unsubscribe_groups")
            .query(&params)
    }

    /// Create an unsubscribe group
    ///
    /// `POST /email_unsubscribe_groups`
    pub fn create_unsubscribe_group(
        &self,
        body: CreateUnsubscribeGroupRequest,
    ) -> crate::ApiRequest<'a, UnsubscribeGroup> {
        self.client
            .op_data(http::Method::POST, "/email_unsubscribe_groups")
            .json(&body)
    }

    /// Retrieve an unsubscribe group
    ///
    /// `GET /email_unsubscribe_groups/{id}`
    pub fn show_unsubscribe_group(&self, id: &str) -> crate::ApiRequest<'a, UnsubscribeGroup> {
        self.client.op_data(
            http::Method::GET,
            format!("/email_unsubscribe_groups/{}", crate::transport::pct(id)),
        )
    }

    /// Update an unsubscribe group
    ///
    /// `PATCH /email_unsubscribe_groups/{id}`
    pub fn update_unsubscribe_group(
        &self,
        id: &str,
        body: UpdateUnsubscribeGroupRequest,
    ) -> crate::ApiRequest<'a, UnsubscribeGroup> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/email_unsubscribe_groups/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete an unsubscribe group
    ///
    /// `DELETE /email_unsubscribe_groups/{id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_unsubscribe_group(
        &self,
        id: &str,
        params: DeleteUnsubscribeGroupParams,
    ) -> crate::ApiRequest<'a, ()> {
        self.client
            .op_empty(
                http::Method::DELETE,
                format!("/email_unsubscribe_groups/{}", crate::transport::pct(id)),
            )
            .query(&params)
    }

    /// List suppressions in a group
    ///
    /// `GET /email_unsubscribe_groups/{id}/suppressions`
    pub fn list_group_suppressions(
        &self,
        id: &str,
        params: ListGroupSuppressionsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<EmailBlock>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/email_unsubscribe_groups/{}/suppressions",
                    crate::transport::pct(id)
                ),
            )
            .query(&params)
    }

    /// Add a group suppression
    ///
    /// `POST /email_unsubscribe_groups/{id}/suppressions`
    pub fn add_group_suppression(
        &self,
        id: &str,
        body: AddGroupSuppressionRequest,
    ) -> crate::ApiRequest<'a, EmailBlock> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/email_unsubscribe_groups/{}/suppressions",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }

    /// Remove a group suppression
    ///
    /// `DELETE /email_unsubscribe_groups/{id}/suppressions/{email}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn remove_group_suppression(&self, id: &str, email: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/email_unsubscribe_groups/{}/suppressions/{}",
                crate::transport::pct(id),
                crate::transport::pct(email)
            ),
        )
    }
}

/// Only `to` is read; all other fields are ignored (`reason: unsubscribe`, `source: manual`, `group_id: <group>` are forced).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AddGroupSuppressionRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

/// Generated from the OpenAPI schema for `CreateUnsubscribeGroupRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateUnsubscribeGroupRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct DeleteUnsubscribeGroupParams {
    /// Force-delete a group with active suppressions. Only `"true"` (string) or `true` (bool) are truthy; all other values are false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force: Option<serde_json::Value>,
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

crate::open_enum! {
    /// View-only discriminator.
    pub enum EmailBlockRecordType {
        /// `email_block`.
        EmailBlock => "email_block",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListGroupSuppressionsParams {
    /// Offset page number (≥1, default 1).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Page size (1–100, default 25).
    /// Server default: 25, maximum: 100.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListUnsubscribeGroupsParams {
    /// Offset page number (≥1, default 1).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Page size (1–100, default 25).
    /// Server default: 25, maximum: 100.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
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

/// Generated from the OpenAPI schema for `UnsubscribeGroup`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UnsubscribeGroup {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Always present (not omit-nullable); `null` when unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// View-only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<UnsubscribeGroupRecordType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// View-only.
    pub enum UnsubscribeGroupRecordType {
        /// `email_unsubscribe_group`.
        EmailUnsubscribeGroup => "email_unsubscribe_group",
    }
}

/// Partial update; `account_id`/`id` are immutable.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateUnsubscribeGroupRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
