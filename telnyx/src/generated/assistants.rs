//! `Assistants` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Assistants` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct AssistantsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> AssistantsApi<'a> {
    /// List assistants
    ///
    /// `GET /ai/assistants`
    pub fn get_assistants_public_assistants_get(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<InferenceEmbeddingAssistant>> {
        self.client.op_body(http::Method::GET, "/ai/assistants")
    }

    /// Create an assistant
    ///
    /// `POST /ai/assistants`
    pub fn create_new_assistant_public_assistants_post(
        &self,
        body: CreateAssistantRequest,
    ) -> crate::ApiRequest<'a, InferenceEmbeddingAssistant> {
        self.client
            .op_body(http::Method::POST, "/ai/assistants")
            .json(&body)
    }

    /// Import assistants from external provider
    ///
    /// `POST /ai/assistants/import`
    pub fn import_assistants_public_assistants_import_post(
        &self,
        body: ImportAssistantsRequest,
    ) -> crate::ApiRequest<'a, crate::ListResponse<InferenceEmbeddingAssistant>> {
        self.client
            .op_body(http::Method::POST, "/ai/assistants/import")
            .json(&body)
    }

    /// Get All Tags
    ///
    /// `GET /ai/assistants/tags`
    pub fn get_all_assistant_tags(&self) -> crate::ApiRequest<'a, TagsResponse> {
        self.client
            .op_body(http::Method::GET, "/ai/assistants/tags")
    }

    /// List assistant tests with pagination
    ///
    /// `GET /ai/assistants/tests`
    pub fn get_assistant_tests_public_assistants_tests_get(
        &self,
        params: GetAssistantTestsPublicAssistantsTestsGetParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<AssistantTestResponse>> {
        self.client
            .op_body(http::Method::GET, "/ai/assistants/tests")
            .query(&params)
    }

    /// Create a new assistant test
    ///
    /// `POST /ai/assistants/tests`
    pub fn create_assistant_test_public_assistants_tests_post(
        &self,
        body: CreateAssistantTestRequest,
    ) -> crate::ApiRequest<'a, AssistantTestResponse> {
        self.client
            .op_body(http::Method::POST, "/ai/assistants/tests")
            .json(&body)
    }

    /// Get all test suite names
    ///
    /// `GET /ai/assistants/tests/test-suites`
    pub fn fetch_test_suites_public_assistants_tests_test_suites_get(
        &self,
    ) -> crate::ApiRequest<'a, crate::ListResponse<String>> {
        self.client
            .op_body(http::Method::GET, "/ai/assistants/tests/test-suites")
    }

    /// Get test suite run history
    ///
    /// `GET /ai/assistants/tests/test-suites/{suite_name}/runs`
    pub fn get_test_suite_runs_for_test_public_assistants_tests_test_suites_suite_name_runs_get(
        &self,
        suite_name: &str,
        params: GetTestSuiteRunsForTestPublicAssistantsTestsTestSuitesSuiteNameRunsGetParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<TestRunResponse>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/ai/assistants/tests/test-suites/{}/runs",
                    crate::transport::pct(suite_name)
                ),
            )
            .query(&params)
    }

    /// Trigger test suite execution
    ///
    /// `POST /ai/assistants/tests/test-suites/{suite_name}/runs`
    pub fn trigger_test_suite_runs_public_assistants_tests_test_suites_suite_name_runs_post(
        &self,
        suite_name: &str,
        body: TriggerTestSuiteRunsRequest,
    ) -> crate::ApiRequest<'a, Vec<TestRunResponse>> {
        self.client
            .op_body(
                http::Method::POST,
                format!(
                    "/ai/assistants/tests/test-suites/{}/runs",
                    crate::transport::pct(suite_name)
                ),
            )
            .json(&body)
    }

    /// Get assistant test by ID
    ///
    /// `GET /ai/assistants/tests/{test_id}`
    pub fn get_assistant_test_public_assistants_tests_test_id_get(
        &self,
        test_id: &str,
    ) -> crate::ApiRequest<'a, AssistantTestResponse> {
        self.client.op_body(
            http::Method::GET,
            format!("/ai/assistants/tests/{}", crate::transport::pct(test_id)),
        )
    }

    /// Update an assistant test
    ///
    /// `PUT /ai/assistants/tests/{test_id}`
    pub fn update_assistant_test_public_assistants_tests_test_id_put(
        &self,
        test_id: &str,
        body: UpdateAssistantTestRequest,
    ) -> crate::ApiRequest<'a, AssistantTestResponse> {
        self.client
            .op_body(
                http::Method::PUT,
                format!("/ai/assistants/tests/{}", crate::transport::pct(test_id)),
            )
            .json(&body)
    }

    /// Delete an assistant test
    ///
    /// `DELETE /ai/assistants/tests/{test_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_assistant_test_public_assistants_tests_test_id_delete(
        &self,
        test_id: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!("/ai/assistants/tests/{}", crate::transport::pct(test_id)),
        )
    }

    /// Get test run history for a specific test
    ///
    /// `GET /ai/assistants/tests/{test_id}/runs`
    pub fn get_test_runs_for_test_public_assistants_tests_test_id_runs_get(
        &self,
        test_id: &str,
        params: GetTestRunsForTestPublicAssistantsTestsTestIdRunsGetParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<TestRunResponse>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/ai/assistants/tests/{}/runs",
                    crate::transport::pct(test_id)
                ),
            )
            .query(&params)
    }

    /// Trigger a manual test run
    ///
    /// `POST /ai/assistants/tests/{test_id}/runs`
    pub fn trigger_test_run_public_assistants_tests_test_id_runs_post(
        &self,
        test_id: &str,
        body: TriggerTestRunRequest,
    ) -> crate::ApiRequest<'a, TestRunResponse> {
        self.client
            .op_body(
                http::Method::POST,
                format!(
                    "/ai/assistants/tests/{}/runs",
                    crate::transport::pct(test_id)
                ),
            )
            .json(&body)
    }

    /// Get specific test run details
    ///
    /// `GET /ai/assistants/tests/{test_id}/runs/{run_id}`
    pub fn get_test_run_public_assistants_tests_test_id_runs_run_id_get(
        &self,
        test_id: &str,
        run_id: &str,
    ) -> crate::ApiRequest<'a, TestRunResponse> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/ai/assistants/tests/{}/runs/{}",
                crate::transport::pct(test_id),
                crate::transport::pct(run_id)
            ),
        )
    }

    /// Get an assistant
    ///
    /// `GET /ai/assistants/{assistant_id}`
    pub fn get_assistant_public_assistants_assistant_id_get(
        &self,
        assistant_id: &str,
        params: GetAssistantPublicAssistantsAssistantIdGetParams,
    ) -> crate::ApiRequest<'a, InferenceEmbeddingAssistant> {
        self.client
            .op_body(
                http::Method::GET,
                format!("/ai/assistants/{}", crate::transport::pct(assistant_id)),
            )
            .query(&params)
    }

    /// Update an assistant
    ///
    /// `POST /ai/assistants/{assistant_id}`
    pub fn update_assistant_public_assistants_assistant_id_post(
        &self,
        assistant_id: &str,
        body: UpdateAssistantRequestWithPromotion,
    ) -> crate::ApiRequest<'a, InferenceEmbeddingAssistant> {
        self.client
            .op_body(
                http::Method::POST,
                format!("/ai/assistants/{}", crate::transport::pct(assistant_id)),
            )
            .json(&body)
    }

    /// Delete an assistant
    ///
    /// `DELETE /ai/assistants/{assistant_id}`
    pub fn delete_assistant_public_assistants_assistant_id_delete(
        &self,
        assistant_id: &str,
    ) -> crate::ApiRequest<'a, AssistantDeletedResponse> {
        self.client.op_body(
            http::Method::DELETE,
            format!("/ai/assistants/{}", crate::transport::pct(assistant_id)),
        )
    }

    /// Get Canary Deploy
    ///
    /// `GET /ai/assistants/{assistant_id}/canary-deploys`
    pub fn get_canary_deploy_assistants_assistant_id_canary_deploys_get(
        &self,
        assistant_id: &str,
    ) -> crate::ApiRequest<'a, CanaryDeployResponse> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/ai/assistants/{}/canary-deploys",
                crate::transport::pct(assistant_id)
            ),
        )
    }

    /// Create Canary Deploy
    ///
    /// `POST /ai/assistants/{assistant_id}/canary-deploys`
    pub fn create_canary_deploy_assistants_assistant_id_canary_deploys_post(
        &self,
        assistant_id: &str,
        body: CanaryDeployRequest,
    ) -> crate::ApiRequest<'a, CanaryDeployResponse> {
        self.client
            .op_body(
                http::Method::POST,
                format!(
                    "/ai/assistants/{}/canary-deploys",
                    crate::transport::pct(assistant_id)
                ),
            )
            .json(&body)
    }

    /// Update Canary Deploy
    ///
    /// `PUT /ai/assistants/{assistant_id}/canary-deploys`
    pub fn update_canary_deploy_assistants_assistant_id_canary_deploys_put(
        &self,
        assistant_id: &str,
        body: CanaryDeployRequest,
    ) -> crate::ApiRequest<'a, CanaryDeployResponse> {
        self.client
            .op_body(
                http::Method::PUT,
                format!(
                    "/ai/assistants/{}/canary-deploys",
                    crate::transport::pct(assistant_id)
                ),
            )
            .json(&body)
    }

    /// Delete Canary Deploy
    ///
    /// `DELETE /ai/assistants/{assistant_id}/canary-deploys`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_canary_deploy_assistants_assistant_id_canary_deploys_delete(
        &self,
        assistant_id: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/ai/assistants/{}/canary-deploys",
                crate::transport::pct(assistant_id)
            ),
        )
    }

    /// Assistant Chat (BETA)
    ///
    /// `POST /ai/assistants/{assistant_id}/chat`
    pub fn assistant_chat_public_assistants_assistant_id_chat_post(
        &self,
        assistant_id: &str,
        body: AssistantChatReq,
    ) -> crate::ApiRequest<'a, AssistantChatResponse> {
        self.client
            .op_body(
                http::Method::POST,
                format!(
                    "/ai/assistants/{}/chat",
                    crate::transport::pct(assistant_id)
                ),
            )
            .json(&body)
    }

    /// Assistant Sms Chat
    ///
    /// `POST /ai/assistants/{assistant_id}/chat/sms`
    pub fn assistant_sms_chat_assistants_assistant_id_chat_sms_post(
        &self,
        assistant_id: &str,
        body: AssistantSmsChatReq,
    ) -> crate::ApiRequest<'a, AssistantSmsChatResponse> {
        self.client
            .op_body(
                http::Method::POST,
                format!(
                    "/ai/assistants/{}/chat/sms",
                    crate::transport::pct(assistant_id)
                ),
            )
            .json(&body)
    }

    /// Clone Assistant
    ///
    /// `POST /ai/assistants/{assistant_id}/clone`
    pub fn clone_assistant_public_assistants_assistant_id_clone_post(
        &self,
        assistant_id: &str,
    ) -> crate::ApiRequest<'a, InferenceEmbeddingAssistant> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/ai/assistants/{}/clone",
                crate::transport::pct(assistant_id)
            ),
        )
    }

    /// Enhance Assistant Instructions
    ///
    /// `POST /ai/assistants/{assistant_id}/instructions/enhance`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn enhance_assistant_instructions_public_assistants_assistant_id_instructions_enhance_post(
        &self,
        assistant_id: &str,
        body: EnhanceInstructionsRequest,
    ) -> crate::ApiRequest<'a, ()> {
        self.client
            .op_empty(
                http::Method::POST,
                format!(
                    "/ai/assistants/{}/instructions/enhance",
                    crate::transport::pct(assistant_id)
                ),
            )
            .json(&body)
    }

    /// List scheduled events
    ///
    /// `GET /ai/assistants/{assistant_id}/scheduled_events`
    pub fn get_scheduled_events(
        &self,
        assistant_id: &str,
        params: GetScheduledEventsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<serde_json::Value>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/ai/assistants/{}/scheduled_events",
                    crate::transport::pct(assistant_id)
                ),
            )
            .query(&params)
    }

    /// Create a scheduled event
    ///
    /// `POST /ai/assistants/{assistant_id}/scheduled_events`
    pub fn create_scheduled_event(
        &self,
        assistant_id: &str,
        body: CreateScheduledEventRequest,
    ) -> crate::ApiRequest<'a, ScheduledEventResponse> {
        self.client
            .op_body(
                http::Method::POST,
                format!(
                    "/ai/assistants/{}/scheduled_events",
                    crate::transport::pct(assistant_id)
                ),
            )
            .json(&body)
    }

    /// Get a scheduled event
    ///
    /// `GET /ai/assistants/{assistant_id}/scheduled_events/{event_id}`
    pub fn get_scheduled_event(
        &self,
        assistant_id: &str,
        event_id: &str,
    ) -> crate::ApiRequest<'a, ScheduledEventResponse> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/ai/assistants/{}/scheduled_events/{}",
                crate::transport::pct(assistant_id),
                crate::transport::pct(event_id)
            ),
        )
    }

    /// Delete a scheduled event
    ///
    /// `DELETE /ai/assistants/{assistant_id}/scheduled_events/{event_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_scheduled_event(
        &self,
        assistant_id: &str,
        event_id: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/ai/assistants/{}/scheduled_events/{}",
                crate::transport::pct(assistant_id),
                crate::transport::pct(event_id)
            ),
        )
    }

    /// Add Assistant Tag
    ///
    /// `POST /ai/assistants/{assistant_id}/tags`
    pub fn add_assistant_tag(
        &self,
        assistant_id: &str,
        body: AddTagRequest,
    ) -> crate::ApiRequest<'a, TagsResponse> {
        self.client
            .op_body(
                http::Method::POST,
                format!(
                    "/ai/assistants/{}/tags",
                    crate::transport::pct(assistant_id)
                ),
            )
            .json(&body)
    }

    /// Remove Assistant Tag
    ///
    /// `DELETE /ai/assistants/{assistant_id}/tags/{tag}`
    pub fn remove_assistant_tag(
        &self,
        assistant_id: &str,
        tag: &str,
    ) -> crate::ApiRequest<'a, TagsResponse> {
        self.client.op_body(
            http::Method::DELETE,
            format!(
                "/ai/assistants/{}/tags/{}",
                crate::transport::pct(assistant_id),
                crate::transport::pct(tag)
            ),
        )
    }

    /// Get assistant texml
    ///
    /// `GET /ai/assistants/{assistant_id}/texml`
    pub fn get_assistant_texml_public_assistants_assistant_id_texml_get(
        &self,
        assistant_id: &str,
    ) -> crate::ApiRequest<'a, String> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/ai/assistants/{}/texml",
                crate::transport::pct(assistant_id)
            ),
        )
    }

    /// Add Assistant Tool
    ///
    /// `PUT /ai/assistants/{assistant_id}/tools/{tool_id}`
    pub fn add_assistant_tool(
        &self,
        assistant_id: &str,
        tool_id: &str,
    ) -> crate::ApiRequest<'a, serde_json::Value> {
        self.client.op_body(
            http::Method::PUT,
            format!(
                "/ai/assistants/{}/tools/{}",
                crate::transport::pct(assistant_id),
                crate::transport::pct(tool_id)
            ),
        )
    }

    /// Remove Assistant Tool
    ///
    /// `DELETE /ai/assistants/{assistant_id}/tools/{tool_id}`
    pub fn remove_assistant_tool(
        &self,
        assistant_id: &str,
        tool_id: &str,
    ) -> crate::ApiRequest<'a, serde_json::Value> {
        self.client.op_body(
            http::Method::DELETE,
            format!(
                "/ai/assistants/{}/tools/{}",
                crate::transport::pct(assistant_id),
                crate::transport::pct(tool_id)
            ),
        )
    }

    /// Test Assistant Tool
    ///
    /// `POST /ai/assistants/{assistant_id}/tools/{tool_id}/test`
    pub fn test_assistant_tool_public_assistants_assistant_id_tools_tool_id_test_post(
        &self,
        assistant_id: &str,
        tool_id: &str,
        body: TestWebhookToolRequest,
    ) -> crate::ApiRequest<'a, TestWebhookToolResponse> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/ai/assistants/{}/tools/{}/test",
                    crate::transport::pct(assistant_id),
                    crate::transport::pct(tool_id)
                ),
            )
            .json(&body)
    }

    /// Get all versions of an assistant
    ///
    /// `GET /ai/assistants/{assistant_id}/versions`
    pub fn get_assistant_versions_public_assistants_assistant_id_versions_get(
        &self,
        assistant_id: &str,
    ) -> crate::ApiRequest<'a, crate::ListResponse<InferenceEmbeddingAssistant>> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/ai/assistants/{}/versions",
                crate::transport::pct(assistant_id)
            ),
        )
    }

    /// Get a specific assistant version
    ///
    /// `GET /ai/assistants/{assistant_id}/versions/{version_id}`
    pub fn get_assistant_version_public_assistants_assistant_id_versions_version_id_get(
        &self,
        assistant_id: &str,
        version_id: &str,
        params: GetAssistantVersionPublicAssistantsAssistantIdVersionsVersionIdGetParams,
    ) -> crate::ApiRequest<'a, InferenceEmbeddingAssistant> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/ai/assistants/{}/versions/{}",
                    crate::transport::pct(assistant_id),
                    crate::transport::pct(version_id)
                ),
            )
            .query(&params)
    }

    /// Update a specific assistant version
    ///
    /// `POST /ai/assistants/{assistant_id}/versions/{version_id}`
    pub fn update_assistant_version_public_assistants_assistant_id_versions_version_id_post(
        &self,
        assistant_id: &str,
        version_id: &str,
        body: UpdateAssistantRequest,
    ) -> crate::ApiRequest<'a, InferenceEmbeddingAssistant> {
        self.client
            .op_body(
                http::Method::POST,
                format!(
                    "/ai/assistants/{}/versions/{}",
                    crate::transport::pct(assistant_id),
                    crate::transport::pct(version_id)
                ),
            )
            .json(&body)
    }

    /// Delete a specific assistant version
    ///
    /// `DELETE /ai/assistants/{assistant_id}/versions/{version_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_assistant_version_public_assistants_assistant_id_versions_version_id_delete(
        &self,
        assistant_id: &str,
        version_id: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/ai/assistants/{}/versions/{}",
                crate::transport::pct(assistant_id),
                crate::transport::pct(version_id)
            ),
        )
    }

    /// Promote an assistant version to main
    ///
    /// `POST /ai/assistants/{assistant_id}/versions/{version_id}/promote`
    pub fn promote_assistant_version_public_assistants_assistant_id_versions_version_id_promote_post(
        &self,
        assistant_id: &str,
        version_id: &str,
    ) -> crate::ApiRequest<'a, InferenceEmbeddingAssistant> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/ai/assistants/{}/versions/{}/promote",
                crate::transport::pct(assistant_id),
                crate::transport::pct(version_id)
            ),
        )
    }

    /// List Tools
    ///
    /// `GET /ai/tools`
    pub fn list_tools(
        &self,
        params: ListToolsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<SharedToolResponse>> {
        self.client
            .op_body(http::Method::GET, "/ai/tools")
            .query(&params)
    }

    /// Create Tool
    ///
    /// `POST /ai/tools`
    pub fn create_tool_post(
        &self,
        body: CreateSharedToolRequest,
    ) -> crate::ApiRequest<'a, SharedToolResponse> {
        self.client
            .op_body(http::Method::POST, "/ai/tools")
            .json(&body)
    }

    /// Get Tool
    ///
    /// `GET /ai/tools/{tool_id}`
    pub fn get_tool_tool_id(&self, tool_id: &str) -> crate::ApiRequest<'a, SharedToolResponse> {
        self.client.op_body(
            http::Method::GET,
            format!("/ai/tools/{}", crate::transport::pct(tool_id)),
        )
    }

    /// Update Tool
    ///
    /// `PATCH /ai/tools/{tool_id}`
    pub fn update_tool_tool_id(
        &self,
        tool_id: &str,
        body: UpdateSharedToolRequest,
    ) -> crate::ApiRequest<'a, SharedToolResponse> {
        self.client
            .op_body(
                http::Method::PATCH,
                format!("/ai/tools/{}", crate::transport::pct(tool_id)),
            )
            .json(&body)
    }

    /// Delete Tool
    ///
    /// `DELETE /ai/tools/{tool_id}`
    pub fn delete_tool_tool_id(&self, tool_id: &str) -> crate::ApiRequest<'a, serde_json::Value> {
        self.client.op_body(
            http::Method::DELETE,
            format!("/ai/tools/{}", crate::transport::pct(tool_id)),
        )
    }
}

