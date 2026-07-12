//! `Conversations` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Conversations` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct ConversationsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> ConversationsApi<'a> {
    /// List conversations
    ///
    /// `GET /ai/conversations`
    pub fn get_conversations_public_conversations_get(
        &self,
        params: GetConversationsPublicConversationsGetParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<Conversation>> {
        self.client
            .op_body(http::Method::GET, "/ai/conversations")
            .query(&params)
    }

    /// Create a conversation
    ///
    /// `POST /ai/conversations`
    pub fn create_new_conversation_public_conversations_post(
        &self,
        body: CreateConversationRequest,
    ) -> crate::ApiRequest<'a, Conversation> {
        self.client
            .op_body(http::Method::POST, "/ai/conversations")
            .json(&body)
    }

    /// Aggregate Conversation Insights
    ///
    /// `GET /ai/conversations/conversation-insights/aggregates`
    pub fn aggregate_conversation_insights(
        &self,
        params: AggregateConversationInsightsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<AggregateConversationInsightsResponseItem>> {
        self.client
            .op_body(
                http::Method::GET,
                "/ai/conversations/conversation-insights/aggregates",
            )
            .query(&params)
    }

    /// Get Insight Template Groups
    ///
    /// `GET /ai/conversations/insight-groups`
    pub fn get_all_insight_groups(
        &self,
        params: GetAllInsightGroupsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<InsightTemplateGroupResp>> {
        self.client
            .op_body(http::Method::GET, "/ai/conversations/insight-groups")
            .query(&params)
    }

    /// Create Insight Template Group
    ///
    /// `POST /ai/conversations/insight-groups`
    pub fn create_insight_group(
        &self,
        body: InsightTemplateGroupCreateReq,
    ) -> crate::ApiRequest<'a, InsightTemplateGroupResp> {
        self.client
            .op_data(http::Method::POST, "/ai/conversations/insight-groups")
            .json(&body)
    }

    /// Get Insight Template Group
    ///
    /// `GET /ai/conversations/insight-groups/{group_id}`
    pub fn get_insight_group_by_id(
        &self,
        group_id: &str,
    ) -> crate::ApiRequest<'a, InsightTemplateGroupResp> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/ai/conversations/insight-groups/{}",
                crate::transport::pct(group_id)
            ),
        )
    }

    /// Update Insight Template Group
    ///
    /// `PUT /ai/conversations/insight-groups/{group_id}`
    pub fn update_insight_group_by_id(
        &self,
        group_id: &str,
        body: InsightTemplateGroupUpdateReq,
    ) -> crate::ApiRequest<'a, InsightTemplateGroupResp> {
        self.client
            .op_data(
                http::Method::PUT,
                format!(
                    "/ai/conversations/insight-groups/{}",
                    crate::transport::pct(group_id)
                ),
            )
            .json(&body)
    }

    /// Delete Insight Template Group
    ///
    /// `DELETE /ai/conversations/insight-groups/{group_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_insight_group_by_id(&self, group_id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/ai/conversations/insight-groups/{}",
                crate::transport::pct(group_id)
            ),
        )
    }

    /// Assign Insight Template To Group
    ///
    /// `POST /ai/conversations/insight-groups/{group_id}/insights/{insight_id}/assign`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn assign_insight_to_group(
        &self,
        group_id: &str,
        insight_id: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::POST,
            format!(
                "/ai/conversations/insight-groups/{}/insights/{}/assign",
                crate::transport::pct(group_id),
                crate::transport::pct(insight_id)
            ),
        )
    }

    /// Unassign Insight Template From Group
    ///
    /// `DELETE /ai/conversations/insight-groups/{group_id}/insights/{insight_id}/unassign`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn unassign_insight_from_group(
        &self,
        group_id: &str,
        insight_id: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/ai/conversations/insight-groups/{}/insights/{}/unassign",
                crate::transport::pct(group_id),
                crate::transport::pct(insight_id)
            ),
        )
    }

    /// Get Insight Templates
    ///
    /// `GET /ai/conversations/insights`
    pub fn get_all_insights(
        &self,
        params: GetAllInsightsParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<InsightTemplateResp>> {
        self.client
            .op_body(http::Method::GET, "/ai/conversations/insights")
            .query(&params)
    }

    /// Create Insight Template
    ///
    /// `POST /ai/conversations/insights`
    pub fn create_insight(
        &self,
        body: InsightTemplateCreateReq,
    ) -> crate::ApiRequest<'a, InsightTemplateResp> {
        self.client
            .op_data(http::Method::POST, "/ai/conversations/insights")
            .json(&body)
    }

    /// Get Insight Template
    ///
    /// `GET /ai/conversations/insights/{insight_id}`
    pub fn get_insight_by_id(
        &self,
        insight_id: &str,
    ) -> crate::ApiRequest<'a, InsightTemplateResp> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/ai/conversations/insights/{}",
                crate::transport::pct(insight_id)
            ),
        )
    }

    /// Update Insight Template
    ///
    /// `PUT /ai/conversations/insights/{insight_id}`
    pub fn update_insight_by_id(
        &self,
        insight_id: &str,
        body: InsightTemplateUpdateReq,
    ) -> crate::ApiRequest<'a, InsightTemplateResp> {
        self.client
            .op_data(
                http::Method::PUT,
                format!(
                    "/ai/conversations/insights/{}",
                    crate::transport::pct(insight_id)
                ),
            )
            .json(&body)
    }

    /// Delete Insight Template
    ///
    /// `DELETE /ai/conversations/insights/{insight_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_insight_by_id(&self, insight_id: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/ai/conversations/insights/{}",
                crate::transport::pct(insight_id)
            ),
        )
    }

    /// Get a conversation
    ///
    /// `GET /ai/conversations/{conversation_id}`
    pub fn get_conversation_by_id_public_conversations_get(
        &self,
        conversation_id: &str,
    ) -> crate::ApiRequest<'a, Conversation> {
        self.client.op_data(
            http::Method::GET,
            format!(
                "/ai/conversations/{}",
                crate::transport::pct(conversation_id)
            ),
        )
    }

    /// Update conversation metadata
    ///
    /// `PUT /ai/conversations/{conversation_id}`
    pub fn update_conversation_by_id_public_conversations_put(
        &self,
        conversation_id: &str,
        body: UpdateConversationRequest,
    ) -> crate::ApiRequest<'a, Conversation> {
        self.client
            .op_data(
                http::Method::PUT,
                format!(
                    "/ai/conversations/{}",
                    crate::transport::pct(conversation_id)
                ),
            )
            .json(&body)
    }

    /// Delete a conversation
    ///
    /// `DELETE /ai/conversations/{conversation_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_conversation_by_id_public_conversations_delete(
        &self,
        conversation_id: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/ai/conversations/{}",
                crate::transport::pct(conversation_id)
            ),
        )
    }

    /// Get insights for a conversation
    ///
    /// `GET /ai/conversations/{conversation_id}/conversations-insights`
    pub fn get_conversations_public_conversation_id_insights_get(
        &self,
        conversation_id: &str,
    ) -> crate::ApiRequest<'a, crate::ListResponse<ConversationInsight>> {
        self.client.op_body(
            http::Method::GET,
            format!(
                "/ai/conversations/{}/conversations-insights",
                crate::transport::pct(conversation_id)
            ),
        )
    }

    /// Create Message
    ///
    /// `POST /ai/conversations/{conversation_id}/message`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn add_new_message(
        &self,
        conversation_id: &str,
        body: CreateMsgReq,
    ) -> crate::ApiRequest<'a, ()> {
        self.client
            .op_empty(
                http::Method::POST,
                format!(
                    "/ai/conversations/{}/message",
                    crate::transport::pct(conversation_id)
                ),
            )
            .json(&body)
    }

    /// Get conversation messages
    ///
    /// `GET /ai/conversations/{conversation_id}/messages`
    pub fn get_conversations_public_conversation_id_messages_get(
        &self,
        conversation_id: &str,
        params: GetConversationsPublicConversationIdMessagesGetParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<ConversationMessage>> {
        self.client
            .op_body(
                http::Method::GET,
                format!(
                    "/ai/conversations/{}/messages",
                    crate::transport::pct(conversation_id)
                ),
            )
            .query(&params)
    }
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct AggregateConversationInsightsParams {
    /// Fields to group by (can be comma-separated or multiple parameters). Prefix a field with 'metadata.' (e.g. 'metadata.assistant_id') to group by the conversation's metadata instead of the insight result. Common fields used for over-time charts: - `score` — Group by the insight's score value (e.g. for …
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_by: Option<Vec<String>>,
    /// Fields to include in the result (can be comma-separated or multiple parameters). Supports the same 'metadata.\<key\>' prefix as group_by. Each returned row will contain the grouped field values plus a `record_count` indicating how many conversation insights match that combination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show: Option<Vec<String>>,
    /// Optional insight ID to filter conversation insights. Only insights matching this ID will be included in the aggregation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insight_id: Option<String>,
    /// Filter by creation datetime to scope the aggregation window. Supports range operators (e.g., `created_at=gte.2025-01-01T00:00:00Z` for the start of the range, `created_at=lt.2025-01-02T00:00:00Z` for the end). To build per-day time series (as the portal does for the 'Insights Over Time' chart), issu…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Filter by assistant ID (e.g., `metadata.assistant_id=eq.<assistant_id>`). When provided, only conversation insights for the specified assistant are aggregated. Used by the portal to scope the 'Insights Over Time' chart to a single assistant.
    #[serde(
        rename = "metadata.assistant_id",
        skip_serializing_if = "Option::is_none"
    )]
    pub metadata_assistant_id: Option<String>,
}

