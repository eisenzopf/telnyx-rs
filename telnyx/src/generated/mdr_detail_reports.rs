//! `MDR Detail Reports` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `MDR Detail Reports` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct MdrDetailReportsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> MdrDetailReportsApi<'a> {
    /// Fetch all Mdr records
    ///
    /// `GET /reports/mdrs`
    pub fn get_paginated_mdrs(
        &self,
        params: GetPaginatedMdrsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<MdrDetailResponse>> {
        self.client
            .op_body(http::Method::GET, "/reports/mdrs")
            .query(&params)
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetPaginatedMdrsParams {
    /// Pagination start date
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// Pagination end date
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// Filter results by identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Filter results by direction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<GetPaginatedMdrsParamsDirection>,
    /// Filter results by profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    /// Filter results by cld.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cld: Option<String>,
    /// Filter results by cli.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cli: Option<String>,
    /// Filter results by status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<GetPaginatedMdrsParamsStatus>,
    /// Filter results by message type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_type: Option<GetPaginatedMdrsParamsMessageType>,
}

crate::open_enum! {
    /// Direction (inbound or outbound)
    pub enum GetPaginatedMdrsParamsDirection {
        /// `INBOUND`.
        Inbound => "INBOUND",
        /// `OUTBOUND`.
        Outbound => "OUTBOUND",
    }
}

crate::open_enum! {
    /// Type of message
    pub enum GetPaginatedMdrsParamsMessageType {
        /// `SMS`.
        Sms => "SMS",
        /// `MMS`.
        Mms => "MMS",
    }
}

crate::open_enum! {
    /// Message status
    pub enum GetPaginatedMdrsParamsStatus {
        /// `GW_TIMEOUT`.
        GwTimeout => "GW_TIMEOUT",
        /// `DELIVERED`.
        Delivered => "DELIVERED",
        /// `DLR_UNCONFIRMED`.
        DlrUnconfirmed => "DLR_UNCONFIRMED",
        /// `DLR_TIMEOUT`.
        DlrTimeout => "DLR_TIMEOUT",
        /// `RECEIVED`.
        Received => "RECEIVED",
        /// `GW_REJECT`.
        GwReject => "GW_REJECT",
        /// `FAILED`.
        Failed => "FAILED",
    }
}

/// Generated from the OpenAPI schema for `MdrDetailResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MdrDetailResponse {
    /// The destination number for a call, or the callee
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cld: Option<String>,
    /// The number associated with the person initiating the call, or the caller
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cli: Option<String>,
    /// Final cost. Cost is calculated as rate * parts
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<String>,
    /// Message sent time
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Currency of the rate and cost
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<MdrDetailResponseCurrency>,
    /// Direction of message - inbound or outbound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
    /// Id of message detail record
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Type of message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_type: Option<MdrDetailResponseMessageType>,
    /// Number of parts this message has. Max number of character is 160. If message contains more characters then that it will be broken down in multiple parts
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parts: Option<f64>,
    /// Configured profile name. New profiles can be created and configured on Telnyx portal
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_name: Option<String>,
    /// Rate applied to the message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Message status
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<MdrDetailResponseStatus>,
}

crate::open_enum! {
    /// Currency of the rate and cost
    pub enum MdrDetailResponseCurrency {
        /// `AUD`.
        Aud => "AUD",
        /// `CAD`.
        Cad => "CAD",
        /// `EUR`.
        Eur => "EUR",
        /// `GBP`.
        Gbp => "GBP",
        /// `USD`.
        Usd => "USD",
    }
}

crate::open_enum! {
    /// Type of message
    pub enum MdrDetailResponseMessageType {
        /// `SMS`.
        Sms => "SMS",
        /// `MMS`.
        Mms => "MMS",
    }
}

crate::open_enum! {
    /// Message status
    pub enum MdrDetailResponseStatus {
        /// `GW_TIMEOUT`.
        GwTimeout => "GW_TIMEOUT",
        /// `DELIVERED`.
        Delivered => "DELIVERED",
        /// `DLR_UNCONFIRMED`.
        DlrUnconfirmed => "DLR_UNCONFIRMED",
        /// `DLR_TIMEOUT`.
        DlrTimeout => "DLR_TIMEOUT",
        /// `RECEIVED`.
        Received => "RECEIVED",
        /// `GW_REJECT`.
        GwReject => "GW_REJECT",
        /// `FAILED`.
        Failed => "FAILED",
    }
}
