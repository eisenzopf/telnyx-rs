//! `Audit Logs` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Audit Logs` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct AuditLogsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> AuditLogsApi<'a> {
    /// List Audit Logs
    ///
    /// `GET /audit_events`
    pub fn list_audit_logs(
        &self,
        params: ListAuditLogsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<AuditLog>> {
        self.client
            .op_body(http::Method::GET, "/audit_events")
            .query(&params)
    }
}

/// Details of the changes made to a resource.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AuditEventChanges {
    /// The name of the field that was changed. May use the dot notation to indicate nested fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    /// The previous value of the field. Can be any JSON type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<serde_json::Value>,
    /// The new value of the field. Can be any JSON type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<serde_json::Value>,
}

/// Generated from the OpenAPI schema for `AuditLog`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AuditLog {
    /// An alternate identifier for a resource which may be considered unique enough to identify the resource but is not the primary identifier for the resource. For example, this field could be used to store the phone number value for a phone number when the primary database identifier is a separate distin…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alternate_resource_id: Option<String>,
    /// Indicates if the change was made by Telnyx on your behalf, the organization owner, a member of your organization, or in the case of managed accounts, the account manager.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_made_by: Option<AuditLogChangeMadeBy>,
    /// The type of change that occurred.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_type: Option<String>,
    /// Details of the changes made to the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changes: Option<Vec<AuditEventChanges>>,
    /// ISO 8601 formatted date indicating when the change occurred.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Unique identifier for the audit log entry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Unique identifier for the organization that owns the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_id: Option<String>,
    /// The type of the resource being audited.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Unique identifier for the resource that was changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_id: Option<String>,
    /// Unique identifier for the user who made the change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

crate::open_enum! {
    /// Indicates if the change was made by Telnyx on your behalf, the organization owner, a member of your organization, or in the case of managed accounts, the account manager.
    pub enum AuditLogChangeMadeBy {
        /// `telnyx`.
        Telnyx => "telnyx",
        /// `account_manager`.
        AccountManager => "account_manager",
        /// `account_owner`.
        AccountOwner => "account_owner",
        /// `organization_member`.
        OrganizationMember => "organization_member",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListAuditLogsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListAuditLogsParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[created_before\], filter\[created_after\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListAuditLogsParamsFilter>,
    /// Set the order of the results by the creation date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListAuditLogsParamsSort>,
}

/// Generated from the OpenAPI schema for `ListAuditLogsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListAuditLogsParamsFilter {
    /// Filter for audit events created after a specific date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_after: Option<chrono::DateTime<chrono::Utc>>,
    /// Filter for audit events created before a specific date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_before: Option<chrono::DateTime<chrono::Utc>>,
}

/// Generated from the OpenAPI schema for `ListAuditLogsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListAuditLogsParamsPage {
    /// Page number to load.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// Number of items per page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

crate::open_enum! {
    /// Values of `ListAuditLogsParamsSort` (open enum).
    pub enum ListAuditLogsParamsSort {
        /// `asc`.
        Asc => "asc",
        /// `desc`.
        Desc => "desc",
    }
}
