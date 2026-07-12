//! `Phone Number Blocks Background Jobs` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Phone Number Blocks Background Jobs` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct PhoneNumberBlocksBackgroundJobsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> PhoneNumberBlocksBackgroundJobsApi<'a> {
    /// Lists the phone number blocks jobs
    ///
    /// `GET /phone_number_blocks/jobs`
    pub fn list_phone_number_blocks_jobs(
        &self,
        params: ListPhoneNumberBlocksJobsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PhoneNumberBlocksJob>> {
        self.client
            .op_body(http::Method::GET, "/phone_number_blocks/jobs")
            .query(&params)
    }

    /// Deletes all numbers associated with a phone number block
    ///
    /// `POST /phone_number_blocks/jobs/delete_phone_number_block`
    pub fn create_phone_number_block_deletion_job(
        &self,
        body: PhoneNumberBlocksJobDeletePhoneNumberBlockRequest,
    ) -> crate::ApiRequest<'a, PhoneNumberBlocksJob> {
        self.client
            .op_data(
                http::Method::POST,
                "/phone_number_blocks/jobs/delete_phone_number_block",
            )
            .json(&body)
    }

    /// Retrieves a phone number blocks job
    ///
    /// `GET /phone_number_blocks/jobs/{id}`
    pub fn get_phone_number_blocks_job(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, PhoneNumberBlocksJob> {
        self.client.op_data(
            http::Method::GET,
            format!("/phone_number_blocks/jobs/{}", crate::transport::pct(id)),
        )
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPhoneNumberBlocksJobsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListPhoneNumberBlocksJobsParamsPage>,
    /// Specifies the sort order for results. If not given, results are sorted by created_at in descending order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListPhoneNumberBlocksJobsParamsSort>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[type\], filter\[status\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListPhoneNumberBlocksJobsParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListPhoneNumberBlocksJobsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPhoneNumberBlocksJobsParamsFilter {
    /// Identifies the status of the background job.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListPhoneNumberBlocksJobsParamsFilterStatus>,
    /// Identifies the type of the background job.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<ListPhoneNumberBlocksJobsParamsFilterType>,
}

crate::open_enum! {
    /// Identifies the status of the background job.
    pub enum ListPhoneNumberBlocksJobsParamsFilterStatus {
        /// `pending`.
        Pending => "pending",
        /// `in_progress`.
        InProgress => "in_progress",
        /// `completed`.
        Completed => "completed",
        /// `failed`.
        Failed => "failed",
    }
}

crate::open_enum! {
    /// Identifies the type of the background job.
    pub enum ListPhoneNumberBlocksJobsParamsFilterType {
        /// `delete_phone_number_block`.
        DeletePhoneNumberBlock => "delete_phone_number_block",
    }
}

/// Generated from the OpenAPI schema for `ListPhoneNumberBlocksJobsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPhoneNumberBlocksJobsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

crate::open_enum! {
    /// Values of `ListPhoneNumberBlocksJobsParamsSort` (open enum).
    pub enum ListPhoneNumberBlocksJobsParamsSort {
        /// `created_at`.
        CreatedAt => "created_at",
    }
}

/// Generated from the OpenAPI schema for `NumbersError`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NumbersError {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<NumbersErrorMeta>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<NumbersErrorSource>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Generated from the OpenAPI schema for `NumbersErrorMeta`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NumbersErrorMeta {
    /// URL with additional information on the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Generated from the OpenAPI schema for `NumbersErrorSource`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NumbersErrorSource {
    /// Indicates which query parameter caused the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameter: Option<String>,
    /// JSON pointer (RFC6901) to the offending entity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pointer: Option<String>,
}

/// Generated from the OpenAPI schema for `PhoneNumberBlocksJob`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumberBlocksJob {
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// ISO 8601 formatted date indicating when the estimated time of completion of the background job.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etc: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed_operations: Option<Vec<PhoneNumberBlocksJobFailedOperation>>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Indicates the completion status of the background operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<PhoneNumberBlocksJobStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub successful_operations: Option<Vec<PhoneNumberBlocksJobSuccessfulOperation>>,
    /// Identifies the type of the background job.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<PhoneNumberBlocksJobType>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `PhoneNumberBlocksJobDeletePhoneNumberBlockRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumberBlocksJobDeletePhoneNumberBlockRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_block_id: Option<String>,
}

/// Generated from the OpenAPI schema for `PhoneNumberBlocksJobFailedOperation`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumberBlocksJobFailedOperation {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<NumbersError>>,
    /// The phone number's ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The phone number in e164 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
}

crate::open_enum! {
    /// Indicates the completion status of the background operation.
    pub enum PhoneNumberBlocksJobStatus {
        /// `pending`.
        Pending => "pending",
        /// `in_progress`.
        InProgress => "in_progress",
        /// `completed`.
        Completed => "completed",
        /// `failed`.
        Failed => "failed",
    }
}

/// Generated from the OpenAPI schema for `PhoneNumberBlocksJobSuccessfulOperation`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumberBlocksJobSuccessfulOperation {
    /// The phone number's ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The phone number in e164 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
}

crate::open_enum! {
    /// Identifies the type of the background job.
    pub enum PhoneNumberBlocksJobType {
        /// `delete_phone_number_block`.
        DeletePhoneNumberBlock => "delete_phone_number_block",
    }
}
