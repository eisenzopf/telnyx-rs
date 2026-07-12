//! `Number Portout` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Number Portout` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct NumberPortoutApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> NumberPortoutApi<'a> {
    /// List all port-out events
    ///
    /// `GET /portouts/events`
    pub fn list_portout_events(
        &self,
        params: ListPortoutEventsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortoutEvent>> {
        self.client
            .op_body(http::Method::GET, "/portouts/events")
            .query(&params)
    }

    /// Show a port-out event
    ///
    /// `GET /portouts/events/{id}`
    pub fn show_portout_event(&self, id: &str) -> crate::ApiRequest<'a, PortoutEvent> {
        self.client.op_data(
            http::Method::GET,
            format!("/portouts/events/{}", crate::transport::pct(id)),
        )
    }

    /// Republish a port-out event
    ///
    /// `POST /portouts/events/{id}/republish`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn republish_portout_event(&self, id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::POST,
            format!("/portouts/events/{}/republish", crate::transport::pct(id)),
        )
    }

    /// List eligible port-out rejection codes for a specific order
    ///
    /// `GET /portouts/rejections/{portout_id}`
    pub fn list_portout_rejections(
        &self,
        portout_id: &str,
        params: ListPortoutRejectionsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortoutRejection>> {
        self.client
            .op_body(
                http::Method::GET,
                format!("/portouts/rejections/{}", crate::transport::pct(portout_id)),
            )
            .query(&params)
    }

    /// List port-out related reports
    ///
    /// `GET /portouts/reports`
    pub fn list_portout_reports(
        &self,
        params: ListPortoutReportsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortoutReport>> {
        self.client
            .op_body(http::Method::GET, "/portouts/reports")
            .query(&params)
    }

    /// Create a port-out related report
    ///
    /// `POST /portouts/reports`
    pub fn create_portout_report(&self) -> crate::ApiRequest<'a, PortoutReport> {
        self.client.op_data(http::Method::POST, "/portouts/reports")
    }

    /// Retrieve a report
    ///
    /// `GET /portouts/reports/{id}`
    pub fn get_portout_report(&self, id: &str) -> crate::ApiRequest<'a, PortoutReport> {
        self.client.op_data(
            http::Method::GET,
            format!("/portouts/reports/{}", crate::transport::pct(id)),
        )
    }

    /// List all comments for a portout request
    ///
    /// `GET /portouts/{id}/comments`
    pub fn find_portout_comments(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortoutComment>> {
        self.client.op_body(
            http::Method::GET,
            format!("/portouts/{}/comments", crate::transport::pct(id)),
        )
    }

    /// Create a comment on a portout request
    ///
    /// `POST /portouts/{id}/comments`
    pub fn post_port_request_comment(
        &self,
        id: &str,
        body: PostPortRequestCommentBody,
    ) -> crate::ApiRequest<'a, PortoutComment> {
        self.client
            .op_data(
                http::Method::POST,
                format!("/portouts/{}/comments", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// List supporting documents on a portout request
    ///
    /// `GET /portouts/{id}/supporting_documents`
    pub fn get_port_request_supporting_documents(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortOutSupportingDocument>> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/portouts/{}/supporting_documents",
                crate::transport::pct(id)
            ),
        )
    }

    /// Create a list of supporting documents on a portout request
    ///
    /// `POST /portouts/{id}/supporting_documents`
    pub fn post_port_request_supporting_documents(
        &self,
        id: &str,
        body: PostPortRequestSupportingDocumentsBody,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortOutSupportingDocument>> {
        self.client
            .op_body(
                http::Method::POST,
                format!(
                    "/portouts/{}/supporting_documents",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }

    /// Update Status
    ///
    /// `PATCH /portouts/{id}/{status}`
    pub fn update_portout_status(
        &self,
        id: &str,
        status: &str,
        body: UpdatePortoutStatusBody,
    ) -> crate::ApiRequest<'a, PortoutDetails> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!(
                    "/portouts/{}/{}",
                    crate::transport::pct(id),
                    crate::transport::pct(status)
                ),
            )
            .json(&body)
    }
}

/// The parameters for generating a port-outs CSV report.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ExportPortoutsCsvReport {
    /// The filters to apply to the export port-out CSV report.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<ExportPortoutsCsvReportFilters>,
}

