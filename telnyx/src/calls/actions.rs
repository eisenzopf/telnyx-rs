//! The [`CallControl`] handle: issue commands against one call leg.

use super::CallCommandParams;
use super::models::CommandResult;
use super::params::{
    AnswerParams, BridgeParams, ClientStateUpdateParams, EnqueueParams, ForkStartParams,
    ForkStopParams, GatherParams, GatherStopParams, GatherUsingAudioParams, GatherUsingSpeakParams,
    HangupParams, LeaveQueueParams, PlaybackStartParams, PlaybackStopParams, RecordControlParams,
    RecordStartParams, ReferParams, RejectParams, SendDtmfParams, SpeakParams,
    StreamingStartParams, StreamingStopParams, TranscriptionStartParams, TranscriptionStopParams,
    TransferParams,
};
use crate::Client;
use crate::transport::{ApiRequest, pct};

/// Commands for one call leg, bound to its `call_control_id` (from
/// [`Calls::dial`](super::Calls::dial) or a webhook event).
///
/// Every command returns a [`CommandResult`] acknowledgement; the outcome
/// arrives asynchronously as a webhook event. Commands are deduplicated
/// server-side by `command_id` (auto-filled with a UUID unless
/// [`auto_command_id(false)`](crate::ClientBuilder::auto_command_id)), which
/// makes the SDK's automatic retries safe for these POSTs.
///
/// ```no_run
/// # async fn demo(event: telnyx::webhooks::Event) -> Result<(), telnyx::Error> {
/// use telnyx::calls::{AnswerParams, SpeakParams};
/// use telnyx::webhooks::EventPayload;
///
/// # let client = telnyx::Client::from_env()?;
/// if let EventPayload::CallInitiated(payload) = &event.payload {
///     let call = client.calls().control(payload.call_control_id.as_deref().unwrap_or_default());
///     call.answer(AnswerParams::default()).await?;
///     call.speak(SpeakParams::text("Welcome!", "female")).await?;
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug)]
pub struct CallControl<'a> {
    pub(crate) client: &'a Client,
    pub(crate) id: String,
}

impl<'a> CallControl<'a> {
    /// The bound `call_control_id`.
    pub fn call_control_id(&self) -> &str {
        &self.id
    }

    fn action<P>(&self, name: &str, mut params: P) -> ApiRequest<'a, CommandResult>
    where
        P: CallCommandParams + serde::Serialize,
    {
        if self.client.config().auto_command_id && params.command_id().is_none() {
            params.set_command_id(uuid::Uuid::new_v4().to_string());
        }
        self.client
            .op_data(
                http::Method::POST,
                format!("/calls/{}/actions/{name}", pct(&self.id)),
            )
            .json(&params)
    }