/// An aggregation row. Contains the grouped field values (keyed by the group_by field names) and a `record_count` integer. For example, when grouping by `score`, each row has a `score` value and a `record_count` of conversations with that score. When also splitting by `metadata.assistant_version_id`, e…
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AggregateConversationInsightsResponseItem {
    /// Number of conversation insights that match this combination of grouped field values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_count: Option<i64>,
}

/// Generated from the OpenAPI schema for `Conversation`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Conversation {
    /// The datetime the conversation was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The datetime of the latest message in the conversation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_message_at: Option<String>,
    /// Metadata associated with the conversation. Telnyx provides several pieces of metadata, but customers can also add their own. The reserved field `ai_disabled` (boolean) can be set to `true` to prevent AI-generated responses on this conversation. When `ai_disabled` is `true`, calls to the chat endpoin…
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Generated from the OpenAPI schema for `ConversationInsight`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConversationInsight {
    /// List of insights extracted from the conversation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_insights: Option<Vec<ConversationInsightConversationInsightsItem>>,
    /// Timestamp of when the object was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Unique identifier for the conversation insight.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Current status of the insight generation for the conversation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ConversationInsightStatus>,
}

/// Generated from the OpenAPI schema for `ConversationInsightConversationInsightsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConversationInsightConversationInsightsItem {
    /// Unique identifier for the insight configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insight_id: Option<String>,
    /// Insight result from the conversation. If the insight has a JSON schema, this will be stringified JSON object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

