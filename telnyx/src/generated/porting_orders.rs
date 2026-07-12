//! `Porting Orders` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Porting Orders` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct PortingOrdersApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> PortingOrdersApi<'a> {
    /// List all porting events
    ///
    /// `GET /porting/events`
    pub fn list_porting_events(
        &self,
        params: ListPortingEventsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortingEvent>> {
        self.client
            .op_body(http::Method::GET, "/porting/events")
            .query(&params)
    }

    /// Show a porting event
    ///
    /// `GET /porting/events/{id}`
    pub fn show_porting_event(&self, id: &str) -> crate::ApiRequest<'a, PortingEvent> {
        self.client.op_data(
            http::Method::GET,
            format!("/porting/events/{}", crate::transport::pct(id)),
        )
    }

    /// Republish a porting event
    ///
    /// `POST /porting/events/{id}/republish`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn republish_porting_event(&self, id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::POST,
            format!("/porting/events/{}/republish", crate::transport::pct(id)),
        )
    }

    /// List LOA configurations
    ///
    /// `GET /porting/loa_configurations`
    pub fn list_loa_configurations(
        &self,
        params: ListLoaConfigurationsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortingLoaConfiguration>> {
        self.client
            .op_body(http::Method::GET, "/porting/loa_configurations")
            .query(&params)
    }

    /// Create a LOA configuration
    ///
    /// `POST /porting/loa_configurations`
    pub fn create_loa_configuration(&self) -> crate::ApiRequest<'a, PortingLoaConfiguration> {
        self.client
            .op_data(http::Method::POST, "/porting/loa_configurations")
    }

    /// Preview the LOA configuration parameters
    ///
    /// `POST /porting/loa_configurations/preview`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn preview_loa_configuration_params(&self) -> crate::ApiRequest<'a, ()> {
        self.client
            .op_empty(http::Method::POST, "/porting/loa_configurations/preview")
    }

    /// Retrieve a LOA configuration
    ///
    /// `GET /porting/loa_configurations/{id}`
    pub fn get_loa_configuration(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, PortingLoaConfiguration> {
        self.client.op_data(
            http::Method::GET,
            format!("/porting/loa_configurations/{}", crate::transport::pct(id)),
        )
    }

    /// Update a LOA configuration
    ///
    /// `PATCH /porting/loa_configurations/{id}`
    pub fn update_loa_configuration(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, PortingLoaConfiguration> {
        self.client.op_data(
            http::Method::PATCH,
            format!("/porting/loa_configurations/{}", crate::transport::pct(id)),
        )
    }

    /// Delete a LOA configuration
    ///
    /// `DELETE /porting/loa_configurations/{id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_loa_configuration(&self, id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!("/porting/loa_configurations/{}", crate::transport::pct(id)),
        )
    }

    /// Preview a LOA configuration
    ///
    /// `GET /porting/loa_configurations/{id}/preview`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn preview_loa_configuration(&self, id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::GET,
            format!(
                "/porting/loa_configurations/{}/preview",
                crate::transport::pct(id)
            ),
        )
    }

    /// List porting related reports
    ///
    /// `GET /porting/reports`
    pub fn list_porting_reports(
        &self,
        params: ListPortingReportsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortingReport>> {
        self.client
            .op_body(http::Method::GET, "/porting/reports")
            .query(&params)
    }

    /// Create a porting related report
    ///
    /// `POST /porting/reports`
    pub fn create_porting_report(&self) -> crate::ApiRequest<'a, PortingReport> {
        self.client.op_data(http::Method::POST, "/porting/reports")
    }

    /// Retrieve a report
    ///
    /// `GET /porting/reports/{id}`
    pub fn get_porting_report(&self, id: &str) -> crate::ApiRequest<'a, PortingReport> {
        self.client.op_data(
            http::Method::GET,
            format!("/porting/reports/{}", crate::transport::pct(id)),
        )
    }

    /// List available carriers in the UK
    ///
    /// `GET /porting/uk_carriers`
    pub fn list_porting_uk_carriers(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortingUkCarrier>> {
        self.client
            .op_body(http::Method::GET, "/porting/uk_carriers")
    }

    /// List all exception types
    ///
    /// `GET /porting_orders/exception_types`
    pub fn list_exception_types(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortingOrdersExceptionType>> {
        self.client
            .op_body(http::Method::GET, "/porting_orders/exception_types")
    }

    /// List all phone number configurations
    ///
    /// `GET /porting_orders/phone_number_configurations`
    pub fn list_phone_number_configurations(
        &self,
        params: ListPhoneNumberConfigurationsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortingPhoneNumberConfiguration>> {
        self.client
            .op_body(
                http::Method::GET,
                "/porting_orders/phone_number_configurations",
            )
            .query(&params)
    }

    /// Create a list of phone number configurations
    ///
    /// `POST /porting_orders/phone_number_configurations`
    pub fn create_phone_number_configurations(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortingPhoneNumberConfiguration>> {
        self.client.op_body(
            http::Method::POST,
            "/porting_orders/phone_number_configurations",
        )
    }

    /// Share a porting order
    ///
    /// `POST /porting_orders/{id}/actions/share`
    pub fn share_porting_order(&self, id: &str) -> crate::ApiRequest<'a, PortingOrderSharingToken> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/porting_orders/{}/actions/share",
                crate::transport::pct(id)
            ),
        )
    }

    /// List all porting activation jobs
    ///
    /// `GET /porting_orders/{id}/activation_jobs`
    pub fn list_porting_order_activation_jobs(
        &self,
        id: &str,
        params: ListPortingOrderActivationJobsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortingOrdersActivationJob>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/porting_orders/{}/activation_jobs",
                    crate::transport::pct(id)
                ),
            )
            .query(&params)
    }

    /// Retrieve a porting activation job
    ///
    /// `GET /porting_orders/{id}/activation_jobs/{activationJobId}`
    pub fn get_porting_orders_activation_job(
        &self,
        id: &str,
        activation_job_id: &str,
    ) -> crate::ApiRequest<'a, PortingOrdersActivationJob> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/porting_orders/{}/activation_jobs/{}",
                crate::transport::pct(id),
                crate::transport::pct(activation_job_id)
            ),
        )
    }

    /// Update a porting activation job
    ///
    /// `PATCH /porting_orders/{id}/activation_jobs/{activationJobId}`
    pub fn update_porting_orders_activation_job(
        &self,
        id: &str,
        activation_job_id: &str,
    ) -> crate::ApiRequest<'a, PortingOrdersActivationJob> {
        self.client.op_data(
            http::Method::PATCH,
            format!(
                "/porting_orders/{}/activation_jobs/{}",
                crate::transport::pct(id),
                crate::transport::pct(activation_job_id)
            ),
        )
    }

    /// List additional documents
    ///
    /// `GET /porting_orders/{id}/additional_documents`
    pub fn list_additional_documents(
        &self,
        id: &str,
        params: ListAdditionalDocumentsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortingAdditionalDocument>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/porting_orders/{}/additional_documents",
                    crate::transport::pct(id)
                ),
            )
            .query(&params)
    }

    /// Create a list of additional documents
    ///
    /// `POST /porting_orders/{id}/additional_documents`
    pub fn create_additional_documents(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortingAdditionalDocument>> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/porting_orders/{}/additional_documents",
                crate::transport::pct(id)
            ),
        )
    }

    /// Delete an additional document
    ///
    /// `DELETE /porting_orders/{id}/additional_documents/{additional_document_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_additional_document(
        &self,
        id: &str,
        additional_document_id: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/porting_orders/{}/additional_documents/{}",
                crate::transport::pct(id),
                crate::transport::pct(additional_document_id)
            ),
        )
    }

    /// List allowed FOC dates
    ///
    /// `GET /porting_orders/{id}/allowed_foc_windows`
    pub fn list_allowed_foc_windows(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortingOrdersAllowedFocWindow>> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/porting_orders/{}/allowed_foc_windows",
                crate::transport::pct(id)
            ),
        )
    }

    /// List all comments of a porting order
    ///
    /// `GET /porting_orders/{id}/comments`
    pub fn list_porting_order_comments(
        &self,
        id: &str,
        params: ListPortingOrderCommentsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortingOrdersComment>> {
        self.client
            .op_body(
                http::Method::GET,
                format!("/porting_orders/{}/comments", crate::transport::pct(id)),
            )
            .query(&params)
    }

    /// Create a comment for a porting order
    ///
    /// `POST /porting_orders/{id}/comments`
    pub fn create_porting_order_comment(
        &self,
        id: &str,
        body: CreatePortingOrderComment,
    ) -> crate::ApiRequest<'a, PortingOrdersComment> {
        self.client
            .op_data(
                http::Method::POST,
                format!("/porting_orders/{}/comments", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Download a porting order loa template
    ///
    /// `GET /porting_orders/{id}/loa_template`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn get_porting_order_loa_template(
        &self,
        id: &str,
        params: GetPortingOrderLoaTemplateParams,
    ) -> crate::ApiRequest<'a, ()> {
        self.client
            .op_empty(
                http::Method::GET,
                format!("/porting_orders/{}/loa_template", crate::transport::pct(id)),
            )
            .query(&params)
    }

    /// List porting order requirements
    ///
    /// `GET /porting_orders/{id}/requirements`
    pub fn list_porting_order_requirements(
        &self,
        id: &str,
        params: ListPortingOrderRequirementsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortingOrderRequirementDetail>> {
        self.client
            .op_body(
                http::Method::GET,
                format!("/porting_orders/{}/requirements", crate::transport::pct(id)),
            )
            .query(&params)
    }

    /// Retrieve the associated V1 sub_request_id and port_request_id
    ///
    /// `GET /porting_orders/{id}/sub_request`
    pub fn get_porting_order_sub_request(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, GetSubRequestByPortingOrder> {
        self.client.op_data(
            http::Method::GET,
            format!("/porting_orders/{}/sub_request", crate::transport::pct(id)),
        )
    }

    /// List verification codes
    ///
    /// `GET /porting_orders/{id}/verification_codes`
    pub fn list_verification_codes(
        &self,
        id: &str,
        params: ListVerificationCodesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortingVerificationCode>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/porting_orders/{}/verification_codes",
                    crate::transport::pct(id)
                ),
            )
            .query(&params)
    }

    /// Send the verification codes
    ///
    /// `POST /porting_orders/{id}/verification_codes/send`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn send_porting_verification_codes(&self, id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::POST,
            format!(
                "/porting_orders/{}/verification_codes/send",
                crate::transport::pct(id)
            ),
        )
    }

    /// Verify the verification code for a list of phone numbers
    ///
    /// `POST /porting_orders/{id}/verification_codes/verify`
    pub fn verify_porting_verification_codes(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortingVerificationCode>> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/porting_orders/{}/verification_codes/verify",
                crate::transport::pct(id)
            ),
        )
    }

    /// List action requirements for a porting order
    ///
    /// `GET /porting_orders/{porting_order_id}/action_requirements`
    pub fn list_porting_action_requirements(
        &self,
        porting_order_id: &str,
        params: ListPortingActionRequirementsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortingActionRequirement>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/porting_orders/{}/action_requirements",
                    crate::transport::pct(porting_order_id)
                ),
            )
            .query(&params)
    }

    /// Initiate an action requirement
    ///
    /// `POST /porting_orders/{porting_order_id}/action_requirements/{id}/initiate`
    pub fn initiate_porting_action_requirement(
        &self,
        porting_order_id: &str,
        id: &str,
    ) -> crate::ApiRequest<'a, PortingActionRequirement> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/porting_orders/{}/action_requirements/{}/initiate",
                crate::transport::pct(porting_order_id),
                crate::transport::pct(id)
            ),
        )
    }

    /// List all associated phone numbers
    ///
    /// `GET /porting_orders/{porting_order_id}/associated_phone_numbers`
    pub fn list_porting_associated_phone_numbers(
        &self,
        porting_order_id: &str,
        params: ListPortingAssociatedPhoneNumbersParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortingAssociatedPhoneNumber>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/porting_orders/{}/associated_phone_numbers",
                    crate::transport::pct(porting_order_id)
                ),
            )
            .query(&params)
    }

    /// Create an associated phone number
    ///
    /// `POST /porting_orders/{porting_order_id}/associated_phone_numbers`
    pub fn create_porting_associated_phone_number(
        &self,
        porting_order_id: &str,
    ) -> crate::ApiRequest<'a, PortingAssociatedPhoneNumber> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/porting_orders/{}/associated_phone_numbers",
                crate::transport::pct(porting_order_id)
            ),
        )
    }

    /// Delete an associated phone number
    ///
    /// `DELETE /porting_orders/{porting_order_id}/associated_phone_numbers/{id}`
    pub fn delete_porting_associated_phone_number(
        &self,
        porting_order_id: &str,
        id: &str,
    ) -> crate::ApiRequest<'a, PortingAssociatedPhoneNumber> {
        self.client.op_data(
            http::Method::DELETE,
            format!(
                "/porting_orders/{}/associated_phone_numbers/{}",
                crate::transport::pct(porting_order_id),
                crate::transport::pct(id)
            ),
        )
    }

    /// List all phone number blocks
    ///
    /// `GET /porting_orders/{porting_order_id}/phone_number_blocks`
    pub fn list_porting_phone_number_blocks(
        &self,
        porting_order_id: &str,
        params: ListPortingPhoneNumberBlocksParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortingPhoneNumberBlock>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/porting_orders/{}/phone_number_blocks",
                    crate::transport::pct(porting_order_id)
                ),
            )
            .query(&params)
    }

    /// Create a phone number block
    ///
    /// `POST /porting_orders/{porting_order_id}/phone_number_blocks`
    pub fn create_porting_phone_number_block(
        &self,
        porting_order_id: &str,
    ) -> crate::ApiRequest<'a, PortingPhoneNumberBlock> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/porting_orders/{}/phone_number_blocks",
                crate::transport::pct(porting_order_id)
            ),
        )
    }

    /// Delete a phone number block
    ///
    /// `DELETE /porting_orders/{porting_order_id}/phone_number_blocks/{id}`
    pub fn delete_porting_phone_number_block(
        &self,
        porting_order_id: &str,
        id: &str,
    ) -> crate::ApiRequest<'a, PortingPhoneNumberBlock> {
        self.client.op_data(
            http::Method::DELETE,
            format!(
                "/porting_orders/{}/phone_number_blocks/{}",
                crate::transport::pct(porting_order_id),
                crate::transport::pct(id)
            ),
        )
    }

    /// List all phone number extensions
    ///
    /// `GET /porting_orders/{porting_order_id}/phone_number_extensions`
    pub fn list_porting_phone_number_extensions(
        &self,
        porting_order_id: &str,
        params: ListPortingPhoneNumberExtensionsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortingPhoneNumberExtension>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/porting_orders/{}/phone_number_extensions",
                    crate::transport::pct(porting_order_id)
                ),
            )
            .query(&params)
    }

    /// Create a phone number extension
    ///
    /// `POST /porting_orders/{porting_order_id}/phone_number_extensions`
    pub fn create_porting_phone_number_extension(
        &self,
        porting_order_id: &str,
    ) -> crate::ApiRequest<'a, PortingPhoneNumberExtension> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/porting_orders/{}/phone_number_extensions",
                crate::transport::pct(porting_order_id)
            ),
        )
    }

    /// Delete a phone number extension
    ///
    /// `DELETE /porting_orders/{porting_order_id}/phone_number_extensions/{id}`
    pub fn delete_porting_phone_number_extension(
        &self,
        porting_order_id: &str,
        id: &str,
    ) -> crate::ApiRequest<'a, PortingPhoneNumberExtension> {
        self.client.op_data(
            http::Method::DELETE,
            format!(
                "/porting_orders/{}/phone_number_extensions/{}",
                crate::transport::pct(porting_order_id),
                crate::transport::pct(id)
            ),
        )
    }

    /// List all porting phone numbers
    ///
    /// `GET /porting_phone_numbers`
    pub fn list_porting_phone_numbers(
        &self,
        params: ListPortingPhoneNumbersParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PortingPhoneNumber>> {
        self.client
            .op_body(http::Method::GET, "/porting_phone_numbers")
            .query(&params)
    }
}