    /// Answer an incoming call.
    ///
    /// `POST /calls/{call_control_id}/actions/answer` → `call.answered`
    pub fn answer(&self, params: AnswerParams) -> ApiRequest<'a, CommandResult> {
        self.action("answer", params)
    }

    /// Bridge this call with another leg (or the top of a queue).
    ///
    /// `POST /calls/{call_control_id}/actions/bridge` → `call.bridged`
    pub fn bridge(&self, params: BridgeParams) -> ApiRequest<'a, CommandResult> {
        self.action("bridge", params)
    }

    /// Put the call into a named queue.
    ///
    /// `POST /calls/{call_control_id}/actions/enqueue` → `call.enqueued`
    pub fn enqueue(&self, params: EnqueueParams) -> ApiRequest<'a, CommandResult> {
        self.action("enqueue", params)
    }

    /// Remove the call from its queue.
    ///
    /// `POST /calls/{call_control_id}/actions/leave_queue` → `call.dequeued`
    pub fn leave_queue(&self, params: LeaveQueueParams) -> ApiRequest<'a, CommandResult> {
        self.action("leave_queue", params)
    }

    /// Start forking raw RTP to your own endpoint.
    ///
    /// `POST /calls/{call_control_id}/actions/fork_start` → `call.fork.started`
    pub fn fork_start(&self, params: ForkStartParams) -> ApiRequest<'a, CommandResult> {
        self.action("fork_start", params)
    }

    /// Stop media forking.
    ///
    /// `POST /calls/{call_control_id}/actions/fork_stop` → `call.fork.stopped`
    pub fn fork_stop(&self, params: ForkStopParams) -> ApiRequest<'a, CommandResult> {
        self.action("fork_stop", params)
    }

    /// Collect DTMF digits.
    ///
    /// `POST /calls/{call_control_id}/actions/gather` → `call.gather.ended`
    pub fn gather(&self, params: GatherParams) -> ApiRequest<'a, CommandResult> {
        self.action("gather", params)
    }

    /// Stop an in-progress gather.
    ///
    /// `POST /calls/{call_control_id}/actions/gather_stop`
    pub fn gather_stop(&self, params: GatherStopParams) -> ApiRequest<'a, CommandResult> {
        self.action("gather_stop", params)
    }

    /// Play a prompt and collect digits.
    ///
    /// `POST /calls/{call_control_id}/actions/gather_using_audio` →
    /// `call.playback.*`, then `call.gather.ended`
    pub fn gather_using_audio(
        &self,
        params: GatherUsingAudioParams,
    ) -> ApiRequest<'a, CommandResult> {
        self.action("gather_using_audio", params)
    }

    /// Speak a prompt and collect digits.
    ///
    /// `POST /calls/{call_control_id}/actions/gather_using_speak` →
    /// `call.speak.*`, then `call.gather.ended`
    pub fn gather_using_speak(
        &self,
        params: GatherUsingSpeakParams,
    ) -> ApiRequest<'a, CommandResult> {
        self.action("gather_using_speak", params)
    }

    /// Hang up the call.
    ///
    /// `POST /calls/{call_control_id}/actions/hangup` → `call.hangup`
    pub fn hangup(&self, params: HangupParams) -> ApiRequest<'a, CommandResult> {
        self.action("hangup", params)
    }

    /// Start audio playback.
    ///
    /// `POST /calls/{call_control_id}/actions/playback_start` →
    /// `call.playback.started` / `call.playback.ended`
    pub fn playback_start(&self, params: PlaybackStartParams) -> ApiRequest<'a, CommandResult> {
        self.action("playback_start", params)
    }

    /// Stop audio playback.
    ///
    /// `POST /calls/{call_control_id}/actions/playback_stop` → `call.playback.ended`
    pub fn playback_stop(&self, params: PlaybackStopParams) -> ApiRequest<'a, CommandResult> {
        self.action("playback_stop", params)
    }

    /// Start recording the call.
    ///
    /// `POST /calls/{call_control_id}/actions/record_start` →
    /// `call.recording.saved` when it completes
    pub fn record_start(&self, params: RecordStartParams) -> ApiRequest<'a, CommandResult> {
        self.action("record_start", params)
    }

    /// Stop the recording.
    ///
    /// `POST /calls/{call_control_id}/actions/record_stop`
    pub fn record_stop(&self, params: RecordControlParams) -> ApiRequest<'a, CommandResult> {
        self.action("record_stop", params)
    }

    /// Pause the recording.
    ///
    /// `POST /calls/{call_control_id}/actions/record_pause`
    pub fn record_pause(&self, params: RecordControlParams) -> ApiRequest<'a, CommandResult> {
        self.action("record_pause", params)
    }

    /// Resume a paused recording.
    ///
    /// `POST /calls/{call_control_id}/actions/record_resume`
    pub fn record_resume(&self, params: RecordControlParams) -> ApiRequest<'a, CommandResult> {
        self.action("record_resume", params)
    }

    /// Transfer via SIP REFER.
    ///
    /// `POST /calls/{call_control_id}/actions/refer` → `call.refer.*`
    pub fn refer(&self, params: ReferParams) -> ApiRequest<'a, CommandResult> {
        self.action("refer", params)
    }

    /// Reject an incoming call.
    ///
    /// `POST /calls/{call_control_id}/actions/reject`
    pub fn reject(&self, params: RejectParams) -> ApiRequest<'a, CommandResult> {
        self.action("reject", params)
    }

    /// Send DTMF digits.
    ///
    /// `POST /calls/{call_control_id}/actions/send_dtmf`
    pub fn send_dtmf(&self, params: SendDtmfParams) -> ApiRequest<'a, CommandResult> {
        self.action("send_dtmf", params)
    }

    /// Speak text (TTS) on the call.
    ///
    /// `POST /calls/{call_control_id}/actions/speak` →
    /// `call.speak.started` / `call.speak.ended`
    pub fn speak(&self, params: SpeakParams) -> ApiRequest<'a, CommandResult> {
        self.action("speak", params)
    }

    /// Start streaming call media to a WebSocket.
    ///
    /// `POST /calls/{call_control_id}/actions/streaming_start` → `streaming.started`
    pub fn streaming_start(&self, params: StreamingStartParams) -> ApiRequest<'a, CommandResult> {
        self.action("streaming_start", params)
    }

    /// Stop media streaming.
    ///
    /// `POST /calls/{call_control_id}/actions/streaming_stop` → `streaming.stopped`
    pub fn streaming_stop(&self, params: StreamingStopParams) -> ApiRequest<'a, CommandResult> {
        self.action("streaming_stop", params)
    }

    /// Start live transcription.
    ///
    /// `POST /calls/{call_control_id}/actions/transcription_start` →
    /// `call.transcription` events
    pub fn transcription_start(
        &self,
        params: TranscriptionStartParams,
    ) -> ApiRequest<'a, CommandResult> {
        self.action("transcription_start", params)
    }

    /// Stop live transcription.
    ///
    /// `POST /calls/{call_control_id}/actions/transcription_stop`
    pub fn transcription_stop(
        &self,
        params: TranscriptionStopParams,
    ) -> ApiRequest<'a, CommandResult> {
        self.action("transcription_stop", params)
    }

    /// Dial a new leg and connect it to this call.
    ///
    /// `POST /calls/{call_control_id}/actions/transfer` → events on both legs
    pub fn transfer(&self, params: TransferParams) -> ApiRequest<'a, CommandResult> {
        self.action("transfer", params)
    }

    /// Replace the call's `client_state` (no `command_id` on this one — it is
    /// naturally idempotent).
    ///
    /// `PUT /calls/{call_control_id}/actions/client_state_update`
    pub fn update_client_state(
        &self,
        params: ClientStateUpdateParams,
    ) -> ApiRequest<'a, CommandResult> {
        self.client
            .op_data(
                http::Method::PUT,
                format!("/calls/{}/actions/client_state_update", pct(&self.id)),
            )
            .json(&params)
    }
}
