//! The webhook event envelope and typed payload dispatch.

use super::WebhookError;
use crate::open_enum;

/// A parsed webhook event.
///
/// Telnyx may deliver events **out of order and more than once** — dedupe on
/// [`id`](Self::id) if your handler isn't idempotent.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Event {
    /// Unique id of this event (stable across redeliveries).
    pub id: String,
    /// What happened, e.g. `call.answered`. Always populated, even when the
    /// payload is not typed by this SDK version.
    pub event_type: EventType,
    /// When the event occurred (RFC 3339).
    pub occurred_at: chrono::DateTime<chrono::Utc>,
    /// The typed payload, or [`EventPayload::Other`] with the raw JSON.
    pub payload: EventPayload,
    /// Delivery metadata (attempt number, destination).
    pub meta: Option<DeliveryMeta>,
}

/// Delivery metadata attached to a webhook.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct DeliveryMeta {
    /// 1-based delivery attempt (retries increment this).
    pub attempt: Option<u32>,
    /// The URL this delivery targeted (primary or failover).
    pub delivered_to: Option<String>,
}

open_enum! {
    /// Every webhook event type this SDK knows about. Always fully compiled
    /// (regardless of product features); unknown values are preserved in
    /// `Unknown`.
    pub enum EventType {
        // -- Messaging ---------------------------------------------------
        /// An inbound message arrived.
        MessageReceived => "message.received",
        /// An outbound message was sent to the carrier.
        MessageSent => "message.sent",
        /// An outbound message reached a final delivery state.
        MessageFinalized => "message.finalized",
        // -- Call Control ------------------------------------------------
        /// An incoming call arrived (or an outgoing leg was created).
        CallInitiated => "call.initiated",
        /// The call was answered.
        CallAnswered => "call.answered",
        /// The call was bridged to another leg.
        CallBridged => "call.bridged",
        /// The call ended.
        CallHangup => "call.hangup",
        /// Call cost information (when enabled).
        CallCost => "call.cost",
        /// The call was put on hold.
        CallHold => "call.hold",
        /// The call was taken off hold.
        CallUnhold => "call.unhold",
        /// The call was added to a queue.
        CallEnqueued => "call.enqueued",
        /// The call left a queue.
        CallDequeued => "call.dequeued",
        /// A DTMF digit was received.
        CallDtmfReceived => "call.dtmf.received",
        /// A gather (digit collection) completed.
        CallGatherEnded => "call.gather.ended",
        /// An AI gather completed.
        CallAiGatherEnded => "call.ai_gather.ended",
        /// Partial results from an in-progress AI gather.
        CallAiGatherPartialResults => "call.ai_gather.partial_results",
        /// The AI gather message history changed.
        CallAiGatherMessageHistoryUpdated => "call.ai_gather.message_history_updated",
        /// Text-to-speech playback started.
        CallSpeakStarted => "call.speak.started",
        /// Text-to-speech playback finished.
        CallSpeakEnded => "call.speak.ended",
        /// Audio playback started.
        CallPlaybackStarted => "call.playback.started",
        /// Audio playback finished.
        CallPlaybackEnded => "call.playback.ended",
        /// Recording started producing a file that was saved.
        CallRecordingSaved => "call.recording.saved",
        /// Recording failed.
        CallRecordingError => "call.recording.error",
        /// A recording transcription was saved.
        CallRecordingTranscriptionSaved => "call.recording.transcription.saved",
        /// Answering-machine detection finished.
        CallMachineDetectionEnded => "call.machine.detection.ended",
        /// Answering-machine greeting analysis finished.
        CallMachineGreetingEnded => "call.machine.greeting.ended",
        /// Premium answering-machine detection finished.
        CallMachinePremiumDetectionEnded => "call.machine.premium.detection.ended",
        /// Premium answering-machine greeting analysis finished.
        CallMachinePremiumGreetingEnded => "call.machine.premium.greeting.ended",
        /// Live transcription text.
        CallTranscription => "call.transcription",
        /// Media forking started.
        CallForkStarted => "call.fork.started",
        /// Media forking stopped.
        CallForkStopped => "call.fork.stopped",
        /// A SIP REFER was initiated.
        CallReferStarted => "call.refer.started",
        /// A SIP REFER completed.
        CallReferCompleted => "call.refer.completed",
        /// A SIP REFER failed.
        CallReferFailed => "call.refer.failed",
        /// AI conversation ended.
        CallConversationEnded => "call.conversation.ended",
        /// AI conversation insights are ready.
        CallConversationInsightsGenerated => "call.conversation_insights.generated",
        // -- Media streaming / SIPREC -------------------------------------
        /// WebSocket media streaming started.
        StreamingStarted => "streaming.started",
        /// WebSocket media streaming stopped.
        StreamingStopped => "streaming.stopped",
        /// WebSocket media streaming failed.
        StreamingFailed => "streaming.failed",
        /// SIPREC session started.
        SiprecStarted => "siprec.started",
        /// SIPREC session stopped.
        SiprecStopped => "siprec.stopped",
        /// SIPREC session failed.
        SiprecFailed => "siprec.failed",
        // -- Conferences ---------------------------------------------------
        /// A conference was created.
        ConferenceCreated => "conference.created",
        /// A conference ended.
        ConferenceEnded => "conference.ended",
        /// The speaking floor changed.
        ConferenceFloorChanged => "conference.floor.changed",
        /// A participant joined.
        ConferenceParticipantJoined => "conference.participant.joined",
        /// A participant left.
        ConferenceParticipantLeft => "conference.participant.left",
        /// Playback to one participant started.
        ConferenceParticipantPlaybackStarted => "conference.participant.playback.started",
        /// Playback to one participant ended.
        ConferenceParticipantPlaybackEnded => "conference.participant.playback.ended",
        /// Speak to one participant started.
        ConferenceParticipantSpeakStarted => "conference.participant.speak.started",
        /// Speak to one participant ended.
        ConferenceParticipantSpeakEnded => "conference.participant.speak.ended",
        /// Conference-wide playback started.
        ConferencePlaybackStarted => "conference.playback.started",
        /// Conference-wide playback ended.
        ConferencePlaybackEnded => "conference.playback.ended",
        /// Conference-wide speak started.
        ConferenceSpeakStarted => "conference.speak.started",
        /// Conference-wide speak ended.
        ConferenceSpeakEnded => "conference.speak.ended",
        /// A conference recording was saved.
        ConferenceRecordingSaved => "conference.recording.saved",
    }
}

