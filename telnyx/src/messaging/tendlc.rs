//! 10DLC compliance (US A2P messaging): brands, campaigns, and
//! number-to-campaign assignments.
//!
//! The Campaign Registry (TCR) API surface uses **camelCase** fields — these
//! models mirror that. Entry points:
//! [`Client::tendlc_brands`](crate::Client::tendlc_brands),
//! [`Client::tendlc_campaigns`](crate::Client::tendlc_campaigns),
//! [`Client::tendlc_phone_number_campaigns`](crate::Client::tendlc_phone_number_campaigns).

use crate::Client;
use crate::pagination::ListResponse;
use crate::transport::{ApiRequest, Extract, pct};

/// A 10DLC brand (your business identity with The Campaign Registry).
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TendlcBrand {
    /// Telnyx's identifier for the brand.
    pub brand_id: Option<String>,
    /// TCR's identifier for the brand.
    pub tcr_brand_id: Option<String>,
    /// Legal company name.
    pub company_name: Option<String>,
    /// Brand display name.
    pub display_name: Option<String>,
    /// `PRIVATE_PROFIT`, `PUBLIC_PROFIT`, `NON_PROFIT`, `SOLE_PROPRIETOR`, …
    pub entity_type: Option<String>,
    /// Contact email.
    pub email: Option<String>,
    /// Contact phone.
    pub phone: Option<String>,
    /// EIN / tax id.
    pub ein: Option<String>,
    /// Industry vertical.
    pub vertical: Option<String>,
    /// Street address.
    pub street: Option<String>,
    /// City.
    pub city: Option<String>,
    /// State (2 letters).
    pub state: Option<String>,
    /// Postal code.
    pub postal_code: Option<String>,
    /// Country (ISO 3166-1 alpha-2).
    pub country: Option<String>,
    /// Website.
    pub website: Option<String>,
    /// Registration status (`OK`, `REGISTRATION_PENDING`, …).
    pub status: Option<String>,
    /// TCR identity verification status.
    pub identity_status: Option<String>,
    /// Reasons registration failed, when it did.
    pub failure_reasons: Option<serde_json::Value>,
    /// Whether the brand is a reseller.
    pub is_reseller: Option<bool>,
    /// Whether this is a mock (test) brand.
    pub mock: Option<bool>,
    /// Webhook URL for brand/campaign status events.
    #[serde(rename = "webhookURL")]
    pub webhook_url: Option<String>,
    /// Failover webhook URL.
    #[serde(rename = "webhookFailoverURL")]
    pub webhook_failover_url: Option<String>,
    /// Creation time.
    pub created_at: Option<String>,
    /// Last update time.
    pub updated_at: Option<String>,
}

/// Body for brand create/update (`POST /10dlc/brand`,
/// `PUT /10dlc/brand/{brandId}`). Create requires `entityType`,
/// `displayName`, `country`, `email`, and `vertical` — see
/// [`TendlcBrandParams::new`].
#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TendlcBrandParams {
    /// `PRIVATE_PROFIT`, `PUBLIC_PROFIT`, `NON_PROFIT`, `SOLE_PROPRIETOR`, …
    /// Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_type: Option<String>,
    /// Brand display name. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Country (ISO 3166-1 alpha-2). Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Contact email. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Industry vertical (e.g. `TECHNOLOGY`). Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vertical: Option<String>,
    /// Legal company name (required for non-sole-proprietors).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// EIN / tax id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ein: Option<String>,
    /// Contact first name (sole proprietors).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Contact last name (sole proprietors).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Contact phone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Mobile phone (sole-proprietor OTP).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mobile_phone: Option<String>,
    /// Street address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    /// City.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// State (2 letters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Postal code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /// Website.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    /// Stock symbol (public companies).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stock_symbol: Option<String>,
    /// Stock exchange (public companies).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stock_exchange: Option<String>,
    /// Whether the brand resells messaging.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_reseller: Option<bool>,
    /// Create a mock (test) brand.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mock: Option<bool>,
    /// Webhook URL for brand/campaign status events.
    #[serde(rename = "webhookURL", skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    /// Failover webhook URL.
    #[serde(rename = "webhookFailoverURL", skip_serializing_if = "Option::is_none")]
    pub webhook_failover_url: Option<String>,
}

