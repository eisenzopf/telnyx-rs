//! Phone numbers: search inventory, order, reserve, and configure numbers.
//!
//! Entry points: [`Client::available_phone_numbers`](crate::Client::available_phone_numbers),
//! [`Client::number_orders`](crate::Client::number_orders),
//! [`Client::number_reservations`](crate::Client::number_reservations), and
//! [`Client::phone_numbers`](crate::Client::phone_numbers).
//!
//! The purchase flow: **search** available inventory, optionally **reserve**
//! the winners, then **order** them:
//!
//! ```no_run
//! # async fn demo() -> Result<(), telnyx::Error> {
//! use telnyx::numbers::{
//!     CreateNumberOrderParams, NumberFeatureName, SearchAvailablePhoneNumbersParams,
//! };
//!
//! let client = telnyx::Client::from_env()?;
//!
//! let found = client
//!     .available_phone_numbers()
//!     .list(SearchAvailablePhoneNumbersParams {
//!         filter_limit: Some(5),
//!         ..SearchAvailablePhoneNumbersParams::in_country(
//!             "US",
//!             [NumberFeatureName::Sms, NumberFeatureName::Voice],
//!         )
//!     })
//!     .await?;
//!
//! if let Some(number) = found.data.first().and_then(|n| n.phone_number.clone()) {
//!     let order = client
//!         .number_orders()
//!         .create(CreateNumberOrderParams::for_numbers([number]))
//!         .await?;
//!     println!("order {:?}: {:?}", order.id, order.status);
//! }
//! # Ok(())
//! # }
//! ```

mod models;
mod params;

pub use models::{
    AvailablePhoneNumber, CallForwardingSettings, CallRecordingSettings, CnamListingSettings,
    CostInformation, EmergencySettings, MediaFeatures, NumberFeature, NumberFeatureName,
    NumberOrder, NumberOrderPhoneNumber, NumberOrderStatus, NumberReservation, PhoneNumber,
    PhoneNumberMessagingSettings, PhoneNumberStatus, PhoneNumberType, PhoneNumberVoiceSettings,
    RegionInformation, ReservedPhoneNumber,
};
pub use params::{
    CreateNumberOrderParams, CreateNumberReservationParams, ListNumberOrdersParams,
    ListNumberReservationsParams, ListPhoneNumbersParams, OrderPhoneNumber, ReservePhoneNumber,
    SearchAvailablePhoneNumbersParams, UpdateMessagingSettingsParams, UpdateNumberOrderParams,
    UpdatePhoneNumberParams, UpdateVoiceSettingsParams,
};

use crate::pagination::{ListResponse, stream_pages};
use crate::transport::{ApiRequest, pct};
use crate::{Client, Error};
use futures_util::Stream;
use std::future::IntoFuture;

/// Search purchasable numbers. Obtained from
/// [`Client::available_phone_numbers`](crate::Client::available_phone_numbers).
#[derive(Clone, Copy, Debug)]
pub struct AvailablePhoneNumbers<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> AvailablePhoneNumbers<'a> {
    /// Search inventory. Limit results with
    /// [`filter_limit`](SearchAvailablePhoneNumbersParams::filter_limit)
    /// (this endpoint has no page-based pagination).
    ///
    /// `GET /available_phone_numbers`
    pub fn list(
        &self,
        params: SearchAvailablePhoneNumbersParams,
    ) -> ApiRequest<'a, ListResponse<AvailablePhoneNumber>> {
        self.client
            .op_body(http::Method::GET, "/available_phone_numbers")
            .query(&params)
    }
}

