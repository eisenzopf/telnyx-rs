//! SIP trunking: credential/FQDN/IP connections, outbound voice profiles,
//! and on-demand telephony credentials.
//!
//! Entry points: [`Client::credential_connections`](crate::Client::credential_connections),
//! [`Client::fqdn_connections`](crate::Client::fqdn_connections),
//! [`Client::ip_connections`](crate::Client::ip_connections),
//! [`Client::outbound_voice_profiles`](crate::Client::outbound_voice_profiles),
//! [`Client::telephony_credentials`](crate::Client::telephony_credentials).
//!
//! The minimal outbound-trunking setup: create an outbound voice profile,
//! then a credential connection that references it:
//!
//! ```no_run
//! # async fn demo() -> Result<(), telnyx::Error> {
//! use telnyx::sip::{
//!     ConnectionOutbound, CredentialConnectionParams, OutboundVoiceProfileParams,
//! };
//!
//! let client = telnyx::Client::from_env()?;
//!
//! let profile = client
//!     .outbound_voice_profiles()
//!     .create(OutboundVoiceProfileParams::new("prod-outbound"))
//!     .await?;
//!
//! let connection = client
//!     .credential_connections()
//!     .create(CredentialConnectionParams {
//!         outbound: Some(ConnectionOutbound {
//!             outbound_voice_profile_id: profile.id.clone(),
//!             ..Default::default()
//!         }),
//!         ..CredentialConnectionParams::new("myuser42", "s3cret-s3cret", "prod-trunk")
//!     })
//!     .await?;
//! println!("SIP trunk ready: {:?}", connection.id);
//! # Ok(())
//! # }
//! ```

mod models;
mod params;

pub use models::{
    ConnectionInbound, ConnectionOutbound, CredentialConnection, FqdnConnection, IpConnection,
    OutboundVoiceProfile, SimultaneousRinging, TelephonyCredential,
};
pub use params::{
    CreateTelephonyCredentialParams, CredentialConnectionParams, FqdnConnectionParams,
    IpConnectionParams, ListConnectionsParams, ListOutboundVoiceProfilesParams,
    ListTelephonyCredentialsParams, OutboundVoiceProfileParams,
};

use crate::pagination::{ListResponse, stream_pages};
use crate::transport::{ApiRequest, Extract, pct};
use crate::{Client, Error};
use futures_util::Stream;
use std::future::IntoFuture;

macro_rules! connection_resource {
    (
        $(#[$meta:meta])*
        $Handle:ident, $accessor:literal, $path:literal, $Model:ident, $Params:ident
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug)]
        pub struct $Handle<'a> {
            pub(crate) client: &'a Client,
        }

        impl<'a> $Handle<'a> {
            /// List connections — one page.
            ///
            #[doc = concat!("`GET ", $path, "`")]
            pub fn list(
                &self,
                params: ListConnectionsParams,
            ) -> ApiRequest<'a, ListResponse<$Model>> {
                self.client.op_body(http::Method::GET, $path).query(&params)
            }

            /// All connections across every page, as a stream.
            pub fn list_stream(
                &self,
                params: ListConnectionsParams,
            ) -> impl Stream<Item = Result<$Model, Error>> + 'a {
                let this = *self;
                stream_pages(params, move |p| this.list(p).into_future())
            }

            /// Create a connection.
            ///
            #[doc = concat!("`POST ", $path, "`")]
            pub fn create(&self, params: $Params) -> ApiRequest<'a, $Model> {
                self.client.op_data(http::Method::POST, $path).json(&params)
            }

            /// Retrieve a connection.
            ///
            #[doc = concat!("`GET ", $path, "/{id}`")]
            pub fn get(&self, id: &str) -> ApiRequest<'a, $Model> {
                self.client
                    .op_data(http::Method::GET, format!("{}/{}", $path, pct(id)))
            }

            /// Update a connection (send only what changes).
            ///
            #[doc = concat!("`PATCH ", $path, "/{id}`")]
            pub fn update(&self, id: &str, params: $Params) -> ApiRequest<'a, $Model> {
                self.client
                    .op_data(http::Method::PATCH, format!("{}/{}", $path, pct(id)))
                    .json(&params)
            }

            /// Delete a connection; returns the deleted resource.
            ///
            #[doc = concat!("`DELETE ", $path, "/{id}`")]
            pub fn delete(&self, id: &str) -> ApiRequest<'a, $Model> {
                self.client
                    .op_data(http::Method::DELETE, format!("{}/{}", $path, pct(id)))
            }
        }
    };
}

connection_resource!(
    /// Manage credential (username/password) SIP connections. Obtained from
    /// [`Client::credential_connections`](crate::Client::credential_connections).
    CredentialConnections,
    "credential_connections",
    "/credential_connections",
    CredentialConnection,
    CredentialConnectionParams
);

connection_resource!(
    /// Manage FQDN (DNS-based) SIP connections. Obtained from
    /// [`Client::fqdn_connections`](crate::Client::fqdn_connections).
    FqdnConnections,
    "fqdn_connections",
    "/fqdn_connections",
    FqdnConnection,
    FqdnConnectionParams
);