impl TendlcBrandParams {
    /// The fields the API requires on create.
    pub fn new(
        entity_type: impl Into<String>,
        display_name: impl Into<String>,
        country: impl Into<String>,
        email: impl Into<String>,
        vertical: impl Into<String>,
    ) -> Self {
        Self {
            entity_type: Some(entity_type.into()),
            display_name: Some(display_name.into()),
            country: Some(country.into()),
            email: Some(email.into()),
            vertical: Some(vertical.into()),
            ..Default::default()
        }
    }
}

/// A 10DLC campaign (a registered messaging use case under a brand).
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TendlcCampaign {
    /// Telnyx's identifier for the campaign.
    pub campaign_id: Option<String>,
    /// TCR's identifier for the campaign.
    pub tcr_campaign_id: Option<String>,
    /// The owning brand.
    pub brand_id: Option<String>,
    /// The registered use case (e.g. `2FA`, `MARKETING`, `MIXED`).
    pub usecase: Option<String>,
    /// Campaign description.
    pub description: Option<String>,
    /// Registration status.
    pub status: Option<String>,
    /// Sample message 1.
    pub sample1: Option<String>,
    /// Sample message 2.
    pub sample2: Option<String>,
    /// Sample message 3.
    pub sample3: Option<String>,
    /// Sample message 4.
    pub sample4: Option<String>,
    /// Sample message 5.
    pub sample5: Option<String>,
    /// Whether messages include embedded links.
    pub embedded_link: Option<bool>,
    /// Whether messages include phone numbers.
    pub embedded_phone: Option<bool>,
    /// Subscriber opt-in flow described.
    pub subscriber_optin: Option<bool>,
    /// Subscriber opt-out honored.
    pub subscriber_optout: Option<bool>,
    /// Subscriber help honored.
    pub subscriber_help: Option<bool>,
    /// Whether the campaign sends affiliate marketing.
    pub affiliate_marketing: Option<bool>,
    /// Whether number pooling is used.
    pub number_pool: Option<bool>,
    /// Whether age gating is required.
    pub age_gated: Option<bool>,
    /// Whether direct lending content is sent.
    pub direct_lending: Option<bool>,
    /// Auto-renewal setting.
    pub auto_renewal: Option<bool>,
    /// Creation time.
    pub create_date: Option<String>,
    /// Failure reasons, when registration failed.
    pub failure_reasons: Option<serde_json::Value>,
}

/// Body for campaign creation via the campaign builder
/// (`POST /10dlc/campaignBuilder`). Requires `brandId`, `usecase`,
/// `description`, and at least `sample1` — see
/// [`CreateTendlcCampaignParams::new`].
#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTendlcCampaignParams {
    /// The owning brand. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand_id: Option<String>,
    /// The use case (from `GET /10dlc/enum/usecase`). Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usecase: Option<String>,
    /// What the campaign sends. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Sample message 1. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample1: Option<String>,
    /// Sample message 2.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample2: Option<String>,
    /// Sample message 3.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample3: Option<String>,
    /// Sample message 4.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample4: Option<String>,
    /// Sample message 5.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample5: Option<String>,
    /// How subscribers opt in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_flow: Option<String>,
    /// Opt-in keywords (comma-separated).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub optin_keywords: Option<String>,
    /// Opt-in confirmation message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub optin_message: Option<String>,
    /// Opt-out keywords (comma-separated).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub optout_keywords: Option<String>,
    /// Opt-out confirmation message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub optout_message: Option<String>,
    /// Help keywords (comma-separated).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub help_keywords: Option<String>,
    /// Help response message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub help_message: Option<String>,
    /// Whether messages include embedded links.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embedded_link: Option<bool>,
    /// Whether messages include phone numbers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embedded_phone: Option<bool>,
    /// Whether number pooling is used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_pool: Option<bool>,
    /// Whether age gating is required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub age_gated: Option<bool>,
    /// Whether direct lending content is sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_lending: Option<bool>,
    /// Subscriber opt-in described (required true for most use cases).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriber_optin: Option<bool>,
    /// Subscriber opt-out honored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriber_optout: Option<bool>,
    /// Subscriber help honored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriber_help: Option<bool>,
    /// Whether affiliate marketing is sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub affiliate_marketing: Option<bool>,
    /// Auto-renew the campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_renewal: Option<bool>,
}

