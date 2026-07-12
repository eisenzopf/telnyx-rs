//! `Voice Channels` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Voice Channels` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct VoiceChannelsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> VoiceChannelsApi<'a> {
    /// List your voice channels for non-US zones
    ///
    /// `GET /channel_zones`
    pub fn get_channel_zones(
        &self,
        params: GetChannelZonesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<GcbChannelZone>> {
        self.client
            .op_body(http::Method::GET, "/channel_zones")
            .query(&params)
    }

    /// Update voice channels for non-US Zones
    ///
    /// `PUT /channel_zones/{channel_zone_id}`
    pub fn patch_channel_zone(
        &self,
        channel_zone_id: &str,
        body: PatchChannelZoneBody,
    ) -> crate::ApiRequest<'a, GcbChannelZone> {
        self.client
            .op_body(
                http::Method::PUT,
                format!("/channel_zones/{}", crate::transport::pct(channel_zone_id)),
            )
            .json(&body)
    }

    /// List your voice channels for US Zone
    ///
    /// `GET /inbound_channels`
    pub fn list_inbound_channels(&self) -> crate::ApiRequest<'a, ListInboundChannelsResponseData> {
        self.client.op_data(http::Method::GET, "/inbound_channels")
    }

    /// Update voice channels for US Zone
    ///
    /// `PATCH /inbound_channels`
    pub fn update_outbound_channels(
        &self,
        body: UpdateOutboundChannelsBody,
    ) -> crate::ApiRequest<'a, UpdateOutboundChannelsResponseData> {
        self.client
            .op_data(http::Method::PATCH, "/inbound_channels")
            .json(&body)
    }

    /// List All Numbers using Channel Billing
    ///
    /// `GET /list`
    pub fn get_all_numbers_channel_zones(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<GetAllNumbersChannelZonesResponseItem>> {
        self.client.op_body(http::Method::GET, "/list")
    }

    /// List Numbers using Channel Billing for a specific Zone
    ///
    /// `GET /list/{channel_zone_id}`
    pub fn get_numbers_channel_zones(
        &self,
        channel_zone_id: &str,
    ) -> crate::ApiRequest<'a, crate::ListResponse<GetNumbersChannelZonesResponseItem>> {
        self.client.op_body(
            http::Method::GET,
            format!("/list/{}", crate::transport::pct(channel_zone_id)),
        )
    }
}

/// Generated from the OpenAPI schema for `GcbChannelZone`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GcbChannelZone {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<i64>,
    /// List of countries (in ISO 3166-2, capitalized) members of the billing channel zone
    #[serde(skip_serializing_if = "Option::is_none")]
    pub countries: Option<Vec<String>>,
    /// ISO 8601 formatted date of when the channel zone was created
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<GcbChannelZoneRecordType>,
    /// ISO 8601 formatted date of when the channel zone was updated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Values of `GcbChannelZoneRecordType` (open enum).
    pub enum GcbChannelZoneRecordType {
        /// `channel_zone`.
        ChannelZone => "channel_zone",
    }
}

/// Generated from the OpenAPI schema for `GetAllNumbersChannelZonesResponseItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GetAllNumbersChannelZonesResponseItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_of_channels: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub numbers: Option<Vec<GetAllNumbersChannelZonesResponseItemNumbersItem>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone_name: Option<String>,
}

/// Generated from the OpenAPI schema for `GetAllNumbersChannelZonesResponseItemNumbersItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GetAllNumbersChannelZonesResponseItemNumbersItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetChannelZonesParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<GetChannelZonesParamsPage>,
}

/// Generated from the OpenAPI schema for `GetChannelZonesParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetChannelZonesParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `GetNumbersChannelZonesResponseItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GetNumbersChannelZonesResponseItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_of_channels: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub numbers: Option<Vec<GetNumbersChannelZonesResponseItemNumbersItem>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone_name: Option<String>,
}

/// Generated from the OpenAPI schema for `GetNumbersChannelZonesResponseItemNumbersItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GetNumbersChannelZonesResponseItemNumbersItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
}

/// Generated from the OpenAPI schema for `ListInboundChannelsResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ListInboundChannelsResponseData {
    /// The current number of concurrent channels set for the account
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<i64>,
    /// Identifies the type of the response
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}

/// Generated from the OpenAPI schema for `PatchChannelZoneBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PatchChannelZoneBody {
    /// The number of reserved channels
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<i64>,
}

/// Generated from the OpenAPI schema for `UpdateOutboundChannelsBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateOutboundChannelsBody {
    /// The new number of concurrent channels for the account
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<i64>,
}

/// Generated from the OpenAPI schema for `UpdateOutboundChannelsResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateOutboundChannelsResponseData {
    /// The number of channels set for the account
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<i64>,
    /// Identifies the type of the response
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}
