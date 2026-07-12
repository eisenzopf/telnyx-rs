//! `Campaign` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Campaign` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct CampaignApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> CampaignApi<'a> {
    /// Accept Shared Campaign
    ///
    /// `POST /10dlc/campaign/acceptSharing/{campaignId}`
    pub fn accept_campaign(
        &self,
        campaign_id: &str,
    ) -> crate::ApiRequest<'a, std::collections::HashMap<String, serde_json::Value>> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/10dlc/campaign/acceptSharing/{}",
                crate::transport::pct(campaign_id)
            ),
        )
    }

    /// Get Campaign Cost
    ///
    /// `GET /10dlc/campaign/usecase/cost`
    pub fn get_campaign_cost(
        &self,
        params: GetCampaignCostParams,
    ) -> crate::ApiRequest<'a, CampaignCost> {
        self.client
            .op_body(http::Method::GET, "/10dlc/campaign/usecase/cost")
            .query(&params)
    }

    /// Update campaign
    ///
    /// `PUT /10dlc/campaign/{campaignId}`
    pub fn update_campaign(
        &self,
        campaign_id: &str,
        body: UpdateCampaignRequest,
    ) -> crate::ApiRequest<'a, TelnyxCampaignCsp> {
        self.client
            .op_body(
                http::Method::PUT,
                format!("/10dlc/campaign/{}", crate::transport::pct(campaign_id)),
            )
            .json(&body)
    }

    /// Submit campaign appeal for manual review
    ///
    /// `POST /10dlc/campaign/{campaignId}/appeal`
    pub fn appeal_campaign(
        &self,
        campaign_id: &str,
        body: AppealCampaignBody,
    ) -> crate::ApiRequest<'a, AppealCampaignResponse> {
        self.client
            .op_body(
                http::Method::POST,
                format!(
                    "/10dlc/campaign/{}/appeal",
                    crate::transport::pct(campaign_id)
                ),
            )
            .json(&body)
    }

    /// Get Campaign Mno Metadata
    ///
    /// `GET /10dlc/campaign/{campaignId}/mnoMetadata`
    pub fn get_campaign_mno_metadata(
        &self,
        campaign_id: &str,
    ) -> crate::ApiRequest<'a, MnoMetadata> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/10dlc/campaign/{}/mnoMetadata",
                crate::transport::pct(campaign_id)
            ),
        )
    }

    /// Get campaign operation status
    ///
    /// `GET /10dlc/campaign/{campaignId}/operationStatus`
    pub fn get_campaign_operation_status(
        &self,
        campaign_id: &str,
    ) -> crate::ApiRequest<'a, std::collections::HashMap<String, serde_json::Value>> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/10dlc/campaign/{}/operationStatus",
                crate::transport::pct(campaign_id)
            ),
        )
    }

    /// Get OSR campaign attributes
    ///
    /// `GET /10dlc/campaign/{campaignId}/osr/attributes`
    pub fn get_campaign_osr_attributes(
        &self,
        campaign_id: &str,
    ) -> crate::ApiRequest<'a, std::collections::HashMap<String, serde_json::Value>> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/10dlc/campaign/{}/osr/attributes",
                crate::transport::pct(campaign_id)
            ),
        )
    }

    /// Get Sharing Status
    ///
    /// `GET /10dlc/campaign/{campaignId}/sharing`
    pub fn get_campaign_sharing_status(
        &self,
        campaign_id: &str,
    ) -> crate::ApiRequest<'a, CampaignSharingChain> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/10dlc/campaign/{}/sharing",
                crate::transport::pct(campaign_id)
            ),
        )
    }

    /// Qualify By Usecase
    ///
    /// `GET /10dlc/campaignBuilder/brand/{brandId}/usecase/{usecase}`
    pub fn get_usecase_qualification(
        &self,
        brand_id: &str,
        usecase: &str,
    ) -> crate::ApiRequest<'a, UsecaseMetadata> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/10dlc/campaignBuilder/brand/{}/usecase/{}",
                crate::transport::pct(brand_id),
                crate::transport::pct(usecase)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `AppealCampaignBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AppealCampaignBody {
    /// Detailed explanation of why the campaign should be reconsidered and what changes have been made to address the rejection reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub appeal_reason: Option<String>,
}

/// Generated from the OpenAPI schema for `AppealCampaignResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AppealCampaignResponse {
    /// Timestamp when the appeal was submitted
    #[serde(skip_serializing_if = "Option::is_none")]
    pub appealed_at: Option<String>,
}

