//! Call queues (read-only monitoring; calls enter queues via the
//! [`enqueue`](super::CallControl::enqueue) command).

use crate::pagination::{ListResponse, stream_pages};
use crate::transport::{ApiRequest, pct};
use crate::{Client, Error, impl_page_params};
use futures_util::Stream;
use std::future::IntoFuture;

/// A call queue.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct Queue {
    /// Identifies the queue.
    pub id: Option<String>,
    /// Always `"queue"`.
    pub record_type: Option<String>,
    /// The queue name (as used in `enqueue`).
    pub name: Option<String>,
    /// Calls currently waiting.
    pub current_size: Option<i64>,
    /// Maximum queue size.
    pub max_size: Option<i64>,
    /// Average wait in seconds.
    pub average_wait_time_secs: Option<i64>,
    /// Creation time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// A call waiting in a queue.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct QueueCall {
    /// Handle for issuing commands against the waiting leg.
    pub call_control_id: Option<String>,
    /// Identifies the leg.
    pub call_leg_id: Option<String>,
    /// Identifies the session.
    pub call_session_id: Option<String>,
    /// The Call Control application handling the call.
    pub connection_id: Option<String>,
    /// Always `"queue_call"`.
    pub record_type: Option<String>,
    /// The queue this call waits in.
    pub queue_id: Option<String>,
    /// Position in the queue (1-based).
    pub queue_position: Option<i64>,
    /// Caller.
    pub from: Option<String>,
    /// Callee.
    pub to: Option<String>,
    /// Whether the call is still up.
    pub is_alive: Option<bool>,
    /// When it entered the queue (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub enqueued_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Seconds waited so far.
    pub wait_time_secs: Option<i64>,
}

/// Query for [`Queues::calls`](Queues::calls).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListQueueCallsParams {
    /// Page number (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<u32>,
    /// Page size.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
}
impl_page_params!(ListQueueCallsParams);

/// Inspect call queues. Obtained from
/// [`Client::queues`](crate::Client::queues).
#[derive(Clone, Copy, Debug)]
pub struct Queues<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> Queues<'a> {
    /// Retrieve a queue's live stats.
    ///
    /// `GET /queues/{queue_name}`
    pub fn get(&self, queue_name: &str) -> ApiRequest<'a, Queue> {
        self.client
            .op_data(http::Method::GET, format!("/queues/{}", pct(queue_name)))
    }

    /// List the calls waiting in a queue — one page.
    ///
    /// `GET /queues/{queue_name}/calls`
    pub fn calls(
        &self,
        queue_name: &str,
        params: ListQueueCallsParams,
    ) -> ApiRequest<'a, ListResponse<QueueCall>> {
        self.client
            .op_body(
                http::Method::GET,
                format!("/queues/{}/calls", pct(queue_name)),
            )
            .query(&params)
    }

    /// All waiting calls across every page, as a stream.
    pub fn calls_stream(
        &self,
        queue_name: &str,
        params: ListQueueCallsParams,
    ) -> impl Stream<Item = Result<QueueCall, Error>> + 'a {
        let this = *self;
        let queue_name = queue_name.to_owned();
        stream_pages(params, move |p| this.calls(&queue_name, p).into_future())
    }

    /// Retrieve one waiting call.
    ///
    /// `GET /queues/{queue_name}/calls/{call_control_id}`
    pub fn call(&self, queue_name: &str, call_control_id: &str) -> ApiRequest<'a, QueueCall> {
        self.client.op_data(
            http::Method::GET,
            format!("/queues/{}/calls/{}", pct(queue_name), pct(call_control_id)),
        )
    }
}