/// Generated from the OpenAPI schema for `CreatePortingOrderComment`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreatePortingOrderComment {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

/// The parameters for generating a porting orders CSV report.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ExportPortingOrdersCsvReport {
    /// The filters to apply to the export porting order CSV report.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<ExportPortingOrdersCsvReportFilters>,
}

/// The filters to apply to the export porting order CSV report.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ExportPortingOrdersCsvReportFilters {
    /// The date and time the porting order was created after.
    #[serde(rename = "created_at__gt", skip_serializing_if = "Option::is_none")]
    pub created_at_gt: Option<String>,
    /// The date and time the porting order was created before.
    #[serde(rename = "created_at__lt", skip_serializing_if = "Option::is_none")]
    pub created_at_lt: Option<String>,
    /// The customer reference of the porting orders to include in the report.
    #[serde(
        rename = "customer_reference__in",
        skip_serializing_if = "Option::is_none"
    )]
    pub customer_reference_in: Option<Vec<String>>,
    /// The status of the porting orders to include in the report.
    #[serde(rename = "status__in", skip_serializing_if = "Option::is_none")]
    pub status_in: Option<Vec<ExportPortingOrdersCsvReportFiltersStatusInItem>>,
}

crate::open_enum! {
    /// Values of `ExportPortingOrdersCsvReportFiltersStatusInItem` (open enum).
    pub enum ExportPortingOrdersCsvReportFiltersStatusInItem {
        /// `draft`.
        Draft => "draft",
        /// `in-process`.
        InProcess => "in-process",
        /// `submitted`.
        Submitted => "submitted",
        /// `exception`.
        Exception => "exception",
        /// `foc-date-confirmed`.
        FocDateConfirmed => "foc-date-confirmed",
        /// `cancel-pending`.
        CancelPending => "cancel-pending",
        /// `ported`.
        Ported => "ported",
        /// `cancelled`.
        Cancelled => "cancelled",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetPortingOrderLoaTemplateParams {
    /// The identifier of the LOA configuration to use for the template. If not provided, the default LOA configuration will be used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loa_configuration_id: Option<String>,
}

/// Generated from the OpenAPI schema for `GetSubRequestByPortingOrder`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GetSubRequestByPortingOrder {
    /// Identifies the Port Request associated with the Porting Order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port_request_id: Option<String>,
    /// Identifies the Sub Request associated with the Porting Order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_request_id: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListAdditionalDocumentsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListAdditionalDocumentsParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[document_type\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListAdditionalDocumentsParamsFilter>,
    /// Consolidated sort parameter (deepObject style). Originally: sort\[value\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListAdditionalDocumentsParamsSort>,
}

/// Generated from the OpenAPI schema for `ListAdditionalDocumentsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListAdditionalDocumentsParamsFilter {
    /// Filter additional documents by a list of document types
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_type: Option<Vec<ListAdditionalDocumentsParamsFilterDocumentTypeItem>>,
}