impl CreateTendlcCampaignParams {
    /// The fields the API requires.
    pub fn new(
        brand_id: impl Into<String>,
        usecase: impl Into<String>,
        description: impl Into<String>,
        sample1: impl Into<String>,
    ) -> Self {
        Self {
            brand_id: Some(brand_id.into()),
            usecase: Some(usecase.into()),
            description: Some(description.into()),
            sample1: Some(sample1.into()),
            ..Default::default()
        }
    }
}

/// A number-to-campaign assignment.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PhoneNumberCampaign {
    /// The assigned number (E.164).
    pub phone_number: Option<String>,
    /// The Telnyx campaign id.
    pub campaign_id: Option<String>,
    /// The Telnyx campaign id (alias field).
    pub telnyx_campaign_id: Option<String>,
    /// The TCR campaign id.
    pub tcr_campaign_id: Option<String>,
    /// The owning brand.
    pub brand_id: Option<String>,
    /// The TCR brand id.
    pub tcr_brand_id: Option<String>,
    /// Carrier assignment status.
    pub assignment_status: Option<String>,
    /// Failure reasons, when assignment failed.
    pub failure_reasons: Option<serde_json::Value>,
    /// Creation time.
    pub created_at: Option<String>,
    /// Last update time.
    pub updated_at: Option<String>,
}

/// The 10DLC list envelope (`records` + camelCase paging, unlike the rest of
/// the API).
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct TendlcPage<T> {
    /// The records on this page.
    #[serde(default = "Vec::new")]
    pub records: Vec<T>,
    /// Total records across all pages.
    #[serde(rename = "totalRecords")]
    pub total_records: Option<i64>,
    /// The current page (1-based).
    pub page: Option<i64>,
}

/// Manage 10DLC brands. Obtained from
/// [`Client::tendlc_brands`](crate::Client::tendlc_brands).
#[derive(Clone, Copy, Debug)]
pub struct TendlcBrands<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> TendlcBrands<'a> {
    /// List brands (paginate with `.query_pair("page", "2")` /
    /// `.query_pair("recordsPerPage", "50")`).
    ///
    /// `GET /10dlc/brand`
    pub fn list(&self) -> ApiRequest<'a, TendlcPage<TendlcBrand>> {
        self.client.op_body(http::Method::GET, "/10dlc/brand")
    }

    /// Register a brand with TCR.
    ///
    /// `POST /10dlc/brand`
    pub fn create(&self, params: TendlcBrandParams) -> ApiRequest<'a, TendlcBrand> {
        self.client
            .op(http::Method::POST, "/10dlc/brand", Extract::Body)
            .json(&params)
    }

    /// Retrieve a brand.
    ///
    /// `GET /10dlc/brand/{brandId}`
    pub fn get(&self, brand_id: &str) -> ApiRequest<'a, TendlcBrand> {
        self.client.op(
            http::Method::GET,
            format!("/10dlc/brand/{}", pct(brand_id)),
            Extract::Body,
        )
    }

    /// Replace a brand's registration data.
    ///
    /// `PUT /10dlc/brand/{brandId}`
    pub fn update(&self, brand_id: &str, params: TendlcBrandParams) -> ApiRequest<'a, TendlcBrand> {
        self.client
            .op(
                http::Method::PUT,
                format!("/10dlc/brand/{}", pct(brand_id)),
                Extract::Body,
            )
            .json(&params)
    }

    /// Delete a brand.
    ///
    /// `DELETE /10dlc/brand/{brandId}`
    pub fn delete(&self, brand_id: &str) -> ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!("/10dlc/brand/{}", pct(brand_id)),
        )
    }
}