/// Generated from the OpenAPI schema for `CampaignCost`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CampaignCost {
    /// Undocumented by the spec.
    #[serde(rename = "campaignUsecase", skip_serializing_if = "Option::is_none")]
    pub campaign_usecase: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "monthlyCost", skip_serializing_if = "Option::is_none")]
    pub monthly_cost: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "upFrontCost", skip_serializing_if = "Option::is_none")]
    pub up_front_cost: Option<String>,
}

/// Generated from the OpenAPI schema for `CampaignSharingChain`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CampaignSharingChain {
    /// Undocumented by the spec.
    #[serde(rename = "sharedByMe", skip_serializing_if = "Option::is_none")]
    pub shared_by_me: Option<CampaignSharingStatus>,
    /// Undocumented by the spec.
    #[serde(rename = "sharedWithMe", skip_serializing_if = "Option::is_none")]
    pub shared_with_me: Option<CampaignSharingStatus>,
}

/// Generated from the OpenAPI schema for `CampaignSharingStatus`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CampaignSharingStatus {
    /// Undocumented by the spec.
    #[serde(rename = "downstreamCnpId", skip_serializing_if = "Option::is_none")]
    pub downstream_cnp_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "sharedDate", skip_serializing_if = "Option::is_none")]
    pub shared_date: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "sharingStatus", skip_serializing_if = "Option::is_none")]
    pub sharing_status: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "statusDate", skip_serializing_if = "Option::is_none")]
    pub status_date: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "upstreamCnpId", skip_serializing_if = "Option::is_none")]
    pub upstream_cnp_id: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetCampaignCostParams {
    /// Filter results by usecase.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usecase: Option<String>,
}

/// Generated from the OpenAPI schema for `MnoMetadata`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MnoMetadata {
    /// Undocumented by the spec.
    #[serde(rename = "10999", skip_serializing_if = "Option::is_none")]
    pub n10999: Option<MnoMetadataItem>,
}

/// Generated from the OpenAPI schema for `MnoMetadataItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MnoMetadataItem {
    /// Undocumented by the spec.
    #[serde(rename = "minMsgSamples", skip_serializing_if = "Option::is_none")]
    pub min_msg_samples: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mno: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "mnoReview", skip_serializing_if = "Option::is_none")]
    pub mno_review: Option<bool>,
    /// Undocumented by the spec.
    #[serde(rename = "mnoSupport", skip_serializing_if = "Option::is_none")]
    pub mno_support: Option<bool>,
    /// Undocumented by the spec.
    #[serde(rename = "noEmbeddedLink", skip_serializing_if = "Option::is_none")]
    pub no_embedded_link: Option<bool>,
    /// Undocumented by the spec.
    #[serde(rename = "noEmbeddedPhone", skip_serializing_if = "Option::is_none")]
    pub no_embedded_phone: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qualify: Option<bool>,
    /// Undocumented by the spec.
    #[serde(rename = "reqSubscriberHelp", skip_serializing_if = "Option::is_none")]
    pub req_subscriber_help: Option<bool>,
    /// Undocumented by the spec.
    #[serde(rename = "reqSubscriberOptin", skip_serializing_if = "Option::is_none")]
    pub req_subscriber_optin: Option<bool>,
    /// Undocumented by the spec.
    #[serde(
        rename = "reqSubscriberOptout",
        skip_serializing_if = "Option::is_none"
    )]
    pub req_subscriber_optout: Option<bool>,
}