crate::open_enum! {
    /// Values of `ListAdditionalDocumentsParamsFilterDocumentTypeItem` (open enum).
    pub enum ListAdditionalDocumentsParamsFilterDocumentTypeItem {
        /// `loa`.
        Loa => "loa",
        /// `invoice`.
        Invoice => "invoice",
        /// `csr`.
        Csr => "csr",
        /// `other`.
        Other => "other",
    }
}

/// Generated from the OpenAPI schema for `ListAdditionalDocumentsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListAdditionalDocumentsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `ListAdditionalDocumentsParamsSort`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListAdditionalDocumentsParamsSort {
    /// Specifies the sort order for results. If not given, results are sorted by created_at in descending order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<ListAdditionalDocumentsParamsSortValue>,
}

crate::open_enum! {
    /// Specifies the sort order for results. If not given, results are sorted by created_at in descending order.
    pub enum ListAdditionalDocumentsParamsSortValue {
        /// `created_at`.
        CreatedAt => "created_at",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListLoaConfigurationsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListLoaConfigurationsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListLoaConfigurationsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListLoaConfigurationsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPhoneNumberConfigurationsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListPhoneNumberConfigurationsParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[porting_order.status\]\[in\]\[\], filter\[porting_phone_number\]\[in\]\[\], filter\[user_bundle_id\]\[in\]\[\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListPhoneNumberConfigurationsParamsFilter>,
    /// Consolidated sort parameter (deepObject style). Originally: sort\[value\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListPhoneNumberConfigurationsParamsSort>,
}

/// Generated from the OpenAPI schema for `ListPhoneNumberConfigurationsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPhoneNumberConfigurationsParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub porting_order: Option<ListPhoneNumberConfigurationsParamsFilterPortingOrder>,
    /// Filter results by a list of porting phone number IDs
    #[serde(skip_serializing_if = "Option::is_none")]
    pub porting_phone_number: Option<Vec<String>>,
    /// Filter results by a list of user bundle IDs
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_bundle_id: Option<Vec<String>>,
}

/// Generated from the OpenAPI schema for `ListPhoneNumberConfigurationsParamsFilterPortingOrder`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPhoneNumberConfigurationsParamsFilterPortingOrder {
    /// Filter results by specific porting order statuses
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<Vec<ListPhoneNumberConfigurationsParamsFilterPortingOrderStatusItem>>,
}

