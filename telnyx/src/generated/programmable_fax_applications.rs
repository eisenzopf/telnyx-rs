//! `Programmable Fax Applications` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Programmable Fax Applications` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct ProgrammableFaxApplicationsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> ProgrammableFaxApplicationsApi<'a> {
    /// List all Fax Applications
    ///
    /// `GET /fax_applications`
    pub fn list_fax_applications(
        &self,
        params: ListFaxApplicationsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<FaxApplication>> {
        self.client
            .op_body(http::Method::GET, "/fax_applications")
            .query(&params)
    }

    /// Creates a Fax Application
    ///
    /// `POST /fax_applications`
    pub fn create_fax_application(
        &self,
        body: CreateFaxApplicationRequest,
    ) -> crate::ApiRequest<'a, FaxApplication> {
        self.client
            .op_data(http::Method::POST, "/fax_applications")
            .json(&body)
    }

    /// Retrieve a Fax Application
    ///
    /// `GET /fax_applications/{id}`
    pub fn get_fax_application(&self, id: &str) -> crate::ApiRequest<'a, FaxApplication> {
        self.client.op_data(
            http::Method::GET,
            format!("/fax_applications/{}", crate::transport::pct(id)),
        )
    }

    /// Update a Fax Application
    ///
    /// `PATCH /fax_applications/{id}`
    pub fn update_fax_application(
        &self,
        id: &str,
        body: UpdateFaxApplicationRequest,
    ) -> crate::ApiRequest<'a, FaxApplication> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/fax_applications/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Deletes a Fax Application
    ///
    /// `DELETE /fax_applications/{id}`
    pub fn delete_fax_application(&self, id: &str) -> crate::ApiRequest<'a, FaxApplication> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/fax_applications/{}", crate::transport::pct(id)),
        )
    }
}

crate::open_enum! {
    /// `Latency` directs Telnyx to route media through the site with the lowest round-trip time to the user's connection. Telnyx calculates this time using ICMP ping messages. This can be disabled by specifying a site to handle all media.
    pub enum AnchorsiteOverride {
        /// `Latency`.
        Latency => "Latency",
        /// `Chicago, IL`.
        ChicagoIl => "Chicago, IL",
        /// `Ashburn, VA`.
        AshburnVa => "Ashburn, VA",
        /// `San Jose, CA`.
        SanJoseCa => "San Jose, CA",
        /// `Sydney, Australia`.
        SydneyAustralia => "Sydney, Australia",
        /// `Amsterdam, Netherlands`.
        AmsterdamNetherlands => "Amsterdam, Netherlands",
        /// `London, UK`.
        LondonUk => "London, UK",
        /// `Toronto, Canada`.
        TorontoCanada => "Toronto, Canada",
        /// `Vancouver, Canada`.
        VancouverCanada => "Vancouver, Canada",
        /// `Frankfurt, Germany`.
        FrankfurtGermany => "Frankfurt, Germany",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type ApplicationName = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type ConnectionActive = serde_json::Value;

/// Generated from the OpenAPI schema for `CreateFaxApplicationRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateFaxApplicationRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<ConnectionActive>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchorsite_override: Option<AnchorsiteOverride>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_name: Option<ApplicationName>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<CreateFaxApplicationRequestInbound>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<CreateFaxApplicationRequestOutbound>,
    /// Tags associated with the Fax Application.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_failover_url: Option<WebhookEventFailoverUrl>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_url: Option<WebhookEventUrl>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_timeout_secs: Option<WebhookTimeoutSecs>,
}

/// Generated from the OpenAPI schema for `CreateFaxApplicationRequestInbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateFaxApplicationRequestInbound {
    /// When set, this will limit the number of concurrent inbound calls to phone numbers associated with this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Specifies a subdomain that can be used to receive Inbound calls to a Connection, in the same way a phone number is used, from a SIP endpoint. Example: the subdomain "example.sip.telnyx.com" can be called from any SIP endpoint by using the SIP URI "sip:@example.sip.telnyx.com" where the user part can…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_subdomain: Option<String>,
    /// This option can be enabled to receive calls from: "Anyone" (any SIP endpoint in the public Internet) or "Only my connections" (any connection assigned to the same Telnyx user).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_subdomain_receive_settings:
        Option<CreateFaxApplicationRequestInboundSipSubdomainReceiveSettings>,
}

crate::open_enum! {
    /// This option can be enabled to receive calls from: "Anyone" (any SIP endpoint in the public Internet) or "Only my connections" (any connection assigned to the same Telnyx user).
    pub enum CreateFaxApplicationRequestInboundSipSubdomainReceiveSettings {
        /// `only_my_connections`.
        OnlyMyConnections => "only_my_connections",
        /// `from_anyone`.
        FromAnyone => "from_anyone",
    }
}

/// Generated from the OpenAPI schema for `CreateFaxApplicationRequestOutbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateFaxApplicationRequestOutbound {
    /// When set, this will limit the number of concurrent outbound calls to phone numbers associated with this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_voice_profile_id: Option<OutboundVoiceProfileId>,
}

/// Generated from the OpenAPI schema for `FaxApplication`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct FaxApplication {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<ConnectionActive>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchorsite_override: Option<AnchorsiteOverride>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_name: Option<ApplicationName>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<IntId>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<FaxApplicationInbound>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<FaxApplicationOutbound>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Tags associated with the Fax Application.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_failover_url: Option<WebhookEventFailoverUrl>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_url: Option<WebhookEventUrl>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_timeout_secs: Option<WebhookTimeoutSecs>,
}