crate::open_enum! {
    /// Current status of the insight generation for the conversation.
    pub enum ConversationInsightStatus {
        /// `pending`.
        Pending => "pending",
        /// `in_progress`.
        InProgress => "in_progress",
        /// `completed`.
        Completed => "completed",
        /// `failed`.
        Failed => "failed",
    }
}

/// Generated from the OpenAPI schema for `ConversationMessage`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConversationMessage {
    /// The datetime the message was created on the conversation. This does not necesarily correspond to the time the message was sent. The best field to use to determine the time the end user experienced the message is `sent_at`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// The role of the message sender.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<ConversationMessageRole>,
    /// The datetime the message was sent to the end user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sent_at: Option<String>,
    /// The message content. Can be null for tool calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Optional tool calls made by the assistant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ConversationMessageToolCallsItem>>,
}

crate::open_enum! {
    /// The role of the message sender.
    pub enum ConversationMessageRole {
        /// `user`.
        User => "user",
        /// `assistant`.
        Assistant => "assistant",
        /// `tool`.
        Tool => "tool",
    }
}

/// Generated from the OpenAPI schema for `ConversationMessageToolCallsItem`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConversationMessageToolCallsItem {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub function: Option<ConversationMessageToolCallsItemFunction>,
    /// Unique identifier for the tool call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Type of the tool call.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<ConversationMessageToolCallsItemType>,
}

/// Generated from the OpenAPI schema for `ConversationMessageToolCallsItemFunction`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ConversationMessageToolCallsItemFunction {
    /// JSON-formatted arguments to pass to the function.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<String>,
    /// Name of the function to call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

crate::open_enum! {
    /// Type of the tool call.
    pub enum ConversationMessageToolCallsItemType {
        /// `function`.
        Function => "function",
    }
}

/// Generated from the OpenAPI schema for `CreateConversationRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateConversationRequest {
    /// Metadata associated with the conversation. Set `ai_disabled` to `true` to create the conversation with AI message responses disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Generated from the OpenAPI schema for `CreateMsgReq`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateMsgReq {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sent_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<std::collections::HashMap<String, serde_json::Value>>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_choice: Option<serde_json::Value>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetAllInsightGroupsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<GetAllInsightGroupsParamsPage>,
}