crate::open_enum! {
    /// Values of `ListPhoneNumberConfigurationsParamsFilterPortingOrderStatusItem` (open enum).
    pub enum ListPhoneNumberConfigurationsParamsFilterPortingOrderStatusItem {
        /// `activation-in-progress`.
        ActivationInProgress => "activation-in-progress",
        /// `cancel-pending`.
        CancelPending => "cancel-pending",
        /// `cancelled`.
        Cancelled => "cancelled",
        /// `draft`.
        Draft => "draft",
        /// `exception`.
        Exception => "exception",
        /// `foc-date-confirmed`.
        FocDateConfirmed => "foc-date-confirmed",
        /// `in-process`.
        InProcess => "in-process",
        /// `ported`.
        Ported => "ported",
        /// `submitted`.
        Submitted => "submitted",
    }
}

/// Generated from the OpenAPI schema for `ListPhoneNumberConfigurationsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPhoneNumberConfigurationsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `ListPhoneNumberConfigurationsParamsSort`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPhoneNumberConfigurationsParamsSort {
    /// Specifies the sort order for results. If not given, results are sorted by created_at in descending order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<ListPhoneNumberConfigurationsParamsSortValue>,
}

crate::open_enum! {
    /// Specifies the sort order for results. If not given, results are sorted by created_at in descending order.
    pub enum ListPhoneNumberConfigurationsParamsSortValue {
        /// `created_at`.
        CreatedAt => "created_at",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingActionRequirementsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListPortingActionRequirementsParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[id\]\[in\]\[\], filter\[requirement_type_id\], filter\[action_type\], filter\[status\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListPortingActionRequirementsParamsFilter>,
    /// Consolidated sort parameter (deepObject style). Originally: sort\[value\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListPortingActionRequirementsParamsSort>,
}

/// Generated from the OpenAPI schema for `ListPortingActionRequirementsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingActionRequirementsParamsFilter {
    /// Filter action requirements by action type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_type: Option<ListPortingActionRequirementsParamsFilterActionType>,
    /// Filter action requirements by a list of IDs
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<Vec<String>>,
    /// Filter action requirements by requirement type ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement_type_id: Option<String>,
    /// Filter action requirements by status
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListPortingActionRequirementsParamsFilterStatus>,
}

crate::open_enum! {
    /// Filter action requirements by action type
    pub enum ListPortingActionRequirementsParamsFilterActionType {
        /// `au_id_verification`.
        AuIdVerification => "au_id_verification",
    }
}

crate::open_enum! {
    /// Filter action requirements by status
    pub enum ListPortingActionRequirementsParamsFilterStatus {
        /// `created`.
        Created => "created",
        /// `pending`.
        Pending => "pending",
        /// `completed`.
        Completed => "completed",
        /// `cancelled`.
        Cancelled => "cancelled",
        /// `failed`.
        Failed => "failed",
    }
}

/// Generated from the OpenAPI schema for `ListPortingActionRequirementsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingActionRequirementsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `ListPortingActionRequirementsParamsSort`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingActionRequirementsParamsSort {
    /// Specifies the sort order for results. If not given, results are sorted by created_at in descending order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<ListPortingActionRequirementsParamsSortValue>,
}

crate::open_enum! {
    /// Specifies the sort order for results. If not given, results are sorted by created_at in descending order.
    pub enum ListPortingActionRequirementsParamsSortValue {
        /// `created_at`.
        CreatedAt => "created_at",
        /// `updated_at`.
        UpdatedAt => "updated_at",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingAssociatedPhoneNumbersParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListPortingAssociatedPhoneNumbersParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[phone_number\], filter\[action\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListPortingAssociatedPhoneNumbersParamsFilter>,
    /// Consolidated sort parameter (deepObject style). Originally: sort\[value\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListPortingAssociatedPhoneNumbersParamsSort>,
}

/// Generated from the OpenAPI schema for `ListPortingAssociatedPhoneNumbersParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingAssociatedPhoneNumbersParamsFilter {
    /// Filter results by action type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<ListPortingAssociatedPhoneNumbersParamsFilterAction>,
    /// Filter results by a phone number. It should be in E.164 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
}

crate::open_enum! {
    /// Filter results by action type
    pub enum ListPortingAssociatedPhoneNumbersParamsFilterAction {
        /// `keep`.
        Keep => "keep",
        /// `disconnect`.
        Disconnect => "disconnect",
    }
}

/// Generated from the OpenAPI schema for `ListPortingAssociatedPhoneNumbersParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingAssociatedPhoneNumbersParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `ListPortingAssociatedPhoneNumbersParamsSort`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingAssociatedPhoneNumbersParamsSort {
    /// Specifies the sort order for results. If not given, results are sorted by created_at in descending order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<ListPortingAssociatedPhoneNumbersParamsSortValue>,
}

