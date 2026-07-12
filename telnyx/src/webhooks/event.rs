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
    /// When the event occurred (RFC 3339, or Telnyx's naive-UTC variant).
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
        // -- Fax -----------------------------------------------------------
        /// A fax was accepted and queued.
        FaxQueued => "fax.queued",
        /// The fax document was downloaded and converted.
        FaxMediaProcessed => "fax.media.processed",
        /// Fax transmission started.
        FaxSendingStarted => "fax.sending.started",
        /// The fax was delivered.
        FaxDelivered => "fax.delivered",
        /// The fax failed.
        FaxFailed => "fax.failed",
        // -- Porting / hosted numbers (payloads not yet typed) ---------------
        /// A porting order was deleted.
        PortingOrderDeleted => "porting_order.deleted",
        /// A porting order's LOA was regenerated.
        PortingOrderLoaUpdated => "porting_order.loa_updated",
        /// A porting order's messaging capability changed.
        PortingOrderMessagingChanged => "porting_order.messaging_changed",
        /// A comment was added to a porting order.
        PortingOrderNewComment => "porting_order.new_comment",
        /// A porting order's sharing token expired.
        PortingOrderSharingTokenExpired => "porting_order.sharing_token_expired",
        /// A porting order was split.
        PortingOrderSplit => "porting_order.split",
        /// A porting order changed status.
        PortingOrderStatusChanged => "porting_order.status_changed",
        /// A port-out request's FOC date changed.
        PortoutFocDateChanged => "portout.foc_date_changed",
        /// A comment was added to a port-out request.
        PortoutNewComment => "portout.new_comment",
        /// A port-out request changed status.
        PortoutStatusChanged => "portout.status_changed",
        /// A hosted-messaging order was created.
        HostedNumbersOrderCreated => "messaging_hosted_numbers_orders.created",
        /// A hosted-messaging order was updated.
        HostedNumbersOrderUpdated => "messaging_hosted_numbers_orders.updated",
        /// A hosted-messaging order was deleted.
        HostedNumbersOrderDeleted => "messaging_hosted_numbers_orders.deleted",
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
    /// Call billing data ([`EventType::CallCost`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallCost(crate::calls::events::CallCost),
    /// The call was put on hold ([`EventType::CallHold`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallHold(crate::calls::events::CallEventBase),
    /// The call was taken off hold ([`EventType::CallUnhold`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallUnhold(crate::calls::events::CallEventBase),
    /// Media forking started ([`EventType::CallForkStarted`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallForkStarted(crate::calls::events::CallForkEvent),
    /// Media forking stopped ([`EventType::CallForkStopped`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallForkStopped(crate::calls::events::CallForkEvent),
    /// SIP REFER initiated ([`EventType::CallReferStarted`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallReferStarted(crate::calls::events::CallReferEvent),
    /// SIP REFER completed ([`EventType::CallReferCompleted`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallReferCompleted(crate::calls::events::CallReferEvent),
    /// SIP REFER failed ([`EventType::CallReferFailed`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallReferFailed(crate::calls::events::CallReferEvent),
    /// Live transcription text ([`EventType::CallTranscription`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallTranscription(crate::calls::events::CallTranscription),
    /// Answering-machine greeting analysis finished
    /// ([`EventType::CallMachineGreetingEnded`] and its premium variant).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    CallMachineGreetingEnded(crate::calls::events::CallMachineDetectionEnded),
    /// Media streaming started ([`EventType::StreamingStarted`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    StreamingStarted(crate::calls::events::StreamingEvent),
    /// Media streaming stopped ([`EventType::StreamingStopped`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    StreamingStopped(crate::calls::events::StreamingEvent),
    /// Media streaming failed ([`EventType::StreamingFailed`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    StreamingFailed(crate::calls::events::StreamingEvent),
    /// SIPREC session started ([`EventType::SiprecStarted`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    SiprecStarted(crate::calls::events::SiprecEvent),
    /// SIPREC session stopped ([`EventType::SiprecStopped`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    SiprecStopped(crate::calls::events::SiprecEvent),
    /// SIPREC session failed ([`EventType::SiprecFailed`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    SiprecFailed(crate::calls::events::SiprecEvent),
    /// Conference-wide playback started ([`EventType::ConferencePlaybackStarted`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    ConferencePlaybackStarted(crate::calls::events::ConferenceMediaEvent),
    /// Conference-wide playback ended ([`EventType::ConferencePlaybackEnded`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    ConferencePlaybackEnded(crate::calls::events::ConferenceMediaEvent),
    /// Conference-wide speak started ([`EventType::ConferenceSpeakStarted`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    ConferenceSpeakStarted(crate::calls::events::ConferenceMediaEvent),
    /// Conference-wide speak ended ([`EventType::ConferenceSpeakEnded`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    ConferenceSpeakEnded(crate::calls::events::ConferenceMediaEvent),
    /// The speaking floor changed ([`EventType::ConferenceFloorChanged`]).
    #[cfg(feature = "calls")]
    #[cfg_attr(docsrs, doc(cfg(feature = "calls")))]
    ConferenceFloorChanged(crate::calls::events::ConferenceEvent),
    /// A fax was queued ([`EventType::FaxQueued`]).
    #[cfg(feature = "fax")]
    #[cfg_attr(docsrs, doc(cfg(feature = "fax")))]
    FaxQueued(crate::fax::FaxEvent),
    /// A fax document was processed ([`EventType::FaxMediaProcessed`]).
    #[cfg(feature = "fax")]
    #[cfg_attr(docsrs, doc(cfg(feature = "fax")))]
    FaxMediaProcessed(crate::fax::FaxEvent),
    /// Fax transmission started ([`EventType::FaxSendingStarted`]).
    #[cfg(feature = "fax")]
    #[cfg_attr(docsrs, doc(cfg(feature = "fax")))]
    FaxSendingStarted(crate::fax::FaxEvent),
    /// A fax was delivered ([`EventType::FaxDelivered`]).
    #[cfg(feature = "fax")]
    #[cfg_attr(docsrs, doc(cfg(feature = "fax")))]
    FaxDelivered(crate::fax::FaxEvent),
    /// A fax failed ([`EventType::FaxFailed`]).
    #[cfg(feature = "fax")]
    #[cfg_attr(docsrs, doc(cfg(feature = "fax")))]
    FaxFailed(crate::fax::FaxEvent),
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
    #[serde(deserialize_with = "crate::types::de_datetime")]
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
        #[cfg(feature = "calls")]
        EventType::CallCost => parse_or_other(raw, EventPayload::CallCost),
        #[cfg(feature = "calls")]
        EventType::CallHold => parse_or_other(raw, EventPayload::CallHold),
        #[cfg(feature = "calls")]
        EventType::CallUnhold => parse_or_other(raw, EventPayload::CallUnhold),
        #[cfg(feature = "calls")]
        EventType::CallForkStarted => parse_or_other(raw, EventPayload::CallForkStarted),
        #[cfg(feature = "calls")]
        EventType::CallForkStopped => parse_or_other(raw, EventPayload::CallForkStopped),
        #[cfg(feature = "calls")]
        EventType::CallReferStarted => parse_or_other(raw, EventPayload::CallReferStarted),
        #[cfg(feature = "calls")]
        EventType::CallReferCompleted => parse_or_other(raw, EventPayload::CallReferCompleted),
        #[cfg(feature = "calls")]
        EventType::CallReferFailed => parse_or_other(raw, EventPayload::CallReferFailed),
        #[cfg(feature = "calls")]
        EventType::CallTranscription => parse_or_other(raw, EventPayload::CallTranscription),
        #[cfg(feature = "calls")]
        EventType::CallMachineGreetingEnded | EventType::CallMachinePremiumGreetingEnded => {
            parse_or_other(raw, EventPayload::CallMachineGreetingEnded)
        }
        #[cfg(feature = "calls")]
        EventType::StreamingStarted => parse_or_other(raw, EventPayload::StreamingStarted),
        #[cfg(feature = "calls")]
        EventType::StreamingStopped => parse_or_other(raw, EventPayload::StreamingStopped),
        #[cfg(feature = "calls")]
        EventType::StreamingFailed => parse_or_other(raw, EventPayload::StreamingFailed),
        #[cfg(feature = "calls")]
        EventType::SiprecStarted => parse_or_other(raw, EventPayload::SiprecStarted),
        #[cfg(feature = "calls")]
        EventType::SiprecStopped => parse_or_other(raw, EventPayload::SiprecStopped),
        #[cfg(feature = "calls")]
        EventType::SiprecFailed => parse_or_other(raw, EventPayload::SiprecFailed),
        #[cfg(feature = "calls")]
        EventType::ConferencePlaybackStarted => {
            parse_or_other(raw, EventPayload::ConferencePlaybackStarted)
        }
        #[cfg(feature = "calls")]
        EventType::ConferencePlaybackEnded => {
            parse_or_other(raw, EventPayload::ConferencePlaybackEnded)
        }
        #[cfg(feature = "calls")]
        EventType::ConferenceSpeakStarted => {
            parse_or_other(raw, EventPayload::ConferenceSpeakStarted)
        }
        #[cfg(feature = "calls")]
        EventType::ConferenceSpeakEnded => parse_or_other(raw, EventPayload::ConferenceSpeakEnded),
        #[cfg(feature = "calls")]
        EventType::ConferenceFloorChanged => {
            parse_or_other(raw, EventPayload::ConferenceFloorChanged)
        }
        #[cfg(feature = "fax")]
        EventType::FaxQueued => parse_or_other(raw, EventPayload::FaxQueued),
        #[cfg(feature = "fax")]
        EventType::FaxMediaProcessed => parse_or_other(raw, EventPayload::FaxMediaProcessed),
        #[cfg(feature = "fax")]
        EventType::FaxSendingStarted => parse_or_other(raw, EventPayload::FaxSendingStarted),
        #[cfg(feature = "fax")]
        EventType::FaxDelivered => parse_or_other(raw, EventPayload::FaxDelivered),
        #[cfg(feature = "fax")]
        EventType::FaxFailed => parse_or_other(raw, EventPayload::FaxFailed),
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