/// Generated from the OpenAPI schema for `FaxApplicationInbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct FaxApplicationInbound {
    /// When set, this will limit the number of concurrent inbound calls to phone numbers associated with this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Specifies a subdomain that can be used to receive Inbound calls to a Connection, in the same way a phone number is used, from a SIP endpoint. Example: the subdomain "example.sip.telnyx.com" can be called from any SIP endpoint by using the SIP URI "sip:@example.sip.telnyx.com" where the user part can…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_subdomain: Option<String>,
    /// This option can be enabled to receive calls from: "Anyone" (any SIP endpoint in the public Internet) or "Only my connections" (any connection assigned to the same Telnyx user).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_subdomain_receive_settings: Option<FaxApplicationInboundSipSubdomainReceiveSettings>,
}

crate::open_enum! {
    /// This option can be enabled to receive calls from: "Anyone" (any SIP endpoint in the public Internet) or "Only my connections" (any connection assigned to the same Telnyx user).
    pub enum FaxApplicationInboundSipSubdomainReceiveSettings {
        /// `only_my_connections`.
        OnlyMyConnections => "only_my_connections",
        /// `from_anyone`.
        FromAnyone => "from_anyone",
    }
}

/// Generated from the OpenAPI schema for `FaxApplicationOutbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct FaxApplicationOutbound {
    /// When set, this will limit the number of concurrent outbound calls to phone numbers associated with this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_voice_profile_id: Option<OutboundVoiceProfileId>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type FaxEmailRecipient = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type IntId = serde_json::Value;

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListFaxApplicationsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListFaxApplicationsParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[application_name\]\[contains\], filter\[outbound_voice_profile_id\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListFaxApplicationsParamsFilter>,
    /// Specifies the sort order for results. By default sorting direction is ascending. To have the results sorted in descending order add the \<code\> -\</code\> prefix.\<br/\>\<br/\> That is: \<ul\> \<li\> \<code\>application_name\</code\>: sorts the result by the \<code\>application_name\</code\> field …
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListFaxApplicationsParamsSort>,
}

/// Generated from the OpenAPI schema for `ListFaxApplicationsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListFaxApplicationsParamsFilter {
    /// Application name filtering operations
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_name: Option<ListFaxApplicationsParamsFilterApplicationName>,
    /// Identifies the associated outbound voice profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_voice_profile_id: Option<String>,
}

/// Application name filtering operations
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListFaxApplicationsParamsFilterApplicationName {
    /// If present, applications with \<code\>application_name\</code\> containing the given value will be returned. Matching is not case-sensitive. Requires at least three characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
}

/// Generated from the OpenAPI schema for `ListFaxApplicationsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListFaxApplicationsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

crate::open_enum! {
    /// Values of `ListFaxApplicationsParamsSort` (open enum).
    pub enum ListFaxApplicationsParamsSort {
        /// `created_at`.
        CreatedAt => "created_at",
        /// `application_name`.
        ApplicationName => "application_name",
        /// `active`.
        Active => "active",
    }
}

/// Free-form schema in the spec; kept as raw JSON.
pub type OutboundVoiceProfileId = serde_json::Value;

/// Generated from the OpenAPI schema for `UpdateFaxApplicationRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateFaxApplicationRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<ConnectionActive>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchorsite_override: Option<AnchorsiteOverride>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_name: Option<ApplicationName>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fax_email_recipient: Option<FaxEmailRecipient>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<UpdateFaxApplicationRequestInbound>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<UpdateFaxApplicationRequestOutbound>,
    /// Tags associated with the Fax Application.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_failover_url: Option<WebhookEventFailoverUrl>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_event_url: Option<WebhookEventUrl>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_timeout_secs: Option<WebhookTimeoutSecs>,
}

/// Generated from the OpenAPI schema for `UpdateFaxApplicationRequestInbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateFaxApplicationRequestInbound {
    /// When set, this will limit the number of concurrent inbound calls to phone numbers associated with this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Specifies a subdomain that can be used to receive Inbound calls to a Connection, in the same way a phone number is used, from a SIP endpoint. Example: the subdomain "example.sip.telnyx.com" can be called from any SIP endpoint by using the SIP URI "sip:@example.sip.telnyx.com" where the user part can…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_subdomain: Option<String>,
    /// This option can be enabled to receive calls from: "Anyone" (any SIP endpoint in the public Internet) or "Only my connections" (any connection assigned to the same Telnyx user).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_subdomain_receive_settings:
        Option<UpdateFaxApplicationRequestInboundSipSubdomainReceiveSettings>,
}

crate::open_enum! {
    /// This option can be enabled to receive calls from: "Anyone" (any SIP endpoint in the public Internet) or "Only my connections" (any connection assigned to the same Telnyx user).
    pub enum UpdateFaxApplicationRequestInboundSipSubdomainReceiveSettings {
        /// `only_my_connections`.
        OnlyMyConnections => "only_my_connections",
        /// `from_anyone`.
        FromAnyone => "from_anyone",
    }
}

/// Generated from the OpenAPI schema for `UpdateFaxApplicationRequestOutbound`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateFaxApplicationRequestOutbound {
    /// When set, this will limit the number of concurrent outbound calls to phone numbers associated with this connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_voice_profile_id: Option<OutboundVoiceProfileId>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type WebhookEventFailoverUrl = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type WebhookEventUrl = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type WebhookTimeoutSecs = serde_json::Value;