crate::open_enum! {
    /// Specifies the sort order for results. If not given, results are sorted by created_at in descending order
    pub enum ListPortingAssociatedPhoneNumbersParamsSortValue {
        /// `-created_at`.
        CreatedAt => "-created_at",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingEventsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListPortingEventsParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[type\], filter\[porting_order_id\], filter\[created_at\]\[gte\], filter\[created_at\]\[lte\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListPortingEventsParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListPortingEventsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingEventsParamsFilter {
    /// Created at date range filtering operations
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<ListPortingEventsParamsFilterCreatedAt>,
    /// Filter by porting order ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub porting_order_id: Option<String>,
    /// Filter by event type.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<ListPortingEventsParamsFilterType>,
}

/// Created at date range filtering operations
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingEventsParamsFilterCreatedAt {
    /// Filter by created at greater than or equal to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gte: Option<chrono::DateTime<chrono::Utc>>,
    /// Filter by created at less than or equal to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lte: Option<chrono::DateTime<chrono::Utc>>,
}

crate::open_enum! {
    /// Filter by event type.
    pub enum ListPortingEventsParamsFilterType {
        /// `porting_order.deleted`.
        PortingOrderDeleted => "porting_order.deleted",
        /// `porting_order.loa_updated`.
        PortingOrderLoaUpdated => "porting_order.loa_updated",
        /// `porting_order.messaging_changed`.
        PortingOrderMessagingChanged => "porting_order.messaging_changed",
        /// `porting_order.status_changed`.
        PortingOrderStatusChanged => "porting_order.status_changed",
        /// `porting_order.sharing_token_expired`.
        PortingOrderSharingTokenExpired => "porting_order.sharing_token_expired",
        /// `porting_order.new_comment`.
        PortingOrderNewComment => "porting_order.new_comment",
        /// `porting_order.split`.
        PortingOrderSplit => "porting_order.split",
    }
}

/// Generated from the OpenAPI schema for `ListPortingEventsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingEventsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingOrderActivationJobsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListPortingOrderActivationJobsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListPortingOrderActivationJobsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingOrderActivationJobsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingOrderCommentsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListPortingOrderCommentsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListPortingOrderCommentsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingOrderCommentsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingOrderRequirementsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListPortingOrderRequirementsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListPortingOrderRequirementsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingOrderRequirementsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingPhoneNumberBlocksParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[porting_order_id\], filter\[support_key\], filter\[status\], filter\[phone_number\], filter\[activation_status\], filter\[portability_status\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListPortingPhoneNumberBlocksParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListPortingPhoneNumberBlocksParamsPage>,
    /// Consolidated sort parameter (deepObject style). Originally: sort\[value\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListPortingPhoneNumberBlocksParamsSort>,
}

/// Generated from the OpenAPI schema for `ListPortingPhoneNumberBlocksParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingPhoneNumberBlocksParamsFilter {
    /// Filter results by activation status
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activation_status: Option<PortingOrderActivationStatus>,
    /// Filter results by a list of phone numbers
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<Vec<String>>,
    /// Filter results by portability status
    #[serde(skip_serializing_if = "Option::is_none")]
    pub portability_status: Option<PortabilityStatus>,
    /// Filter results by a list of porting order ids
    #[serde(skip_serializing_if = "Option::is_none")]
    pub porting_order_id: Option<Vec<String>>,
    /// Filter porting orders by status(es). Originally: filter\[status\], filter\[status\]\[in\]\[\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<serde_json::Value>,
    /// Filter results by support key(s). Originally: filter\[support_key\]\[eq\], filter\[support_key\]\[in\]\[\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub support_key: Option<serde_json::Value>,
}

/// Generated from the OpenAPI schema for `ListPortingPhoneNumberBlocksParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingPhoneNumberBlocksParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `ListPortingPhoneNumberBlocksParamsSort`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingPhoneNumberBlocksParamsSort {
    /// Specifies the sort order for results. If not given, results are sorted by created_at in descending order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<ListPortingPhoneNumberBlocksParamsSortValue>,
}

crate::open_enum! {
    /// Specifies the sort order for results. If not given, results are sorted by created_at in descending order
    pub enum ListPortingPhoneNumberBlocksParamsSortValue {
        /// `-created_at`.
        CreatedAt => "-created_at",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingPhoneNumberExtensionsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListPortingPhoneNumberExtensionsParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[porting_phone_number_id\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListPortingPhoneNumberExtensionsParamsFilter>,
    /// Consolidated sort parameter (deepObject style). Originally: sort\[value\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListPortingPhoneNumberExtensionsParamsSort>,
}

/// Generated from the OpenAPI schema for `ListPortingPhoneNumberExtensionsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingPhoneNumberExtensionsParamsFilter {
    /// Filter results by porting phone number id
    #[serde(skip_serializing_if = "Option::is_none")]
    pub porting_phone_number_id: Option<String>,
}

/// Generated from the OpenAPI schema for `ListPortingPhoneNumberExtensionsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingPhoneNumberExtensionsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `ListPortingPhoneNumberExtensionsParamsSort`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingPhoneNumberExtensionsParamsSort {
    /// Specifies the sort order for results. If not given, results are sorted by created_at in descending order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<ListPortingPhoneNumberExtensionsParamsSortValue>,
}

crate::open_enum! {
    /// Specifies the sort order for results. If not given, results are sorted by created_at in descending order
    pub enum ListPortingPhoneNumberExtensionsParamsSortValue {
        /// `-created_at`.
        CreatedAt => "-created_at",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingPhoneNumbersParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListPortingPhoneNumbersParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[porting_order_status\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListPortingPhoneNumbersParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListPortingPhoneNumbersParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingPhoneNumbersParamsFilter {
    /// Filter results by porting order status
    #[serde(skip_serializing_if = "Option::is_none")]
    pub porting_order_status: Option<ListPortingPhoneNumbersParamsFilterPortingOrderStatus>,
}

crate::open_enum! {
    /// Filter results by porting order status
    pub enum ListPortingPhoneNumbersParamsFilterPortingOrderStatus {
        /// `draft`.
        Draft => "draft",
        /// `in-process`.
        InProcess => "in-process",
        /// `submitted`.
        Submitted => "submitted",
        /// `exception`.
        Exception => "exception",
        /// `foc-date-confirmed`.
        FocDateConfirmed => "foc-date-confirmed",
        /// `cancel-pending`.
        CancelPending => "cancel-pending",
        /// `ported`.
        Ported => "ported",
        /// `cancelled`.
        Cancelled => "cancelled",
    }
}

/// Generated from the OpenAPI schema for `ListPortingPhoneNumbersParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingPhoneNumbersParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingReportsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListPortingReportsParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[report_type\], filter\[status\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListPortingReportsParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListPortingReportsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingReportsParamsFilter {
    /// Filter reports of a specific type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_type: Option<ListPortingReportsParamsFilterReportType>,
    /// Filter reports of a specific status
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListPortingReportsParamsFilterStatus>,
}

crate::open_enum! {
    /// Filter reports of a specific type
    pub enum ListPortingReportsParamsFilterReportType {
        /// `export_porting_orders_csv`.
        ExportPortingOrdersCsv => "export_porting_orders_csv",
    }
}

crate::open_enum! {
    /// Filter reports of a specific status
    pub enum ListPortingReportsParamsFilterStatus {
        /// `pending`.
        Pending => "pending",
        /// `completed`.
        Completed => "completed",
    }
}

/// Generated from the OpenAPI schema for `ListPortingReportsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPortingReportsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListVerificationCodesParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListVerificationCodesParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[verified\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListVerificationCodesParamsFilter>,
    /// Consolidated sort parameter (deepObject style). Originally: sort\[value\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListVerificationCodesParamsSort>,
}

/// Generated from the OpenAPI schema for `ListVerificationCodesParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListVerificationCodesParamsFilter {
    /// Filter verification codes that have been verified or not
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verified: Option<bool>,
}

/// Generated from the OpenAPI schema for `ListVerificationCodesParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListVerificationCodesParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `ListVerificationCodesParamsSort`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListVerificationCodesParamsSort {
    /// Specifies the sort order for results. If not given, results are sorted by created_at in descending order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<ListVerificationCodesParamsSortValue>,
}