/// The filters to apply to the export port-out CSV report.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ExportPortoutsCsvReportFilters {
    /// The date and time the port-out was created after.
    #[serde(rename = "created_at__gt", skip_serializing_if = "Option::is_none")]
    pub created_at_gt: Option<String>,
    /// The date and time the port-out was created before.
    #[serde(rename = "created_at__lt", skip_serializing_if = "Option::is_none")]
    pub created_at_lt: Option<String>,
    /// The customer reference of the port-outs to include in the report.
    #[serde(
        rename = "customer_reference__in",
        skip_serializing_if = "Option::is_none"
    )]
    pub customer_reference_in: Option<Vec<String>>,
    /// The end user name of the port-outs to include in the report.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_user_name: Option<String>,
    /// A list of phone numbers that the port-outs phone numbers must overlap with.
    #[serde(
        rename = "phone_numbers__overlaps",
        skip_serializing_if = "Option::is_none"
    )]
    pub phone_numbers_overlaps: Option<Vec<String>>,
    /// The status of the port-outs to include in the report.
    #[serde(rename = "status__in", skip_serializing_if = "Option::is_none")]
    pub status_in: Option<Vec<ExportPortoutsCsvReportFiltersStatusInItem>>,
}

crate::open_enum! {
    /// Values of `ExportPortoutsCsvReportFiltersStatusInItem` (open enum).
    pub enum ExportPortoutsCsvReportFiltersStatusInItem {
        /// `pending`.
        Pending => "pending",
        /// `authorized`.
        Authorized => "authorized",
        /// `ported`.
        Ported => "ported",
        /// `rejected`.
        Rejected => "rejected",
        /// `rejected-pending`.
        RejectedPending => "rejected-pending",
        /// `canceled`.
        Canceled => "canceled",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortoutEventsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListPortoutEventsParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[event_type\], filter\[portout_id\], filter\[created_at\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListPortoutEventsParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListPortoutEventsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortoutEventsParamsFilter {
    /// Filter by created_at date range using nested operations
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<ListPortoutEventsParamsFilterCreatedAt>,
    /// Filter by event type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_type: Option<ListPortoutEventsParamsFilterEventType>,
    /// Filter by port-out order ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub portout_id: Option<String>,
}

/// Filter by created_at date range using nested operations
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortoutEventsParamsFilterCreatedAt {
    /// Filter by created at greater than or equal to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<chrono::DateTime<chrono::Utc>>,
    /// Filter by created at less than or equal to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<chrono::DateTime<chrono::Utc>>,
}

crate::open_enum! {
    /// Filter by event type.
    pub enum ListPortoutEventsParamsFilterEventType {
        /// `portout.status_changed`.
        PortoutStatusChanged => "portout.status_changed",
        /// `portout.new_comment`.
        PortoutNewComment => "portout.new_comment",
        /// `portout.foc_date_changed`.
        PortoutFocDateChanged => "portout.foc_date_changed",
    }
}

/// Generated from the OpenAPI schema for `ListPortoutEventsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortoutEventsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortoutRejectionsParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[code\], filter\[code\]\[in\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListPortoutRejectionsParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListPortoutRejectionsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortoutRejectionsParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<serde_json::Value>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortoutReportsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListPortoutReportsParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[report_type\], filter\[status\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListPortoutReportsParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListPortoutReportsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortoutReportsParamsFilter {
    /// Filter reports of a specific type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_type: Option<ListPortoutReportsParamsFilterReportType>,
    /// Filter reports of a specific status
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListPortoutReportsParamsFilterStatus>,
}

crate::open_enum! {
    /// Filter reports of a specific type
    pub enum ListPortoutReportsParamsFilterReportType {
        /// `export_portouts_csv`.
        ExportPortoutsCsv => "export_portouts_csv",
    }
}

crate::open_enum! {
    /// Filter reports of a specific status
    pub enum ListPortoutReportsParamsFilterStatus {
        /// `pending`.
        Pending => "pending",
        /// `completed`.
        Completed => "completed",
    }
}

/// Generated from the OpenAPI schema for `ListPortoutReportsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortoutReportsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `PortOutSupportingDocument`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortOutSupportingDocument {
    /// Supporting document creation timestamp in ISO 8601 format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the associated document
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Identifies the associated port request
    #[serde(skip_serializing_if = "Option::is_none")]
    pub portout_id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Identifies the type of the document
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<PortOutSupportingDocumentType>,
    /// Supporting document last changed timestamp in ISO 8601 format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Identifies the type of the document
    pub enum PortOutSupportingDocumentType {
        /// `loa`.
        Loa => "loa",
        /// `invoice`.
        Invoice => "invoice",
    }
}

/// Generated from the OpenAPI schema for `PortoutComment`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortoutComment {
    /// Comment body
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// Comment creation timestamp in ISO 8601 format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Identifies the associated port request
    #[serde(skip_serializing_if = "Option::is_none")]
    pub portout_id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Identifies the user who created the comment. Will be null if created by Telnyx Admin
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

/// Generated from the OpenAPI schema for `PortoutDetails`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortoutDetails {
    /// Is true when the number is already ported
    #[serde(skip_serializing_if = "Option::is_none")]
    pub already_ported: Option<bool>,
    /// Name of person authorizing the porting order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorized_name: Option<String>,
    /// Carrier the number will be ported out to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub carrier_name: Option<String>,
    /// City or municipality of billing address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// ISO 8601 formatted date of when the portout was created
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// The current carrier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_carrier: Option<String>,
    /// Person name or company name requesting the port
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_user_name: Option<String>,
    /// ISO 8601 formatted Date/Time of the FOC date
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foc_date: Option<String>,
    /// Indicates whether messaging services should be maintained with Telnyx after the port out completes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_messaging: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// ISO 8601 formatted date of when the portout was created
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inserted_at: Option<String>,
    /// The Local Service Request
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lsr: Option<Vec<String>>,
    /// Phone numbers associated with this portout
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<String>>,
    /// Port order number assigned by the carrier the number will be ported out to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pon: Option<String>,
    /// The reason why the order is being rejected by the user. If the order is authorized, this field can be left null
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The rejection code for one of the valid rejections to reject a port out order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rejection_code: Option<i64>,
    /// ISO 8601 formatted Date/Time of the user requested FOC date
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requested_foc_date: Option<String>,
    /// First line of billing address (street address)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_address: Option<String>,
    /// New service provider spid
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spid: Option<String>,
    /// State, province, or similar of billing address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Status of portout request
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<PortoutDetailsStatus>,
    /// A key to reference this port out request when contacting Telnyx customer support
    #[serde(skip_serializing_if = "Option::is_none")]
    pub support_key: Option<String>,
    /// ISO 8601 formatted date of when the portout was last updated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Identifies the user (or organization) who requested the port out
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// Telnyx partner providing network coverage
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vendor: Option<String>,
    /// Postal Code of billing address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zip: Option<String>,
}

