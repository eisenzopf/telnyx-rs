//! `Queue Commands` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `Queue Commands` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct QueueCommandsApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> QueueCommandsApi<'a> {
    /// List queues
    ///
    /// `GET /queues`
    pub fn list_queues(
        &self,
        params: ListQueuesParams,
    ) -> crate::ApiRequest<'a, crate::ListResponse<Queue>> {
        self.client
            .op_body(http::Method::GET, "/queues")
            .query(&params)
    }

    /// Create a queue
    ///
    /// `POST /queues`
    pub fn create_queue(&self, body: CreateQueueRequest) -> crate::ApiRequest<'a, Queue> {
        self.client
            .op_data(http::Method::POST, "/queues")
            .json(&body)
    }

    /// Update a queue
    ///
    /// `POST /queues/{queue_name}`
    pub fn update_queue(
        &self,
        queue_name: &str,
        body: UpdateQueueRequest,
    ) -> crate::ApiRequest<'a, Queue> {
        self.client
            .op_data(
                http::Method::POST,
                format!("/queues/{}", crate::transport::pct(queue_name)),
            )
            .json(&body)
    }

    /// Delete a queue
    ///
    /// `DELETE /queues/{queue_name}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn delete_queue(&self, queue_name: &str) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!("/queues/{}", crate::transport::pct(queue_name)),
        )
    }

    /// Update queued call
    ///
    /// `PATCH /queues/{queue_name}/calls/{call_control_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn update_call_in_queue(
        &self,
        queue_name: &str,
        call_control_id: &str,
        body: UpdateQueuedCallRequest,
    ) -> crate::ApiRequest<'a, ()> {
        self.client
            .op_empty(
                http::Method::PATCH,
                format!(
                    "/queues/{}/calls/{}",
                    crate::transport::pct(queue_name),
                    crate::transport::pct(call_control_id)
                ),
            )
            .json(&body)
    }

    /// Force remove a call from a queue
    ///
    /// `DELETE /queues/{queue_name}/calls/{call_control_id}`
    /// (Response body is empty or non-JSON — use `.send_raw()` for raw payloads.)
    pub fn remove_queue_call(
        &self,
        queue_name: &str,
        call_control_id: &str,
    ) -> crate::ApiRequest<'a, ()> {
        self.client.op_empty(
            http::Method::DELETE,
            format!(
                "/queues/{}/calls/{}",
                crate::transport::pct(queue_name),
                crate::transport::pct(call_control_id)
            ),
        )
    }
}

/// Generated from the OpenAPI schema for `CreateQueueRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreateQueueRequest {
    /// The maximum number of calls allowed in the queue.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_size: Option<i64>,
    /// The name of the queue. Must be between 1 and 255 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queue_name: Option<String>,
}

/// Query parameters for the corresponding operation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListQueuesParams {
    /// The page number to load
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<i64>,
    /// The size of the page
    /// Server default: 20, maximum: 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

/// Generated from the OpenAPI schema for `Queue`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Queue {
    /// The average time that the calls currently in the queue have spent waiting, given in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub average_wait_time_secs: Option<i64>,
    /// ISO 8601 formatted date of when the queue was created
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// The number of calls currently in the queue
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_size: Option<i64>,
    /// Uniquely identifies the queue
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The maximum number of calls allowed in the queue
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_size: Option<i64>,
    /// Name of the queue
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<QueueRecordType>,
    /// ISO 8601 formatted date of when the queue was last updated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

crate::open_enum! {
    /// Values of `QueueRecordType` (open enum).
    pub enum QueueRecordType {
        /// `queue`.
        Queue => "queue",
    }
}

/// Generated from the OpenAPI schema for `UpdateQueueRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateQueueRequest {
    /// The maximum number of calls allowed in the queue.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_size: Option<i64>,
}

/// Generated from the OpenAPI schema for `UpdateQueuedCallRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UpdateQueuedCallRequest {
    /// Whether the call should remain in queue after hangup.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_after_hangup: Option<bool>,
}