crate::open_enum! {
    /// Specifies the sort order for results. If not given, results are sorted by created_at in descending order.
    pub enum ListVerificationCodesParamsSortValue {
        /// `created_at`.
        CreatedAt => "created_at",
    }
}

crate::open_enum! {
    /// Specifies whether Telnyx is able to confirm portability this number in the United States & Canada. International phone numbers are provisional by default.
    pub enum PortabilityStatus {
        /// `pending`.
        Pending => "pending",
        /// `confirmed`.
        Confirmed => "confirmed",
        /// `provisional`.
        Provisional => "provisional",
    }
}

/// Generated from the OpenAPI schema for `PortingActionRequirement`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingActionRequirement {
    /// The type of action required
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_type: Option<String>,
    /// Optional URL for the action
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_url: Option<String>,
    /// Reason for cancellation if status is 'cancelled'
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_reason: Option<String>,
    /// ISO 8601 formatted date-time indicating when the resource was created
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the action requirement
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The ID of the porting order this action requirement belongs to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub porting_order_id: Option<String>,
    /// Identifies the type of the resource
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<PortingActionRequirementRecordType>,
    /// The ID of the requirement type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement_type_id: Option<String>,
    /// Current status of the action requirement
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<PortingActionRequirementStatus>,
    /// ISO 8601 formatted date-time indicating when the resource was updated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Identifies the type of the resource
    pub enum PortingActionRequirementRecordType {
        /// `porting_action_requirement`.
        PortingActionRequirement => "porting_action_requirement",
    }
}

crate::open_enum! {
    /// Current status of the action requirement
    pub enum PortingActionRequirementStatus {
        /// `created`.
        Created => "created",
        /// `pending`.
        Pending => "pending",
        /// `completed`.
        Completed => "completed",
        /// `cancelled`.
        Cancelled => "cancelled",
        /// `failed`.
        Failed => "failed",
    }
}

/// Generated from the OpenAPI schema for `PortingAdditionalDocument`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingAdditionalDocument {
    /// The content type of the related document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Identifies the associated document
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_id: Option<String>,
    /// Identifies the type of additional document
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_type: Option<PortingAdditionalDocumentDocumentType>,
    /// The filename of the related document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    /// Uniquely identifies this additional document
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Identifies the associated porting order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub porting_order_id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Identifies the type of additional document
    pub enum PortingAdditionalDocumentDocumentType {
        /// `loa`.
        Loa => "loa",
        /// `invoice`.
        Invoice => "invoice",
        /// `csr`.
        Csr => "csr",
        /// `other`.
        Other => "other",
    }
}

/// Generated from the OpenAPI schema for `PortingAssociatedPhoneNumber`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingAssociatedPhoneNumber {
    /// Specifies the action to take with this phone number during partial porting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<PortingAssociatedPhoneNumberAction>,
    /// Specifies the country code for this associated phone number. It is a two-letter ISO 3166-1 alpha-2 country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Uniquely identifies this associated phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Specifies the phone number range for this associated phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_range: Option<PortingAssociatedPhoneNumberPhoneNumberRange>,
    /// Specifies the phone number type for this associated phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<PortingAssociatedPhoneNumberPhoneNumberType>,
    /// Identifies the porting order associated with this phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub porting_order_id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Specifies the action to take with this phone number during partial porting.
    pub enum PortingAssociatedPhoneNumberAction {
        /// `keep`.
        Keep => "keep",
        /// `disconnect`.
        Disconnect => "disconnect",
    }
}

/// Specifies the phone number range for this associated phone number.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingAssociatedPhoneNumberPhoneNumberRange {
    /// Specifies the end of the phone number range for this associated phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_at: Option<String>,
    /// Specifies the start of the phone number range for this associated phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_at: Option<String>,
}

crate::open_enum! {
    /// Specifies the phone number type for this associated phone number.
    pub enum PortingAssociatedPhoneNumberPhoneNumberType {
        /// `landline`.
        Landline => "landline",
        /// `local`.
        Local => "local",
        /// `mobile`.
        Mobile => "mobile",
        /// `national`.
        National => "national",
        /// `shared_cost`.
        SharedCost => "shared_cost",
        /// `toll_free`.
        TollFree => "toll_free",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type PortingEvent = serde_json::Value;

/// Generated from the OpenAPI schema for `PortingLoaConfiguration`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingLoaConfiguration {
    /// The address of the company.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<PortingLoaConfigurationAddress>,
    /// The name of the company
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// The contact information of the company.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact: Option<PortingLoaConfigurationContact>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Uniquely identifies the LOA configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The logo to be used in the LOA.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo: Option<PortingLoaConfigurationLogo>,
    /// The name of the LOA configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The organization that owns the LOA configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// The address of the company.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingLoaConfigurationAddress {
    /// The locality of the company
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// The country code of the company
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// The extended address of the company
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_address: Option<String>,
    /// The administrative area of the company
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// The street address of the company
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_address: Option<String>,
    /// The postal code of the company
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zip_code: Option<String>,
}

/// The contact information of the company.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingLoaConfigurationContact {
    /// The email address of the contact
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// The phone number of the contact
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
}

/// The logo to be used in the LOA.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingLoaConfigurationLogo {
    /// The content type of the logo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<PortingLoaConfigurationLogoContentType>,
    /// Identifies the document that contains the logo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_id: Option<String>,
}

crate::open_enum! {
    /// The content type of the logo.
    pub enum PortingLoaConfigurationLogoContentType {
        /// `image/png`.
        ImagePng => "image/png",
    }
}

crate::open_enum! {
    /// Activation status
    pub enum PortingOrderActivationStatus {
        /// `New`.
        New => "New",
        /// `Pending`.
        Pending => "Pending",
        /// `Conflict`.
        Conflict => "Conflict",
        /// `Cancel Pending`.
        CancelPending => "Cancel Pending",
        /// `Failed`.
        Failed => "Failed",
        /// `Concurred`.
        Concurred => "Concurred",
        /// `Activate RDY`.
        ActivateRdy => "Activate RDY",
        /// `Disconnect Pending`.
        DisconnectPending => "Disconnect Pending",
        /// `Concurrence Sent`.
        ConcurrenceSent => "Concurrence Sent",
        /// `Old`.
        Old => "Old",
        /// `Sending`.
        Sending => "Sending",
        /// `Active`.
        Active => "Active",
        /// `Cancelled`.
        Cancelled => "Cancelled",
    }
}

/// Generated from the OpenAPI schema for `PortingOrderRequirementDetail`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingOrderRequirementDetail {
    /// Type of value expected on field_value field
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_type: Option<PortingOrderRequirementDetailFieldType>,
    /// Identifies the document that satisfies this requirement
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_value: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Status of the requirement
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement_status: Option<String>,
    /// Identifies the requirement type that meets this requirement
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement_type: Option<PortingOrderRequirementDetailRequirementType>,
}

