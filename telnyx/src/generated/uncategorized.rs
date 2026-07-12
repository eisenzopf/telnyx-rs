//! `Uncategorized` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Uncategorized` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct UncategorizedApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> UncategorizedApi<'a> {
    /// Get monthly charges breakdown
    ///
    /// `GET /charges_breakdown`
    pub fn get_monthly_charges_breakdown(
        &self,
        params: GetMonthlyChargesBreakdownParams,
    ) -> crate::ApiRequest<'a, BreakdownData> {
        self.client
            .op_data(http::Method::GET, "/charges_breakdown")
            .query(&params)
    }

    /// Get monthly charges summary
    ///
    /// `GET /charges_summary`
    pub fn get_monthly_charges_summary(
        &self,
        params: GetMonthlyChargesSummaryParams,
    ) -> crate::ApiRequest<'a, SummaryAndTotal> {
        self.client
            .op_data(http::Method::GET, "/charges_summary")
            .query(&params)
    }

    /// List invoices
    ///
    /// `GET /invoices`
    pub fn list_invoices(
        &self,
        params: ListInvoicesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<Invoice>> {
        self.client
            .op_body(http::Method::GET, "/invoices")
            .query(&params)
    }

    /// Get invoice by ID
    ///
    /// `GET /invoices/{id}`
    pub fn get_invoice_by_id(
        &self,
        id: &str,
        params: GetInvoiceByIdParams,
    ) -> crate::ApiRequest<'a, InvoiceDetail> {
        self.client
            .op_data(
                http::Method::GET,
                format!("/invoices/{}", crate::transport::pct(id)),
            )
            .query(&params)
    }
}

/// Generated from the OpenAPI schema for `AdjustmentLine`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AdjustmentLine {
    /// Adjustment amount as decimal string
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    /// Description of the adjustment
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Date when the adjustment occurred
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_date: Option<String>,
}

/// Generated from the OpenAPI schema for `BreakdownData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BreakdownData {
    /// Currency code
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// End date of the breakdown period
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// List of phone number charge breakdowns
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results: Option<Vec<NumberBreakdownResult>>,
    /// Start date of the breakdown period
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// User email address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_email: Option<String>,
    /// User identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetInvoiceByIdParams {
    /// Invoice action
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<GetInvoiceByIdParamsAction>,
}

crate::open_enum! {
    /// Values of `GetInvoiceByIdParamsAction` (open enum).
    pub enum GetInvoiceByIdParamsAction {
        /// `json`.
        Json => "json",
        /// `link`.
        Link => "link",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetMonthlyChargesBreakdownParams {
    /// Start date for the charges breakdown in ISO date format (YYYY-MM-DD)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// End date for the charges breakdown in ISO date format (YYYY-MM-DD). If not provided, defaults to start_date + 1 month. The date is exclusive, data for the end_date itself is not included in the report. The interval between start_date and end_date cannot exceed 31 days.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// Response format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<GetMonthlyChargesBreakdownParamsFormat>,
}

crate::open_enum! {
    /// Values of `GetMonthlyChargesBreakdownParamsFormat` (open enum).
    pub enum GetMonthlyChargesBreakdownParamsFormat {
        /// `json`.
        Json => "json",
        /// `csv`.
        Csv => "csv",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetMonthlyChargesSummaryParams {
    /// Start date for the charges summary in ISO date format (YYYY-MM-DD)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// End date for the charges summary in ISO date format (YYYY-MM-DD). The date is exclusive, data for the end_date itself is not included in the report. The interval between start_date and end_date cannot exceed 31 days.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
}

/// Generated from the OpenAPI schema for `Invoice`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Invoice {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Generated from the OpenAPI schema for `InvoiceDetail`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InvoiceDetail {
    /// Present only if the query parameter `action=link` is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub download_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListInvoicesParams {
    /// Specifies the sort order for results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListInvoicesParamsSort>,
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListInvoicesParamsPage>,
}

/// Generated from the OpenAPI schema for `ListInvoicesParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListInvoicesParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

crate::open_enum! {
    /// Values of `ListInvoicesParamsSort` (open enum).
    pub enum ListInvoicesParamsSort {
        /// `period_start`.
        PeriodStart => "period_start",
    }
}

/// Generated from the OpenAPI schema for `NumberBreakdownResult`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NumberBreakdownResult {
    /// Type of charge for the number
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charge_type: Option<String>,
    /// Email address of the service owner
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_owner_email: Option<String>,
    /// User ID of the service owner
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_owner_user_id: Option<String>,
    /// List of services associated with this number
    #[serde(skip_serializing_if = "Option::is_none")]
    pub services: Option<Vec<ServiceDetail>>,
    /// Phone number
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tn: Option<String>,
}

/// Generated from the OpenAPI schema for `ServiceDetail`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ServiceDetail {
    /// Cost per unit as decimal string
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<String>,
    /// Type of cost (MRC or OTC)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_type: Option<String>,
    /// Service name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Generated from the OpenAPI schema for `Summary`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Summary {
    /// List of billing adjustments
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adjustments: Option<Vec<AdjustmentLine>>,
    /// List of charge summary lines
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lines: Option<Vec<SummaryLine>>,
}

/// Generated from the OpenAPI schema for `SummaryAndTotal`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SummaryAndTotal {
    /// Currency code
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// End date of the summary period
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// Start date of the summary period
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<Summary>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<TotalSummary>,
    /// User email address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_email: Option<String>,
    /// User identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type SummaryLine = serde_json::Value;

/// Generated from the OpenAPI schema for `TotalSummary`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TotalSummary {
    /// Total credits as decimal string
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credits: Option<String>,
    /// Total existing monthly recurring charges as decimal string
    #[serde(skip_serializing_if = "Option::is_none")]
    pub existing_mrc: Option<String>,
    /// Grand total of all charges as decimal string
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grand_total: Option<String>,
    /// Ledger adjustments as decimal string
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ledger_adjustments: Option<String>,
    /// Total new monthly recurring charges as decimal string
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_mrc: Option<String>,
    /// Total new one-time charges as decimal string
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_otc: Option<String>,
    /// Other charges as decimal string
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other: Option<String>,
}
