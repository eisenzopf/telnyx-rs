//! Detail records: billed usage records (CDRs/MDRs) across every product.
//!
//! Entry point: [`Client::detail_records`](crate::Client::detail_records).
//!
//! ```no_run
//! # async fn demo() -> Result<(), telnyx::Error> {
//! use telnyx::reporting::{DetailRecordType, ListDetailRecordsParams};
//!
//! let client = telnyx::Client::from_env()?;
//! let page = client
//!     .detail_records()
//!     .list(ListDetailRecordsParams {
//!         filter_date_range: Some("last_7_days".into()),
//!         ..ListDetailRecordsParams::of_type(DetailRecordType::Messaging)
//!     })
//!     // Record-type-specific filters go through query_pair:
//!     .query_pair("filter[status]", "delivered")
//!     .await?;
//! println!("{} record(s)", page.data.len());
//! # Ok(())
//! # }
//! ```

use crate::pagination::{ListResponse, stream_pages};
use crate::transport::ApiRequest;
use crate::{Client, Error, impl_page_params, open_enum};
use futures_util::Stream;
use std::future::IntoFuture;

open_enum! {
    /// Which product's detail records to search.
    pub enum DetailRecordType {
        /// SMS/MMS message records.
        Messaging => "messaging",
        /// Call Control records.
        CallControl => "call-control",
        /// SIP trunking call records.
        SipTrunking => "sip-trunking",
        /// Conference records.
        Conference => "conference",
        /// Conference participant records.
        ConferenceParticipant => "conference-participant",
        /// Answering-machine detection usage.
        Amd => "amd",
        /// Fax records.
        Fax => "fax",
        /// Verify (2FA) usage.
        Verify => "verify",
        /// WebRTC usage.
        Webrtc => "webrtc",
        /// Wireless data usage.
        Wireless => "wireless",
        /// Call recording usage.
        Recording => "recording",
        /// Media streaming usage.
        MediaStreaming => "media-streaming",
        /// Media storage usage.
        MediaStorage => "media_storage",
        /// Speech-to-text usage.
        Stt => "stt",
        /// Text-to-speech usage.
        Tts => "tts",
        /// Noise suppression usage.
        NoiseSuppression => "noise-suppression",
        /// SIPREC client usage.
        SiprecClient => "siprec-client",
        /// AI inference usage.
        Inference => "inference",
        /// AI speech-to-text inference usage.
        InferenceSpeechToText => "inference-speech-to-text",
        /// AI embedding usage.
        Embedding => "embedding",
        /// AI voice assistant usage.
        AiVoiceAssistant => "ai-voice-assistant",
    }
}

/// One usage record. Shapes differ per
/// [`record_type`](Self::record_type) — the remaining fields are exposed
/// raw in [`fields`](Self::fields).
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct DetailRecord {
    /// Which product produced this record.
    pub record_type: Option<String>,
    /// All record fields (product-specific shape; see the Telnyx debugging
    /// docs for each record type).
    #[serde(flatten)]
    pub fields: serde_json::Map<String, serde_json::Value>,
}

/// Query for [`DetailRecords::list`](DetailRecords::list)
/// (`GET /detail_records`).
///
/// `filter[record_type]` is required by the API. Record-type-specific
/// filters (e.g. `filter[status]`, `filter[cld]`) aren't statically typed —
/// chain [`query_pair`](crate::ApiRequest::query_pair) for those.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListDetailRecordsParams {
    /// Which product's records to search. Required.
    #[serde(
        rename = "filter[record_type]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_record_type: Option<DetailRecordType>,
    /// Preset time window: `today`, `yesterday`, `this_week`, `this_month`,
    /// `last_2_days`, `last_7_days`, `last_30_days`, `last_90_days`, …
    #[serde(rename = "filter[date_range]", skip_serializing_if = "Option::is_none")]
    pub filter_date_range: Option<String>,
    /// Page number (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<u32>,
    /// Page size. Server default 20, maximum 50.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// Sort keys (e.g. `created_at`, `-created_at`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<Vec<String>>,
}
impl_page_params!(ListDetailRecordsParams);

impl ListDetailRecordsParams {
    /// Search records of the given product type.
    pub fn of_type(record_type: DetailRecordType) -> Self {
        Self {
            filter_record_type: Some(record_type),
            ..Default::default()
        }
    }
}

/// Search usage detail records. Obtained from
/// [`Client::detail_records`](crate::Client::detail_records).
#[derive(Clone, Copy, Debug)]
pub struct DetailRecords<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> DetailRecords<'a> {
    /// Search detail records — one page.
    ///
    /// `GET /detail_records`
    pub fn list(
        &self,
        params: ListDetailRecordsParams,
    ) -> ApiRequest<'a, ListResponse<DetailRecord>> {
        self.client
            .op_body(http::Method::GET, "/detail_records")
            .query(&params)
    }

    /// All matching records across every page, as a stream.
    pub fn list_stream(
        &self,
        params: ListDetailRecordsParams,
    ) -> impl Stream<Item = Result<DetailRecord, Error>> + 'a {
        let this = *self;
        stream_pages(params, move |p| this.list(p).into_future())
    }
}