crate::open_enum! {
    /// Type of value expected on field_value field
    pub enum PortingOrderRequirementDetailFieldType {
        /// `document`.
        Document => "document",
        /// `textual`.
        Textual => "textual",
    }
}

/// Identifies the requirement type that meets this requirement
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingOrderRequirementDetailRequirementType {
    /// The acceptance criteria for the requirement type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acceptance_criteria: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// A description of the requirement type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// An example of the requirement type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub example: Option<String>,
    /// Identifies the requirement type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The name of the requirement type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The type of the requirement type
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
}

/// Generated from the OpenAPI schema for `PortingOrderSharingToken`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingOrderSharingToken {
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// ISO 8601 formatted date indicating when the sharing token expires.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    /// The number of seconds until the sharing token expires
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_in_seconds: Option<i64>,
    /// Uniquely identifies this sharing token
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The permissions granted to the sharing token
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Vec<PortingOrderSharingTokenPermissionsItem>>,
    /// Identifies the porting order resource being shared
    #[serde(skip_serializing_if = "Option::is_none")]
    pub porting_order_id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// A signed JWT token that can be used to access the shared resource
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

crate::open_enum! {
    /// Values of `PortingOrderSharingTokenPermissionsItem` (open enum).
    pub enum PortingOrderSharingTokenPermissionsItem {
        /// `porting_order.document.read`.
        PortingOrderDocumentRead => "porting_order.document.read",
        /// `porting_order.document.update`.
        PortingOrderDocumentUpdate => "porting_order.document.update",
    }
}

/// Generated from the OpenAPI schema for `PortingOrdersActivationJob`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingOrdersActivationJob {
    /// ISO 8601 formatted date indicating when the activation job should be executed. This time should be between some activation window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activate_at: Option<String>,
    /// Specifies the type of this activation job
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activation_type: Option<PortingOrdersActivationJobActivationType>,
    /// List of allowed activation windows for this activation job
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activation_windows: Option<Vec<PortingOrdersActivationJobActivationWindowsItem>>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Uniquely identifies this activation job
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Specifies the status of this activation job
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<PortingOrdersActivationJobStatus>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Specifies the type of this activation job
    pub enum PortingOrdersActivationJobActivationType {
        /// `scheduled`.
        Scheduled => "scheduled",
        /// `on-demand`.
        OnDemand => "on-demand",
    }
}

/// Generated from the OpenAPI schema for `PortingOrdersActivationJobActivationWindowsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingOrdersActivationJobActivationWindowsItem {
    /// ISO 8601 formatted date indicating when the activation window ends
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_at: Option<String>,
    /// ISO 8601 formatted date indicating when the activation window starts
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_at: Option<String>,
}

crate::open_enum! {
    /// Specifies the status of this activation job
    pub enum PortingOrdersActivationJobStatus {
        /// `created`.
        Created => "created",
        /// `in-process`.
        InProcess => "in-process",
        /// `completed`.
        Completed => "completed",
        /// `failed`.
        Failed => "failed",
    }
}

/// Generated from the OpenAPI schema for `PortingOrdersAllowedFocWindow`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingOrdersAllowedFocWindow {
    /// ISO 8601 formatted date indicating the end of the range of foc window
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date indicating the start of the range of foc window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
}

/// Generated from the OpenAPI schema for `PortingOrdersComment`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingOrdersComment {
    /// Body of comment
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub porting_order_id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Indicates whether this comment was created by a Telnyx Admin, user, or system
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_type: Option<PortingOrdersCommentUserType>,
}

crate::open_enum! {
    /// Indicates whether this comment was created by a Telnyx Admin, user, or system
    pub enum PortingOrdersCommentUserType {
        /// `admin`.
        Admin => "admin",
        /// `user`.
        User => "user",
        /// `system`.
        System => "system",
    }
}

/// Generated from the OpenAPI schema for `PortingOrdersExceptionType`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingOrdersExceptionType {
    /// Identifier of an exception type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<PortingOrdersExceptionTypeCode>,
    /// Description of an exception type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

crate::open_enum! {
    /// Identifier of an exception type
    pub enum PortingOrdersExceptionTypeCode {
        /// `ACCOUNT_NUMBER_MISMATCH`.
        AccountNumberMismatch => "ACCOUNT_NUMBER_MISMATCH",
        /// `AUTH_PERSON_MISMATCH`.
        AuthPersonMismatch => "AUTH_PERSON_MISMATCH",
        /// `BTN_ATN_MISMATCH`.
        BtnAtnMismatch => "BTN_ATN_MISMATCH",
        /// `ENTITY_NAME_MISMATCH`.
        EntityNameMismatch => "ENTITY_NAME_MISMATCH",
        /// `FOC_EXPIRED`.
        FocExpired => "FOC_EXPIRED",
        /// `FOC_REJECTED`.
        FocRejected => "FOC_REJECTED",
        /// `LOCATION_MISMATCH`.
        LocationMismatch => "LOCATION_MISMATCH",
        /// `LSR_PENDING`.
        LsrPending => "LSR_PENDING",
        /// `MAIN_BTN_PORTING`.
        MainBtnPorting => "MAIN_BTN_PORTING",
        /// `OSP_IRRESPONSIVE`.
        OspIrresponsive => "OSP_IRRESPONSIVE",
        /// `OTHER`.
        Other => "OTHER",
        /// `PASSCODE_PIN_INVALID`.
        PasscodePinInvalid => "PASSCODE_PIN_INVALID",
        /// `PHONE_NUMBER_HAS_SPECIAL_FEATURE`.
        PhoneNumberHasSpecialFeature => "PHONE_NUMBER_HAS_SPECIAL_FEATURE",
        /// `PHONE_NUMBER_MISMATCH`.
        PhoneNumberMismatch => "PHONE_NUMBER_MISMATCH",
        /// `PHONE_NUMBER_NOT_PORTABLE`.
        PhoneNumberNotPortable => "PHONE_NUMBER_NOT_PORTABLE",
        /// `PORT_TYPE_INCORRECT`.
        PortTypeIncorrect => "PORT_TYPE_INCORRECT",
        /// `PORTING_ORDER_SPLIT_REQUIRED`.
        PortingOrderSplitRequired => "PORTING_ORDER_SPLIT_REQUIRED",
        /// `POSTAL_CODE_MISMATCH`.
        PostalCodeMismatch => "POSTAL_CODE_MISMATCH",
        /// `RATE_CENTER_NOT_PORTABLE`.
        RateCenterNotPortable => "RATE_CENTER_NOT_PORTABLE",
        /// `SV_CONFLICT`.
        SvConflict => "SV_CONFLICT",
        /// `SV_UNKNOWN_FAILURE`.
        SvUnknownFailure => "SV_UNKNOWN_FAILURE",
    }
}

