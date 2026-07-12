//! Media storage: upload documents/audio by URL and reference them by
//! `media_name` in playback, fax, and hold-music commands.
//!
//! Entry point: [`Client::media`](crate::Client::media).
//!
//! ```no_run
//! # async fn demo() -> Result<(), telnyx::Error> {
//! use telnyx::storage::UploadMediaParams;
//!
//! let client = telnyx::Client::from_env()?;
//! client
//!     .media()
//!     .upload(UploadMediaParams {
//!         media_name: Some("welcome-prompt".into()),
//!         ..UploadMediaParams::from_url("https://example.com/welcome.mp3")
//!     })
//!     .await?;
//! // …later: PlaybackStartParams { media_name: Some("welcome-prompt".into()), … }
//! # Ok(())
//! # }
//! ```

use crate::pagination::ListResponse;
use crate::transport::{ApiRequest, pct};
use crate::{Client, Error};

/// A stored media object.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct MediaResource {
    /// The name used to reference this media in commands.
    pub media_name: Option<String>,
    /// MIME type detected at upload.
    pub content_type: Option<String>,
    /// When the media expires (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Creation time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Body for [`Media::upload`](Media::upload) (`POST /media`). Telnyx fetches
/// the document from `media_url` — see [`UploadMediaParams::from_url`].
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct UploadMediaParams {
    /// Where Telnyx downloads the media from. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_url: Option<String>,
    /// The name to reference it by (auto-generated when omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_name: Option<String>,
    /// Seconds until the media expires.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttl_secs: Option<i64>,
}

impl UploadMediaParams {
    /// Upload by URL.
    pub fn from_url(media_url: impl Into<String>) -> Self {
        Self {
            media_url: Some(media_url.into()),
            ..Default::default()
        }
    }
}

/// Manage stored media. Obtained from [`Client::media`](crate::Client::media).
#[derive(Clone, Copy, Debug)]
pub struct Media<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> Media<'a> {
    /// Upload media by URL.
    ///
    /// `POST /media`
    pub fn upload(&self, params: UploadMediaParams) -> ApiRequest<'a, MediaResource> {
        self.client
            .op_data(http::Method::POST, "/media")
            .json(&params)
    }

    /// List stored media. Optionally filter by content type via
    /// `.query_pair("filter[content_type][]", "audio/mpeg")`.
    ///
    /// `GET /media`
    pub fn list(&self) -> ApiRequest<'a, ListResponse<MediaResource>> {
        self.client.op_body(http::Method::GET, "/media")
    }

    /// Retrieve a stored media object's metadata.
    ///
    /// `GET /media/{media_name}`
    pub fn get(&self, media_name: &str) -> ApiRequest<'a, MediaResource> {
        self.client
            .op_data(http::Method::GET, format!("/media/{}", pct(media_name)))
    }

    /// Replace a stored media object (re-download from `media_url` and/or
    /// change its TTL).
    ///
    /// `PUT /media/{media_name}`
    pub fn update(
        &self,
        media_name: &str,
        params: UploadMediaParams,
    ) -> ApiRequest<'a, MediaResource> {
        self.client
            .op_data(http::Method::PUT, format!("/media/{}", pct(media_name)))
            .json(&params)
    }

    /// Delete a stored media object.
    ///
    /// `DELETE /media/{media_name}`
    pub fn delete(&self, media_name: &str) -> ApiRequest<'a, ()> {
        self.client
            .op_empty(http::Method::DELETE, format!("/media/{}", pct(media_name)))
    }

    /// Download a stored media object's bytes.
    ///
    /// `GET /media/{media_name}/download`
    pub async fn download(&self, media_name: &str) -> Result<bytes::Bytes, Error> {
        let raw = self
            .client
            .op::<()>(
                http::Method::GET,
                format!("/media/{}/download", pct(media_name)),
                crate::transport::Extract::Body,
            )
            .send_raw()
            .await?;
        Ok(raw.body)
    }
}
