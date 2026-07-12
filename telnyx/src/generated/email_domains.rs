//! `Email Domains` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Email Domains` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct EmailDomainsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> EmailDomainsApi<'a> {
    /// List email domains
    ///
    /// `GET /email_domains`
    pub fn list_email_domains(
        &self,
        params: ListEmailDomainsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<EmailDomain>> {
        self.client
            .op_body(http::Method::GET, "/email_domains")
            .query(&params)
    }

    /// Create an email domain
    ///
    /// `POST /email_domains`
    pub fn create_email_domain(
        &self,
        body: CreateEmailDomainRequest,
    ) -> crate::ApiRequest<'a, EmailDomain> {
        self.client
            .op_data(http::Method::POST, "/email_domains")
            .json(&body)
    }

    /// Retrieve an email domain
    ///
    /// `GET /email_domains/{id}`
    pub fn get_email_domain(&self, id: &str) -> crate::ApiRequest<'a, EmailDomain> {
        self.client.op_data(
            http::Method::GET,
            format!("/email_domains/{}", crate::transport::pct(id)),
        )
    }

    /// Update an email domain
    ///
    /// `PATCH /email_domains/{id}`
    pub fn update_email_domain(
        &self,
        id: &str,
        body: UpdateEmailDomainRequest,
    ) -> crate::ApiRequest<'a, EmailDomain> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/email_domains/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Delete an email domain
    ///
    /// `DELETE /email_domains/{id}`
    pub fn delete_email_domain(
        &self,
        id: &str,
        params: DeleteEmailDomainParams,
    ) -> crate::ApiRequest<'a, EmailDomain> {
        self.client
            .op_data(
                http::Method::DELETE,
                format!("/email_domains/{}", crate::transport::pct(id)),
            )
            .query(&params)
    }

    /// Get domain health summary
    ///
    /// `GET /email_domains/{id}/health`
    pub fn get_email_domain_health(&self, id: &str) -> crate::ApiRequest<'a, EmailDomainHealth> {
        self.client.op_data(
            http::Method::GET,
            format!("/email_domains/{}/health", crate::transport::pct(id)),
        )
    }
}

/// Generated from the OpenAPI schema for `CreateEmailDomainRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateEmailDomainRequest {
    /// DMARC policy. Omit/null for the advisory default (v=DMARC1; p=none; rua=mailto:dmarc@telnyx.com).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dmarc_policy: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    /// Enable inbound routing for this domain
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking: Option<TrackingSettings>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct DeleteEmailDomainParams {
    /// Required as true when deleting verified domains
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force: Option<bool>,
}

/// Generated from the OpenAPI schema for `DkimStatus`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DkimStatus {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub algorithm: Option<DkimStatusAlgorithm>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_length: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rotated_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
}

crate::open_enum! {
    /// Values of `DkimStatusAlgorithm` (open enum).
    pub enum DkimStatusAlgorithm {
        /// `rsa-sha256`.
        RsaSha256 => "rsa-sha256",
    }
}

/// Generated from the OpenAPI schema for `DnsRecord`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DnsRecord {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual_value: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purpose: Option<DnsRecordPurpose>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<DnsRecordRecordType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<DnsRecordStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

crate::open_enum! {
    /// Values of `DnsRecordPurpose` (open enum).
    pub enum DnsRecordPurpose {
        /// `ownership`.
        Ownership => "ownership",
        /// `spf`.
        Spf => "spf",
        /// `dkim`.
        Dkim => "dkim",
        /// `dmarc`.
        Dmarc => "dmarc",
        /// `mx`.
        Mx => "mx",
    }
}

crate::open_enum! {
    /// Values of `DnsRecordRecordType` (open enum).
    pub enum DnsRecordRecordType {
        /// `TXT`.
        Txt => "TXT",
        /// `MX`.
        Mx => "MX",
    }
}

crate::open_enum! {
    /// Values of `DnsRecordStatus` (open enum).
    pub enum DnsRecordStatus {
        /// `pending`.
        Pending => "pending",
        /// `verified`.
        Verified => "verified",
        /// `failed`.
        Failed => "failed",
        /// `not_required`.
        NotRequired => "not_required",
    }
}