/// Campaign is generated by the 10DLC registry once the corresponding campaign request is approved. Each campaign is assigned a unique identifier - **campaignId**. Once a campaign is activated, limited information is published to the NetNumber OSR service for consumption by members of the ecosystem. Wh…
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TelnyxCampaignCsp {
    /// Age gated content in campaign.
    #[serde(rename = "ageGated", skip_serializing_if = "Option::is_none")]
    pub age_gated: Option<bool>,
    /// Campaign subscription auto-renewal status.
    #[serde(rename = "autoRenewal", skip_serializing_if = "Option::is_none")]
    pub auto_renewal: Option<bool>,
    /// Campaign recent billed date.
    #[serde(rename = "billedDate", skip_serializing_if = "Option::is_none")]
    pub billed_date: Option<String>,
    /// Display or marketing name of the brand.
    #[serde(rename = "brandDisplayName", skip_serializing_if = "Option::is_none")]
    pub brand_display_name: Option<String>,
    /// Unique identifier assigned to the brand.
    #[serde(rename = "brandId", skip_serializing_if = "Option::is_none")]
    pub brand_id: Option<String>,
    /// Unique identifier for a campaign.
    #[serde(rename = "campaignId", skip_serializing_if = "Option::is_none")]
    pub campaign_id: Option<String>,
    /// Campaign status
    #[serde(rename = "campaignStatus", skip_serializing_if = "Option::is_none")]
    pub campaign_status: Option<TelnyxCampaignCspCampaignStatus>,
    /// Unix timestamp when campaign was created.
    #[serde(rename = "createDate", skip_serializing_if = "Option::is_none")]
    pub create_date: Option<String>,
    /// Alphanumeric identifier of the CSP associated with this campaign.
    #[serde(rename = "cspId", skip_serializing_if = "Option::is_none")]
    pub csp_id: Option<String>,
    /// Summary description of this campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "directLending", skip_serializing_if = "Option::is_none")]
    pub direct_lending: Option<bool>,
    /// Does message generated by the campaign include URL link in SMS?
    #[serde(rename = "embeddedLink", skip_serializing_if = "Option::is_none")]
    pub embedded_link: Option<bool>,
    /// Sample of an embedded link that will be sent to subscribers.
    #[serde(rename = "embeddedLinkSample", skip_serializing_if = "Option::is_none")]
    pub embedded_link_sample: Option<String>,
    /// Does message generated by the campaign include phone number in SMS?
    #[serde(rename = "embeddedPhone", skip_serializing_if = "Option::is_none")]
    pub embedded_phone: Option<bool>,
    /// Failure reasons if campaign submission failed
    #[serde(rename = "failureReasons", skip_serializing_if = "Option::is_none")]
    pub failure_reasons: Option<String>,
    /// Subscriber help keywords. Multiple keywords are comma separated without space.
    #[serde(rename = "helpKeywords", skip_serializing_if = "Option::is_none")]
    pub help_keywords: Option<String>,
    /// Help message of the campaign.
    #[serde(rename = "helpMessage", skip_serializing_if = "Option::is_none")]
    pub help_message: Option<String>,
    /// Indicates whether the campaign has a T-Mobile number pool ID associated with it.
    #[serde(
        rename = "isTMobileNumberPoolingEnabled",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_t_mobile_number_pooling_enabled: Option<bool>,
    /// Indicates whether the campaign is registered with T-Mobile.
    #[serde(
        rename = "isTMobileRegistered",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_t_mobile_registered: Option<bool>,
    /// Indicates whether the campaign is suspended with T-Mobile.
    #[serde(rename = "isTMobileSuspended", skip_serializing_if = "Option::is_none")]
    pub is_t_mobile_suspended: Option<bool>,
    /// Message flow description.
    #[serde(rename = "messageFlow", skip_serializing_if = "Option::is_none")]
    pub message_flow: Option<String>,
    /// Campaign created from mock brand. Mocked campaign cannot be shared with an upstream CNP.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mock: Option<bool>,
    /// When the campaign would be due for its next renew/bill date.
    #[serde(
        rename = "nextRenewalOrExpirationDate",
        skip_serializing_if = "Option::is_none"
    )]
    pub next_renewal_or_expiration_date: Option<String>,
    /// Does campaign utilize pool of phone numbers?
    #[serde(rename = "numberPool", skip_serializing_if = "Option::is_none")]
    pub number_pool: Option<bool>,
    /// Subscriber opt-in keywords. Multiple keywords are comma separated without space.
    #[serde(rename = "optinKeywords", skip_serializing_if = "Option::is_none")]
    pub optin_keywords: Option<String>,
    /// Subscriber opt-in message.
    #[serde(rename = "optinMessage", skip_serializing_if = "Option::is_none")]
    pub optin_message: Option<String>,
    /// Subscriber opt-out keywords. Multiple keywords are comma separated without space.
    #[serde(rename = "optoutKeywords", skip_serializing_if = "Option::is_none")]
    pub optout_keywords: Option<String>,
    /// Subscriber opt-out message.
    #[serde(rename = "optoutMessage", skip_serializing_if = "Option::is_none")]
    pub optout_message: Option<String>,
    /// Link to the campaign's privacy policy.
    #[serde(rename = "privacyPolicyLink", skip_serializing_if = "Option::is_none")]
    pub privacy_policy_link: Option<String>,
    /// Caller supplied campaign reference ID. If supplied, the value must be unique across all submitted campaigns. Can be used to prevent duplicate campaign registrations.
    #[serde(rename = "referenceId", skip_serializing_if = "Option::is_none")]
    pub reference_id: Option<String>,
    /// Alphanumeric identifier of the reseller that you want to associate with this campaign.
    #[serde(rename = "resellerId", skip_serializing_if = "Option::is_none")]
    pub reseller_id: Option<String>,
    /// Message sample. Some campaign tiers require 1 or more message samples.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample1: Option<String>,
    /// Message sample. Some campaign tiers require 2 or more message samples.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample2: Option<String>,
    /// Message sample. Some campaign tiers require 3 or more message samples.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample3: Option<String>,
    /// Message sample. Some campaign tiers require 4 or more message samples.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample4: Option<String>,
    /// Message sample. Some campaign tiers require 5 or more message samples.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample5: Option<String>,
    /// Current campaign status. Possible values: ACTIVE, EXPIRED. A newly created campaign defaults to ACTIVE status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Campaign sub-usecases. Must be of defined valid sub-usecase types. Use `/10dlc/enum/usecase` operation to retrieve list of valid sub-usecases
    #[serde(rename = "subUsecases", skip_serializing_if = "Option::is_none")]
    pub sub_usecases: Option<Vec<String>>,
    /// Campaign submission status
    #[serde(rename = "submissionStatus", skip_serializing_if = "Option::is_none")]
    pub submission_status: Option<TelnyxCampaignCspSubmissionStatus>,
    /// Does campaign responds to help keyword(s)?
    #[serde(rename = "subscriberHelp", skip_serializing_if = "Option::is_none")]
    pub subscriber_help: Option<bool>,
    /// Does campaign require subscriber to opt-in before SMS is sent to subscriber?
    #[serde(rename = "subscriberOptin", skip_serializing_if = "Option::is_none")]
    pub subscriber_optin: Option<bool>,
    /// Does campaign support subscriber opt-out keyword(s)?
    #[serde(rename = "subscriberOptout", skip_serializing_if = "Option::is_none")]
    pub subscriber_optout: Option<bool>,
    /// Unique identifier assigned to the brand by the registry.
    #[serde(rename = "tcrBrandId", skip_serializing_if = "Option::is_none")]
    pub tcr_brand_id: Option<String>,
    /// Unique identifier assigned to the campaign by the registry.
    #[serde(rename = "tcrCampaignId", skip_serializing_if = "Option::is_none")]
    pub tcr_campaign_id: Option<String>,
    /// Is terms & conditions accepted?
    #[serde(rename = "termsAndConditions", skip_serializing_if = "Option::is_none")]
    pub terms_and_conditions: Option<bool>,
    /// Link to the campaign's terms and conditions.
    #[serde(
        rename = "termsAndConditionsLink",
        skip_serializing_if = "Option::is_none"
    )]
    pub terms_and_conditions_link: Option<String>,
    /// Campaign usecase. Must be of defined valid types. Use `/10dlc/enum/usecase` operation to retrieve usecases available for given brand.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usecase: Option<String>,
    /// Business/industry segment of this campaign (Deprecated). Must be of defined valid types. Use `/registry/enum/vertical` operation to retrieve verticals available for given brand, vertical combination. This field is deprecated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vertical: Option<String>,
    /// Failover webhook to which campaign status updates are sent.
    #[serde(rename = "webhookFailoverURL", skip_serializing_if = "Option::is_none")]
    pub webhook_failover_url: Option<String>,
    /// Webhook to which campaign status updates are sent.
    #[serde(rename = "webhookURL", skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

