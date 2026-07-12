//! `Phone Number Orders` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Phone Number Orders` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct PhoneNumberOrdersApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> PhoneNumberOrdersApi<'a> {
    /// Retrieve all comments
    ///
    /// `GET /comments`
    pub fn list_comments(
        &self,
        params: ListCommentsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<Comment>> {
        self.client
            .op_body(http::Method::GET, "/comments")
            .query(&params)
    }

    /// Create a comment
    ///
    /// `POST /comments`
    pub fn create_comment(
        &self,
        body: Comment,
    ) -> crate::ApiRequest<'a, CreateCommentResponseData> {
        self.client
            .op_data(http::Method::POST, "/comments")
            .json(&body)
    }

    /// Retrieve a comment
    ///
    /// `GET /comments/{id}`
    pub fn retrieve_comment(&self, id: &str) -> crate::ApiRequest<'a, RetrieveCommentResponseData> {
        self.client.op_data(
            http::Method::GET,
            format!("/comments/{}", crate::transport::pct(id)),
        )
    }

    /// Mark a comment as read
    ///
    /// `PATCH /comments/{id}/read`
    pub fn mark_comment_read(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, MarkCommentReadResponseData> {
        self.client.op_data(
            http::Method::PATCH,
            format!("/comments/{}/read", crate::transport::pct(id)),
        )
    }

    /// Retrieve a list of phone numbers associated to orders
    ///
    /// `GET /number_order_phone_numbers`
    pub fn retrieve_order_phone_numbers(
        &self,
        params: RetrieveOrderPhoneNumbersParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<NumberOrderPhoneNumber>> {
        self.client
            .op_body(http::Method::GET, "/number_order_phone_numbers")
            .query(&params)
    }

    /// Retrieve a single phone number within a number order.
    ///
    /// `GET /number_order_phone_numbers/{number_order_phone_number_id}`
    pub fn get_number_order_phone_number(
        &self,
        number_order_phone_number_id: &str,
    ) -> crate::ApiRequest<'a, NumberOrderPhoneNumber> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/number_order_phone_numbers/{}",
                crate::transport::pct(number_order_phone_number_id)
            ),
        )
    }

    /// Update requirements for a single phone number within a number order.
    ///
    /// `PATCH /number_order_phone_numbers/{number_order_phone_number_id}`
    pub fn update_number_order_phone_number(
        &self,
        number_order_phone_number_id: &str,
        body: UpdateNumberOrderPhoneNumberRequest,
    ) -> crate::ApiRequest<'a, NumberOrderPhoneNumber> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!(
                    "/number_order_phone_numbers/{}",
                    crate::transport::pct(number_order_phone_number_id)
                ),
            )
            .json(&body)
    }

    /// List sub number orders
    ///
    /// `GET /sub_number_orders`
    pub fn list_sub_number_orders(
        &self,
        params: ListSubNumberOrdersParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<SubNumberOrder>> {
        self.client
            .op_body(http::Method::GET, "/sub_number_orders")
            .query(&params)
    }

    /// Retrieve a sub number order
    ///
    /// `GET /sub_number_orders/{sub_number_order_id}`
    pub fn get_sub_number_order(
        &self,
        sub_number_order_id: &str,
        params: GetSubNumberOrderParams,
    ) -> crate::ApiRequest<'a, SubNumberOrder> {
        self.client
            .op_data(
                http::Method::GET,
                format!(
                    "/sub_number_orders/{}",
                    crate::transport::pct(sub_number_order_id)
                ),
            )
            .query(&params)
    }

    /// Update a sub number order's requirements
    ///
    /// `PATCH /sub_number_orders/{sub_number_order_id}`
    pub fn update_sub_number_order(
        &self,
        sub_number_order_id: &str,
        body: UpdateSubNumberOrderRequest,
    ) -> crate::ApiRequest<'a, SubNumberOrder> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!(
                    "/sub_number_orders/{}",
                    crate::transport::pct(sub_number_order_id)
                ),
            )
            .json(&body)
    }

    /// Cancel a sub number order
    ///
    /// `PATCH /sub_number_orders/{sub_number_order_id}/cancel`
    pub fn cancel_sub_number_order(
        &self,
        sub_number_order_id: &str,
    ) -> crate::ApiRequest<'a, SubNumberOrder> {
        self.client.op_data(
            http::Method::PATCH,
            format!(
                "/sub_number_orders/{}/cancel",
                crate::transport::pct(sub_number_order_id)
            ),
        )
    }

    /// Create a sub number orders report
    ///
    /// `POST /sub_number_orders_report`
    pub fn create_sub_number_orders_report(
        &self,
        body: CreateSubNumberOrdersReportRequest,
    ) -> crate::ApiRequest<'a, SubNumberOrdersReport> {
        self.client
            .op_data(http::Method::POST, "/sub_number_orders_report")
            .json(&body)
    }

    /// Retrieve a sub number orders report
    ///
    /// `GET /sub_number_orders_report/{report_id}`
    pub fn get_sub_number_orders_report(
        &self,
        report_id: &str,
    ) -> crate::ApiRequest<'a, SubNumberOrdersReport> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/sub_number_orders_report/{}",
                crate::transport::pct(report_id)
            ),
        )
    }

    /// Download a sub number orders report
    ///
    /// `GET /sub_number_orders_report/{report_id}/download`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn download_sub_number_orders_report(&self, report_id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::GET,
            format!(
                "/sub_number_orders_report/{}/download",
                crate::transport::pct(report_id)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `Comment`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Comment {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment_record_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment_record_type: Option<CommentCommentRecordType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commenter: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commenter_type: Option<CommentCommenterType>,
    /// An ISO 8901 datetime string denoting when the comment was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// An ISO 8901 datetime string for when the comment was read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_at: Option<String>,
    /// An ISO 8901 datetime string for when the comment was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Values of `CommentCommentRecordType` (open enum).
    pub enum CommentCommentRecordType {
        /// `sub_number_order`.
        SubNumberOrder => "sub_number_order",
        /// `requirement_group`.
        RequirementGroup => "requirement_group",
    }
}

crate::open_enum! {
    /// Values of `CommentCommenterType` (open enum).
    pub enum CommentCommenterType {
        /// `admin`.
        Admin => "admin",
        /// `user`.
        User => "user",
    }
}

/// Generated from the OpenAPI schema for `CreateCommentResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateCommentResponseData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment_record_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment_record_type: Option<CreateCommentResponseDataCommentRecordType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commenter: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commenter_type: Option<CreateCommentResponseDataCommenterType>,
    /// An ISO 8901 datetime string denoting when the comment was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// An ISO 8901 datetime string for when the comment was read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_at: Option<String>,
    /// An ISO 8901 datetime string for when the comment was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Values of `CreateCommentResponseDataCommentRecordType` (open enum).
    pub enum CreateCommentResponseDataCommentRecordType {
        /// `sub_number_order`.
        SubNumberOrder => "sub_number_order",
        /// `requirement_group`.
        RequirementGroup => "requirement_group",
    }
}

