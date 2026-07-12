//! `CSV Downloads` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `CSV Downloads` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct CsvDownloadsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> CsvDownloadsApi<'a> {
    /// List CSV downloads
    ///
    /// `GET /phone_numbers/csv_downloads`
    pub fn list_csv_downloads(
        &self,
        params: ListCsvDownloadsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<CsvDownload>> {
        self.client
            .op_body(http::Method::GET, "/phone_numbers/csv_downloads")
            .query(&params)
    }

    /// Create a CSV download
    ///
    /// `POST /phone_numbers/csv_downloads`
    pub fn create_csv_download(
        &self,
        params: CreateCsvDownloadParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<CsvDownload>> {
        self.client
            .op_body(http::Method::POST, "/phone_numbers/csv_downloads")
            .query(&params)
    }

    /// Retrieve a CSV download
    ///
    /// `GET /phone_numbers/csv_downloads/{id}`
    pub fn get_csv_download(
        &self,
        id: &str,
    ) -> crate::ApiRequest<'a, crate::ListResponse<CsvDownload>> {
        self.client.op_body(
            http::Method::GET,
            format!("/phone_numbers/csv_downloads/{}", crate::transport::pct(id)),
        )
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CreateCsvDownloadParams {
    /// Which format to use when generating the CSV file. The default for backwards compatibility is 'V1'
    #[serde(skip_serializing_if = "Option::is_none")]
    pub csv_format: Option<CreateCsvDownloadParamsCsvFormat>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[has_bundle\], filter\[tag\], filter\[connection_id\], filter\[phone_number\], filter\[status\], filter\[voice.connection_name\], filter\[voice.usage_payment_method\], filter\[billing_group_id\], filter\[emergency_address_id\], fil…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<CreateCsvDownloadParamsFilter>,
}

crate::open_enum! {
    /// Values of `CreateCsvDownloadParamsCsvFormat` (open enum).
    pub enum CreateCsvDownloadParamsCsvFormat {
        /// `V1`.
        V1 => "V1",
        /// `V2`.
        V2 => "V2",
    }
}

/// Generated from the OpenAPI schema for `CreateCsvDownloadParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CreateCsvDownloadParamsFilter {
    /// Filter by the billing_group_id associated with phone numbers. To filter to only phone numbers that have no billing group associated them, set the value of this filter to the string 'null'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_group_id: Option<String>,
    /// Filter by connection_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// Filter numbers via the customer_reference set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Filter by the emergency_address_id associated with phone numbers. To filter only phone numbers that have no emergency address associated with them, set the value of this filter to the string 'null'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emergency_address_id: Option<String>,
    /// Filter by phone number that have bundles.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_bundle: Option<String>,
    /// Filter by phone number. Requires at least three digits. Non-numerical characters will result in no values being returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Filter by phone number status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<CreateCsvDownloadParamsFilterStatus>,
    /// Filter by phone number tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Filter by voice connection name pattern matching.
    #[serde(
        rename = "voice.connection_name",
        skip_serializing_if = "Option::is_none"
    )]
    pub voice_connection_name: Option<CreateCsvDownloadParamsFilterVoiceConnectionName>,
    /// Filter by usage_payment_method.
    #[serde(
        rename = "voice.usage_payment_method",
        skip_serializing_if = "Option::is_none"
    )]
    pub voice_usage_payment_method: Option<CreateCsvDownloadParamsFilterVoiceUsagePaymentMethod>,
}

crate::open_enum! {
    /// Filter by phone number status.
    pub enum CreateCsvDownloadParamsFilterStatus {
        /// `purchase-pending`.
        PurchasePending => "purchase-pending",
        /// `purchase-failed`.
        PurchaseFailed => "purchase-failed",
        /// `port-pending`.
        PortPending => "port-pending",
        /// `active`.
        Active => "active",
        /// `deleted`.
        Deleted => "deleted",
        /// `port-failed`.
        PortFailed => "port-failed",
        /// `emergency-only`.
        EmergencyOnly => "emergency-only",
        /// `ported-out`.
        PortedOut => "ported-out",
        /// `port-out-pending`.
        PortOutPending => "port-out-pending",
    }
}

/// Filter by voice connection name pattern matching.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CreateCsvDownloadParamsFilterVoiceConnectionName {
    /// Filter contains connection name. Requires at least three characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
    /// Filter ends with connection name. Requires at least three characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_with: Option<String>,
    /// Filter by connection name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
    /// Filter starts with connection name. Requires at least three characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starts_with: Option<String>,
}

crate::open_enum! {
    /// Filter by usage_payment_method.
    pub enum CreateCsvDownloadParamsFilterVoiceUsagePaymentMethod {
        /// `pay-per-minute`.
        PayPerMinute => "pay-per-minute",
        /// `channel`.
        Channel => "channel",
    }
}

/// Generated from the OpenAPI schema for `CsvDownload`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CsvDownload {
    /// Identifies the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Indicates the completion level of the CSV report. Only complete CSV download requests will be able to be retrieved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<CsvDownloadStatus>,
    /// The URL at which the CSV file can be retrieved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

crate::open_enum! {
    /// Indicates the completion level of the CSV report. Only complete CSV download requests will be able to be retrieved.
    pub enum CsvDownloadStatus {
        /// `pending`.
        Pending => "pending",
        /// `complete`.
        Complete => "complete",
        /// `failed`.
        Failed => "failed",
        /// `expired`.
        Expired => "expired",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCsvDownloadsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListCsvDownloadsParamsPage>,
}

/// Generated from the OpenAPI schema for `ListCsvDownloadsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListCsvDownloadsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}