/// Generated from the OpenAPI schema for `AddTagRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AddTagRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
}

/// Generated from the OpenAPI schema for `AssistantChatReq`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AssistantChatReq {
    /// The message content sent by the client to the assistant
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// A unique identifier for the conversation thread, used to maintain context
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<String>,
    /// The optional display name of the user sending the message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Generated from the OpenAPI schema for `AssistantChatResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AssistantChatResponse {
    /// The assistant's generated response based on the input message and context.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

/// Aligns with the OpenAI API: `https://platform.openai.com/docs/api-reference/assistants/deleteAssistant`
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AssistantDeletedResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deleted: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,
}

/// Reference to a connected integration attached to an assistant. Discover available integrations with `/ai/integrations` and connected integrations with `/ai/integrations/connections`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AssistantIntegration {
    /// Optional per-assistant allowlist of integration tool names. When omitted or empty, all tools allowed by the connected integration are available to the assistant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_list: Option<Vec<String>>,
    /// Catalog integration ID to attach. This is the `id` from the integrations catalog at `/ai/integrations` (the same value also appears as `integration_id` on entries returned by `/ai/integrations/connections`). It is **not** the connection-level `id` from `/ai/integrations/connections`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration_id: Option<String>,
}

/// Reference to an MCP server attached to an assistant. Create and manage MCP servers with the `/ai/mcp_servers` endpoints, then attach them to assistants by ID.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AssistantMcpServer {
    /// Optional per-assistant allowlist of MCP tool names. When omitted, the assistant uses the MCP server's configured `allowed_tools`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_tools: Option<Vec<String>>,
    /// ID of the MCP server to attach. This must be the `id` of an MCP server returned by the `/ai/mcp_servers` endpoints.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