/// Manage 10DLC campaigns. Obtained from
/// [`Client::tendlc_campaigns`](crate::Client::tendlc_campaigns).
#[derive(Clone, Copy, Debug)]
pub struct TendlcCampaigns<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> TendlcCampaigns<'a> {
    /// List a brand's campaigns (paginate with `.query_pair("page", "2")`).
    ///
    /// `GET /10dlc/campaign` (requires the `brandId` query parameter)
    pub fn list(&self, brand_id: &str) -> ApiRequest<'a, TendlcPage<TendlcCampaign>> {
        self.client
            .op(http::Method::GET, "/10dlc/campaign", Extract::Body)
            .query_pair("brandId", brand_id)
    }

    /// Submit a campaign via the campaign builder.
    ///
    /// `POST /10dlc/campaignBuilder`
    pub fn create(&self, params: CreateTendlcCampaignParams) -> ApiRequest<'a, TendlcCampaign> {
        self.client
            .op(http::Method::POST, "/10dlc/campaignBuilder", Extract::Body)
            .json(&params)
    }

    /// Retrieve a campaign.
    ///
    /// `GET /10dlc/campaign/{campaignId}`
    pub fn get(&self, campaign_id: &str) -> ApiRequest<'a, TendlcCampaign> {
        self.client.op(
            http::Method::GET,
            format!("/10dlc/campaign/{}", pct(campaign_id)),
            Extract::Body,
        )
    }

    /// Deactivate a campaign; returns the deactivation record.
    ///
    /// `DELETE /10dlc/campaign/{campaignId}`
    pub fn deactivate(&self, campaign_id: &str) -> ApiRequest<'a, serde_json::Value> {
        self.client.op(
            http::Method::DELETE,
            format!("/10dlc/campaign/{}", pct(campaign_id)),
            Extract::Body,
        )
    }
}

/// Body for assigning a number to a campaign
/// (`POST /10dlc/phone_number_campaigns`).
#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhoneNumberCampaignParams {
    /// The number to assign (E.164). Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// The campaign to assign it to. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub campaign_id: Option<String>,
}

impl PhoneNumberCampaignParams {
    /// Assign `phone_number` to `campaign_id`.
    pub fn new(phone_number: impl Into<String>, campaign_id: impl Into<String>) -> Self {
        Self {
            phone_number: Some(phone_number.into()),
            campaign_id: Some(campaign_id.into()),
        }
    }
}

/// Manage number-to-campaign assignments. Obtained from
/// [`Client::tendlc_phone_number_campaigns`](crate::Client::tendlc_phone_number_campaigns).
#[derive(Clone, Copy, Debug)]
pub struct PhoneNumberCampaigns<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> PhoneNumberCampaigns<'a> {
    /// List assignments (filter with `.query_pair("filter[telnyx_campaign_id]", …)`).
    ///
    /// `GET /10dlc/phone_number_campaigns`
    pub fn list(&self) -> ApiRequest<'a, ListResponse<PhoneNumberCampaign>> {
        self.client
            .op_body(http::Method::GET, "/10dlc/phone_number_campaigns")
    }

    /// Assign a number to a campaign.
    ///
    /// `POST /10dlc/phone_number_campaigns`
    pub fn create(&self, params: PhoneNumberCampaignParams) -> ApiRequest<'a, PhoneNumberCampaign> {
        self.client
            .op(
                http::Method::POST,
                "/10dlc/phone_number_campaigns",
                Extract::Body,
            )
            .json(&params)
    }

    /// Retrieve a number's assignment.
    ///
    /// `GET /10dlc/phone_number_campaigns/{phoneNumber}`
    pub fn get(&self, phone_number: &str) -> ApiRequest<'a, PhoneNumberCampaign> {
        self.client.op(
            http::Method::GET,
            format!("/10dlc/phone_number_campaigns/{}", pct(phone_number)),
            Extract::Body,
        )
    }

    /// Remove a number's assignment; returns the removed record.
    ///
    /// `DELETE /10dlc/phone_number_campaigns/{phoneNumber}`
    pub fn delete(&self, phone_number: &str) -> ApiRequest<'a, PhoneNumberCampaign> {
        self.client.op(
            http::Method::DELETE,
            format!("/10dlc/phone_number_campaigns/{}", pct(phone_number)),
            Extract::Body,
        )
    }
}
