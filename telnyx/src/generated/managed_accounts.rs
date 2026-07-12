//! `Managed Accounts` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Managed Accounts` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct ManagedAccountsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> ManagedAccountsApi<'a> {
    /// Lists accounts managed by the current user.
    ///
    /// `GET /managed_accounts`
    pub fn list_managed_accounts(
        &self,
        params: ListManagedAccountsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<ManagedAccountMultiListing>> {
        self.client
            .op_body(http::Method::GET, "/managed_accounts")
            .query(&params)
    }

    /// Create a new managed account.
    ///
    /// `POST /managed_accounts`
    pub fn create_managed_account(
        &self,
        body: CreateManagedAccountRequest,
    ) -> crate::ApiRequest<'a, ManagedAccount> {
        self.client
            .op_data(http::Method::POST, "/managed_accounts")
            .json(&body)
    }

    /// Display information about allocatable global outbound channels for the current user.
    ///
    /// `GET /managed_accounts/allocatable_global_outbound_channels`
    pub fn list_allocatable_global_outbound_channels(
        &self,
    ) -> crate::ApiRequest<'a, ManagedAccountsGlobalOutboundChannels> {
        self.client.op_data(
            http::Method::GET,
            "/managed_accounts/allocatable_global_outbound_channels",
        )
    }

    /// Retrieve a managed account
    ///
    /// `GET /managed_accounts/{id}`
    pub fn retrieve_managed_account(&self, id: &str) -> crate::ApiRequest<'a, ManagedAccount> {
        self.client.op_data(
            http::Method::GET,
            format!("/managed_accounts/{}", crate::transport::pct(id)),
        )
    }

    /// Update a managed account
    ///
    /// `PATCH /managed_accounts/{id}`
    pub fn update_managed_account(
        &self,
        id: &str,
        body: UpdateManagedAccountRequest,
    ) -> crate::ApiRequest<'a, ManagedAccount> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/managed_accounts/{}", crate::transport::pct(id)),
            )
            .json(&body)
    }

    /// Disables a managed account
    ///
    /// `POST /managed_accounts/{id}/actions/disable`
    pub fn disable_managed_account(&self, id: &str) -> crate::ApiRequest<'a, ManagedAccount> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/managed_accounts/{}/actions/disable",
                crate::transport::pct(id)
            ),
        )
    }

    /// Enables a managed account
    ///
    /// `POST /managed_accounts/{id}/actions/enable`
    pub fn enable_managed_account(
        &self,
        id: &str,
        body: EnableManagedAccountBody,
    ) -> crate::ApiRequest<'a, ManagedAccount> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/managed_accounts/{}/actions/enable",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }

    /// Update the amount of allocatable global outbound channels allocated to a specific managed account.
    ///
    /// `PATCH /managed_accounts/{id}/update_global_channel_limit`
    pub fn update_managed_account_global_channel_limit(
        &self,
        id: &str,
        body: UpdateManagedAccountGlobalChannelLimitRequest,
    ) -> crate::ApiRequest<'a, SingleManagedAccountGlobalOutboundChannels> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!(
                    "/managed_accounts/{}/update_global_channel_limit",
                    crate::transport::pct(id)
                ),
            )
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `CreateManagedAccountRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateManagedAccountRequest {
    /// The name of the business for which the new managed account is being created, that will be used as the managed accounts's organization's name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_name: Option<String>,
    /// The email address for the managed account. If not provided, the email address will be generated based on the email address of the manager account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Boolean value that indicates if the managed account is able to have custom pricing set for it or not. If false, uses the pricing of the manager account. Defaults to false. This value may be changed after creation, but there may be time lag between when the value is changed and pricing changes take e…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_account_allow_custom_pricing: Option<bool>,
    /// Password for the managed account. If a password is not supplied, the account will not be able to be signed into directly. (A password reset may still be performed later to enable sign-in via password.)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// Boolean value that indicates if the billing information and charges to the managed account "roll up" to the manager account. If true, the managed account will not have its own balance and will use the shared balance with the manager account. This value cannot be changed after account creation withou…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rollup_billing: Option<bool>,
}

/// Generated from the OpenAPI schema for `EnableManagedAccountBody`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EnableManagedAccountBody {
    /// When true, all connections owned by this managed account will automatically be re-enabled. Note: Any connections that do not pass validations will not be re-enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reenable_all_connections: Option<bool>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListManagedAccountsParams {
    /// Consolidated filter parameter (deepObject style). Originally: filter\[email\]\[contains\], filter\[email\]\[eq\], filter\[organization_name\]\[contains\], filter\[organization_name\]\[eq\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListManagedAccountsParamsFilter>,
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListManagedAccountsParamsPage>,
    /// Specifies the sort order for results. By default sorting direction is ascending. To have the results sorted in descending order add the \<code\> -\</code\> prefix.\<br/\>\<br/\> That is: \<ul\> \<li\> \<code\>email\</code\>: sorts the result by the \<code\>email\</code\> field in ascending order. \<…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListManagedAccountsParamsSort>,
    /// Specifies if cancelled accounts should be included in the results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_cancelled_accounts: Option<bool>,
}

/// Generated from the OpenAPI schema for `ListManagedAccountsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListManagedAccountsParamsFilter {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<ListManagedAccountsParamsFilterEmail>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_name: Option<ListManagedAccountsParamsFilterOrganizationName>,
}

/// Generated from the OpenAPI schema for `ListManagedAccountsParamsFilterEmail`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListManagedAccountsParamsFilterEmail {
    /// If present, email containing the given value will be returned. Matching is not case-sensitive. Requires at least three characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
    /// If present, only returns results with the \<code\>email\</code\> matching exactly the value given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Generated from the OpenAPI schema for `ListManagedAccountsParamsFilterOrganizationName`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListManagedAccountsParamsFilterOrganizationName {
    /// If present, only returns results with the \<code\>organization_name\</code\> containing the given value. Matching is not case-sensitive. Requires at least three characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
    /// If present, only returns results with the \<code\>organization_name\</code\> matching exactly the value given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eq: Option<String>,
}