/// Generated from the OpenAPI schema for `AssistantSmsChatReq`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AssistantSmsChatReq {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub should_create_conversation: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

/// Generated from the OpenAPI schema for `AssistantSmsChatResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AssistantSmsChatResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<String>,
}

/// Response model containing complete assistant test information. Returns all test configuration details including evaluation criteria, scheduling, and metadata. Used when retrieving individual tests or after creating/updating tests.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AssistantTestResponse {
    /// Timestamp when the test was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Detailed description of the test's purpose and scope.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Target destination for test conversations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    /// Detailed test scenario instructions and objectives.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// Maximum allowed duration for test execution in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_duration_seconds: Option<i64>,
    /// Human-readable name of the test.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Evaluation criteria used to assess test performance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rubric: Option<Vec<AssistantTestResponseRubricItem>>,
    /// Communication channel used for test execution.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telnyx_conversation_channel: Option<AssistantTestResponseTelnyxConversationChannel>,
    /// Unique identifier for the assistant test.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_id: Option<String>,
    /// Test suite grouping for organizational purposes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_suite: Option<String>,
}

/// Generated from the OpenAPI schema for `AssistantTestResponseRubricItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AssistantTestResponseRubricItem {
    /// Specific guidance on how to assess the assistant’s performance for this rubric item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub criteria: Option<String>,
    /// Label for the evaluation criterion, e.g., Empathy, Accuracy, Clarity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type AssistantTestResponseTelnyxConversationChannel = serde_json::Value;

/// Free-form schema in the spec; kept as raw JSON.
pub type AssistantTools = serde_json::Value;

/// Generated from the OpenAPI schema for `AudioVisualizerConfig`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AudioVisualizerConfig {
    /// The color theme for the audio visualizer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<AudioVisualizerConfigColor>,
    /// The preset style for the audio visualizer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
}

crate::open_enum! {
    /// The color theme for the audio visualizer.
    pub enum AudioVisualizerConfigColor {
        /// `verdant`.
        Verdant => "verdant",
        /// `twilight`.
        Twilight => "twilight",
        /// `bloom`.
        Bloom => "bloom",
        /// `mystic`.
        Mystic => "mystic",
        /// `flare`.
        Flare => "flare",
        /// `glacier`.
        Glacier => "glacier",
    }
}

crate::open_enum! {
    /// Authentication method used when connecting to the external LLM endpoint.
    pub enum AuthenticationMethod {
        /// `token`.
        Token => "token",
        /// `certificate`.
        Certificate => "certificate",
    }
}

/// Create/update request body. Accepts: - ``rules`` — canonical ordered list of routing rules
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CanaryDeployRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules: Option<Vec<RuleInput>>,
}

/// Response shape. Always carries ``rules`` (canonical).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CanaryDeployResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assistant_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules: Option<Vec<RuleOutput>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// A single attribute/operator/values check. A clause matches when the routing context's value for ``attribute`` satisfies ``operator`` against any of ``values``.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Clause {
    /// Attribute name from the routing context
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attribute: Option<String>,
    /// Match operator
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operator: Option<Operator>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<String>>,
}

crate::open_enum! {
    /// Values of `ConversationChannelType` (open enum).
    pub enum ConversationChannelType {
        /// `phone_call`.
        PhoneCall => "phone_call",
        /// `sms_chat`.
        SmsChat => "sms_chat",
    }
}

/// Conversation flow as returned by the API.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConversationFlow {
    /// Directed transitions between nodes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edges: Option<Vec<FlowEdge>>,
    /// All nodes in the flow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nodes: Option<Vec<serde_json::Value>>,
    /// ID of the node where the conversation begins.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_node_id: Option<String>,
}

/// Conversation flow as supplied by API clients (create / update). A directed graph of `FlowNodeReq` connected by `FlowEdge`s. Validation enforces unique node/edge IDs, that `start_node_id` references a real node, and that every edge's endpoints reference real nodes.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConversationFlowReq {
    /// Directed transitions between nodes. May be empty for a single-node flow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edges: Option<Vec<FlowEdge>>,
    /// All nodes in the flow. Must contain `start_node_id`. Each node is a prompt node (`type: prompt`) or a tool node (`type: tool`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nodes: Option<Vec<serde_json::Value>>,
    /// ID of the node where the conversation begins.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_node_id: Option<String>,
}

/// Generated from the OpenAPI schema for `CreateAssistantRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateAssistantRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_flow: Option<ConversationFlowReq>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Map of dynamic variables and their default values
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_variables: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Timeout in milliseconds for the dynamic variables webhook. Must be between 1 and 10000 ms. If the webhook does not respond within this timeout, the call proceeds with default values. See the dynamic variables guide (`https://developers.telnyx.com/docs/inference/ai-assistants/dynamic-variables`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_variables_webhook_timeout_ms: Option<i64>,
    /// If `dynamic_variables_webhook_url` is set, Telnyx sends a POST request to this URL at the start of the conversation to resolve dynamic variables. **Gotcha:** the webhook response must wrap variables under a top-level `dynamic_variables` object, e.g. `{"dynamic_variables": {"customer_name": "Jane"}}`…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_variables_webhook_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled_features: Option<Vec<EnabledFeatures>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_llm: Option<ExternalLlmReq>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_config: Option<FallbackConfigReq>,
    /// Text that the assistant will use to start the conversation. This may be templated with dynamic variables (`https://developers.telnyx.com/docs/inference/ai-assistants/dynamic-variables`). Use an empty string to have the assistant wait for the user to speak first. Use the special value `<assistant-spe`…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub greeting: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insight_settings: Option<InsightSettings>,
    /// System instructions for the assistant. These may be templated with dynamic variables (`https://developers.telnyx.com/docs/inference/ai-assistants/dynamic-variables`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// Connected integrations attached to the assistant. The catalog of available integrations is at `/ai/integrations`; the user's connected integrations are at `/ai/integrations/connections`. Each item references a catalog integration by `integration_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integrations: Option<Vec<AssistantIntegration>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interruption_settings: Option<InferenceEmbeddingInterruptionSettings>,
    /// This is only needed when using third-party inference providers selected by `model`. The `identifier` for an integration secret /v2/integration_secrets (`https://developers.telnyx.com/api-reference/integration-secrets/create-a-secret`) that refers to your LLM provider's API key. For bring-your-own en…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm_api_key_ref: Option<String>,
    /// MCP servers attached to the assistant. Create MCP servers with `/ai/mcp_servers`, then reference them by `id` here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp_servers: Option<Vec<AssistantMcpServer>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_settings: Option<MessagingSettings>,
    /// ID of the model to use when `external_llm` is not set. You can use the Get models API (`https://developers.telnyx.com/api-reference/openai-chat/get-available-models-openai-compatible`) to see available models. If `external_llm` is provided, the assistant uses `external_llm` instead of this field. If…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observability_settings: Option<ObservabilityReq>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_conversation_settings: Option<PostConversationSettingsReq>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privacy_settings: Option<PrivacySettings>,
    /// Tags associated with the assistant. Tags can also be managed with the assistant tag endpoints.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telephony_settings: Option<TelephonySettings>,
    /// IDs of shared tools to attach to the assistant. New integrations should prefer `tool_ids` over inline `tools`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_ids: Option<Vec<String>>,
    /// Deprecated for new integrations. Inline tool definitions available to the assistant. Prefer `tool_ids` to attach shared tools created with the AI Tools endpoints.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<AssistantTools>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription: Option<TranscriptionSettings>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_settings: Option<VoiceSettings>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub widget_settings: Option<WidgetSettings>,
}