crate::open_enum! {
    /// Campaign status
    pub enum TelnyxCampaignCspCampaignStatus {
        /// `TCR_PENDING`.
        TcrPending => "TCR_PENDING",
        /// `TCR_SUSPENDED`.
        TcrSuspended => "TCR_SUSPENDED",
        /// `TCR_EXPIRED`.
        TcrExpired => "TCR_EXPIRED",
        /// `TCR_ACCEPTED`.
        TcrAccepted => "TCR_ACCEPTED",
        /// `TCR_FAILED`.
        TcrFailed => "TCR_FAILED",
        /// `TELNYX_ACCEPTED`.
        TelnyxAccepted => "TELNYX_ACCEPTED",
        /// `TELNYX_FAILED`.
        TelnyxFailed => "TELNYX_FAILED",
        /// `MNO_PENDING`.
        MnoPending => "MNO_PENDING",
        /// `MNO_ACCEPTED`.
        MnoAccepted => "MNO_ACCEPTED",
        /// `MNO_REJECTED`.
        MnoRejected => "MNO_REJECTED",
        /// `MNO_PROVISIONED`.
        MnoProvisioned => "MNO_PROVISIONED",
        /// `MNO_PROVISIONING_FAILED`.
        MnoProvisioningFailed => "MNO_PROVISIONING_FAILED",
    }
}

