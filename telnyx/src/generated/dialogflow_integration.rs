//! `Dialogflow Integration` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Dialogflow Integration` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct DialogflowIntegrationApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> DialogflowIntegrationApi<'a> {
    /// Retrieve stored Dialogflow Connection
    ///
    /// `GET /dialogflow_connections/{connection_id}`
    pub fn get_dialogflow_connection(
        &self,
        connection_id: &str,
    ) -> crate::ApiRequest<'a, GetDialogflowConnectionResponseData> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/dialogflow_connections/{}",
                crate::transport::pct(connection_id)
            ),
        )
    }

    /// Create a Dialogflow Connection
    ///
    /// `POST /dialogflow_connections/{connection_id}`
    pub fn create_dialogflow_connection(
        &self,
        connection_id: &str,
    ) -> crate::ApiRequest<'a, CreateDialogflowConnectionResponseData> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/dialogflow_connections/{}",
                crate::transport::pct(connection_id)
            ),
        )
    }

    /// Update stored Dialogflow Connection
    ///
    /// `PUT /dialogflow_connections/{connection_id}`
    pub fn update_dialogflow_connection(
        &self,
        connection_id: &str,
    ) -> crate::ApiRequest<'a, UpdateDialogflowConnectionResponseData> {
        self.client.op_data(
            http::Method::PUT,
            format!(
                "/dialogflow_connections/{}",
                crate::transport::pct(connection_id)
            ),
        )
    }

    /// Delete stored Dialogflow Connection
    ///
    /// `DELETE /dialogflow_connections/{connection_id}`
    pub fn delete_dialogflow_connection(
        &self,
        connection_id: &str,
    ) -> crate::ApiRequest<'a, MediaStreamingErrors> {
        self.client.op_body(
            http::Method::DELETE,
            format!(
                "/dialogflow_connections/{}",
                crate::transport::pct(connection_id)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `CreateDialogflowConnectionResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateDialogflowConnectionResponseData {
    /// Uniquely identifies a Telnyx application (Call Control).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// The id of a configured conversation profile on your Dialogflow account. (If you use Dialogflow CX, this param is required)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_profile_id: Option<String>,
    /// Which Dialogflow environment will be used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environment: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The JSON map to connect your Dialoglow account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_account: Option<String>,
}

/// Generated from the OpenAPI schema for `GetDialogflowConnectionResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GetDialogflowConnectionResponseData {
    /// Uniquely identifies a Telnyx application (Call Control).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// The id of a configured conversation profile on your Dialogflow account. (If you use Dialogflow CX, this param is required)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_profile_id: Option<String>,
    /// Which Dialogflow environment will be used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environment: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The JSON map to connect your Dialoglow account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_account: Option<String>,
}

/// Generated from the OpenAPI schema for `MediaStreamingError`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MediaStreamingError {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<MediaStreamingErrorSource>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Generated from the OpenAPI schema for `MediaStreamingErrorSource`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MediaStreamingErrorSource {
    /// Indicates which query parameter caused the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameter: Option<String>,
    /// JSON pointer (RFC6901) to the offending entity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pointer: Option<String>,
}

/// Generated from the OpenAPI schema for `MediaStreamingErrors`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MediaStreamingErrors {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<MediaStreamingError>>,
}

/// Generated from the OpenAPI schema for `UpdateDialogflowConnectionResponseData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateDialogflowConnectionResponseData {
    /// Uniquely identifies a Telnyx application (Call Control).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// The id of a configured conversation profile on your Dialogflow account. (If you use Dialogflow CX, this param is required)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_profile_id: Option<String>,
    /// Which Dialogflow environment will be used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environment: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The JSON map to connect your Dialoglow account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_account: Option<String>,
}