/// Request model for creating a new assistant test. This model defines all the required and optional parameters needed to create a comprehensive test for an AI assistant, including test configuration, evaluation criteria, and scheduling options.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateAssistantTestRequest {
    /// Optional detailed description of what this test evaluates and its purpose. Helps team members understand the test's objectives.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The target destination for the test conversation. Format depends on the channel: phone number for SMS/voice, webhook URL for web chat, etc.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    /// Detailed instructions that define the test scenario and what the assistant should accomplish. This guides the test execution and evaluation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// Maximum duration in seconds that the test conversation should run before timing out. If not specified, uses system default timeout.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_duration_seconds: Option<i64>,
    /// A descriptive name for the assistant test. This will be used to identify the test in the UI and reports.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Evaluation criteria used to assess the assistant's performance. Each rubric item contains a name and specific criteria for evaluation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rubric: Option<Vec<CreateAssistantTestRequestRubricItem>>,
    /// The communication channel through which the test will be conducted. Determines how the assistant will receive and respond to test messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telnyx_conversation_channel: Option<CreateAssistantTestRequestTelnyxConversationChannel>,
    /// Optional test suite name to group related tests together. Useful for organizing tests by feature, team, or release cycle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_suite: Option<String>,
}

/// Generated from the OpenAPI schema for `CreateAssistantTestRequestRubricItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateAssistantTestRequestRubricItem {
    /// Specific guidance on how to assess the assistant’s performance for this rubric item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub criteria: Option<String>,
    /// Label for the evaluation criterion, e.g., Empathy, Accuracy, Clarity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type CreateAssistantTestRequestTelnyxConversationChannel = serde_json::Value;

/// Generated from the OpenAPI schema for `CreateScheduledEventRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateScheduledEventRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_settings: Option<ScheduledCallSettings>,
    /// Metadata associated with the conversation. Telnyx provides several pieces of metadata, but customers can also add their own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// A map of dynamic variable names to values. These variables can be referenced in the assistant's instructions and messages using {{variable_name}} syntax.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_variables: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Configure number of retries on client errors: busy, no-answer, failed, canceled (caller hung up before the callee answered)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_retries_client_errors: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_interval_secs: Option<i64>,
    /// The datetime at which the event should be scheduled. Formatted as ISO 8601.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_at_fixed_datetime: Option<String>,
    /// The phone number, SIP URI, to schedule the call or text from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telnyx_agent_target: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telnyx_conversation_channel: Option<ConversationChannelType>,
    /// The phone number, SIP URI, to schedule the call or text to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telnyx_end_user_target: Option<String>,
    /// Required for sms scheduled events. The text to be sent to the end user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Request model for creating a shared (org-level) tool.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateSharedToolRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_side_tool: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub function: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handoff: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invite: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retrieval: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<i64>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<std::collections::HashMap<String, serde_json::Value>>,
}

crate::open_enum! {
    /// If `telephony` is enabled, the assistant will be able to make and receive calls. If `messaging` is enabled, the assistant will be able to send and receive messages.
    pub enum EnabledFeatures {
        /// `telephony`.
        Telephony => "telephony",
        /// `messaging`.
        Messaging => "messaging",
    }
}

/// Generated from the OpenAPI schema for `EnhanceInstructionsRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EnhanceInstructionsRequest {
    /// Optional guidance describing how the instructions should be enhanced. When provided, the LLM applies these requested changes in addition to fixing any identified issues.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enhancement_prompt: Option<String>,
    /// The instructions to enhance. When omitted, the assistant's existing instructions are used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
}

/// Generated from the OpenAPI schema for `ExternalLlm`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ExternalLlm {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authentication_method: Option<AuthenticationMethod>,
    /// Base URL for the external LLM endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    /// Integration secret identifier for the client certificate used with certificate authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate_ref: Option<String>,
    /// When `true`, Telnyx forwards the assistant's dynamic variables to the external LLM endpoint as a top-level `extra_metadata` object on the chat completion request body. Defaults to `false`. Example payload sent to the external endpoint: `{"extra_metadata": {"customer_name": "Jane", "account_id": "acc`…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forward_metadata: Option<bool>,
    /// Integration secret identifier for the external LLM API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm_api_key_ref: Option<String>,
    /// Model identifier to use with the external LLM endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// URL used to retrieve an access token when certificate authentication is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_retrieval_url: Option<String>,
}

/// Generated from the OpenAPI schema for `ExternalLlmReq`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ExternalLlmReq {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authentication_method: Option<AuthenticationMethod>,
    /// Base URL for the external LLM endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    /// Integration secret identifier for the client certificate used with certificate authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate_ref: Option<String>,
    /// When `true`, Telnyx forwards the assistant's dynamic variables to the external LLM endpoint as a top-level `extra_metadata` object on the chat completion request body. Defaults to `false`. Example payload sent to the external endpoint: `{"extra_metadata": {"customer_name": "Jane", "account_id": "acc`…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forward_metadata: Option<bool>,
    /// Integration secret identifier for the external LLM API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm_api_key_ref: Option<String>,
    /// Model identifier to use with the external LLM endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// URL used to retrieve an access token when certificate authentication is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_retrieval_url: Option<String>,
}

/// Generated from the OpenAPI schema for `FallbackConfig`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct FallbackConfig {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_llm: Option<ExternalLlm>,
    /// Integration secret identifier for the fallback model API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm_api_key_ref: Option<String>,
    /// Fallback Telnyx-hosted model to use when the primary LLM provider is unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// Generated from the OpenAPI schema for `FallbackConfigReq`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct FallbackConfigReq {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_llm: Option<ExternalLlmReq>,
    /// Integration secret identifier for the fallback model API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm_api_key_ref: Option<String>,
    /// Fallback Telnyx-hosted model to use when the primary LLM provider is unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// Directed transition from one node to a target, gated by a condition. The target is either another node in the same flow (`NodeTarget`) or a different assistant (`AssistantTarget`). Multiple edges may share a `start_node_id`; the runtime evaluates them in the order they're declared and takes the firs…
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct FlowEdge {
    /// Condition that gates the transition. Discriminated by `type`: `llm`, `expression`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub condition: Option<serde_json::Value>,
    /// Caller-supplied unique identifier for this edge within the flow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// ID of the node this edge transitions away from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_node_id: Option<String>,
    /// Destination of the transition. Discriminated by `type`: `node` (jump to another node in this flow) or `assistant` (hand off to a different assistant).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<serde_json::Value>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetAssistantPublicAssistantsAssistantIdGetParams {
    /// Whether to fetch dynamic variables from the configured webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fetch_dynamic_variables_from_webhook: Option<bool>,
    /// Start of the filter range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// End of the filter range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Filter results by call control id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_control_id: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetAssistantTestsPublicAssistantsTestsGetParams {
    /// Filter tests by test suite name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_suite: Option<String>,
    /// Filter tests by communication channel (e.g., 'web_chat', 'sms')
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telnyx_conversation_channel: Option<String>,
    /// Filter tests by destination (phone number, webhook URL, etc.)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<GetAssistantTestsPublicAssistantsTestsGetParamsPage>,
}

/// Generated from the OpenAPI schema for `GetAssistantTestsPublicAssistantsTestsGetParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetAssistantTestsPublicAssistantsTestsGetParamsPage {
    /// Page number to retrieve (1-based indexing)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// Number of tests to return per page (1-100)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetAssistantVersionPublicAssistantsAssistantIdVersionsVersionIdGetParams {
    /// Whether to include MCP servers in the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_mcp_servers: Option<bool>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetScheduledEventsParams {
    /// Start of the date range filter (inclusive, ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    /// End of the date range filter (inclusive, ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
    /// Filter results by conversation channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_channel: Option<ConversationChannelType>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<GetScheduledEventsParamsPage>,
}

/// Generated from the OpenAPI schema for `GetScheduledEventsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetScheduledEventsParamsPage {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetTestRunsForTestPublicAssistantsTestsTestIdRunsGetParams {
    /// Filter runs by execution status (pending, running, completed, failed, timeout)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<GetTestRunsForTestPublicAssistantsTestsTestIdRunsGetParamsPage>,
}

/// Generated from the OpenAPI schema for `GetTestRunsForTestPublicAssistantsTestsTestIdRunsGetParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetTestRunsForTestPublicAssistantsTestsTestIdRunsGetParamsPage {
    /// Page number to retrieve (1-based indexing)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// Number of test runs to return per page (1-100)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetTestSuiteRunsForTestPublicAssistantsTestsTestSuitesSuiteNameRunsGetParams {
    /// Filter runs by execution status (pending, running, completed, failed, timeout)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Filter runs by specific suite execution batch ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_suite_run_id: Option<String>,
    /// Consolidated page parameter (deepObject style). Originally: page\[size\], page\[number\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page:
        Option<GetTestSuiteRunsForTestPublicAssistantsTestsTestSuitesSuiteNameRunsGetParamsPage>,
}

/// Generated from the OpenAPI schema for `GetTestSuiteRunsForTestPublicAssistantsTestsTestSuitesSuiteNameRunsGetParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetTestSuiteRunsForTestPublicAssistantsTestsTestSuitesSuiteNameRunsGetParamsPage {
    /// Page number to retrieve (1-based indexing)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// Number of test runs to return per page (1-100)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Generated from the OpenAPI schema for `ImportAssistantsRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ImportAssistantsRequest {
    /// Integration secret pointer that refers to the API key for the external provider. This should be an identifier for an integration secret created via /v2/integration_secrets.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_ref: Option<String>,
    /// Optional list of assistant IDs to import from the external provider. If not provided, all assistants will be imported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub import_ids: Option<Vec<String>>,
    /// The external provider to import assistants from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<ImportAssistantsRequestProvider>,
}

