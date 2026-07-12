//! `Reports` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Reports` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct ReportsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> ReportsApi<'a> {
    /// Create a ledger billing group report
    ///
    /// `POST /ledger_billing_group_reports`
    pub fn create_billing_group_report(
        &self,
        body: NewLedgerBillingGroupReport,
    ) -> crate::ApiRequest<'a, LedgerBillingGroupReport> {
        self.client
            .op_data(http::Method::POST, "/ledger_billing_group_reports")
            .json(&body)
    }

    /// Get a ledger billing group report
    ///
    /// `GET /ledger_billing_group_reports/{id}`
    pub fn get_billing_group_report(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, LedgerBillingGroupReport> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/ledger_billing_group_reports/{}",
                crate::transport::pct(id)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `LedgerBillingGroupReport`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LedgerBillingGroupReport {
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the type of resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Uniquely identifies the organization that owns the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<LedgerBillingGroupReportRecordType>,
    /// External url of the ledger billing group report, if the status is complete
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_url: Option<String>,
    /// Status of the ledger billing group report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<LedgerBillingGroupReportStatus>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Identifies the type of the resource.
    pub enum LedgerBillingGroupReportRecordType {
        /// `ledger_billing_group_report`.
        LedgerBillingGroupReport => "ledger_billing_group_report",
    }
}

crate::open_enum! {
    /// Status of the ledger billing group report
    pub enum LedgerBillingGroupReportStatus {
        /// `pending`.
        Pending => "pending",
        /// `complete`.
        Complete => "complete",
        /// `failed`.
        Failed => "failed",
        /// `deleted`.
        Deleted => "deleted",
    }
}

/// Generated from the OpenAPI schema for `NewLedgerBillingGroupReport`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NewLedgerBillingGroupReport {
    /// Month of the ledger billing group report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub month: Option<i64>,
    /// Year of the ledger billing group report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year: Option<i64>,
}