/// Generated from the OpenAPI schema for `ListManagedAccountsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListManagedAccountsParamsPage {
    /// The page number to load
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

crate::open_enum! {
    /// Values of `ListManagedAccountsParamsSort` (open enum).
    pub enum ListManagedAccountsParamsSort {
        /// `created_at`.
        CreatedAt => "created_at",
        /// `email`.
        Email => "email",
    }
}

/// Generated from the OpenAPI schema for `ManagedAccount`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ManagedAccount {
    /// The managed account's V2 API access key
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    /// The managed account's V1 API token
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_token: Option<String>,
    /// The manager account's email, which serves as the V1 API user identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_user: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance: Option<ManagedAccountBalance>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// The managed account's email.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Uniquely identifies the managed account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Boolean value that indicates if the managed account is able to have custom pricing set for it or not. If false, uses the pricing of the manager account. Defaults to false. There may be time lag between when the value is changed and pricing changes take effect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_account_allow_custom_pricing: Option<bool>,
    /// The ID of the manager account associated with the managed account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manager_account_id: Option<String>,
    /// The organization the managed account is associated with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_name: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<ManagedAccountRecordType>,
    /// Boolean value that indicates if the billing information and charges to the managed account "roll up" to the manager account. If true, the managed account will not have its own balance and will use the shared balance with the manager account. This value cannot be changed after account creation withou…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rollup_billing: Option<bool>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `ManagedAccountBalance`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ManagedAccountBalance {
    /// Available amount to spend (balance + credit limit)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_credit: Option<String>,
    /// The account's current balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance: Option<String>,
    /// The account's credit limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit_limit: Option<String>,
    /// The ISO 4217 currency identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<ManagedAccountBalanceRecordType>,
}

crate::open_enum! {
    /// Identifies the type of the resource.
    pub enum ManagedAccountBalanceRecordType {
        /// `balance`.
        Balance => "balance",
    }
}

/// Generated from the OpenAPI schema for `ManagedAccountMultiListing`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ManagedAccountMultiListing {
    /// The manager account's email, which serves as the V1 API user identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_user: Option<String>,
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// The managed account's email.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Uniquely identifies the managed account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Boolean value that indicates if the managed account is able to have custom pricing set for it or not. If false, uses the pricing of the manager account. Defaults to false. There may be time lag between when the value is changed and pricing changes take effect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_account_allow_custom_pricing: Option<bool>,
    /// The ID of the manager account associated with the managed account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manager_account_id: Option<String>,
    /// The organization the managed account is associated with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_name: Option<String>,
    /// Identifies the type of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<ManagedAccountMultiListingRecordType>,
    /// Boolean value that indicates if the billing information and charges to the managed account "roll up" to the manager account. If true, the managed account will not have its own balance and will use the shared balance with the manager account. This value cannot be changed after account creation withou…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rollup_billing: Option<bool>,
    /// ISO 8601 formatted date indicating when the resource was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Identifies the type of the resource.
    pub enum ManagedAccountMultiListingRecordType {
        /// `managed_account`.
        ManagedAccount => "managed_account",
    }
}

crate::open_enum! {
    /// Identifies the type of the resource.
    pub enum ManagedAccountRecordType {
        /// `managed_account`.
        ManagedAccount => "managed_account",
    }
}

/// Generated from the OpenAPI schema for `ManagedAccountsGlobalOutboundChannels`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ManagedAccountsGlobalOutboundChannels {
    /// The total amount of allocatable global outbound channels available to the authenticated manager. Will be 0 if the feature is not enabled for their account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allocatable_global_outbound_channels: Option<i64>,
    /// Boolean value that indicates if the managed account is able to have custom pricing set for it or not. If false, uses the pricing of the manager account. Defaults to false. This value may be changed, but there may be time lag between when the value is changed and pricing changes take effect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_account_allow_custom_pricing: Option<bool>,
    /// The type of the data contained in this record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The total number of allocatable global outbound channels currently allocated across all managed accounts for the authenticated user. This includes any amount of channels allocated by default at managed account creation time. Will be 0 if the feature is not enabled for their account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_global_channels_allocated: Option<i64>,
}

/// Generated from the OpenAPI schema for `SingleManagedAccountGlobalOutboundChannels`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SingleManagedAccountGlobalOutboundChannels {
    /// Integer value that indicates the number of allocatable global outbound channels that are allocated to the managed account. If the value is 0 then the account will have no usable channels and will not be able to perform outbound calling.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
    /// The email of the managed account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// The user ID of the managed account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The user ID of the manager of the account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manager_account_id: Option<String>,
    /// The name of the type of data in the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
}

/// Generated from the OpenAPI schema for `UpdateManagedAccountGlobalChannelLimitRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateManagedAccountGlobalChannelLimitRequest {
    /// Integer value that indicates the number of allocatable global outbound channels that should be allocated to the managed account. Must be 0 or more. If the value is 0 then the account will have no usable channels and will not be able to perform outbound calling.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_limit: Option<i64>,
}

/// Generated from the OpenAPI schema for `UpdateManagedAccountRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateManagedAccountRequest {
    /// Boolean value that indicates if the managed account is able to have custom pricing set for it or not. If false, uses the pricing of the manager account. Defaults to false. This value may be changed, but there may be time lag between when the value is changed and pricing changes take effect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_account_allow_custom_pricing: Option<bool>,
}