crate::open_enum! {
    /// The external provider to import assistants from.
    pub enum ImportAssistantsRequestProvider {
        /// `elevenlabs`.
        Elevenlabs => "elevenlabs",
        /// `vapi`.
        Vapi => "vapi",
        /// `retell`.
        Retell => "retell",
    }
}

/// Generated from the OpenAPI schema for `ImportMetadata`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ImportMetadata {
    /// ID of the assistant in the provider's system.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub import_id: Option<String>,
    /// Provider the assistant was imported from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub import_provider: Option<ImportMetadataImportProvider>,
}

crate::open_enum! {
    /// Provider the assistant was imported from.
    pub enum ImportMetadataImportProvider {
        /// `elevenlabs`.
        Elevenlabs => "elevenlabs",
        /// `vapi`.
        Vapi => "vapi",
        /// `retell`.
        Retell => "retell",
    }
}

/// Generated from the OpenAPI schema for `InferenceEmbeddingAssistant`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InferenceEmbeddingAssistant {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_flow: Option<ConversationFlow>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Map of dynamic variables and their values
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_variables: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Timeout in milliseconds for the dynamic variables webhook. Must be between 1 and 10000 ms. If the webhook does not respond within this timeout, the call proceeds with default values. See the dynamic variables guide (`https://developers.telnyx.com/docs/inference/ai-assistants/dynamic-variables`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_variables_webhook_timeout_ms: Option<i64>,
    /// If `dynamic_variables_webhook_url` is set, Telnyx sends a POST request to this URL at the start of the conversation to resolve dynamic variables. **Gotcha:** the webhook response must wrap variables under a top-level `dynamic_variables` object, e.g. `{"dynamic_variables": {"customer_name": "Jane"}}`…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_variables_webhook_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled_features: Option<Vec<EnabledFeatures>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_llm: Option<ExternalLlm>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_config: Option<FallbackConfig>,
    /// Text that the assistant will use to start the conversation. This may be templated with dynamic variables (`https://developers.telnyx.com/docs/inference/ai-assistants/dynamic-variables`). Use an empty string to have the assistant wait for the user to speak first. Use the special value `<assistant-spe`…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub greeting: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub import_metadata: Option<ImportMetadata>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insight_settings: Option<InsightSettings>,
    /// System instructions for the assistant. These may be templated with dynamic variables (`https://developers.telnyx.com/docs/inference/ai-assistants/dynamic-variables`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// Connected integrations attached to the assistant. The catalog of available integrations is at `/ai/integrations`; the user's connected integrations are at `/ai/integrations/connections`. Each item references a catalog integration by `integration_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integrations: Option<Vec<AssistantIntegration>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interruption_settings: Option<InferenceEmbeddingInterruptionSettings>,
    /// This is only needed when using third-party inference providers selected by `model`. The `identifier` for an integration secret /v2/integration_secrets (`https://developers.telnyx.com/api-reference/integration-secrets/create-a-secret`) that refers to your LLM provider's API key. For bring-your-own en…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm_api_key_ref: Option<String>,
    /// MCP servers attached to the assistant. Create MCP servers with `/ai/mcp_servers`, then reference them by `id` here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp_servers: Option<Vec<AssistantMcpServer>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_settings: Option<MessagingSettings>,
    /// ID of the model to use when `external_llm` is not set. You can use the Get models API (`https://developers.telnyx.com/api-reference/openai-chat/get-available-models-openai-compatible`) to see available models. If `external_llm` is provided, the assistant uses `external_llm` instead of this field. If…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observability_settings: Option<Observability>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_conversation_settings: Option<PostConversationSettings>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privacy_settings: Option<PrivacySettings>,
    /// IDs of missions related to this assistant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub related_mission_ids: Option<Vec<String>>,
    /// Tags associated with the assistant. Tags can also be managed with the assistant tag endpoints.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telephony_settings: Option<TelephonySettings>,
    /// Deprecated for new integrations. Inline tool definitions available to the assistant. Prefer `tool_ids` to attach shared tools created with the AI Tools endpoints.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<AssistantTools>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription: Option<TranscriptionSettings>,
    /// Timestamp when this assistant version was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_created_at: Option<String>,
    /// Identifier for the assistant version returned by version-aware assistant endpoints.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_id: Option<String>,
    /// Human-readable name for the assistant version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_settings: Option<VoiceSettings>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub widget_settings: Option<WidgetSettings>,
}

/// Settings for interruptions and how the assistant decides the user has finished speaking. These timings are most relevant when using non turn-taking transcription models. For turn-taking models like `deepgram/flux`, end-of-turn behavior is controlled by the transcription end-of-turn settings under `t`…
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InferenceEmbeddingInterruptionSettings {
    /// When true, disables user interruptions while the assistant greeting is playing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_greeting_interruption: Option<bool>,
    /// Whether users can interrupt the assistant while it is speaking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_speaking_plan: Option<StartSpeakingPlan>,
}

/// Generated from the OpenAPI schema for `InsightSettings`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InsightSettings {
    /// Reference to an Insight Group. Insights in this group will be run automatically for all the assistant's conversations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insight_group_id: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListToolsParams {
    /// Filter results by filter type.
    #[serde(rename = "filter[type]", skip_serializing_if = "Option::is_none")]
    pub filter_type: Option<String>,
    /// Filter results by filter name.
    #[serde(rename = "filter[name]", skip_serializing_if = "Option::is_none")]
    pub filter_name: Option<String>,
    /// Number of items to return per page.
    /// Server default: 20, maximum: 100.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Page number to retrieve (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
}

/// Generated from the OpenAPI schema for `MessagingSettings`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MessagingSettings {
    /// If more than this many minutes have passed since the last message, the assistant will start a new conversation instead of continuing the existing one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_inactivity_minutes: Option<i64>,
    /// Default Messaging Profile used for messaging exchanges with your assistant. This will be created automatically on assistant creation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_messaging_profile_id: Option<String>,
    /// The URL where webhooks related to delivery statused for assistant messages will be sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_status_webhook_url: Option<String>,
}

/// Generated from the OpenAPI schema for `Observability`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Observability {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_label: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_sync: Option<PromptSyncStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_version: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_key_ref: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret_key_ref: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ObservabilityStatus>,
}

/// Generated from the OpenAPI schema for `ObservabilityReq`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ObservabilityReq {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_label: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_sync: Option<PromptSyncStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_version: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_key_ref: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret_key_ref: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ObservabilityStatus>,
}

crate::open_enum! {
    /// Values of `ObservabilityStatus` (open enum).
    pub enum ObservabilityStatus {
        /// `enabled`.
        Enabled => "enabled",
        /// `disabled`.
        Disabled => "disabled",
    }
}

crate::open_enum! {
    /// Values of `Operator` (open enum).
    pub enum Operator {
        /// `in`.
        In => "in",
        /// `not_in`.
        NotIn => "not_in",
        /// `starts_with`.
        StartsWith => "starts_with",
    }
}

/// Configuration for post-conversation processing. When enabled, the assistant receives one additional LLM turn after the conversation ends, allowing it to execute tool calls such as logging to a CRM or sending a summary. The assistant can execute multiple parallel or sequential tools during this phase…
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PostConversationSettings {
    /// Whether post-conversation processing is enabled. When true, the assistant will be invoked after the conversation ends to perform any final tool calls. Defaults to false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

/// Configuration for post-conversation processing. When enabled, the assistant receives one additional LLM turn after the conversation ends, allowing it to execute tool calls such as logging to a CRM or sending a summary. The assistant can execute multiple parallel or sequential tools during this phase…
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PostConversationSettingsReq {
    /// Whether post-conversation processing is enabled. When true, the assistant will be invoked after the conversation ends to perform any final tool calls. Defaults to false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

/// Generated from the OpenAPI schema for `PrivacySettings`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PrivacySettings {
    /// If true, conversation history and insights will be stored. If false, they will not be stored. This in‑tool toggle governs solely the retention of conversation history and insights via the AI assistant. It has no effect on any separate recording, transcription, or storage configuration that you have …
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_retention: Option<bool>,
}

crate::open_enum! {
    /// Whether to auto-publish the assistant's instructions as a Langfuse prompt. When ENABLED + prompt_name set, every assistant create/update pushes `instructions` to Langfuse via create_prompt and stores the returned version in prompt_version.
    pub enum PromptSyncStatus {
        /// `enabled`.
        Enabled => "enabled",
        /// `disabled`.
        Disabled => "disabled",
    }
}

/// One slot in a percentage rollout.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RolloutSlot {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<f64>,
}

/// A targeting rule: ``match`` clauses (AND) gate ``serve``. An empty ``match`` is a catch-all (always fires).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RuleInput {
    /// Undocumented by the spec.
    #[serde(rename = "match", skip_serializing_if = "Option::is_none")]
    pub match_: Option<Vec<Clause>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub serve: Option<Serve>,
}

/// A targeting rule: ``match`` clauses (AND) gate ``serve``. An empty ``match`` is a catch-all (always fires).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RuleOutput {
    /// Undocumented by the spec.
    #[serde(rename = "match", skip_serializing_if = "Option::is_none")]
    pub match_: Option<Vec<Clause>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub serve: Option<Serve>,
}

/// Per-call telephony overrides applied when a scheduled phone-call event dispatches. Phone-call events only. New per-call dispatch options should be added here rather than as top-level event fields.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ScheduledCallSettings {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip_region: Option<SipRegion>,
}

/// Free-form schema in the spec; kept as raw JSON.
pub type ScheduledEventResponse = serde_json::Value;

/// What a rule serves when matched. Exactly one of: - ``version_id`` — serve a specific version - ``rollout`` — weighted random across versions; weights must sum to less than 100, with the leftover routing to the main version
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Serve {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rollout: Option<Vec<RolloutSlot>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_id: Option<String>,
}

/// Generated from the OpenAPI schema for `SharedToolResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SharedToolResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_definition: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
}

