//! `Enterprises` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Enterprises` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct EnterprisesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> EnterprisesApi<'a> {
    /// List enterprises
    ///
    /// `GET /enterprises`
    pub fn list_enterprises(
        &self,
        params: ListEnterprisesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<EnterprisePublic>> {
        self.client
            .op_body(http::Method::GET, "/enterprises")
            .query(&params)
    }

    /// Create an enterprise
    ///
    /// `POST /enterprises`
    pub fn create_enterprise(
        &self,
        body: EnterpriseCreate,
    ) -> crate::ApiRequest<'a, EnterprisePublic> {
        self.client
            .op_data(http::Method::POST, "/enterprises")
            .json(&body)
    }

    /// Get an enterprise
    ///
    /// `GET /enterprises/{enterprise_id}`
    pub fn get_enterprise(&self, enterprise_id: &str) -> crate::ApiRequest<'a, EnterprisePublic> {
        self.client.op_data(
            http::Method::GET,
            format!("/enterprises/{}", crate::transport::pct(enterprise_id)),
        )
    }

    /// Replace an enterprise
    ///
    /// `PUT /enterprises/{enterprise_id}`
    pub fn update_enterprise(
        &self,
        enterprise_id: &str,
        body: EnterpriseUpdate,
    ) -> crate::ApiRequest<'a, EnterprisePublic> {
        self.client
            .op_data(
                http::Method::PUT,
                format!("/enterprises/{}", crate::transport::pct(enterprise_id)),
            )
            .json(&body)
    }

    /// Delete an enterprise
    ///
    /// `DELETE /enterprises/{enterprise_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_enterprise(&self, enterprise_id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!("/enterprises/{}", crate::transport::pct(enterprise_id)),
        )
    }

    /// Activate Branded Calling on an enterprise
    ///
    /// `POST /enterprises/{enterprise_id}/branded_calling`
    pub fn activate_branded_calling(
        &self,
        enterprise_id: &str,
    ) -> crate::ApiRequest<'a, EnterprisePublic> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/enterprises/{}/branded_calling",
                crate::transport::pct(enterprise_id)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `BillingAddress`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BillingAddress {
    /// State or province code (e.g. `IL`, `ON`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub administrative_area: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// ISO 3166-1 alpha-2 code (currently `US` or `CA`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_address: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_address: Option<String>,
}

/// Generated from the OpenAPI schema for `BillingContact`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BillingContact {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// E.164 format with leading `+`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
}

/// Generated from the OpenAPI schema for `EnterpriseCreate`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EnterpriseCreate {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_address: Option<BillingAddress>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_contact: Option<BillingContact>,
    /// Optional corporate-registration / company-number identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corporate_registration_number: Option<String>,
    /// ISO 3166-1 alpha-2 country code. Currently `US` and `CA` are supported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Optional free-form string the caller can attach for their own bookkeeping. Telnyx does not interpret it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub doing_business_as: Option<String>,
    /// Optional D-U-N-S Number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dun_bradstreet_number: Option<String>,
    /// US Federal Employer Identification Number (`NN-NNNNNNN`) or Canadian equivalent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fein: Option<String>,
    /// Industry classification.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry: Option<EnterpriseCreateIndustry>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jurisdiction_of_incorporation: Option<String>,
    /// Legal name of the enterprise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legal_name: Option<String>,
    /// Approximate headcount range. Used for vetting heuristics; pick the bucket that contains your current employee count.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_of_employees: Option<EnterpriseCreateNumberOfEmployees>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_contact: Option<OrganizationContact>,
    /// Legal-entity form. Pick the form that matches your incorporation documents: - `corporation` - C-corp or S-corp. - `llc` - limited liability company. - `partnership` - general/limited partnership. - `nonprofit` - non-profit corporation, charitable trust, or 501(c)(3)/equivalent. - `other` - anything …
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_legal_type: Option<EnterpriseCreateOrganizationLegalType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_physical_address: Option<PhysicalAddress>,
    /// Organization category for vetting purposes: - `commercial` - for-profit business entities (LLC, corp, partnership, sole proprietorship). Most callers fall here. - `government` - federal/state/local government bodies. - `non_profit` - registered 501(c)(3)/equivalent (incl. educational institutions, c…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_type: Option<EnterpriseCreateOrganizationType>,
    /// Optional SIC code for the primary line of business.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_business_domain_sic_code: Option<String>,
    /// Optional professional-license number for regulated industries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub professional_license_number: Option<String>,
    /// `enterprise` for an organization registering its own DIRs; `bpo` for a Business Process Outsourcer placing calls on behalf of one or more enterprises.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_type: Option<EnterpriseCreateRoleType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
}