connection_resource!(
    /// Manage IP-authenticated SIP connections. Obtained from
    /// [`Client::ip_connections`](crate::Client::ip_connections).
    IpConnections,
    "ip_connections",
    "/ip_connections",
    IpConnection,
    IpConnectionParams
);

/// Manage outbound voice profiles. Obtained from
/// [`Client::outbound_voice_profiles`](crate::Client::outbound_voice_profiles).
#[derive(Clone, Copy, Debug)]
pub struct OutboundVoiceProfiles<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> OutboundVoiceProfiles<'a> {
    /// List profiles — one page.
    ///
    /// `GET /outbound_voice_profiles`
    pub fn list(
        &self,
        params: ListOutboundVoiceProfilesParams,
    ) -> ApiRequest<'a, ListResponse<OutboundVoiceProfile>> {
        self.client
            .op_body(http::Method::GET, "/outbound_voice_profiles")
            .query(&params)
    }

    /// All profiles across every page, as a stream.
    pub fn list_stream(
        &self,
        params: ListOutboundVoiceProfilesParams,
    ) -> impl Stream<Item = Result<OutboundVoiceProfile, Error>> + 'a {
        let this = *self;
        stream_pages(params, move |p| this.list(p).into_future())
    }

    /// Create a profile.
    ///
    /// `POST /outbound_voice_profiles`
    pub fn create(
        &self,
        params: OutboundVoiceProfileParams,
    ) -> ApiRequest<'a, OutboundVoiceProfile> {
        self.client
            .op_data(http::Method::POST, "/outbound_voice_profiles")
            .json(&params)
    }

    /// Retrieve a profile.
    ///
    /// `GET /outbound_voice_profiles/{id}`
    pub fn get(&self, id: &str) -> ApiRequest<'a, OutboundVoiceProfile> {
        self.client.op_data(
            http::Method::GET,
            format!("/outbound_voice_profiles/{}", pct(id)),
        )
    }

    /// Update a profile.
    ///
    /// `PATCH /outbound_voice_profiles/{id}`
    pub fn update(
        &self,
        id: &str,
        params: OutboundVoiceProfileParams,
    ) -> ApiRequest<'a, OutboundVoiceProfile> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/outbound_voice_profiles/{}", pct(id)),
            )
            .json(&params)
    }

    /// Delete a profile; returns the deleted resource.
    ///
    /// `DELETE /outbound_voice_profiles/{id}`
    pub fn delete(&self, id: &str) -> ApiRequest<'a, OutboundVoiceProfile> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/outbound_voice_profiles/{}", pct(id)),
        )
    }
}

/// Manage on-demand telephony credentials (for WebRTC and dynamic SIP
/// endpoints). Obtained from
/// [`Client::telephony_credentials`](crate::Client::telephony_credentials).
#[derive(Clone, Copy, Debug)]
pub struct TelephonyCredentials<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> TelephonyCredentials<'a> {
    /// List credentials — one page.
    ///
    /// `GET /telephony_credentials`
    pub fn list(
        &self,
        params: ListTelephonyCredentialsParams,
    ) -> ApiRequest<'a, ListResponse<TelephonyCredential>> {
        self.client
            .op_body(http::Method::GET, "/telephony_credentials")
            .query(&params)
    }

    /// All credentials across every page, as a stream.
    pub fn list_stream(
        &self,
        params: ListTelephonyCredentialsParams,
    ) -> impl Stream<Item = Result<TelephonyCredential, Error>> + 'a {
        let this = *self;
        stream_pages(params, move |p| this.list(p).into_future())
    }

    /// Create credentials on a credential connection.
    ///
    /// `POST /telephony_credentials`
    pub fn create(
        &self,
        params: CreateTelephonyCredentialParams,
    ) -> ApiRequest<'a, TelephonyCredential> {
        self.client
            .op_data(http::Method::POST, "/telephony_credentials")
            .json(&params)
    }

    /// Retrieve a credential.
    ///
    /// `GET /telephony_credentials/{id}`
    pub fn get(&self, id: &str) -> ApiRequest<'a, TelephonyCredential> {
        self.client.op_data(
            http::Method::GET,
            format!("/telephony_credentials/{}", pct(id)),
        )
    }

    /// Delete a credential; returns the deleted resource.
    ///
    /// `DELETE /telephony_credentials/{id}`
    pub fn delete(&self, id: &str) -> ApiRequest<'a, TelephonyCredential> {
        self.client.op_data(
            http::Method::DELETE,
            format!("/telephony_credentials/{}", pct(id)),
        )
    }

    /// Create a short-lived access token (JWT) for the credential — what a
    /// WebRTC client uses to authenticate. Note: the API returns the token as
    /// plain text, not JSON.
    ///
    /// `POST /telephony_credentials/{id}/token`
    pub async fn create_token(&self, id: &str) -> Result<String, Error> {
        let raw = self
            .client
            .op::<String>(
                http::Method::POST,
                format!("/telephony_credentials/{}/token", pct(id)),
                Extract::Body,
            )
            .send_raw()
            .await?;
        Ok(String::from_utf8_lossy(&raw.body).into_owned())
    }
}