crate::open_enum! {
    /// Campaign submission status
    pub enum TelnyxCampaignCspSubmissionStatus {
        /// `CREATED`.
        Created => "CREATED",
        /// `FAILED`.
        Failed => "FAILED",
        /// `PENDING`.
        Pending => "PENDING",
    }
}

/// Generated from the OpenAPI schema for `UpdateCampaignRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateCampaignRequest {
    /// Help message of the campaign.
    #[serde(rename = "autoRenewal", skip_serializing_if = "Option::is_none")]
    pub auto_renewal: Option<bool>,
    /// Help message of the campaign.
    #[serde(rename = "helpMessage", skip_serializing_if = "Option::is_none")]
    pub help_message: Option<String>,
    /// Message flow description.
    #[serde(rename = "messageFlow", skip_serializing_if = "Option::is_none")]
    pub message_flow: Option<String>,
    /// Alphanumeric identifier of the reseller that you want to associate with this campaign.
    #[serde(rename = "resellerId", skip_serializing_if = "Option::is_none")]
    pub reseller_id: Option<String>,
    /// Message sample. Some campaign tiers require 1 or more message samples.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample1: Option<String>,
    /// Message sample. Some campaign tiers require 2 or more message samples.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample2: Option<String>,
    /// Message sample. Some campaign tiers require 3 or more message samples.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample3: Option<String>,
    /// Message sample. Some campaign tiers require 4 or more message samples.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample4: Option<String>,
    /// Message sample. Some campaign tiers require 5 or more message samples.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample5: Option<String>,
    /// Webhook failover to which campaign status updates are sent.
    #[serde(rename = "webhookFailoverURL", skip_serializing_if = "Option::is_none")]
    pub webhook_failover_url: Option<String>,
    /// Webhook to which campaign status updates are sent.
    #[serde(rename = "webhookURL", skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// Generated from the OpenAPI schema for `UsecaseMetadata`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UsecaseMetadata {
    /// Campaign annual subscription fee
    #[serde(rename = "annualFee", skip_serializing_if = "Option::is_none")]
    pub annual_fee: Option<f64>,
    /// Maximum number of sub-usecases declaration required.
    #[serde(rename = "maxSubUsecases", skip_serializing_if = "Option::is_none")]
    pub max_sub_usecases: Option<i64>,
    /// Minimum number of sub-usecases declaration required.
    #[serde(rename = "minSubUsecases", skip_serializing_if = "Option::is_none")]
    pub min_sub_usecases: Option<i64>,
    /// Map of usecase metadata for each MNO. Key is the network ID of the MNO (e.g. 10017), Value is the mno metadata for the usecase.
    #[serde(rename = "mnoMetadata", skip_serializing_if = "Option::is_none")]
    pub mno_metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Campaign monthly subscription fee
    #[serde(rename = "monthlyFee", skip_serializing_if = "Option::is_none")]
    pub monthly_fee: Option<f64>,
    /// Campaign quarterly subscription fee
    #[serde(rename = "quarterlyFee", skip_serializing_if = "Option::is_none")]
    pub quarterly_fee: Option<f64>,
    /// Campaign usecase
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usecase: Option<String>,
}