/// Purchase numbers. Obtained from
/// [`Client::number_orders`](crate::Client::number_orders).
#[derive(Clone, Copy, Debug)]
pub struct NumberOrders<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> NumberOrders<'a> {
    /// List number orders — one page.
    ///
    /// `GET /number_orders`
    pub fn list(
        &self,
        params: ListNumberOrdersParams,
    ) -> ApiRequest<'a, ListResponse<NumberOrder>> {
        self.client
            .op_body(http::Method::GET, "/number_orders")
            .query(&params)
    }

    /// All number orders across every page, as a stream.
    pub fn list_stream(
        &self,
        params: ListNumberOrdersParams,
    ) -> impl Stream<Item = Result<NumberOrder, Error>> + 'a {
        let this = *self;
        stream_pages(params, move |p| this.list(p).into_future())
    }

    /// Purchase numbers (from a search). Orders complete asynchronously —
    /// poll [`get`](Self::get) or configure order-event webhooks.
    ///
    /// `POST /number_orders`
    pub fn create(&self, params: CreateNumberOrderParams) -> ApiRequest<'a, NumberOrder> {
        self.client
            .op_data(http::Method::POST, "/number_orders")
            .json(&params)
    }

    /// Retrieve a number order.
    ///
    /// `GET /number_orders/{number_order_id}`
    pub fn get(&self, number_order_id: &str) -> ApiRequest<'a, NumberOrder> {
        self.client.op_data(
            http::Method::GET,
            format!("/number_orders/{}", pct(number_order_id)),
        )
    }

    /// Update a pending number order.
    ///
    /// `PATCH /number_orders/{number_order_id}`
    pub fn update(
        &self,
        number_order_id: &str,
        params: UpdateNumberOrderParams,
    ) -> ApiRequest<'a, NumberOrder> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/number_orders/{}", pct(number_order_id)),
            )
            .json(&params)
    }
}

/// Hold numbers while completing a purchase flow. Obtained from
/// [`Client::number_reservations`](crate::Client::number_reservations).
#[derive(Clone, Copy, Debug)]
pub struct NumberReservations<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> NumberReservations<'a> {
    /// List reservations — one page.
    ///
    /// `GET /number_reservations`
    pub fn list(
        &self,
        params: ListNumberReservationsParams,
    ) -> ApiRequest<'a, ListResponse<NumberReservation>> {
        self.client
            .op_body(http::Method::GET, "/number_reservations")
            .query(&params)
    }

    /// All reservations across every page, as a stream.
    pub fn list_stream(
        &self,
        params: ListNumberReservationsParams,
    ) -> impl Stream<Item = Result<NumberReservation, Error>> + 'a {
        let this = *self;
        stream_pages(params, move |p| this.list(p).into_future())
    }

    /// Reserve numbers (holds them for ~30 minutes).
    ///
    /// `POST /number_reservations`
    pub fn create(
        &self,
        params: CreateNumberReservationParams,
    ) -> ApiRequest<'a, NumberReservation> {
        self.client
            .op_data(http::Method::POST, "/number_reservations")
            .json(&params)
    }

    /// Retrieve a reservation.
    ///
    /// `GET /number_reservations/{number_reservation_id}`
    pub fn get(&self, number_reservation_id: &str) -> ApiRequest<'a, NumberReservation> {
        self.client.op_data(
            http::Method::GET,
            format!("/number_reservations/{}", pct(number_reservation_id)),
        )
    }

    /// Extend an active reservation's hold.
    ///
    /// `POST /number_reservations/{number_reservation_id}/actions/extend`
    pub fn extend(&self, number_reservation_id: &str) -> ApiRequest<'a, NumberReservation> {
        self.client.op_data(
            http::Method::POST,
            format!(
                "/number_reservations/{}/actions/extend",
                pct(number_reservation_id)
            ),
        )
    }
}