crate::open_enum! {
    /// SIP region passed to Telnyx when initiating an outbound call. Values match the Telnyx TeXML `SipRegion` parameter exactly. Telnyx defaults to `US` when omitted.
    pub enum SipRegion {
        /// `US`.
        Us => "US",
        /// `Europe`.
        Europe => "Europe",
        /// `Canada`.
        Canada => "Canada",
        /// `Australia`.
        Australia => "Australia",
        /// `Middle East`.
        MiddleEast => "Middle East",
    }
}

/// Controls when the assistant starts speaking after the user stops. These thresholds primarily apply to non turn-taking transcription models. For turn-taking models like `deepgram/flux`, end-of-turn detection is driven by the transcription end-of-turn settings under `transcription.settings` instead.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct StartSpeakingPlan {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription_endpointing_plan: Option<TranscriptionEndpointingPlan>,
    /// Minimum seconds to wait before the assistant starts speaking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wait_seconds: Option<f64>,
}

/// Generated from the OpenAPI schema for `TagsResponse`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TagsResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

/// Generated from the OpenAPI schema for `TelephonySettings`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TelephonySettings {
    /// Default Texml App used for voice calls with your assistant. This will be created automatically on assistant creation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_texml_app_id: Option<String>,
    /// The noise suppression engine to use. Use 'disabled' to turn off noise suppression.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_suppression: Option<TelephonySettingsNoiseSuppression>,
    /// Configuration for noise suppression. Only applicable when noise_suppression is 'deepfilternet'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_suppression_config: Option<TelephonySettingsNoiseSuppressionConfig>,
    /// Configuration for call recording format and channel settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recording_settings: Option<TelephonySettingsRecordingSettings>,
    /// When enabled, allows users to interact with your AI assistant directly from your website without requiring authentication. This is required for FE widgets that work with assistants that have telephony enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_unauthenticated_web_calls: Option<bool>,
    /// Maximum duration in seconds for the AI assistant to participate on the call. When this limit is reached the assistant will be stopped. This limit does not apply to portions of a call without an active assistant (for instance, a call transferred to a human representative).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_limit_secs: Option<i64>,
    /// Duration in seconds of end user silence before the assistant checks in on the user. When this limit is reached the assistant will prompt the user to respond. This is distinct from user_idle_timeout_secs which stops the assistant entirely.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_idle_reply_secs: Option<i64>,
    /// Maximum duration in seconds of end user silence on the call. When this limit is reached the assistant will be stopped. This limit does not apply to portions of a call without an active assistant (for instance, a call transferred to a human representative).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_idle_timeout_secs: Option<i64>,
    /// Configuration for voicemail detection (AMD - Answering Machine Detection) on outgoing calls. These settings only apply if AMD is enabled on the Dial command. See TeXML Dial documentation (`https://developers.telnyx.com/api-reference/texml-rest-commands/initiate-an-outbound-call`) for enabling AMD. R…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voicemail_detection: Option<TelephonySettingsVoicemailDetection>,
}

crate::open_enum! {
    /// The noise suppression engine to use. Use 'disabled' to turn off noise suppression.
    pub enum TelephonySettingsNoiseSuppression {
        /// `krisp`.
        Krisp => "krisp",
        /// `deepfilternet`.
        Deepfilternet => "deepfilternet",
        /// `disabled`.
        Disabled => "disabled",
    }
}

/// Configuration for noise suppression. Only applicable when noise_suppression is 'deepfilternet'.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TelephonySettingsNoiseSuppressionConfig {
    /// Attenuation limit for noise suppression. Range: 0-100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attenuation_limit: Option<i64>,
    /// Mode for noise suppression configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<TelephonySettingsNoiseSuppressionConfigMode>,
}

crate::open_enum! {
    /// Mode for noise suppression configuration.
    pub enum TelephonySettingsNoiseSuppressionConfigMode {
        /// `advanced`.
        Advanced => "advanced",
    }
}

/// Configuration for call recording format and channel settings.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TelephonySettingsRecordingSettings {
    /// The number of channels for the recording. 'single' for mono, 'dual' for stereo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<TelephonySettingsRecordingSettingsChannels>,
    /// Whether call recording is enabled. When set to false, calls will not be recorded regardless of other recording configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// The format of the recording file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<TelephonySettingsRecordingSettingsFormat>,
    /// When enabled, the call recording will stop when the conversation ends (for example, when the assistant hangs up or the call is transferred). When disabled, recording continues until the call itself ends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_on_conversation_end: Option<bool>,
}

crate::open_enum! {
    /// The number of channels for the recording. 'single' for mono, 'dual' for stereo.
    pub enum TelephonySettingsRecordingSettingsChannels {
        /// `single`.
        Single => "single",
        /// `dual`.
        Dual => "dual",
    }
}

crate::open_enum! {
    /// The format of the recording file.
    pub enum TelephonySettingsRecordingSettingsFormat {
        /// `wav`.
        Wav => "wav",
        /// `mp3`.
        Mp3 => "mp3",
    }
}

/// Configuration for voicemail detection (AMD - Answering Machine Detection) on outgoing calls. These settings only apply if AMD is enabled on the Dial command. See TeXML Dial documentation (`https://developers.telnyx.com/api-reference/texml-rest-commands/initiate-an-outbound-call`) for enabling AMD. R…
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TelephonySettingsVoicemailDetection {
    /// Action to take when voicemail is detected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_voicemail_detected: Option<TelephonySettingsVoicemailDetectionOnVoicemailDetected>,
}

/// Action to take when voicemail is detected.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TelephonySettingsVoicemailDetectionOnVoicemailDetected {
    /// The action to take when voicemail is detected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<TelephonySettingsVoicemailDetectionOnVoicemailDetectedAction>,
    /// Configuration for the voicemail message to leave. Only applicable when action is 'leave_message_and_stop_assistant'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voicemail_message:
        Option<TelephonySettingsVoicemailDetectionOnVoicemailDetectedVoicemailMessage>,
}

crate::open_enum! {
    /// The action to take when voicemail is detected.
    pub enum TelephonySettingsVoicemailDetectionOnVoicemailDetectedAction {
        /// `stop_assistant`.
        StopAssistant => "stop_assistant",
        /// `leave_message_and_stop_assistant`.
        LeaveMessageAndStopAssistant => "leave_message_and_stop_assistant",
        /// `continue_assistant`.
        ContinueAssistant => "continue_assistant",
    }
}

/// Configuration for the voicemail message to leave. Only applicable when action is 'leave_message_and_stop_assistant'.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TelephonySettingsVoicemailDetectionOnVoicemailDetectedVoicemailMessage {
    /// The specific message to leave as voicemail. Only applicable when type is 'message'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// The prompt to use for generating the voicemail message. Only applicable when type is 'prompt'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// The type of voicemail message. Use 'prompt' to have the assistant generate a message based on a prompt, or 'message' to leave a specific message.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<TelephonySettingsVoicemailDetectionOnVoicemailDetectedVoicemailMessageType>,
}

crate::open_enum! {
    /// The type of voicemail message. Use 'prompt' to have the assistant generate a message based on a prompt, or 'message' to leave a specific message.
    pub enum TelephonySettingsVoicemailDetectionOnVoicemailDetectedVoicemailMessageType {
        /// `prompt`.
        Prompt => "prompt",
        /// `message`.
        Message => "message",
    }
}

crate::open_enum! {
    /// Values of `TelnyxConversationChannel` (open enum).
    pub enum TelnyxConversationChannel {
        /// `phone_call`.
        PhoneCall => "phone_call",
        /// `web_call`.
        WebCall => "web_call",
        /// `sms_chat`.
        SmsChat => "sms_chat",
        /// `web_chat`.
        WebChat => "web_chat",
    }
}

/// Generated from the OpenAPI schema for `TestRunDetailResult`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TestRunDetailResult {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<TestStatus>,
}

/// Response model containing test run execution details and results. Provides comprehensive information about a test execution including status, timing, logs, and detailed evaluation results.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TestRunResponse {
    /// Timestamp when the test run finished execution.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
    /// Identifier of the conversation created during test execution.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<String>,
    /// Identifier for conversation analysis and insights data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_insights_id: Option<String>,
    /// Timestamp when the test run was created and queued.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Detailed evaluation results for each rubric criteria. Name is name of the criteria from the rubric and status is the result of the evaluation. This list will have a result for every criteria in the rubric section.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail_status: Option<Vec<TestRunDetailResult>>,
    /// Detailed execution logs and debug information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logs: Option<String>,
    /// Unique identifier for this specific test run execution.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<TestStatus>,
    /// Identifier of the assistant test that was executed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_id: Option<String>,
    /// Identifier linking this run to a test suite execution batch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_suite_run_id: Option<String>,
    /// How this test run was initiated (manual, scheduled, or API).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub triggered_by: Option<String>,
    /// Timestamp of the last update to this test run.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Represents the lifecycle of a test: - 'pending': Test is waiting to be executed. - 'starting': Test execution is initializing. - 'running': Test is currently executing. - 'passed': Test completed successfully. - 'failed': Test executed but did not pass. - 'error': An error occurred during test execu…
    pub enum TestStatus {
        /// `pending`.
        Pending => "pending",
        /// `starting`.
        Starting => "starting",
        /// `running`.
        Running => "running",
        /// `passed`.
        Passed => "passed",
        /// `failed`.
        Failed => "failed",
        /// `error`.
        Error => "error",
    }
}

/// Request model for testing a webhook tool
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TestWebhookToolRequest {
    /// Key-value arguments to use for the webhook test
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Key-value dynamic variables to use for the webhook test
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_variables: Option<std::collections::HashMap<String, serde_json::Value>>,
}

/// Response model for webhook tool test results
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TestWebhookToolResponse {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_code: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success: Option<bool>,
}

/// Endpointing thresholds used to decide when the user has finished speaking. Applies to non turn-taking transcription models. For `deepgram/flux`, use `transcription.settings.eot_threshold` / `eot_timeout_ms` / `eager_eot_threshold`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TranscriptionEndpointingPlan {
    /// Seconds to wait after the transcript ends without punctuation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_no_punctuation_seconds: Option<f64>,
    /// Seconds to wait after the transcript ends with a number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_number_seconds: Option<f64>,
    /// Seconds to wait after the transcript ends with punctuation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_punctuation_seconds: Option<f64>,
}