crate::open_enum! {
    /// Status of portout request
    pub enum PortoutDetailsStatus {
        /// `pending`.
        Pending => "pending",
        /// `authorized`.
        Authorized => "authorized",
        /// `ported`.
        Ported => "ported",
        /// `rejected`.
        Rejected => "rejected",
        /// `rejected-pending`.
        RejectedPending => "rejected-pending",
        /// `canceled`.
        Canceled => "canceled",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type PortoutEvent = serde_json::Value;

/// Generated from the OpenAPI schema for `PortoutRejection`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortoutRejection {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason_required: Option<bool>,
}

/// Generated from the OpenAPI schema for `PortoutReport`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortoutReport {
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the document that was uploaded when report was generated. This field is only populated when the report is under completed status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_id: Option<String>,
    /// Uniquely identifies the report.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<ExportPortoutsCsvReport>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Identifies the type of report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_type: Option<PortoutReportReportType>,
    /// The current status of the report generation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<PortoutReportStatus>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Identifies the type of report
    pub enum PortoutReportReportType {
        /// `export_portouts_csv`.
        ExportPortoutsCsv => "export_portouts_csv",
    }
}

crate::open_enum! {
    /// The current status of the report generation.
    pub enum PortoutReportStatus {
        /// `pending`.
        Pending => "pending",
        /// `completed`.
        Completed => "completed",
    }
}

/// Generated from the OpenAPI schema for `PostPortRequestCommentBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PostPortRequestCommentBody {
    /// Comment to post on this portout request
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

/// Generated from the OpenAPI schema for `PostPortRequestSupportingDocumentsBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PostPortRequestSupportingDocumentsBody {
    /// List of supporting documents parameters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents: Option<Vec<PostPortRequestSupportingDocumentsBodyDocumentsItem>>,
}

/// Generated from the OpenAPI schema for `PostPortRequestSupportingDocumentsBodyDocumentsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PostPortRequestSupportingDocumentsBodyDocumentsItem {
    /// Identifies the associated document
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_id: Option<String>,
    /// Identifies the type of the document
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<PostPortRequestSupportingDocumentsBodyDocumentsItemType>,
}

crate::open_enum! {
    /// Identifies the type of the document
    pub enum PostPortRequestSupportingDocumentsBodyDocumentsItemType {
        /// `loa`.
        Loa => "loa",
        /// `invoice`.
        Invoice => "invoice",
    }
}

/// Generated from the OpenAPI schema for `UpdatePortoutStatusBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdatePortoutStatusBody {
    /// Indicates whether messaging services should be maintained with Telnyx after the port out completes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_messaging: Option<bool>,
    /// Provide a reason if rejecting the port out request
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}