/// Manage the numbers you own. Obtained from
/// [`Client::phone_numbers`](crate::Client::phone_numbers).
#[derive(Clone, Copy, Debug)]
pub struct PhoneNumbers<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> PhoneNumbers<'a> {
    /// List your numbers — one page.
    ///
    /// `GET /phone_numbers`
    pub fn list(
        &self,
        params: ListPhoneNumbersParams,
    ) -> ApiRequest<'a, ListResponse<PhoneNumber>> {
        self.client
            .op_body(http::Method::GET, "/phone_numbers")
            .query(&params)
    }

    /// All your numbers across every page, as a stream.
    pub fn list_stream(
        &self,
        params: ListPhoneNumbersParams,
    ) -> impl Stream<Item = Result<PhoneNumber, Error>> + 'a {
        let this = *self;
        stream_pages(params, move |p| this.list(p).into_future())
    }

    /// Retrieve one of your numbers (by resource id or E.164 number).
    ///
    /// `GET /phone_numbers/{id}`
    pub fn get(&self, id: &str) -> ApiRequest<'a, PhoneNumber> {
        self.client
            .op_data(http::Method::GET, format!("/phone_numbers/{}", pct(id)))
    }

    /// Update a number's routing/settings.
    ///
    /// `PATCH /phone_numbers/{id}`
    pub fn update(&self, id: &str, params: UpdatePhoneNumberParams) -> ApiRequest<'a, PhoneNumber> {
        self.client
            .op_data(http::Method::PATCH, format!("/phone_numbers/{}", pct(id)))
            .json(&params)
    }

    /// Release a number from your account; returns the deleted resource.
    /// **Irreversible** once completed.
    ///
    /// `DELETE /phone_numbers/{id}`
    pub fn delete(&self, id: &str) -> ApiRequest<'a, PhoneNumber> {
        self.client
            .op_data(http::Method::DELETE, format!("/phone_numbers/{}", pct(id)))
    }

    /// Retrieve a number's voice configuration.
    ///
    /// `GET /phone_numbers/{id}/voice`
    pub fn voice_settings(&self, id: &str) -> ApiRequest<'a, PhoneNumberVoiceSettings> {
        self.client.op_data(
            http::Method::GET,
            format!("/phone_numbers/{}/voice", pct(id)),
        )
    }

    /// Update a number's voice configuration.
    ///
    /// `PATCH /phone_numbers/{id}/voice`
    pub fn update_voice_settings(
        &self,
        id: &str,
        params: UpdateVoiceSettingsParams,
    ) -> ApiRequest<'a, PhoneNumberVoiceSettings> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/phone_numbers/{}/voice", pct(id)),
            )
            .json(&params)
    }

    /// Retrieve a number's messaging configuration.
    ///
    /// `GET /phone_numbers/{id}/messaging`
    pub fn messaging_settings(&self, id: &str) -> ApiRequest<'a, PhoneNumberMessagingSettings> {
        self.client.op_data(
            http::Method::GET,
            format!("/phone_numbers/{}/messaging", pct(id)),
        )
    }

    /// Update a number's messaging configuration (e.g. move it to a
    /// messaging profile).
    ///
    /// `PATCH /phone_numbers/{id}/messaging`
    pub fn update_messaging_settings(
        &self,
        id: &str,
        params: UpdateMessagingSettingsParams,
    ) -> ApiRequest<'a, PhoneNumberMessagingSettings> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/phone_numbers/{}/messaging", pct(id)),
            )
            .json(&params)
    }

    /// Retrieve a number's voicemail configuration.
    ///
    /// `GET /phone_numbers/{phone_number_id}/voicemail`
    pub fn voicemail(&self, id: &str) -> ApiRequest<'a, VoicemailSettings> {
        self.client.op_data(
            http::Method::GET,
            format!("/phone_numbers/{}/voicemail", pct(id)),
        )
    }

    /// Enable/configure voicemail on a number (first-time setup).
    ///
    /// `POST /phone_numbers/{phone_number_id}/voicemail`
    pub fn create_voicemail(
        &self,
        id: &str,
        params: VoicemailSettings,
    ) -> ApiRequest<'a, VoicemailSettings> {
        self.client
            .op_data(
                http::Method::POST,
                format!("/phone_numbers/{}/voicemail", pct(id)),
            )
            .json(&params)
    }

    /// Update a number's voicemail configuration.
    ///
    /// `PATCH /phone_numbers/{phone_number_id}/voicemail`
    pub fn update_voicemail(
        &self,
        id: &str,
        params: VoicemailSettings,
    ) -> ApiRequest<'a, VoicemailSettings> {
        self.client
            .op_data(
                http::Method::PATCH,
                format!("/phone_numbers/{}/voicemail", pct(id)),
            )
            .json(&params)
    }
}

/// Voicemail configuration of a phone number (both the request body and the
/// response shape).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VoicemailSettings {
    /// Whether voicemail is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// The PIN used to access the mailbox.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pin: Option<String>,
}