/// Generated from the OpenAPI schema for `EmailDomain`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailDomain {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dkim: Option<DkimStatus>,
    /// Customer DMARC policy. null means use the advisory default (v=DMARC1; p=none; rua=mailto:dmarc@telnyx.com).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dmarc_policy: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_records: Option<Vec<DnsRecord>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound: Option<InboundConfig>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<EmailDomainRecordType>,
    /// Sender reputation for this domain (present on all domain responses).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reputation: Option<EmailDomainReputation>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<EmailDomainStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking: Option<TrackingSettings>,
    /// Domain type. `custom` domains are account-owned (BYOD). `shared` domains are Telnyx-managed, visible to and usable by ALL accounts for sending, but read-only: only the owning (system) account may modify, verify, or delete them; other accounts receive 403 (code 10008).
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<EmailDomainType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usable_for_inbound: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usable_for_sending: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verification: Option<EmailDomainVerification>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verified_at: Option<String>,
}

/// Generated from the OpenAPI schema for `EmailDomainHealth`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailDomainHealth {
    /// Timestamp of the last health check
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checked_at: Option<String>,
    /// Unique identifier for the email domain
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Record type discriminator
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<EmailDomainHealthRecordType>,
    /// Current domain status
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<EmailDomainHealthStatus>,
    /// Whether the domain is usable for receiving inbound email
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usable_for_inbound: Option<bool>,
    /// Whether the domain is usable for sending email
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usable_for_sending: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verification: Option<EmailDomainVerification>,
}

crate::open_enum! {
    /// Record type discriminator
    pub enum EmailDomainHealthRecordType {
        /// `email_domain_health`.
        EmailDomainHealth => "email_domain_health",
    }
}

crate::open_enum! {
    /// Current domain status
    pub enum EmailDomainHealthStatus {
        /// `pending`.
        Pending => "pending",
        /// `verifying`.
        Verifying => "verifying",
        /// `verified`.
        Verified => "verified",
        /// `failed`.
        Failed => "failed",
        /// `degraded`.
        Degraded => "degraded",
        /// `suspended`.
        Suspended => "suspended",
    }
}

crate::open_enum! {
    /// Values of `EmailDomainRecordType` (open enum).
    pub enum EmailDomainRecordType {
        /// `email_domain`.
        EmailDomain => "email_domain",
    }
}

/// Sender reputation for this domain (present on all domain responses).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailDomainReputation {
    /// Reputation band, e.g. good/warn/poor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub band: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub breakdown: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub computed_at: Option<String>,
}

crate::open_enum! {
    /// Values of `EmailDomainStatus` (open enum).
    pub enum EmailDomainStatus {
        /// `pending`.
        Pending => "pending",
        /// `verifying`.
        Verifying => "verifying",
        /// `verified`.
        Verified => "verified",
        /// `failed`.
        Failed => "failed",
        /// `degraded`.
        Degraded => "degraded",
        /// `suspended`.
        Suspended => "suspended",
    }
}

crate::open_enum! {
    /// Values of `EmailDomainType` (open enum).
    pub enum EmailDomainType {
        /// `custom`.
        Custom => "custom",
        /// `shared`.
        Shared => "shared",
    }
}

/// Generated from the OpenAPI schema for `EmailDomainVerification`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmailDomainVerification {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dkim: Option<EmailDomainVerificationDkim>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dmarc: Option<EmailDomainVerificationDmarc>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mx: Option<EmailDomainVerificationMx>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ownership: Option<EmailDomainVerificationOwnership>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spf: Option<EmailDomainVerificationSpf>,
}

crate::open_enum! {
    /// Values of `EmailDomainVerificationDkim` (open enum).
    pub enum EmailDomainVerificationDkim {
        /// `pending`.
        Pending => "pending",
        /// `verified`.
        Verified => "verified",
        /// `failed`.
        Failed => "failed",
    }
}