/// The typed payload of an [`Event`], dispatched on
/// [`event_type`](Event::event_type).
///
/// Variants exist only for product features that are enabled; everything else
/// (including payloads newer than this SDK version, and typed payloads that
/// failed to parse due to upstream drift) lands in [`Other`](Self::Other)
/// with the raw JSON preserved — nothing is ever lost. When `payload` is
/// `Other` but `event_type` is a known variant, the JSON didn't match the
/// expected shape; please file an issue with the payload.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum EventPayload {
    /// An inbound message ([`EventType::MessageReceived`]).
    #[cfg(feature = "messaging")]
    #[cfg_attr(docsrs, doc(cfg(feature = "messaging")))]
    MessageReceived(crate::messaging::Message),
    /// Outbound message accepted by the carrier ([`EventType::MessageSent`]).
    #[cfg(feature = "messaging")]
    #[cfg_attr(docsrs, doc(cfg(feature = "messaging")))]
    MessageSent(crate::messaging::Message),
    /// Outbound message reached a final state ([`EventType::MessageFinalized`]).
    #[cfg(feature = "messaging")]
    #[cfg_attr(docsrs, doc(cfg(feature = "messaging")))]
    MessageFinalized(crate::messaging::Message),
    /// An incoming call arrived / an outgoing leg was created
    /// ([`EventType::CallInitiated`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallInitiated(crate::calls::events::CallInitiated),
    /// The call was answered ([`EventType::CallAnswered`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallAnswered(crate::calls::events::CallAnswered),
    /// The call ended ([`EventType::CallHangup`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallHangup(crate::calls::events::CallHangup),
    /// The call was bridged ([`EventType::CallBridged`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallBridged(crate::calls::events::CallBridged),
    /// A DTMF digit arrived ([`EventType::CallDtmfReceived`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallDtmfReceived(crate::calls::events::CallDtmfReceived),
    /// Digit collection finished ([`EventType::CallGatherEnded`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallGatherEnded(crate::calls::events::CallGatherEnded),
    /// TTS playback began ([`EventType::CallSpeakStarted`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallSpeakStarted(crate::calls::events::CallSpeakStarted),
    /// TTS playback finished ([`EventType::CallSpeakEnded`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallSpeakEnded(crate::calls::events::CallSpeakEnded),
    /// Audio playback began ([`EventType::CallPlaybackStarted`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallPlaybackStarted(crate::calls::events::CallPlaybackStarted),
    /// Audio playback finished ([`EventType::CallPlaybackEnded`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallPlaybackEnded(crate::calls::events::CallPlaybackEnded),
    /// A recording is ready ([`EventType::CallRecordingSaved`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallRecordingSaved(crate::calls::events::CallRecordingSaved),
    /// Answering-machine detection finished
    /// ([`EventType::CallMachineDetectionEnded`] and its premium variant).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallMachineDetectionEnded(crate::calls::events::CallMachineDetectionEnded),
    /// The call joined a queue ([`EventType::CallEnqueued`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallEnqueued(crate::calls::events::CallEnqueued),
    /// The call left a queue ([`EventType::CallDequeued`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallDequeued(crate::calls::events::CallDequeued),
    /// A conference was created ([`EventType::ConferenceCreated`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    ConferenceCreated(crate::calls::events::ConferenceEvent),
    /// A conference ended ([`EventType::ConferenceEnded`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    ConferenceEnded(crate::calls::events::ConferenceEvent),
    /// A participant joined ([`EventType::ConferenceParticipantJoined`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    ConferenceParticipantJoined(crate::calls::events::ConferenceEvent),
    /// A participant left ([`EventType::ConferenceParticipantLeft`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    ConferenceParticipantLeft(crate::calls::events::ConferenceEvent),
    /// A conference recording is ready ([`EventType::ConferenceRecordingSaved`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    ConferenceRecordingSaved(crate::calls::events::ConferenceRecordingSaved),
    /// Untyped payload: an event type without a typed variant (or with its
    /// product feature disabled), or a payload that failed to parse.
    Other(serde_json::Value),
}

