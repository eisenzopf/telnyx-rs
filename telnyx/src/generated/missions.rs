//! `Missions` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Missions` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct MissionsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> MissionsApi<'a> {
    /// List missions
    ///
    /// `GET /ai/missions`
    pub fn get_public_missions_missions(
        &self,
        params: GetPublicMissionsMissionsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<MissionData>> {
        self.client
            .op_body(http::Method::GET, "/ai/missions")
            .query(&params)
    }

    /// Create mission
    ///
    /// `POST /ai/missions`
    pub fn post_public_missions_missions(
        &self,
        body: CreateMissionRequest,
    ) -> crate::ApiRequest<'a, MissionData> {
        self.client
            .op_data(http::Method::POST, "/ai/missions")
            .json(&body)
    }

    /// List recent events
    ///
    /// `GET /ai/missions/events`
    pub fn get_public_missions_missions_events(
        &self,
        params: GetPublicMissionsMissionsEventsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<EventData>> {
        self.client
            .op_body(http::Method::GET, "/ai/missions/events")
            .query(&params)
    }

    /// List recent runs
    ///
    /// `GET /ai/missions/runs`
    pub fn get_public_missions_missions_runs(
        &self,
        params: GetPublicMissionsMissionsRunsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<MissionRunData>> {
        self.client
            .op_body(http::Method::GET, "/ai/missions/runs")
            .query(&params)
    }

    /// Get mission
    ///
    /// `GET /ai/missions/{mission_id}`
    pub fn get_public_missions_missions_mission_id(
        &self,
        mission_id: &str,
    ) -> crate::ApiRequest<'a, MissionData> {
        self.client.op_data(
            http::Method::GET,
            format!("/ai/missions/{}", crate::transport::pct(mission_id)),
        )
    }

    /// Update mission
    ///
    /// `PUT /ai/missions/{mission_id}`
    pub fn put_public_missions_missions_mission_id(
        &self,
        mission_id: &str,
        body: UpdateMissionRequest,
    ) -> crate::ApiRequest<'a, MissionData> {
        self.client
            .op_data(
                http::Method::PUT,
                format!("/ai/missions/{}", crate::transport::pct(mission_id)),
            )
            .json(&body)
    }

    /// Delete mission
    ///
    /// `DELETE /ai/missions/{mission_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_public_missions_missions_mission_id(
        &self,
        mission_id: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!("/ai/missions/{}", crate::transport::pct(mission_id)),
        )
    }

    /// Clone mission
    ///
    /// `POST /ai/missions/{mission_id}/clone`
    pub fn post_public_missions_missions_mission_id_clone(
        &self,
        mission_id: &str,
    ) -> crate::ApiRequest<'a, serde_json::Value> {
        self.client.op_body(
            http::Method::POST,
            format!("/ai/missions/{}/clone", crate::transport::pct(mission_id)),
        )
    }

    /// List knowledge bases
    ///
    /// `GET /ai/missions/{mission_id}/knowledge-bases`
    pub fn get_public_missions_missions_mission_id_knowledge_bases(
        &self,
        mission_id: &str,
    ) -> crate::ApiRequest<'a, serde_json::Value> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/ai/missions/{}/knowledge-bases",
                crate::transport::pct(mission_id)
            ),
        )
    }

    /// Create knowledge base
    ///
    /// `POST /ai/missions/{mission_id}/knowledge-bases`
    pub fn post_public_missions_missions_mission_id_knowledge_bases(
        &self,
        mission_id: &str,
    ) -> crate::ApiRequest<'a, serde_json::Value> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/ai/missions/{}/knowledge-bases",
                crate::transport::pct(mission_id)
            ),
        )
    }

    /// Get knowledge base
    ///
    /// `GET /ai/missions/{mission_id}/knowledge-bases/{knowledge_base_id}`
    pub fn get_public_missions_missions_mission_id_knowledge_bases_knowledge_base_id(
        &self,
        mission_id: &str,
        knowledge_base_id: &str,
    ) -> crate::ApiRequest<'a, serde_json::Value> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/ai/missions/{}/knowledge-bases/{}",
                crate::transport::pct(mission_id),
                crate::transport::pct(knowledge_base_id)
            ),
        )
    }

    /// Update knowledge base
    ///
    /// `PUT /ai/missions/{mission_id}/knowledge-bases/{knowledge_base_id}`
    pub fn put_public_missions_missions_mission_id_knowledge_bases_knowledge_base_id(
        &self,
        mission_id: &str,
        knowledge_base_id: &str,
    ) -> crate::ApiRequest<'a, serde_json::Value> {
        self.client.op_body(
            http::Method::PUT,
            format!(
                "/ai/missions/{}/knowledge-bases/{}",
                crate::transport::pct(mission_id),
                crate::transport::pct(knowledge_base_id)
            ),
        )
    }

    /// Delete knowledge base
    ///
    /// `DELETE /ai/missions/{mission_id}/knowledge-bases/{knowledge_base_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_public_missions_missions_mission_id_knowledge_bases_knowledge_base_id(
        &self,
        mission_id: &str,
        knowledge_base_id: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/ai/missions/{}/knowledge-bases/{}",
                crate::transport::pct(mission_id),
                crate::transport::pct(knowledge_base_id)
            ),
        )
    }

    /// List MCP servers
    ///
    /// `GET /ai/missions/{mission_id}/mcp-servers`
    pub fn get_public_missions_missions_mission_id_mcp_servers(
        &self,
        mission_id: &str,
    ) -> crate::ApiRequest<'a, serde_json::Value> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/ai/missions/{}/mcp-servers",
                crate::transport::pct(mission_id)
            ),
        )
    }

    /// Create MCP server
    ///
    /// `POST /ai/missions/{mission_id}/mcp-servers`
    pub fn post_public_missions_missions_mission_id_mcp_servers(
        &self,
        mission_id: &str,
    ) -> crate::ApiRequest<'a, serde_json::Value> {
        self.client.op_body(
            http::Method::POST,
            format!(
                "/ai/missions/{}/mcp-servers",
                crate::transport::pct(mission_id)
            ),
        )
    }

    /// Get MCP server
    ///
    /// `GET /ai/missions/{mission_id}/mcp-servers/{mcp_server_id}`
    pub fn get_public_missions_missions_mission_id_mcp_servers_mcp_server_id(
        &self,
        mission_id: &str,
        mcp_server_id: &str,
    ) -> crate::ApiRequest<'a, serde_json::Value> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/ai/missions/{}/mcp-servers/{}",
                crate::transport::pct(mission_id),
                crate::transport::pct(mcp_server_id)
            ),
        )
    }

    /// Update MCP server
    ///
    /// `PUT /ai/missions/{mission_id}/mcp-servers/{mcp_server_id}`
    pub fn put_public_missions_missions_mission_id_mcp_servers_mcp_server_id(
        &self,
        mission_id: &str,
        mcp_server_id: &str,
    ) -> crate::ApiRequest<'a, serde_json::Value> {
        self.client.op_body(
            http::Method::PUT,
            format!(
                "/ai/missions/{}/mcp-servers/{}",
                crate::transport::pct(mission_id),
                crate::transport::pct(mcp_server_id)
            ),
        )
    }

    /// Delete MCP server
    ///
    /// `DELETE /ai/missions/{mission_id}/mcp-servers/{mcp_server_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_public_missions_missions_mission_id_mcp_servers_mcp_server_id(
        &self,
        mission_id: &str,
        mcp_server_id: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/ai/missions/{}/mcp-servers/{}",
                crate::transport::pct(mission_id),
                crate::transport::pct(mcp_server_id)
            ),
        )
    }

    /// List runs for mission
    ///
    /// `GET /ai/missions/{mission_id}/runs`
    pub fn get_public_missions_missions_mission_id_runs(
        &self,
        mission_id: &str,
        params: GetPublicMissionsMissionsMissionIdRunsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<MissionRunData>> {
        self.client
            .op_body(
                http::Method::GET,
                format!("/ai/missions/{}/runs", crate::transport::pct(mission_id)),
            )
            .query(&params)
    }

    /// Start a run
    ///
    /// `POST /ai/missions/{mission_id}/runs`
    pub fn post_public_missions_missions_mission_id_runs(
        &self,
        mission_id: &str,
        body: CreateMissionRunRequest,
    ) -> crate::ApiRequest<'a, MissionRunData> {
        self.client
            .op_data(
                http::Method::POST,
                format!("/ai/missions/{}/runs", crate::transport::pct(mission_id)),
            )
            .json(&body)
    }

    /// Get run details
    ///
    /// `GET /ai/missions/{mission_id}/runs/{run_id}`
    pub fn get_public_missions_missions_mission_id_runs_run_id(
        &self,
        mission_id: &str,
        run_id: &str,
    ) -> crate::ApiRequest<'a, MissionRunData> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/ai/missions/{}/runs/{}",
                crate::transport::pct(mission_id),
                crate::transport::pct(run_id)
            ),
        )
    }

    /// Update run
    ///
    /// `PATCH /ai/missions/{mission_id}/runs/{run_id}`
    pub fn patch_public_missions_missions_mission_id_runs_run_id(
        &self,
        mission_id: &str,
        run_id: &str,
        body: UpdateMissionRunRequest,
    ) -> crate::ApiRequest<'a, MissionRunData> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!(
                    "/ai/missions/{}/runs/{}",
                    crate::transport::pct(mission_id),
                    crate::transport::pct(run_id)
                ),
            )
            .json(&body)
    }

    /// Cancel run
    ///
    /// `POST /ai/missions/{mission_id}/runs/{run_id}/cancel`
    pub fn post_public_missions_missions_mission_id_runs_run_id_cancel(
        &self,
        mission_id: &str,
        run_id: &str,
    ) -> crate::ApiRequest<'a, MissionRunData> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/ai/missions/{}/runs/{}/cancel",
                crate::transport::pct(mission_id),
                crate::transport::pct(run_id)
            ),
        )
    }

    /// List events
    ///
    /// `GET /ai/missions/{mission_id}/runs/{run_id}/events`
    pub fn get_public_missions_missions_mission_id_runs_run_id_events(
        &self,
        mission_id: &str,
        run_id: &str,
        params: GetPublicMissionsMissionsMissionIdRunsRunIdEventsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<EventData>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/ai/missions/{}/runs/{}/events",
                    crate::transport::pct(mission_id),
                    crate::transport::pct(run_id)
                ),
            )
            .query(&params)
    }

    /// Log event
    ///
    /// `POST /ai/missions/{mission_id}/runs/{run_id}/events`
    pub fn post_public_missions_missions_mission_id_runs_run_id_events(
        &self,
        mission_id: &str,
        run_id: &str,
        body: CreateEventRequest,
    ) -> crate::ApiRequest<'a, EventData> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/ai/missions/{}/runs/{}/events",
                    crate::transport::pct(mission_id),
                    crate::transport::pct(run_id)
                ),
            )
            .json(&body)
    }

    /// Get event details
    ///
    /// `GET /ai/missions/{mission_id}/runs/{run_id}/events/{event_id}`
    pub fn get_public_missions_missions_mission_id_runs_run_id_events_event_id(
        &self,
        mission_id: &str,
        run_id: &str,
        event_id: &str,
    ) -> crate::ApiRequest<'a, EventData> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/ai/missions/{}/runs/{}/events/{}",
                crate::transport::pct(mission_id),
                crate::transport::pct(run_id),
                crate::transport::pct(event_id)
            ),
        )
    }

    /// Pause run
    ///
    /// `POST /ai/missions/{mission_id}/runs/{run_id}/pause`
    pub fn post_public_missions_missions_mission_id_runs_run_id_pause(
        &self,
        mission_id: &str,
        run_id: &str,
    ) -> crate::ApiRequest<'a, MissionRunData> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/ai/missions/{}/runs/{}/pause",
                crate::transport::pct(mission_id),
                crate::transport::pct(run_id)
            ),
        )
    }

    /// Get plan
    ///
    /// `GET /ai/missions/{mission_id}/runs/{run_id}/plan`
    pub fn get_public_missions_missions_mission_id_runs_run_id_plan(
        &self,
        mission_id: &str,
        run_id: &str,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PlanStepData>> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/ai/missions/{}/runs/{}/plan",
                crate::transport::pct(mission_id),
                crate::transport::pct(run_id)
            ),
        )
    }

    /// Create initial plan
    ///
    /// `POST /ai/missions/{mission_id}/runs/{run_id}/plan`
    pub fn post_public_missions_missions_mission_id_runs_run_id_plan(
        &self,
        mission_id: &str,
        run_id: &str,
        body: CreatePlanRequest,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PlanStepData>> {
        self.client
            .op_body(
                http::Method::POST,
                format!(
                    "/ai/missions/{}/runs/{}/plan",
                    crate::transport::pct(mission_id),
                    crate::transport::pct(run_id)
                ),
            )
            .json(&body)
    }

    /// Add step(s) to plan
    ///
    /// `POST /ai/missions/{mission_id}/runs/{run_id}/plan/steps`
    pub fn post_public_missions_missions_mission_id_runs_run_id_plan_steps(
        &self,
        mission_id: &str,
        run_id: &str,
        body: AddPlanStepsRequest,
    ) -> crate::ApiRequest<'a, crate::ListResponse<PlanStepData>> {
        self.client
            .op_body(
                http::Method::POST,
                format!(
                    "/ai/missions/{}/runs/{}/plan/steps",
                    crate::transport::pct(mission_id),
                    crate::transport::pct(run_id)
                ),
            )
            .json(&body)
    }

    /// Get step details
    ///
    /// `GET /ai/missions/{mission_id}/runs/{run_id}/plan/steps/{step_id}`
    pub fn get_public_missions_missions_mission_id_runs_run_id_plan_steps_step_id(
        &self,
        mission_id: &str,
        run_id: &str,
        step_id: &str,
    ) -> crate::ApiRequest<'a, PlanStepData> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/ai/missions/{}/runs/{}/plan/steps/{}",
                crate::transport::pct(mission_id),
                crate::transport::pct(run_id),
                crate::transport::pct(step_id)
            ),
        )
    }

    /// Update step status
    ///
    /// `PATCH /ai/missions/{mission_id}/runs/{run_id}/plan/steps/{step_id}`
    pub fn patch_public_missions_missions_mission_id_runs_run_id_plan_steps_step_id(
        &self,
        mission_id: &str,
        run_id: &str,
        step_id: &str,
        body: UpdatePlanStepRequest,
    ) -> crate::ApiRequest<'a, PlanStepData> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!(
                    "/ai/missions/{}/runs/{}/plan/steps/{}",
                    crate::transport::pct(mission_id),
                    crate::transport::pct(run_id),
                    crate::transport::pct(step_id)
                ),
            )
            .json(&body)
    }

    /// Resume run
    ///
    /// `POST /ai/missions/{mission_id}/runs/{run_id}/resume`
    pub fn post_public_missions_missions_mission_id_runs_run_id_resume(
        &self,
        mission_id: &str,
        run_id: &str,
    ) -> crate::ApiRequest<'a, MissionRunData> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/ai/missions/{}/runs/{}/resume",
                crate::transport::pct(mission_id),
                crate::transport::pct(run_id)
            ),
        )
    }

    /// List linked Telnyx agents
    ///
    /// `GET /ai/missions/{mission_id}/runs/{run_id}/telnyx-agents`
    pub fn get_public_missions_missions_mission_id_runs_run_id_telnyx_agents(
        &self,
        mission_id: &str,
        run_id: &str,
    ) -> crate::ApiRequest<'a, crate::ListResponse<TelnyxAgentData>> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/ai/missions/{}/runs/{}/telnyx-agents",
                crate::transport::pct(mission_id),
                crate::transport::pct(run_id)
            ),
        )
    }

    /// Link Telnyx agent to run
    ///
    /// `POST /ai/missions/{mission_id}/runs/{run_id}/telnyx-agents`
    pub fn post_public_missions_missions_mission_id_runs_run_id_telnyx_agents(
        &self,
        mission_id: &str,
        run_id: &str,
        body: LinkTelnyxAgentRequest,
    ) -> crate::ApiRequest<'a, TelnyxAgentData> {
        self.client
            .op_data(
                http::Method::POST,
                format!(
                    "/ai/missions/{}/runs/{}/telnyx-agents",
                    crate::transport::pct(mission_id),
                    crate::transport::pct(run_id)
                ),
            )
            .json(&body)
    }

    /// Unlink Telnyx agent
    ///
    /// `DELETE /ai/missions/{mission_id}/runs/{run_id}/telnyx-agents/{telnyx_agent_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_public_missions_missions_mission_id_runs_run_id_telnyx_agents_telnyx_agent_id(
        &self,
        mission_id: &str,
        run_id: &str,
        telnyx_agent_id: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/ai/missions/{}/runs/{}/telnyx-agents/{}",
                crate::transport::pct(mission_id),
                crate::transport::pct(run_id),
                crate::transport::pct(telnyx_agent_id)
            ),
        )
    }

    /// List tools
    ///
    /// `GET /ai/missions/{mission_id}/tools`
    pub fn get_public_missions_missions_mission_id_tools(
        &self,
        mission_id: &str,
    ) -> crate::ApiRequest<'a, serde_json::Value> {
        self.client.op_body(
            http::Method::GET,
            format!("/ai/missions/{}/tools", crate::transport::pct(mission_id)),
        )
    }

    /// Create tool
    ///
    /// `POST /ai/missions/{mission_id}/tools`
    pub fn post_public_missions_missions_mission_id_tools(
        &self,
        mission_id: &str,
    ) -> crate::ApiRequest<'a, serde_json::Value> {
        self.client.op_body(
            http::Method::POST,
            format!("/ai/missions/{}/tools", crate::transport::pct(mission_id)),
        )
    }

    /// Get tool
    ///
    /// `GET /ai/missions/{mission_id}/tools/{tool_id}`
    pub fn get_public_missions_missions_mission_id_tools_tool_id(
        &self,
        mission_id: &str,
        tool_id: &str,
    ) -> crate::ApiRequest<'a, serde_json::Value> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/ai/missions/{}/tools/{}",
                crate::transport::pct(mission_id),
                crate::transport::pct(tool_id)
            ),
        )
    }

    /// Update tool
    ///
    /// `PUT /ai/missions/{mission_id}/tools/{tool_id}`
    pub fn put_public_missions_missions_mission_id_tools_tool_id(
        &self,
        mission_id: &str,
        tool_id: &str,
    ) -> crate::ApiRequest<'a, serde_json::Value> {
        self.client.op_body(
            http::Method::PUT,
            format!(
                "/ai/missions/{}/tools/{}",
                crate::transport::pct(mission_id),
                crate::transport::pct(tool_id)
            ),
        )
    }

    /// Delete tool
    ///
    /// `DELETE /ai/missions/{mission_id}/tools/{tool_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_public_missions_missions_mission_id_tools_tool_id(
        &self,
        mission_id: &str,
        tool_id: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/ai/missions/{}/tools/{}",
                crate::transport::pct(mission_id),
                crate::transport::pct(tool_id)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `AddPlanStepsRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AddPlanStepsRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<CreatePlanStepRequest>>,
}

/// Generated from the OpenAPI schema for `CreateEventRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateEventRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
    /// Prevents duplicate events on retry
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<EventType>,
}

