//! `MCP Servers` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `MCP Servers` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct McpServersApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> McpServersApi<'a> {
    /// List MCP Servers
    ///
    /// `GET /ai/mcp_servers`
    pub fn list_mcp_servers(
        &self,
        params: ListMcpServersParams,
    ) -> crate::ApiRequest<'a, McpServersListResponse> {
        self.client
            .op_body(http::Method::GET, "/ai/mcp_servers")
            .query(&params)
    }

    /// Create MCP Server
    ///
    /// `POST /ai/mcp_servers`
    pub fn create_mcp_server(
        &self,
        body: CreateMcpServerRequest,
    ) -> crate::ApiRequest<'a, McpServer> {
        self.client
            .op_body(http::Method::POST, "/ai/mcp_servers")
            .json(&body)
    }

    /// Get MCP Server
    ///
    /// `GET /ai/mcp_servers/{mcp_server_id}`
    pub fn get_mcp_server(&self, mcp_server_id: &str) -> crate::ApiRequest<'a, McpServer> {
        self.client.op_body(
            http::Method::GET,
            format!("/ai/mcp_servers/{}", crate::transport::pct(mcp_server_id)),
        )
    }

    /// Update MCP Server
    ///
    /// `PUT /ai/mcp_servers/{mcp_server_id}`
    pub fn update_mcp_server(
        &self,
        mcp_server_id: &str,
        body: UpdateMcpServerRequest,
    ) -> crate::ApiRequest<'a, McpServer> {
        self.client
            .op_body(
                http::Method::PUT,
                format!("/ai/mcp_servers/{}", crate::transport::pct(mcp_server_id)),
            )
            .json(&body)
    }

    /// Delete MCP Server
    ///
    /// `DELETE /ai/mcp_servers/{mcp_server_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_mcp_server(&self, mcp_server_id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!("/ai/mcp_servers/{}", crate::transport::pct(mcp_server_id)),
        )
    }
}

/// Generated from the OpenAPI schema for `CreateMcpServerRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateMcpServerRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_tools: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_ref: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListMcpServersParams {
    /// Filter results by type.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    /// Filter results by url.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Number of items to return per page.
    /// Server default: 20, maximum: 100.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Page number to retrieve (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
}

/// Generated from the OpenAPI schema for `McpServer`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct McpServer {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_tools: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_ref: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type McpServersListResponse = serde_json::Value;

/// Generated from the OpenAPI schema for `UpdateMcpServerRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateMcpServerRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_tools: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_ref: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}