crate::open_enum! {
    /// Values of `EmailDomainVerificationDmarc` (open enum).
    pub enum EmailDomainVerificationDmarc {
        /// `missing_optional`.
        MissingOptional => "missing_optional",
        /// `verified`.
        Verified => "verified",
        /// `failed`.
        Failed => "failed",
    }
}

crate::open_enum! {
    /// Values of `EmailDomainVerificationMx` (open enum).
    pub enum EmailDomainVerificationMx {
        /// `not_required`.
        NotRequired => "not_required",
        /// `pending`.
        Pending => "pending",
        /// `verified`.
        Verified => "verified",
        /// `failed`.
        Failed => "failed",
    }
}

crate::open_enum! {
    /// Values of `EmailDomainVerificationOwnership` (open enum).
    pub enum EmailDomainVerificationOwnership {
        /// `pending`.
        Pending => "pending",
        /// `verified`.
        Verified => "verified",
    }
}

crate::open_enum! {
    /// Values of `EmailDomainVerificationSpf` (open enum).
    pub enum EmailDomainVerificationSpf {
        /// `missing_optional`.
        MissingOptional => "missing_optional",
        /// `verified`.
        Verified => "verified",
        /// `failed`.
        Failed => "failed",
    }
}

/// Generated from the OpenAPI schema for `InboundConfig`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InboundConfig {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub catch_all: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mx_required: Option<bool>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListEmailDomainsParams {
    /// Page number to return (offset pagination)
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Number of records per page
    /// Server default: 25, maximum: 100.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Cursor for records after the provided value (cursor pagination)
    #[serde(rename = "page[after]", skip_serializing_if = "Option::is_none")]
    pub page_after: Option<String>,
    /// Cursor for records before the provided value (cursor pagination)
    #[serde(rename = "page[before]", skip_serializing_if = "Option::is_none")]
    pub page_before: Option<String>,
    /// Field to sort by. Prefix with `-` for descending order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListEmailDomainsParamsSort>,
    /// `filter[status]` (undocumented by the spec).
    #[serde(rename = "filter[status]", skip_serializing_if = "Option::is_none")]
    pub filter_status: Option<EmailDomainStatus>,
    /// Partial match on domain name (case-insensitive)
    #[serde(rename = "filter[domain]", skip_serializing_if = "Option::is_none")]
    pub filter_domain: Option<String>,
    /// Filter by profile UUID
    #[serde(rename = "filter[profile_id]", skip_serializing_if = "Option::is_none")]
    pub filter_profile_id: Option<String>,
    /// `filter[type]` (undocumented by the spec).
    #[serde(rename = "filter[type]", skip_serializing_if = "Option::is_none")]
    pub filter_type: Option<EmailDomainType>,
    /// `filter[usable_for_sending]` (undocumented by the spec).
    #[serde(
        rename = "filter[usable_for_sending]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_usable_for_sending: Option<bool>,
    /// `filter[usable_for_inbound]` (undocumented by the spec).
    #[serde(
        rename = "filter[usable_for_inbound]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_usable_for_inbound: Option<bool>,
}

crate::open_enum! {
    /// Values of `ListEmailDomainsParamsSort` (open enum).
    pub enum ListEmailDomainsParamsSort {
        /// `created_at`.
        CreatedAt => "created_at",
        /// `domain`.
        Domain => "domain",
    }
}

/// Generated from the OpenAPI schema for `TrackingSettings`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TrackingSettings {
    /// Rewrite HTML links through a tracking redirect to record click events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub click_tracking: Option<bool>,
    /// Inject a tracking pixel into HTML messages to record open events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_tracking: Option<bool>,
    /// Add RFC 8058 List-Unsubscribe headers with a signed one-click unsubscribe URL. Enabled by default; Gmail/Yahoo bulk-sender rules require one-click unsubscribe support.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unsubscribe_tracking: Option<bool>,
}

/// Generated from the OpenAPI schema for `UpdateEmailDomainRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateEmailDomainRequest {
    /// Update the DMARC policy. The recommended _dmarc TXT record is rebuilt and its verification reset to pending.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dmarc_policy: Option<String>,
    /// Enable or disable inbound routing for this domain
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking: Option<TrackingSettings>,
}