/// Generated from the OpenAPI schema for `CreateMissionRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateMissionRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub execution_mode: Option<ExecutionMode>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Generated from the OpenAPI schema for `CreateMissionRunRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateMissionRunRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
}

/// Generated from the OpenAPI schema for `CreatePlanRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreatePlanRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<CreatePlanStepRequest>>,
}

/// Generated from the OpenAPI schema for `CreatePlanStepRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreatePlanStepRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_step_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequence: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step_id: Option<String>,
}

/// Generated from the OpenAPI schema for `EventData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EventData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
    /// Undocumented by the spec.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<EventType>,
}

crate::open_enum! {
    /// Values of `EventType` (open enum).
    pub enum EventType {
        /// `status_change`.
        StatusChange => "status_change",
        /// `step_started`.
        StepStarted => "step_started",
        /// `step_completed`.
        StepCompleted => "step_completed",
        /// `step_failed`.
        StepFailed => "step_failed",
        /// `tool_call`.
        ToolCall => "tool_call",
        /// `tool_result`.
        ToolResult => "tool_result",
        /// `message`.
        Message => "message",
        /// `error`.
        Error => "error",
        /// `custom`.
        Custom => "custom",
    }
}

crate::open_enum! {
    /// Values of `ExecutionMode` (open enum).
    pub enum ExecutionMode {
        /// `external`.
        External => "external",
        /// `managed`.
        Managed => "managed",
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetPublicMissionsMissionsEventsParams {
    /// Filter results by type.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    /// Page number (1-based)
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Number of items per page
    /// Server default: 50, maximum: 1000.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetPublicMissionsMissionsMissionIdRunsParams {
    /// Filter results by status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Page number (1-based)
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Number of items per page
    /// Server default: 20, maximum: 1000.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetPublicMissionsMissionsMissionIdRunsRunIdEventsParams {
    /// Filter results by type.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    /// Filter results by step id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step_id: Option<String>,
    /// Filter results by agent id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
    /// Page number (1-based)
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Number of items per page
    /// Server default: 50, maximum: 1000.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetPublicMissionsMissionsParams {
    /// Page number (1-based)
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Number of items per page
    /// Server default: 20, maximum: 1000.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetPublicMissionsMissionsRunsParams {
    /// Filter results by status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Page number (1-based)
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// Number of items per page
    /// Server default: 20, maximum: 1000.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

/// Generated from the OpenAPI schema for `LinkTelnyxAgentRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LinkTelnyxAgentRequest {
    /// The Telnyx AI agent ID to link
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telnyx_agent_id: Option<String>,
}

/// Generated from the OpenAPI schema for `MissionData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MissionData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub execution_mode: Option<ExecutionMode>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mission_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `MissionRunData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MissionRunData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mission_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_payload: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_summary: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<RunStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Generated from the OpenAPI schema for `PlanStepData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PlanStepData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_step_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequence: Option<i64>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<StepStatus>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step_id: Option<String>,
}

crate::open_enum! {
    /// Values of `RunStatus` (open enum).
    pub enum RunStatus {
        /// `pending`.
        Pending => "pending",
        /// `running`.
        Running => "running",
        /// `paused`.
        Paused => "paused",
        /// `succeeded`.
        Succeeded => "succeeded",
        /// `failed`.
        Failed => "failed",
        /// `cancelled`.
        Cancelled => "cancelled",
    }
}

crate::open_enum! {
    /// Values of `StepStatus` (open enum).
    pub enum StepStatus {
        /// `pending`.
        Pending => "pending",
        /// `in_progress`.
        InProgress => "in_progress",
        /// `completed`.
        Completed => "completed",
        /// `skipped`.
        Skipped => "skipped",
        /// `failed`.
        Failed => "failed",
    }
}

/// Generated from the OpenAPI schema for `TelnyxAgentData`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TelnyxAgentData {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telnyx_agent_id: Option<String>,
}

/// Generated from the OpenAPI schema for `UpdateMissionRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateMissionRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub execution_mode: Option<ExecutionMode>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Generated from the OpenAPI schema for `UpdateMissionRunRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateMissionRunRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_payload: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_summary: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<RunStatus>,
}

/// Generated from the OpenAPI schema for `UpdatePlanStepRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdatePlanStepRequest {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<StepStatus>,
}