/// Generated from the OpenAPI schema for `GetAllInsightGroupsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetAllInsightGroupsParamsPage {
    /// Page number (0-based)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// Number of items per page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetAllInsightsParams {
    /// Consolidated page parameter (deepObject style). Originally: page\[number\], page\[size\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<GetAllInsightsParamsPage>,
}

/// Generated from the OpenAPI schema for `GetAllInsightsParamsPage`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetAllInsightsParamsPage {
    /// Page number (0-based)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    /// Number of items per page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetConversationsPublicConversationIdMessagesGetParams {
    /// The number of messages to return per page.
    /// Server default: 20, maximum: 100.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// The page number to retrieve.
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct GetConversationsPublicConversationsGetParams {
    /// Filter by conversation ID (e.g. id=eq.123)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Filter by conversation Name (e.g. `name=like.Voice%`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Filter by creation datetime (e.g., `created_at=gte.2025-01-01`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Filter by last message datetime (e.g., `last_message_at=lte.2025-06-01`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_message_at: Option<String>,
    /// Filter by assistant ID (e.g., `metadata->assistant_id=eq.assistant-123`)
    #[serde(
        rename = "metadata->assistant_id",
        skip_serializing_if = "Option::is_none"
    )]
    pub metadata_assistant_id: Option<String>,
    /// Filter by call control ID (e.g., `metadata->call_control_id=eq.v3:123`)
    #[serde(
        rename = "metadata->call_control_id",
        skip_serializing_if = "Option::is_none"
    )]
    pub metadata_call_control_id: Option<String>,
    /// Filter by the phone number, SIP URI, or other identifier for the agent (e.g., `metadata->telnyx_agent_target=eq.+13128675309`)
    #[serde(
        rename = "metadata->telnyx_agent_target",
        skip_serializing_if = "Option::is_none"
    )]
    pub metadata_telnyx_agent_target: Option<String>,
    /// Filter by the phone number, SIP URI, or other identifier for the end user (e.g., `metadata->telnyx_end_user_target=eq.+13128675309`)
    #[serde(
        rename = "metadata->telnyx_end_user_target",
        skip_serializing_if = "Option::is_none"
    )]
    pub metadata_telnyx_end_user_target: Option<String>,
    /// Filter by conversation channel (e.g., `metadata->telnyx_conversation_channel=eq.phone_call`)
    #[serde(
        rename = "metadata->telnyx_conversation_channel",
        skip_serializing_if = "Option::is_none"
    )]
    pub metadata_telnyx_conversation_channel: Option<String>,
    /// Limit the number of returned conversations (e.g., `limit=10`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Order the results by specific fields (e.g., `order=created_at.desc` or `order=last_message_at.asc`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
    /// Apply OR conditions using PostgREST syntax (e.g., `or=(created_at.gte.2025-04-01,last_message_at.gte.2025-04-01)`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub or: Option<String>,
}

/// Generated from the OpenAPI schema for `InsightTemplateCreateReq`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InsightTemplateCreateReq {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// If specified, the output will follow the JSON schema.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub json_schema: Option<serde_json::Value>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}

/// Generated from the OpenAPI schema for `InsightTemplateGroupCreateReq`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InsightTemplateGroupCreateReq {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}

/// Generated from the OpenAPI schema for `InsightTemplateGroupResp`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InsightTemplateGroupResp {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insights: Option<Vec<InsightTemplateResp>>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}

/// Generated from the OpenAPI schema for `InsightTemplateGroupUpdateReq`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InsightTemplateGroupUpdateReq {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}

/// Generated from the OpenAPI schema for `InsightTemplateResp`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InsightTemplateResp {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insight_type: Option<TemplateType>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// If specified, the output will follow the JSON schema.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub json_schema: Option<serde_json::Value>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}

/// Generated from the OpenAPI schema for `InsightTemplateUpdateReq`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InsightTemplateUpdateReq {
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub json_schema: Option<serde_json::Value>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}

crate::open_enum! {
    /// Values of `TemplateType` (open enum).
    pub enum TemplateType {
        /// `custom`.
        Custom => "custom",
        /// `default`.
        Default => "default",
    }
}

/// Generated from the OpenAPI schema for `UpdateConversationRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateConversationRequest {
    /// Metadata associated with the conversation. Set `ai_disabled` to `true` to stop AI from responding to messages (e.g., when a human agent takes over). Set to `false` to re-enable AI responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
}