crate::open_enum! {
    /// Industry classification.
    pub enum EnterpriseCreateIndustry {
        /// `accounting`.
        Accounting => "accounting",
        /// `finance`.
        Finance => "finance",
        /// `billing`.
        Billing => "billing",
        /// `collections`.
        Collections => "collections",
        /// `business`.
        Business => "business",
        /// `charity`.
        Charity => "charity",
        /// `nonprofit`.
        Nonprofit => "nonprofit",
        /// `communications`.
        Communications => "communications",
        /// `telecom`.
        Telecom => "telecom",
        /// `customer service`.
        CustomerService => "customer service",
        /// `support`.
        Support => "support",
        /// `delivery`.
        Delivery => "delivery",
        /// `shipping`.
        Shipping => "shipping",
        /// `logistics`.
        Logistics => "logistics",
        /// `education`.
        Education => "education",
        /// `financial`.
        Financial => "financial",
        /// `banking`.
        Banking => "banking",
        /// `government`.
        Government => "government",
        /// `public`.
        Public => "public",
        /// `healthcare`.
        Healthcare => "healthcare",
        /// `health`.
        Health => "health",
        /// `pharmacy`.
        Pharmacy => "pharmacy",
        /// `medical`.
        Medical => "medical",
        /// `insurance`.
        Insurance => "insurance",
        /// `legal`.
        Legal => "legal",
        /// `law`.
        Law => "law",
        /// `notifications`.
        Notifications => "notifications",
        /// `scheduling`.
        Scheduling => "scheduling",
        /// `real estate`.
        RealEstate => "real estate",
        /// `property`.
        Property => "property",
        /// `retail`.
        Retail => "retail",
        /// `ecommerce`.
        Ecommerce => "ecommerce",
        /// `sales`.
        Sales => "sales",
        /// `marketing`.
        Marketing => "marketing",
        /// `software`.
        Software => "software",
        /// `technology`.
        Technology => "technology",
        /// `tech`.
        Tech => "tech",
        /// `media`.
        Media => "media",
        /// `surveys`.
        Surveys => "surveys",
        /// `market research`.
        MarketResearch => "market research",
        /// `travel`.
        Travel => "travel",
        /// `hospitality`.
        Hospitality => "hospitality",
        /// `hotel`.
        Hotel => "hotel",
    }
}

crate::open_enum! {
    /// Approximate headcount range. Used for vetting heuristics; pick the bucket that contains your current employee count.
    pub enum EnterpriseCreateNumberOfEmployees {
        /// `1-10`.
        N110 => "1-10",
        /// `11-50`.
        N1150 => "11-50",
        /// `51-200`.
        N51200 => "51-200",
        /// `201-500`.
        N201500 => "201-500",
        /// `501-2000`.
        N5012000 => "501-2000",
        /// `2001-10000`.
        N200110000 => "2001-10000",
        /// `10001+`.
        N10001 => "10001+",
    }
}

crate::open_enum! {
    /// Legal-entity form. Pick the form that matches your incorporation documents: - `corporation` - C-corp or S-corp. - `llc` - limited liability company. - `partnership` - general/limited partnership. - `nonprofit` - non-profit corporation, charitable trust, or 501(c)(3)/equivalent. - `other` - anything …
    pub enum EnterpriseCreateOrganizationLegalType {
        /// `corporation`.
        Corporation => "corporation",
        /// `llc`.
        Llc => "llc",
        /// `partnership`.
        Partnership => "partnership",
        /// `nonprofit`.
        Nonprofit => "nonprofit",
        /// `other`.
        Other => "other",
    }
}

crate::open_enum! {
    /// Organization category for vetting purposes: - `commercial` - for-profit business entities (LLC, corp, partnership, sole proprietorship). Most callers fall here. - `government` - federal/state/local government bodies. - `non_profit` - registered 501(c)(3)/equivalent (incl. educational institutions, c…
    pub enum EnterpriseCreateOrganizationType {
        /// `commercial`.
        Commercial => "commercial",
        /// `government`.
        Government => "government",
        /// `non_profit`.
        NonProfit => "non_profit",
    }
}

crate::open_enum! {
    /// `enterprise` for an organization registering its own DIRs; `bpo` for a Business Process Outsourcer placing calls on behalf of one or more enterprises.
    pub enum EnterpriseCreateRoleType {
        /// `enterprise`.
        Enterprise => "enterprise",
        /// `bpo`.
        Bpo => "bpo",
    }
}

