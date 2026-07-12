//! `Push Credentials` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Push Credentials` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct PushCredentialsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> PushCredentialsApi<'a> {
    /// List mobile push credentials
    ///
    /// `GET /mobile_push_credentials`
    pub fn list_push_credentials(
        &self,
        params: ListPushCredentialsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PushCredential>> {
        self.client
            .op_body(http::Method::GET, "/mobile_push_credentials")
            .query(&params)
    }

    /// Creates a new mobile push credential
    ///
    /// `POST /mobile_push_credentials`
    pub fn create_push_credential(
        &self,
        body: serde_json::Value,
    ) -> crate::ApiRequest<'a, PushCredential> {
        self.client
            .op_data(http::Method::POST, "/mobile_push_credentials")
            .json(&body)
    }

    /// Retrieves a mobile push credential
    ///
    /// `GET /mobile_push_credentials/{push_credential_id}`
    pub fn get_push_credential_by_id(
        &self,
        push_credential_id: &str,
    ) -> crate::ApiRequest<'a, PushCredential> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/mobile_push_credentials/{}",
                crate::transport::pct(push_credential_id)
            ),
        )
    }

    /// Deletes a mobile push credential
    ///
    /// `DELETE /mobile_push_credentials/{push_credential_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_push_credential_by_id(
        &self,
        push_credential_id: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/mobile_push_credentials/{}",
                crate::transport::pct(push_credential_id)
            ),
        )
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPushCredentialsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<ListPushCredentialsParamsPage>,
    /// Consolidated filter parameter (deepObject style). Originally: filter\[type\], filter\[alias\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<ListPushCredentialsParamsFilter>,
}

/// Generated from the OpenAPI schema for `ListPushCredentialsParamsFilter`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPushCredentialsParamsFilter {
    /// Unique mobile push credential alias
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    /// type of mobile push credentials
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<ListPushCredentialsParamsFilterType>,
}

crate::open_enum! {
    /// type of mobile push credentials
    pub enum ListPushCredentialsParamsFilterType {
        /// `ios`.
        Ios => "ios",
        /// `android`.
        Android => "android",
    }
}

/// Generated from the OpenAPI schema for `ListPushCredentialsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPushCredentialsParamsPage {
    /// The page number to load.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// The size of the page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `PushCredential`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PushCredential {
    /// Alias to uniquely identify a credential
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    /// Apple certificate for sending push notifications. For iOS only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate: Option<String>,
    /// ISO 8601 timestamp when the room was created
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Unique identifier of a push credential
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Apple private key for a given certificate for sending push notifications. For iOS only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private_key: Option<String>,
    /// Google server key for sending push notifications. For Android only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_account_json_file: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// Type of mobile push credential. Either \<code\>ios\</code\> or \<code\>android\</code\>
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    /// ISO 8601 timestamp when the room was updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}