crate::open_enum! {
    /// Values of `CreateCommentResponseDataCommenterType` (open enum).
    pub enum CreateCommentResponseDataCommenterType {
        /// `admin`.
        Admin => "admin",
        /// `user`.
        User => "user",
    }
}

/// Generated from the OpenAPI schema for `CreateSubNumberOrdersReportRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateSubNumberOrdersReportRequest {
    /// Filter by country code
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Filter for orders created after this date
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at_gt: Option<String>,
    /// Filter for orders created before this date
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at_lt: Option<String>,
    /// Filter by customer reference
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Filter by specific order request ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_request_id: Option<String>,
    /// Filter by order status
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<CreateSubNumberOrdersReportRequestStatus>,
}

crate::open_enum! {
    /// Filter by order status
    pub enum CreateSubNumberOrdersReportRequestStatus {
        /// `pending`.
        Pending => "pending",
        /// `success`.
        Success => "success",
        /// `failure`.
        Failure => "failure",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetSubNumberOrderParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[include_phone_numbers\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<GetSubNumberOrderParamsFilter>,
}

/// Generated from the OpenAPI schema for `GetSubNumberOrderParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetSubNumberOrderParamsFilter {
    /// Include the first 50 phone number objects in the results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_phone_numbers: Option<bool>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCommentsParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[comment_record_type\], filter\[comment_record_id\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListCommentsParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListCommentsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCommentsParamsFilter {
    /// ID of the record the comments relate to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment_record_id: Option<String>,
    /// Record type that the comment relates to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment_record_type: Option<ListCommentsParamsFilterCommentRecordType>,
}

crate::open_enum! {
    /// Record type that the comment relates to
    pub enum ListCommentsParamsFilterCommentRecordType {
        /// `sub_number_order`.
        SubNumberOrder => "sub_number_order",
        /// `requirement_group`.
        RequirementGroup => "requirement_group",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListSubNumberOrdersParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[status\], filter\[order_request_id\], filter\[country_code\], filter\[phone_number_type\], filter\[phone_numbers_count\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListSubNumberOrdersParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListSubNumberOrdersParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListSubNumberOrdersParamsFilter {
    /// ISO alpha-2 country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// ID of the number order the sub number order belongs to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_request_id: Option<String>,
    /// Phone Number Type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<String>,
    /// Amount of numbers in the sub number order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers_count: Option<i64>,
    /// Filter sub number orders by status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type MarkCommentReadResponseData = serde_json::Value;

/// Generated from the OpenAPI schema for `NumberOrderPhoneNumber`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NumberOrderPhoneNumber {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bundle_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deadline: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_block_number: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locality: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_request_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<NumberOrderPhoneNumberPhoneNumberType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regulatory_requirements: Option<Vec<SubNumberOrderRegulatoryRequirementWithValue>>,
    /// True if all requirements are met for a phone number, false otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirements_met: Option<bool>,
    /// Status of requirements (if applicable)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirements_status: Option<NumberOrderPhoneNumberRequirementsStatus>,
    /// The status of the phone number in the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<NumberOrderPhoneNumberStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_number_order_id: Option<String>,
}

crate::open_enum! {
    /// Values of `NumberOrderPhoneNumberPhoneNumberType` (open enum).
    pub enum NumberOrderPhoneNumberPhoneNumberType {
        /// `local`.
        Local => "local",
        /// `toll_free`.
        TollFree => "toll_free",
        /// `mobile`.
        Mobile => "mobile",
        /// `national`.
        National => "national",
        /// `shared_cost`.
        SharedCost => "shared_cost",
        /// `landline`.
        Landline => "landline",
    }
}

crate::open_enum! {
    /// Status of requirements (if applicable)
    pub enum NumberOrderPhoneNumberRequirementsStatus {
        /// `pending`.
        Pending => "pending",
        /// `approved`.
        Approved => "approved",
        /// `cancelled`.
        Cancelled => "cancelled",
        /// `deleted`.
        Deleted => "deleted",
        /// `requirement-info-exception`.
        RequirementInfoException => "requirement-info-exception",
        /// `requirement-info-pending`.
        RequirementInfoPending => "requirement-info-pending",
        /// `requirement-info-under-review`.
        RequirementInfoUnderReview => "requirement-info-under-review",
    }
}

crate::open_enum! {
    /// The status of the phone number in the order.
    pub enum NumberOrderPhoneNumberStatus {
        /// `pending`.
        Pending => "pending",
        /// `success`.
        Success => "success",
        /// `failure`.
        Failure => "failure",
    }
}

/// Generated from the OpenAPI schema for `RetrieveCommentResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RetrieveCommentResponseData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment_record_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment_record_type: Option<RetrieveCommentResponseDataCommentRecordType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commenter: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commenter_type: Option<RetrieveCommentResponseDataCommenterType>,
    /// An ISO 8901 datetime string denoting when the comment was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// An ISO 8901 datetime string for when the comment was read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_at: Option<String>,
    /// An ISO 8901 datetime string for when the comment was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Values of `RetrieveCommentResponseDataCommentRecordType` (open enum).
    pub enum RetrieveCommentResponseDataCommentRecordType {
        /// `sub_number_order`.
        SubNumberOrder => "sub_number_order",
        /// `requirement_group`.
        RequirementGroup => "requirement_group",
    }
}

crate::open_enum! {
    /// Values of `RetrieveCommentResponseDataCommenterType` (open enum).
    pub enum RetrieveCommentResponseDataCommenterType {
        /// `admin`.
        Admin => "admin",
        /// `user`.
        User => "user",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct RetrieveOrderPhoneNumbersParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[country_code\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<RetrieveOrderPhoneNumbersParamsFilter>,
}

/// Generated from the OpenAPI schema for `RetrieveOrderPhoneNumbersParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct RetrieveOrderPhoneNumbersParamsFilter {
    /// Country code of the order phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
}

/// Generated from the OpenAPI schema for `SubNumberOrder`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SubNumberOrder {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// An ISO 8901 datetime string denoting when the number order was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// A customer reference string for customer look ups.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// True if the sub number order is a block sub number order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_block_sub_number_order: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_request_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_type: Option<SubNumberOrderPhoneNumberType>,
    /// The count of phone numbers in the number order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers_count: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regulatory_requirements: Option<Vec<SubNumberOrderRegulatoryRequirement>>,
    /// True if all requirements are met for every phone number, false otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirements_met: Option<bool>,
    /// The status of the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<SubNumberOrderStatus>,
    /// An ISO 8901 datetime string for when the number order was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

crate::open_enum! {
    /// Values of `SubNumberOrderPhoneNumberType` (open enum).
    pub enum SubNumberOrderPhoneNumberType {
        /// `local`.
        Local => "local",
        /// `toll_free`.
        TollFree => "toll_free",
        /// `mobile`.
        Mobile => "mobile",
        /// `national`.
        National => "national",
        /// `shared_cost`.
        SharedCost => "shared_cost",
        /// `landline`.
        Landline => "landline",
    }
}

/// Generated from the OpenAPI schema for `SubNumberOrderRegulatoryRequirement`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SubNumberOrderRegulatoryRequirement {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_type: Option<SubNumberOrderRegulatoryRequirementFieldType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Unique id for a requirement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement_id: Option<String>,
}

crate::open_enum! {
    /// Values of `SubNumberOrderRegulatoryRequirementFieldType` (open enum).
    pub enum SubNumberOrderRegulatoryRequirementFieldType {
        /// `textual`.
        Textual => "textual",
        /// `datetime`.
        Datetime => "datetime",
        /// `address`.
        Address => "address",
        /// `document`.
        Document => "document",
    }
}

/// Generated from the OpenAPI schema for `SubNumberOrderRegulatoryRequirementWithValue`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SubNumberOrderRegulatoryRequirementWithValue {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_type: Option<SubNumberOrderRegulatoryRequirementWithValueFieldType>,
    /// The value of the requirement, this could be an id to a resource or a string value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_value: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Unique id for a requirement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement_id: Option<String>,
}

crate::open_enum! {
    /// Values of `SubNumberOrderRegulatoryRequirementWithValueFieldType` (open enum).
    pub enum SubNumberOrderRegulatoryRequirementWithValueFieldType {
        /// `textual`.
        Textual => "textual",
        /// `datetime`.
        Datetime => "datetime",
        /// `address`.
        Address => "address",
        /// `document`.
        Document => "document",
    }
}

crate::open_enum! {
    /// The status of the order.
    pub enum SubNumberOrderStatus {
        /// `pending`.
        Pending => "pending",
        /// `success`.
        Success => "success",
        /// `failure`.
        Failure => "failure",
    }
}

/// Generated from the OpenAPI schema for `SubNumberOrdersReport`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SubNumberOrdersReport {
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// The filters that were applied to generate this report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<SubNumberOrdersReportFilters>,
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The type of order report.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_type: Option<String>,
    /// Indicates the completion level of the sub number orders report. The report must have a status of 'success' before it can be downloaded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<SubNumberOrdersReportStatus>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// The ID of the user who created the report.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

/// The filters that were applied to generate this report
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SubNumberOrdersReportFilters {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at_gt: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at_lt: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_request_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

crate::open_enum! {
    /// Indicates the completion level of the sub number orders report. The report must have a status of 'success' before it can be downloaded.
    pub enum SubNumberOrdersReportStatus {
        /// `pending`.
        Pending => "pending",
        /// `success`.
        Success => "success",
        /// `failed`.
        Failed => "failed",
        /// `expired`.
        Expired => "expired",
    }
}

/// Generated from the OpenAPI schema for `UpdateNumberOrderPhoneNumberRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateNumberOrderPhoneNumberRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regulatory_requirements: Option<Vec<UpdateRegulatoryRequirement>>,
}

/// Generated from the OpenAPI schema for `UpdateRegulatoryRequirement`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateRegulatoryRequirement {
    /// The value of the requirement. For address and document requirements, this should be the ID of the resource. For textual, this should be the value of the requirement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_value: Option<String>,
    /// Unique id for a requirement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement_id: Option<String>,
}

/// Generated from the OpenAPI schema for `UpdateSubNumberOrderRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateSubNumberOrderRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regulatory_requirements: Option<Vec<UpdateRegulatoryRequirement>>,
}
