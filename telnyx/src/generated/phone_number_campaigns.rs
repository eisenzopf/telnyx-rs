//! `Phone Number Campaigns` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Phone Number Campaigns` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct PhoneNumberCampaignsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> PhoneNumberCampaignsApi<'a> {
    /// Create New Phone Number Campaign
    ///
    /// `PUT /10dlc/phone_number_campaigns/{phoneNumber}`
    pub fn put_phone_number_campaign(
        &self,
        phone_number: &str,
        body: PhoneNumberCampaignCreate,
    ) -> crate::ApiRequest<'a, PhoneNumberCampaign> {
        self.client
            .op_body(
                http::Method::PUT,
                format!(
                    "/10dlc/phone_number_campaigns/{}",
                    crate::transport::pct(phone_number)
                ),
            )
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `PhoneNumberCampaign`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumberCampaign {
    /// The assignment status of the number.
    #[serde(rename = "assignmentStatus", skip_serializing_if = "Option::is_none")]
    pub assignment_status: Option<PhoneNumberCampaignAssignmentStatus>,
    /// Brand ID. Empty if the number is associated to a shared campaign.
    #[serde(rename = "brandId", skip_serializing_if = "Option::is_none")]
    pub brand_id: Option<String>,
    /// For shared campaigns, this is the TCR campaign ID, otherwise it is the campaign ID
    #[serde(rename = "campaignId", skip_serializing_if = "Option::is_none")]
    pub campaign_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "createdAt", skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Extra info about a failure to assign/unassign a number. Relevant only if the assignmentStatus is either FAILED_ASSIGNMENT or FAILED_UNASSIGNMENT
    #[serde(rename = "failureReasons", skip_serializing_if = "Option::is_none")]
    pub failure_reasons: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "phoneNumber", skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// TCR's alphanumeric ID for the brand.
    #[serde(rename = "tcrBrandId", skip_serializing_if = "Option::is_none")]
    pub tcr_brand_id: Option<String>,
    /// TCR's alphanumeric ID for the campaign.
    #[serde(rename = "tcrCampaignId", skip_serializing_if = "Option::is_none")]
    pub tcr_campaign_id: Option<String>,
    /// Campaign ID. Empty if the number is associated to a shared campaign.
    #[serde(rename = "telnyxCampaignId", skip_serializing_if = "Option::is_none")]
    pub telnyx_campaign_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "updatedAt", skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// The assignment status of the number.
    pub enum PhoneNumberCampaignAssignmentStatus {
        /// `FAILED_ASSIGNMENT`.
        FailedAssignment => "FAILED_ASSIGNMENT",
        /// `PENDING_ASSIGNMENT`.
        PendingAssignment => "PENDING_ASSIGNMENT",
        /// `ASSIGNED`.
        Assigned => "ASSIGNED",
        /// `PENDING_UNASSIGNMENT`.
        PendingUnassignment => "PENDING_UNASSIGNMENT",
        /// `FAILED_UNASSIGNMENT`.
        FailedUnassignment => "FAILED_UNASSIGNMENT",
    }
}

/// Generated from the OpenAPI schema for `PhoneNumberCampaignCreate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhoneNumberCampaignCreate {
    /// The ID of the campaign you want to link to the specified phone number.
    #[serde(rename = "campaignId", skip_serializing_if = "Option::is_none")]
    pub campaign_id: Option<String>,
    /// The phone number you want to link to a specified campaign.
    #[serde(rename = "phoneNumber", skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
}