/// Generated from the OpenAPI schema for `TranscriptionSettings`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TranscriptionSettings {
    /// Integration secret identifier for the transcription provider API key. Currently used for Azure transcription regions that require a customer-provided API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_ref: Option<String>,
    /// The language of the audio to be transcribed. If not set, or if set to `auto`, supported models will automatically detect the language. For `deepgram/flux`, supported values are: `auto` (Telnyx language detection controls the language hint), `multi` (no language hint), and language-specific hints `en`…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// The speech to text model to be used by the voice assistant. All Deepgram models are run on-premise. - `deepgram/flux` is optimized for turn-taking with multilingual language hints. - `deepgram/nova-3` is multilingual with automatic language detection. - `deepgram/nova-2` is Deepgram's previous-gener…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<TranscriptionSettingsModel>,
    /// Region on third party cloud providers (currently Azure) if using one of their models. Some regions require `api_key_ref`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<TranscriptionSettingsConfig>,
}

/// Generated from the OpenAPI schema for `TranscriptionSettingsConfig`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TranscriptionSettingsConfig {
    /// Available only for deepgram/flux. Confidence threshold for eager end of turn detection. Must be lower than or equal to eot_threshold. Setting this equal to eot_threshold effectively disables eager end of turn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eager_eot_threshold: Option<f64>,
    /// Available only for soniox/stt-rt-v4. When true, Soniox emits end-of-utterance events at the cadence configured by `max_endpoint_delay_ms`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_endpoint_detection: Option<bool>,
    /// Available only for assemblyai/universal-streaming. Confidence level required to trigger an end of turn. Higher values require more certainty before ending a turn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_of_turn_confidence_threshold: Option<f64>,
    /// Available only for deepgram/flux. Confidence required to trigger an end of turn. Higher values = more reliable turn detection but slightly increased latency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eot_threshold: Option<f64>,
    /// Available only for deepgram/flux. Maximum milliseconds of silence before forcing an end of turn, regardless of confidence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eot_timeout_ms: Option<i64>,
    /// Available only for soniox/stt-rt-v4. When true, Soniox streams interim (non-final) results in addition to finalized transcripts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interim_results: Option<bool>,
    /// Available only for deepgram/nova-3 and deepgram/flux. A comma-separated list of key terms to boost for recognition during transcription. Helps improve accuracy for domain-specific terminology, proper nouns, or uncommon words. This field may be templated with dynamic variables (`https://developers.te`…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyterm: Option<String>,
    /// Available only for soniox/stt-rt-v4. Maximum silence (in milliseconds) before Soniox emits an end-of-utterance event. Only honored when `enable_endpoint_detection` is true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_endpoint_delay_ms: Option<i64>,
    /// Available only for assemblyai/universal-streaming. Maximum duration of silence in milliseconds before forcing an end of turn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_turn_silence: Option<i64>,
    /// Available only for assemblyai/universal-streaming. Minimum duration of silence in milliseconds before a turn can end. Must be less than or equal to max_turn_silence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_turn_silence: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub numerals: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smart_format: Option<bool>,
}

crate::open_enum! {
    /// The speech to text model to be used by the voice assistant. All Deepgram models are run on-premise. - `deepgram/flux` is optimized for turn-taking with multilingual language hints. - `deepgram/nova-3` is multilingual with automatic language detection. - `deepgram/nova-2` is Deepgram's previous-gener…
    pub enum TranscriptionSettingsModel {
        /// `deepgram/flux`.
        DeepgramFlux => "deepgram/flux",
        /// `deepgram/nova-3`.
        DeepgramNova3 => "deepgram/nova-3",
        /// `deepgram/nova-2`.
        DeepgramNova2 => "deepgram/nova-2",
        /// `azure/fast`.
        AzureFast => "azure/fast",
        /// `assemblyai/universal-streaming`.
        AssemblyaiUniversalStreaming => "assemblyai/universal-streaming",
        /// `xai/grok-stt`.
        XaiGrokStt => "xai/grok-stt",
        /// `soniox/stt-rt-v4`.
        SonioxSttRtV4 => "soniox/stt-rt-v4",
        /// `parakeet/tdt-0.6b-v3`.
        ParakeetTdt06bV3 => "parakeet/tdt-0.6b-v3",
        /// `distil-whisper/distil-large-v2`.
        DistilWhisperDistilLargeV2 => "distil-whisper/distil-large-v2",
        /// `openai/whisper-large-v3-turbo`.
        OpenaiWhisperLargeV3Turbo => "openai/whisper-large-v3-turbo",
    }
}

/// Request model for triggering a single test run. Optional request body for the trigger test run endpoint.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TriggerTestRunRequest {
    /// Optional assistant version ID to use for this test run. If provided, the version must exist or a 400 error will be returned. If not provided, test will run on main version
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination_version_id: Option<String>,
}

/// Request model for triggering test suite runs. Optional request body for the trigger test suite runs endpoint.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TriggerTestSuiteRunsRequest {
    /// Optional assistant version ID to use for all test runs in this suite. If provided, the version must exist or a 400 error will be returned. If not provided, test will run on main version
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination_version_id: Option<String>,
}

/// Generated from the OpenAPI schema for `UpdateAssistantRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateAssistantRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_flow: Option<ConversationFlowReq>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Map of dynamic variables and their default values
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_variables: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Timeout in milliseconds for the dynamic variables webhook. Must be between 1 and 10000 ms. If the webhook does not respond within this timeout, the call proceeds with default values. See the dynamic variables guide (`https://developers.telnyx.com/docs/inference/ai-assistants/dynamic-variables`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_variables_webhook_timeout_ms: Option<i64>,
    /// If `dynamic_variables_webhook_url` is set, Telnyx sends a POST request to this URL at the start of the conversation to resolve dynamic variables. **Gotcha:** the webhook response must wrap variables under a top-level `dynamic_variables` object, e.g. `{"dynamic_variables": {"customer_name": "Jane"}}`…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_variables_webhook_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled_features: Option<Vec<EnabledFeatures>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_llm: Option<ExternalLlmReq>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_config: Option<FallbackConfigReq>,
    /// Text that the assistant will use to start the conversation. This may be templated with dynamic variables (`https://developers.telnyx.com/docs/inference/ai-assistants/dynamic-variables`). Use an empty string to have the assistant wait for the user to speak first. Use the special value `<assistant-spe`…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub greeting: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insight_settings: Option<InsightSettings>,
    /// System instructions for the assistant. These may be templated with dynamic variables (`https://developers.telnyx.com/docs/inference/ai-assistants/dynamic-variables`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// Connected integrations attached to the assistant. The catalog of available integrations is at `/ai/integrations`; the user's connected integrations are at `/ai/integrations/connections`. Each item references a catalog integration by `integration_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integrations: Option<Vec<AssistantIntegration>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interruption_settings: Option<InferenceEmbeddingInterruptionSettings>,
    /// This is only needed when using third-party inference providers selected by `model`. The `identifier` for an integration secret /v2/integration_secrets (`https://developers.telnyx.com/api-reference/integration-secrets/create-a-secret`) that refers to your LLM provider's API key. For bring-your-own en…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm_api_key_ref: Option<String>,
    /// MCP servers attached to the assistant. Create MCP servers with `/ai/mcp_servers`, then reference them by `id` here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp_servers: Option<Vec<AssistantMcpServer>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_settings: Option<MessagingSettings>,
    /// ID of the model to use when `external_llm` is not set. You can use the Get models API (`https://developers.telnyx.com/api-reference/openai-chat/get-available-models-openai-compatible`) to see available models. If `external_llm` is provided, the assistant uses `external_llm` instead of this field. If…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observability_settings: Option<ObservabilityReq>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_conversation_settings: Option<PostConversationSettingsReq>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privacy_settings: Option<PrivacySettings>,
    /// Tags associated with the assistant. Tags can also be managed with the assistant tag endpoints.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telephony_settings: Option<TelephonySettings>,
    /// IDs of shared tools to attach to the assistant. New integrations should prefer `tool_ids` over inline `tools`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_ids: Option<Vec<String>>,
    /// Deprecated for new integrations. Inline tool definitions available to the assistant. Prefer `tool_ids` to attach shared tools created with the AI Tools endpoints.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<AssistantTools>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription: Option<TranscriptionSettings>,
    /// Human-readable name for the assistant version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_settings: Option<VoiceSettings>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub widget_settings: Option<WidgetSettings>,
}

