//! `Bulk Phone Number Campaigns` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Bulk Phone Number Campaigns` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct BulkPhoneNumberCampaignsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> BulkPhoneNumberCampaignsApi<'a> {
    /// Assign Messaging Profile To Campaign
    ///
    /// `POST /10dlc/phoneNumberAssignmentByProfile`
    pub fn post_assign_messaging_profile_to_campaign(
        &self,
        body: AssignProfileToCampaignRequest,
    ) -> crate::ApiRequest<'a, AssignProfileToCampaignResponse> {
        self.client
            .op_body(http::Method::POST, "/10dlc/phoneNumberAssignmentByProfile")
            .json(&body)
    }

    /// Get Assignment Task Status
    ///
    /// `GET /10dlc/phoneNumberAssignmentByProfile/{taskId}`
    pub fn get_assignment_task_status(
        &self,
        task_id: &str,
    ) -> crate::ApiRequest<'a, AssignmentTaskStatusResponse> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/10dlc/phoneNumberAssignmentByProfile/{}",
                crate::transport::pct(task_id)
            ),
        )
    }

    /// Get Phone Number Status
    ///
    /// `GET /10dlc/phoneNumberAssignmentByProfile/{taskId}/phoneNumbers`
    pub fn get_phone_number_status(
        &self,
        task_id: &str,
        params: GetPhoneNumberStatusParams,
    ) -> crate::ApiRequest<'a, PhoneNumberStatusResponsePaginated> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/10dlc/phoneNumberAssignmentByProfile/{}/phoneNumbers",
                    crate::transport::pct(task_id)
                ),
            )
            .query(&params)
    }
}

/// Generated from the OpenAPI schema for `AssignProfileToCampaignRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AssignProfileToCampaignRequest {
    /// The ID of the campaign you want to link to the specified messaging profile. If you supply this ID in the request, do not also include a tcrCampaignId.
    #[serde(rename = "campaignId", skip_serializing_if = "Option::is_none")]
    pub campaign_id: Option<String>,
    /// The ID of the messaging profile that you want to link to the specified campaign.
    #[serde(rename = "messagingProfileId", skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// The TCR ID of the shared campaign you want to link to the specified messaging profile (for campaigns not created using Telnyx 10DLC services only). If you supply this ID in the request, do not also include a campaignId.
    #[serde(rename = "tcrCampaignId", skip_serializing_if = "Option::is_none")]
    pub tcr_campaign_id: Option<String>,
}

/// Generated from the OpenAPI schema for `AssignProfileToCampaignResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AssignProfileToCampaignResponse {
    /// The ID of the campaign you want to link to the specified messaging profile. If you supply this ID in the request, do not also include a tcrCampaignId.
    #[serde(rename = "campaignId", skip_serializing_if = "Option::is_none")]
    pub campaign_id: Option<String>,
    /// The ID of the messaging profile that you want to link to the specified campaign.
    #[serde(rename = "messagingProfileId", skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// The ID of the task associated with assigning a messaging profile to a campaign.
    #[serde(rename = "taskId", skip_serializing_if = "Option::is_none")]
    pub task_id: Option<String>,
    /// The TCR ID of the shared campaign you want to link to the specified messaging profile (for campaigns not created using Telnyx 10DLC services only). If you supply this ID in the request, do not also include a campaignId.
    #[serde(rename = "tcrCampaignId", skip_serializing_if = "Option::is_none")]
    pub tcr_campaign_id: Option<String>,
}

/// Generated from the OpenAPI schema for `AssignmentTaskStatusResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AssignmentTaskStatusResponse {
    /// Undocumented by the spec.
    #[serde(rename = "createdAt", skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// The status of the task associated with assigning a messaging profile to a campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "taskId", skip_serializing_if = "Option::is_none")]
    pub task_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "updatedAt", skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetPhoneNumberStatusParams {
    /// Number of records to return per page.
    #[serde(rename = "recordsPerPage", skip_serializing_if = "Option::is_none")]
    pub records_per_page: Option<i64>,
    /// Page number to retrieve (1-based).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
}

/// Generated from the OpenAPI schema for `PhoneNumberStatusResponsePaginated`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumberStatusResponsePaginated {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub records: Option<Vec<ProfileAssignmentPhoneNumbers>>,
}

/// Generated from the OpenAPI schema for `ProfileAssignmentPhoneNumbers`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ProfileAssignmentPhoneNumbers {
    /// The phone number that the status is being checked for.
    #[serde(rename = "phoneNumber", skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// The status of the associated phone number assignment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The ID of the task associated with the phone number.
    #[serde(rename = "taskId", skip_serializing_if = "Option::is_none")]
    pub task_id: Option<String>,
}