/// Generated from the OpenAPI schema for `PortingPhoneNumber`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingPhoneNumber {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activation_status: Option<PortingOrderActivationStatus>,
    /// E164 formatted phone number
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// The type of the phone number
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<PortingPhoneNumberPhoneNumberType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub portability_status: Option<PortabilityStatus>,
    /// Identifies the associated port request
    #[serde(skip_serializing_if = "Option::is_none")]
    pub porting_order_id: Option<String>,
    /// The current status of the porting order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub porting_order_status: Option<PortingPhoneNumberPortingOrderStatus>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The current status of the requirements in a INTL porting order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirements_status: Option<PortingPhoneNumberRequirementsStatus>,
    /// A key to reference this porting order when contacting Telnyx customer support
    #[serde(skip_serializing_if = "Option::is_none")]
    pub support_key: Option<String>,
}

/// Generated from the OpenAPI schema for `PortingPhoneNumberBlock`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingPhoneNumberBlock {
    /// Specifies the activation ranges for this porting phone number block. The activation range must be within the phone number range and should not overlap with other activation ranges.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activation_ranges: Option<Vec<PortingPhoneNumberBlockActivationRangesItem>>,
    /// Specifies the country code for this porting phone number block. It is a two-letter ISO 3166-1 alpha-2 country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Uniquely identifies this porting phone number block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Specifies the phone number range for this porting phone number block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_range: Option<PortingPhoneNumberBlockPhoneNumberRange>,
    /// Specifies the phone number type for this porting phone number block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<PortingPhoneNumberBlockPhoneNumberType>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `PortingPhoneNumberBlockActivationRangesItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingPhoneNumberBlockActivationRangesItem {
    /// Specifies the end of the activation range. It must be no more than the end of the phone number range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_at: Option<String>,
    /// Specifies the start of the activation range. Must be greater or equal the start of the phone number range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_at: Option<String>,
}

/// Specifies the phone number range for this porting phone number block.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingPhoneNumberBlockPhoneNumberRange {
    /// Specifies the end of the phone number range for this porting phone number block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_at: Option<String>,
    /// Specifies the start of the phone number range for this porting phone number block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_at: Option<String>,
}

crate::open_enum! {
    /// Specifies the phone number type for this porting phone number block.
    pub enum PortingPhoneNumberBlockPhoneNumberType {
        /// `landline`.
        Landline => "landline",
        /// `local`.
        Local => "local",
        /// `mobile`.
        Mobile => "mobile",
        /// `national`.
        National => "national",
        /// `shared_cost`.
        SharedCost => "shared_cost",
        /// `toll_free`.
        TollFree => "toll_free",
    }
}

/// Generated from the OpenAPI schema for `PortingPhoneNumberConfiguration`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingPhoneNumberConfiguration {
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Uniquely identifies this phone number configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Identifies the associated porting phone number
    #[serde(skip_serializing_if = "Option::is_none")]
    pub porting_phone_number_id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Identifies the associated user bundle
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_bundle_id: Option<String>,
}

/// Generated from the OpenAPI schema for `PortingPhoneNumberExtension`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingPhoneNumberExtension {
    /// Specifies the activation ranges for this porting phone number extension. The activation range must be within the extension range and should not overlap with other activation ranges.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activation_ranges: Option<Vec<PortingPhoneNumberExtensionActivationRangesItem>>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Specifies the extension range for this porting phone number extension.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extension_range: Option<PortingPhoneNumberExtensionExtensionRange>,
    /// Uniquely identifies this porting phone number extension.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Identifies the porting phone number associated with this porting phone number extension.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub porting_phone_number_id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was last updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `PortingPhoneNumberExtensionActivationRangesItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingPhoneNumberExtensionActivationRangesItem {
    /// Specifies the end of the activation range. It must be no more than the end of the extension range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_at: Option<i64>,
    /// Specifies the start of the activation range. Must be greater or equal the start of the extension range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_at: Option<i64>,
}

/// Specifies the extension range for this porting phone number extension.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingPhoneNumberExtensionExtensionRange {
    /// Specifies the end of the extension range for this porting phone number extension.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_at: Option<i64>,
    /// Specifies the start of the extension range for this porting phone number extension.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_at: Option<i64>,
}

crate::open_enum! {
    /// The type of the phone number
    pub enum PortingPhoneNumberPhoneNumberType {
        /// `landline`.
        Landline => "landline",
        /// `local`.
        Local => "local",
        /// `mobile`.
        Mobile => "mobile",
        /// `national`.
        National => "national",
        /// `shared_cost`.
        SharedCost => "shared_cost",
        /// `toll_free`.
        TollFree => "toll_free",
    }
}

crate::open_enum! {
    /// The current status of the porting order
    pub enum PortingPhoneNumberPortingOrderStatus {
        /// `draft`.
        Draft => "draft",
        /// `in-process`.
        InProcess => "in-process",
        /// `submitted`.
        Submitted => "submitted",
        /// `exception`.
        Exception => "exception",
        /// `foc-date-confirmed`.
        FocDateConfirmed => "foc-date-confirmed",
        /// `cancel-pending`.
        CancelPending => "cancel-pending",
        /// `ported`.
        Ported => "ported",
        /// `cancelled`.
        Cancelled => "cancelled",
    }
}

crate::open_enum! {
    /// The current status of the requirements in a INTL porting order
    pub enum PortingPhoneNumberRequirementsStatus {
        /// `requirement-info-pending`.
        RequirementInfoPending => "requirement-info-pending",
        /// `requirement-info-under-review`.
        RequirementInfoUnderReview => "requirement-info-under-review",
        /// `requirement-info-exception`.
        RequirementInfoException => "requirement-info-exception",
        /// `approved`.
        Approved => "approved",
    }
}

/// Generated from the OpenAPI schema for `PortingReport`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingReport {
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
    pub params: Option<ExportPortingOrdersCsvReport>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Identifies the type of report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_type: Option<PortingReportReportType>,
    /// The current status of the report generation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<PortingReportStatus>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Identifies the type of report
    pub enum PortingReportReportType {
        /// `export_porting_orders_csv`.
        ExportPortingOrdersCsv => "export_porting_orders_csv",
    }
}

crate::open_enum! {
    /// The current status of the report generation.
    pub enum PortingReportStatus {
        /// `pending`.
        Pending => "pending",
        /// `completed`.
        Completed => "completed",
    }
}

/// Generated from the OpenAPI schema for `PortingUkCarrier`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingUkCarrier {
    /// Alternative CUPIDs of the carrier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alternative_cupids: Option<Vec<String>>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// The CUPID of the carrier. This is a 3 digit number code that identifies the carrier in the UK.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cupid: Option<String>,
    /// Identifies the UK carrier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The name of the carrier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `PortingVerificationCode`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PortingVerificationCode {
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Uniquely identifies this porting verification code
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// E164 formatted phone number
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Identifies the associated porting order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub porting_order_id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Indicates whether the verification code has been verified
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verified: Option<bool>,
}