/// Generated from the OpenAPI schema for `UpdateAssistantRequestWithPromotion`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateAssistantRequestWithPromotion {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_flow: Option<ConversationFlowReq>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Map of dynamic variables and their default values
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_variables: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Timeout in milliseconds for the dynamic variables webhook. Must be between 1 and 10000 ms. If the webhook does not respond within this timeout, the call proceeds with default values. See the dynamic variables guide (`https://developers.telnyx.com/docs/inference/ai-assistants/dynamic-variables`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_variables_webhook_timeout_ms: Option<i64>,
    /// If `dynamic_variables_webhook_url` is set, Telnyx sends a POST request to this URL at the start of the conversation to resolve dynamic variables. **Gotcha:** the webhook response must wrap variables under a top-level `dynamic_variables` object, e.g. `{"dynamic_variables": {"customer_name": "Jane"}}`…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_variables_webhook_url: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled_features: Option<Vec<EnabledFeatures>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_llm: Option<ExternalLlmReq>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_config: Option<FallbackConfigReq>,
    /// Text that the assistant will use to start the conversation. This may be templated with dynamic variables (`https://developers.telnyx.com/docs/inference/ai-assistants/dynamic-variables`). Use an empty string to have the assistant wait for the user to speak first. Use the special value `<assistant-spe`…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub greeting: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insight_settings: Option<InsightSettings>,
    /// System instructions for the assistant. These may be templated with dynamic variables (`https://developers.telnyx.com/docs/inference/ai-assistants/dynamic-variables`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// Connected integrations attached to the assistant. The catalog of available integrations is at `/ai/integrations`; the user's connected integrations are at `/ai/integrations/connections`. Each item references a catalog integration by `integration_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integrations: Option<Vec<AssistantIntegration>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interruption_settings: Option<InferenceEmbeddingInterruptionSettings>,
    /// This is only needed when using third-party inference providers selected by `model`. The `identifier` for an integration secret /v2/integration_secrets (`https://developers.telnyx.com/api-reference/integration-secrets/create-a-secret`) that refers to your LLM provider's API key. For bring-your-own en…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm_api_key_ref: Option<String>,
    /// MCP servers attached to the assistant. Create MCP servers with `/ai/mcp_servers`, then reference them by `id` here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp_servers: Option<Vec<AssistantMcpServer>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_settings: Option<MessagingSettings>,
    /// ID of the model to use when `external_llm` is not set. You can use the Get models API (`https://developers.telnyx.com/api-reference/openai-chat/get-available-models-openai-compatible`) to see available models. If `external_llm` is provided, the assistant uses `external_llm` instead of this field. If…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observability_settings: Option<ObservabilityReq>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_conversation_settings: Option<PostConversationSettingsReq>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privacy_settings: Option<PrivacySettings>,
    /// Indicates whether the assistant should be promoted to the main version. Defaults to true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub promote_to_main: Option<bool>,
    /// Tags associated with the assistant. Tags can also be managed with the assistant tag endpoints.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telephony_settings: Option<TelephonySettings>,
    /// IDs of shared tools to attach to the assistant. New integrations should prefer `tool_ids` over inline `tools`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_ids: Option<Vec<String>>,
    /// Deprecated for new integrations. Inline tool definitions available to the assistant. Prefer `tool_ids` to attach shared tools created with the AI Tools endpoints.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<AssistantTools>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription: Option<TranscriptionSettings>,
    /// Human-readable name for the assistant version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_settings: Option<VoiceSettings>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub widget_settings: Option<WidgetSettings>,
}

/// Request model for updating an existing assistant test. All fields are optional, allowing partial updates of test configuration. Only provided fields will be updated, others remain unchanged.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateAssistantTestRequest {
    /// Updated description of the test's purpose and evaluation criteria.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Updated target destination for test conversations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    /// Updated test scenario instructions and objectives.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// Updated maximum test duration in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_duration_seconds: Option<i64>,
    /// Updated name for the assistant test. Must be unique and descriptive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Updated evaluation criteria for assessing assistant performance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rubric: Option<Vec<UpdateAssistantTestRequestRubricItem>>,
    /// Updated communication channel for the test execution.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telnyx_conversation_channel: Option<TelnyxConversationChannel>,
    /// Updated test suite assignment for better organization.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_suite: Option<String>,
}

/// Generated from the OpenAPI schema for `UpdateAssistantTestRequestRubricItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateAssistantTestRequestRubricItem {
    /// Specific guidance on how to assess the assistant’s performance for this rubric item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub criteria: Option<String>,
    /// Label for the evaluation criterion, e.g., Empathy, Accuracy, Clarity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Request model for updating a shared tool.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateSharedToolRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_side_tool: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub function: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handoff: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invite: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retrieval: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<i64>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<std::collections::HashMap<String, serde_json::Value>>,
}

/// Generated from the OpenAPI schema for `VoiceSettings`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VoiceSettings {
    /// The `identifier` for an integration secret /v2/integration_secrets (`https://developers.telnyx.com/api-reference/integration-secrets/create-a-secret`) that refers to your ElevenLabs API key. Warning: Free plans are unlikely to work with this integration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_ref: Option<String>,
    /// Optional background audio to play on the call. Use a predefined media bed, or supply a looped MP3 URL. If a media URL is chosen in the portal, customers can preview it before saving.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_audio: Option<serde_json::Value>,
    /// Enables emotionally expressive speech using SSML emotion tags. When enabled, the assistant uses audio tags like angry, excited, content, and sad to add emotional nuance. Only supported for Telnyx Ultra voices.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expressive_mode: Option<bool>,
    /// Enhances recognition for specific languages and dialects during MiniMax TTS synthesis. Default is null (no boost). Set to 'auto' for automatic language detection. Only applicable when using MiniMax voices.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_boost: Option<VoiceSettingsLanguageBoost>,
    /// Determines how closely the AI should adhere to the original voice when attempting to replicate it. Only applicable when using ElevenLabs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub similarity_boost: Option<f64>,
    /// Adjusts speech velocity. 1.0 is default speed; values less than 1.0 slow speech; values greater than 1.0 accelerate it. Only applicable when using ElevenLabs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
    /// Determines the style exaggeration of the voice. Amplifies speaker style but consumes additional resources when set above 0. Only applicable when using ElevenLabs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<f64>,
    /// Determines how stable the voice is and the randomness between each generation. Lower values create a broader emotional range; higher values produce more consistent, monotonous output. Only applicable when using ElevenLabs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    /// Amplifies similarity to the original speaker voice. Increases computational load and latency slightly. Only applicable when using ElevenLabs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_speaker_boost: Option<bool>,
    /// The voice to be used by the voice assistant. Check the full list of available voices (`https://developers.telnyx.com/docs/tts-stt/tts-available-voices`) via our voices API. To use ElevenLabs, you must reference your ElevenLabs API key as an integration secret under the `api_key_ref` field. See integ…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    /// The speed of the voice in the range \[0.25, 2.0\]. 1.0 is deafult speed. Larger numbers make the voice faster, smaller numbers make it slower. This is only applicable for Telnyx Natural voices.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_speed: Option<f64>,
}

crate::open_enum! {
    /// Enhances recognition for specific languages and dialects during MiniMax TTS synthesis. Default is null (no boost). Set to 'auto' for automatic language detection. Only applicable when using MiniMax voices.
    pub enum VoiceSettingsLanguageBoost {
        /// `auto`.
        Auto => "auto",
        /// `Chinese`.
        Chinese => "Chinese",
        /// `Chinese,Yue`.
        ChineseYue => "Chinese,Yue",
        /// `English`.
        English => "English",
        /// `Arabic`.
        Arabic => "Arabic",
        /// `Russian`.
        Russian => "Russian",
        /// `Spanish`.
        Spanish => "Spanish",
        /// `French`.
        French => "French",
        /// `Portuguese`.
        Portuguese => "Portuguese",
        /// `German`.
        German => "German",
        /// `Turkish`.
        Turkish => "Turkish",
        /// `Dutch`.
        Dutch => "Dutch",
        /// `Ukrainian`.
        Ukrainian => "Ukrainian",
        /// `Vietnamese`.
        Vietnamese => "Vietnamese",
        /// `Indonesian`.
        Indonesian => "Indonesian",
        /// `Japanese`.
        Japanese => "Japanese",
        /// `Italian`.
        Italian => "Italian",
        /// `Korean`.
        Korean => "Korean",
        /// `Thai`.
        Thai => "Thai",
        /// `Polish`.
        Polish => "Polish",
        /// `Romanian`.
        Romanian => "Romanian",
        /// `Greek`.
        Greek => "Greek",
        /// `Czech`.
        Czech => "Czech",
        /// `Finnish`.
        Finnish => "Finnish",
        /// `Hindi`.
        Hindi => "Hindi",
        /// `Bulgarian`.
        Bulgarian => "Bulgarian",
        /// `Danish`.
        Danish => "Danish",
        /// `Hebrew`.
        Hebrew => "Hebrew",
        /// `Malay`.
        Malay => "Malay",
        /// `Persian`.
        Persian => "Persian",
        /// `Slovak`.
        Slovak => "Slovak",
        /// `Swedish`.
        Swedish => "Swedish",
        /// `Croatian`.
        Croatian => "Croatian",
        /// `Filipino`.
        Filipino => "Filipino",
        /// `Hungarian`.
        Hungarian => "Hungarian",
        /// `Norwegian`.
        Norwegian => "Norwegian",
        /// `Slovenian`.
        Slovenian => "Slovenian",
        /// `Catalan`.
        Catalan => "Catalan",
        /// `Nynorsk`.
        Nynorsk => "Nynorsk",
        /// `Tamil`.
        Tamil => "Tamil",
        /// `Afrikaans`.
        Afrikaans => "Afrikaans",
    }
}

/// Configuration settings for the assistant's web widget.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WidgetSettings {
    /// Text displayed while the agent is processing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_thinking_text: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_visualizer_config: Option<AudioVisualizerConfig>,
    /// The default state of the widget.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_state: Option<WidgetSettingsDefaultState>,
    /// URL for users to give feedback.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub give_feedback_url: Option<String>,
    /// URL to a custom logo icon for the widget.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_icon_url: Option<String>,
    /// The positioning style for the widget.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<WidgetSettingsPosition>,
    /// URL for users to report issues.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_issue_url: Option<String>,
    /// Text prompting users to speak to interrupt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speak_to_interrupt_text: Option<String>,
    /// Custom text displayed on the start call button.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_call_text: Option<String>,
    /// The visual theme for the widget.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<WidgetSettingsTheme>,
    /// URL to view conversation history.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_history_url: Option<String>,
}

crate::open_enum! {
    /// The default state of the widget.
    pub enum WidgetSettingsDefaultState {
        /// `expanded`.
        Expanded => "expanded",
        /// `collapsed`.
        Collapsed => "collapsed",
    }
}

crate::open_enum! {
    /// The positioning style for the widget.
    pub enum WidgetSettingsPosition {
        /// `fixed`.
        Fixed => "fixed",
        /// `static`.
        Static => "static",
    }
}

crate::open_enum! {
    /// The visual theme for the widget.
    pub enum WidgetSettingsTheme {
        /// `light`.
        Light => "light",
        /// `dark`.
        Dark => "dark",
    }
}
