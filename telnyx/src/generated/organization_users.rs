//! `Organization Users` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Organization Users` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct OrganizationUsersApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> OrganizationUsersApi<'a> {
    /// List organization users
    ///
    /// `GET /organizations/users`
    pub fn list_organization_users(
        &self,
        params: ListOrganizationUsersParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<OrganizationUser>> {
        self.client
            .op_body(http::Method::GET, "/organizations/users")
            .query(&params)
    }

    /// Get organization users groups report
    ///
    /// `GET /organizations/users/users_groups_report`
    pub fn get_organization_users_groups_report(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<OrganizationUserWithGroups>> {
        self.client.op_body(
            http::Method::GET,
            "/organizations/users/users_groups_report",
        )
    }

    /// Get organization user
    ///
    /// `GET /organizations/users/{id}`
    pub fn get_organization_user(
        &self,
        id: &str,
        params: GetOrganizationUserParams,
    ) -> crate::ApiRequest<'a, OrganizationUser> {
        self.client
            .op_data(
                http::Method::GET,
                format!("/organizations/users/{}", crate::transport::pct(id)),
            )
            .query(&params)
    }

    /// Delete organization user
    ///
    /// `POST /organizations/users/{id}/actions/remove`
    pub fn delete_organization_user(&self, id: &str) -> crate::ApiRequest<'a, OrganizationUser> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/organizations/users/{}/actions/remove",
                crate::transport::pct(id)
            ),
        )
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetOrganizationUserParams {
    /// When set to true, includes the groups array for each user in the response. The groups array contains objects with id and name for each group the user belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_groups: Option<bool>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListOrganizationUsersParams {
    /// The page number to load
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// The size of the page
    /// Server default: 250, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Filter by user status
    #[serde(
        rename = "filter[user_status]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_user_status: Option<ListOrganizationUsersParamsFilterUserStatus>,
    /// Filter by email address (partial match)
    #[serde(rename = "filter[email]", skip_serializing_if = "Option::is_none")]
    pub filter_email: Option<String>,
    /// When set to true, includes the groups array for each user in the response. The groups array contains objects with id and name for each group the user belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_groups: Option<bool>,
}

crate::open_enum! {
    /// Values of `ListOrganizationUsersParamsFilterUserStatus` (open enum).
    pub enum ListOrganizationUsersParamsFilterUserStatus {
        /// `enabled`.
        Enabled => "enabled",
        /// `disabled`.
        Disabled => "disabled",
        /// `blocked`.
        Blocked => "blocked",
    }
}

/// Generated from the OpenAPI schema for `OrganizationUser`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OrganizationUser {
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// The email address of the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// The groups the user belongs to. Only included when include_groups parameter is true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<UserGroupReference>>,
    /// Identifies the specific resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// ISO 8601 formatted date indicating when the resource last signed into the portal. Null if the user has never signed in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_sign_in_at: Option<String>,
    /// Indicates whether this user is allowed to bypass SSO and use password authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_user_bypasses_sso: Option<bool>,
    /// Identifies the type of the resource. Can be 'organization_owner' or 'organization_sub_user'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The status of the account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_status: Option<OrganizationUserUserStatus>,
}

crate::open_enum! {
    /// The status of the account.
    pub enum OrganizationUserUserStatus {
        /// `enabled`.
        Enabled => "enabled",
        /// `disabled`.
        Disabled => "disabled",
        /// `blocked`.
        Blocked => "blocked",
    }
}

/// An organization user with their group memberships always included.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct OrganizationUserWithGroups {
    /// ISO 8601 formatted date indicating when the resource was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// The email address of the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// The groups the user belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<UserGroupReference>>,
    /// Identifies the specific resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// ISO 8601 formatted date indicating when the resource last signed into the portal. Null if the user has never signed in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_sign_in_at: Option<String>,
    /// Indicates whether this user is allowed to bypass SSO and use password authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_user_bypasses_sso: Option<bool>,
    /// Identifies the type of the resource. Can be 'organization_owner' or 'organization_sub_user'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The status of the account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_status: Option<OrganizationUserWithGroupsUserStatus>,
}

crate::open_enum! {
    /// The status of the account.
    pub enum OrganizationUserWithGroupsUserStatus {
        /// `enabled`.
        Enabled => "enabled",
        /// `disabled`.
        Disabled => "disabled",
        /// `blocked`.
        Blocked => "blocked",
    }
}

/// A reference to a group that a user belongs to.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UserGroupReference {
    /// The unique identifier of the group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The name of the group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