#[derive(serde::Deserialize)]
struct Envelope {
    data: EventData,
    meta: Option<DeliveryMeta>,
}

#[derive(serde::Deserialize)]
struct EventData {
    event_type: String,
    id: String,
    occurred_at: chrono::DateTime<chrono::Utc>,
    #[serde(default)]
    payload: serde_json::Value,
}

impl Event {
    /// Parse the raw body of a webhook delivery
    /// (`{"data": {…}, "meta": {…}}`) into a typed event.
    ///
    /// Prefer [`Verifier::unwrap`](super::Verifier::unwrap), which verifies
    /// the signature first.
    pub fn from_json(raw: &[u8]) -> Result<Event, WebhookError> {
        let envelope: Envelope = serde_json::from_slice(raw)?;
        let event_type = EventType::from(envelope.data.event_type.as_str());
        let payload = dispatch(&event_type, envelope.data.payload);
        Ok(Event {
            id: envelope.data.id,
            event_type,
            occurred_at: envelope.data.occurred_at,
            payload,
            meta: envelope.meta,
        })
    }
}

fn dispatch(event_type: &EventType, raw: serde_json::Value) -> EventPayload {
    match event_type {
        #[cfg(feature = "messaging")]
        EventType::MessageReceived => parse_or_other(raw, EventPayload::MessageReceived),
        #[cfg(feature = "messaging")]
        EventType::MessageSent => parse_or_other(raw, EventPayload::MessageSent),
        #[cfg(feature = "messaging")]
        EventType::MessageFinalized => parse_or_other(raw, EventPayload::MessageFinalized),
        #[cfg(feature = "calls")]
        EventType::CallInitiated => parse_or_other(raw, EventPayload::CallInitiated),
        #[cfg(feature = "calls")]
        EventType::CallAnswered => parse_or_other(raw, EventPayload::CallAnswered),
        #[cfg(feature = "calls")]
        EventType::CallHangup => parse_or_other(raw, EventPayload::CallHangup),
        #[cfg(feature = "calls")]
        EventType::CallBridged => parse_or_other(raw, EventPayload::CallBridged),
        #[cfg(feature = "calls")]
        EventType::CallDtmfReceived => parse_or_other(raw, EventPayload::CallDtmfReceived),
        #[cfg(feature = "calls")]
        EventType::CallGatherEnded => parse_or_other(raw, EventPayload::CallGatherEnded),
        #[cfg(feature = "calls")]
        EventType::CallSpeakStarted => parse_or_other(raw, EventPayload::CallSpeakStarted),
        #[cfg(feature = "calls")]
        EventType::CallSpeakEnded => parse_or_other(raw, EventPayload::CallSpeakEnded),
        #[cfg(feature = "calls")]
        EventType::CallPlaybackStarted => parse_or_other(raw, EventPayload::CallPlaybackStarted),
        #[cfg(feature = "calls")]
        EventType::CallPlaybackEnded => parse_or_other(raw, EventPayload::CallPlaybackEnded),
        #[cfg(feature = "calls")]
        EventType::CallRecordingSaved => parse_or_other(raw, EventPayload::CallRecordingSaved),
        #[cfg(feature = "calls")]
        EventType::CallMachineDetectionEnded | EventType::CallMachinePremiumDetectionEnded => {
            parse_or_other(raw, EventPayload::CallMachineDetectionEnded)
        }
        #[cfg(feature = "calls")]
        EventType::CallEnqueued => parse_or_other(raw, EventPayload::CallEnqueued),
        #[cfg(feature = "calls")]
        EventType::CallDequeued => parse_or_other(raw, EventPayload::CallDequeued),
        #[cfg(feature = "calls")]
        EventType::ConferenceCreated => parse_or_other(raw, EventPayload::ConferenceCreated),
        #[cfg(feature = "calls")]
        EventType::ConferenceEnded => parse_or_other(raw, EventPayload::ConferenceEnded),
        #[cfg(feature = "calls")]
        EventType::ConferenceParticipantJoined => {
            parse_or_other(raw, EventPayload::ConferenceParticipantJoined)
        }
        #[cfg(feature = "calls")]
        EventType::ConferenceParticipantLeft => {
            parse_or_other(raw, EventPayload::ConferenceParticipantLeft)
        }
        #[cfg(feature = "calls")]
        EventType::ConferenceRecordingSaved => {
            parse_or_other(raw, EventPayload::ConferenceRecordingSaved)
        }
        _ => EventPayload::Other(raw),
    }
}

/// Parse into the typed payload; degrade to `Other` (raw preserved) if the
/// shape doesn't match — deployed handlers must survive upstream spec drift.
fn parse_or_other<T: serde::de::DeserializeOwned>(
    raw: serde_json::Value,
    wrap: fn(T) -> EventPayload,
) -> EventPayload {
    match serde_json::from_value::<T>(raw.clone()) {
        Ok(v) => wrap(v),
        Err(_e) => {
            #[cfg(feature = "tracing")]
            tracing::warn!(
                error = %_e,
                "telnyx: typed webhook payload failed to parse; degrading to EventPayload::Other"
            );
            EventPayload::Other(raw)
        }
    }
}