/// Generated from the OpenAPI schema for `EnterprisePublic`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EnterprisePublic {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_address: Option<BillingAddress>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_contact: Option<BillingContact>,
    /// True once Branded Calling has been activated on this enterprise (see `POST /enterprises/{id}/branded_calling`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branded_calling_enabled: Option<bool>,
    /// Optional corporate-registration / company-number identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corporate_registration_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub doing_business_as: Option<String>,
    /// Optional D-U-N-S Number issued by Dun & Bradstreet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dun_bradstreet_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fein: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jurisdiction_of_incorporation: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legal_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_of_employees: Option<String>,
    /// True once Phone Number Reputation has been enabled on this enterprise (see `POST /enterprises/{id}/reputation`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_reputation_enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_contact: Option<OrganizationContact>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_legal_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_physical_address: Option<PhysicalAddress>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_type: Option<String>,
    /// Optional SIC code for the primary line of business.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_business_domain_sic_code: Option<String>,
    /// Optional professional-license number for regulated industries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub professional_license_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
}

/// All fields are optional; only the ones supplied are updated. The same field-level rules from `EnterpriseCreateRequest` apply.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EnterpriseUpdate {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_address: Option<BillingAddress>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_contact: Option<BillingContact>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corporate_registration_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub doing_business_as: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dun_bradstreet_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fein: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry: Option<EnterpriseUpdateIndustry>,
    /// Updated state/province/country of incorporation. Optional on update.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jurisdiction_of_incorporation: Option<String>,
    /// Legal name of the enterprise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legal_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_of_employees: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_contact: Option<OrganizationContact>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_legal_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_physical_address: Option<PhysicalAddress>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_business_domain_sic_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub professional_license_number: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
}

crate::open_enum! {
    /// Values of `EnterpriseUpdateIndustry` (open enum).
    pub enum EnterpriseUpdateIndustry {
        /// `accounting`.
        Accounting => "accounting",
        /// `finance`.
        Finance => "finance",
        /// `billing`.
        Billing => "billing",
        /// `collections`.
        Collections => "collections",
        /// `business`.
        Business => "business",
        /// `charity`.
        Charity => "charity",
        /// `nonprofit`.
        Nonprofit => "nonprofit",
        /// `communications`.
        Communications => "communications",
        /// `telecom`.
        Telecom => "telecom",
        /// `customer service`.
        CustomerService => "customer service",
        /// `support`.
        Support => "support",
        /// `delivery`.
        Delivery => "delivery",
        /// `shipping`.
        Shipping => "shipping",
        /// `logistics`.
        Logistics => "logistics",
        /// `education`.
        Education => "education",
        /// `financial`.
        Financial => "financial",
        /// `banking`.
        Banking => "banking",
        /// `government`.
        Government => "government",
        /// `public`.
        Public => "public",
        /// `healthcare`.
        Healthcare => "healthcare",
        /// `health`.
        Health => "health",
        /// `pharmacy`.
        Pharmacy => "pharmacy",
        /// `medical`.
        Medical => "medical",
        /// `insurance`.
        Insurance => "insurance",
        /// `legal`.
        Legal => "legal",
        /// `law`.
        Law => "law",
        /// `notifications`.
        Notifications => "notifications",
        /// `scheduling`.
        Scheduling => "scheduling",
        /// `real estate`.
        RealEstate => "real estate",
        /// `property`.
        Property => "property",
        /// `retail`.
        Retail => "retail",
        /// `ecommerce`.
        Ecommerce => "ecommerce",
        /// `sales`.
        Sales => "sales",
        /// `marketing`.
        Marketing => "marketing",
        /// `software`.
        Software => "software",
        /// `technology`.
        Technology => "technology",
        /// `tech`.
        Tech => "tech",
        /// `media`.
        Media => "media",
        /// `surveys`.
        Surveys => "surveys",
        /// `market research`.
        MarketResearch => "market research",
        /// `travel`.
        Travel => "travel",
        /// `hospitality`.
        Hospitality => "hospitality",
        /// `hotel`.
        Hotel => "hotel",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListEnterprisesParams {
    /// 1-based page number. Out-of-range values return an empty page with correct meta.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Items per page. Default 10. Maximum 250; values above are clamped to 250.
    /// Server default: 10, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Filter by legal name (partial match).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legal_name: Option<String>,
    /// Case-insensitive partial match on legal name.
    #[serde(
        rename = "filter[legal_name][contains]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_legal_name_contains: Option<String>,
}

/// Generated from the OpenAPI schema for `OrganizationContact`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OrganizationContact {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job_title: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// E.164 format with leading `+`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
}

/// Generated from the OpenAPI schema for `PhysicalAddress`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PhysicalAddress {
    /// State or province code (e.g. `IL`, `ON`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub administrative_area: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// ISO 3166-1 alpha-2 code (currently `US` or `CA`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_address: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_address: Option<String>,
}
