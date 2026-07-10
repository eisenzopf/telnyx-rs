//! Phone-number request parameters. Construct with struct-update syntax
//! (`..Default::default()`).

use super::models::{NumberFeatureName, PhoneNumberStatus, PhoneNumberType};
use crate::impl_page_params;

/// Query for [`AvailablePhoneNumbers::list`](super::AvailablePhoneNumbers::list)
/// (`GET /available_phone_numbers`).
///
/// This endpoint is filter-limited rather than paginated: use
/// [`filter_limit`](Self::filter_limit) (not `page[size]`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct SearchAvailablePhoneNumbersParams {
    /// Numbers starting with a pattern (e.g. `+1312`).
    #[serde(
        rename = "filter[phone_number][starts_with]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_starts_with: Option<String>,
    /// Numbers ending with a pattern.
    #[serde(
        rename = "filter[phone_number][ends_with]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_ends_with: Option<String>,
    /// Numbers containing a pattern.
    #[serde(
        rename = "filter[phone_number][contains]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_contains: Option<String>,
    /// Required capabilities (all must be present).
    #[serde(rename = "filter[features]", skip_serializing_if = "Option::is_none")]
    pub filter_features: Option<Vec<NumberFeatureName>>,
    /// Country (ISO 3166-1 alpha-2, e.g. `US`).
    #[serde(
        rename = "filter[country_code]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_country_code: Option<String>,
    /// City/locality (e.g. `Chicago`).
    #[serde(rename = "filter[locality]", skip_serializing_if = "Option::is_none")]
    pub filter_locality: Option<String>,
    /// State/province (e.g. `IL`).
    #[serde(
        rename = "filter[administrative_area]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_administrative_area: Option<String>,
    /// National destination code (area code).
    #[serde(
        rename = "filter[national_destination_code]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_national_destination_code: Option<String>,
    /// Rate center (US).
    #[serde(
        rename = "filter[rate_center]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_rate_center: Option<String>,
    /// Kind of number (local, toll-free, …).
    #[serde(
        rename = "filter[phone_number_type]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_phone_number_type: Option<PhoneNumberType>,
    /// Maximum results (server default 100).
    #[serde(rename = "filter[limit]", skip_serializing_if = "Option::is_none")]
    pub filter_limit: Option<u32>,
    /// Relax filters when few exact matches exist.
    #[serde(
        rename = "filter[best_effort]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_best_effort: Option<bool>,
    /// Only numbers eligible for immediate provisioning.
    #[serde(rename = "filter[quickship]", skip_serializing_if = "Option::is_none")]
    pub filter_quickship: Option<bool>,
    /// Only reservable numbers.
    #[serde(rename = "filter[reservable]", skip_serializing_if = "Option::is_none")]
    pub filter_reservable: Option<bool>,
    /// Exclude numbers currently held by reservations.
    #[serde(
        rename = "filter[exclude_held_numbers]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_exclude_held_numbers: Option<bool>,
}

impl SearchAvailablePhoneNumbersParams {
    /// Search a country for numbers with the given capabilities.
    pub fn in_country(
        country_code: impl Into<String>,
        features: impl IntoIterator<Item = NumberFeatureName>,
    ) -> Self {
        Self {
            filter_country_code: Some(country_code.into()),
            filter_features: Some(features.into_iter().collect()),
            ..Default::default()
        }
    }
}

/// One number to purchase in a
/// [`CreateNumberOrderParams`].
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct OrderPhoneNumber {
    /// E.164 number (from a search result).
    pub phone_number: String,
    /// Requirement group satisfying regulatory requirements, if needed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement_group_id: Option<String>,
    /// Regulatory bundle satisfying requirements, if needed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bundle_id: Option<String>,
}

/// Body for [`NumberOrders::create`](super::NumberOrders::create)
/// (`POST /number_orders`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CreateNumberOrderParams {
    /// The numbers to purchase. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<OrderPhoneNumber>>,
    /// Connection to attach the numbers to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// Messaging profile to attach the numbers to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// Billing group for the numbers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_group_id: Option<String>,
    /// Your reference string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
}

impl CreateNumberOrderParams {
    /// Order the given E.164 numbers.
    pub fn for_numbers<S: Into<String>>(numbers: impl IntoIterator<Item = S>) -> Self {
        Self {
            phone_numbers: Some(
                numbers
                    .into_iter()
                    .map(|n| OrderPhoneNumber {
                        phone_number: n.into(),
                        ..Default::default()
                    })
                    .collect(),
            ),
            ..Default::default()
        }
    }
}

/// Query for [`NumberOrders::list`](super::NumberOrders::list)
/// (`GET /number_orders`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNumberOrdersParams {
    /// Page number (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<u32>,
    /// Page size.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// Filter by order status.
    #[serde(rename = "filter[status]", skip_serializing_if = "Option::is_none")]
    pub filter_status: Option<String>,
    /// Filter by your reference string.
    #[serde(
        rename = "filter[customer_reference]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_customer_reference: Option<String>,
    /// Orders containing this number.
    #[serde(
        rename = "filter[phone_numbers.phone_number]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_phone_number: Option<String>,
    /// Whether all requirements are met.
    #[serde(
        rename = "filter[requirements_met]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_requirements_met: Option<bool>,
    /// Created after (RFC 3339).
    #[serde(
        rename = "filter[created_at][gt]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_created_after: Option<String>,
    /// Created before (RFC 3339).
    #[serde(
        rename = "filter[created_at][lt]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_created_before: Option<String>,
}
impl_page_params!(ListNumberOrdersParams);

/// Body for [`NumberOrders::update`](super::NumberOrders::update)
/// (`PATCH /number_orders/{id}`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct UpdateNumberOrderParams {
    /// Your reference string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
}

/// A number to hold in a [`CreateNumberReservationParams`].
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ReservePhoneNumber {
    /// E.164 number (from a search result).
    pub phone_number: String,
}

/// Body for [`NumberReservations::create`](super::NumberReservations::create)
/// (`POST /number_reservations`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CreateNumberReservationParams {
    /// The numbers to hold. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<ReservePhoneNumber>>,
    /// Your reference string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
}

impl CreateNumberReservationParams {
    /// Reserve the given E.164 numbers.
    pub fn for_numbers<S: Into<String>>(numbers: impl IntoIterator<Item = S>) -> Self {
        Self {
            phone_numbers: Some(
                numbers
                    .into_iter()
                    .map(|n| ReservePhoneNumber {
                        phone_number: n.into(),
                    })
                    .collect(),
            ),
            ..Default::default()
        }
    }
}

/// Query for [`NumberReservations::list`](super::NumberReservations::list)
/// (`GET /number_reservations`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListNumberReservationsParams {
    /// Page number (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<u32>,
    /// Page size.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// Filter by reservation status.
    #[serde(rename = "filter[status]", skip_serializing_if = "Option::is_none")]
    pub filter_status: Option<String>,
    /// Filter by your reference string.
    #[serde(
        rename = "filter[customer_reference]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_customer_reference: Option<String>,
    /// Reservations containing this number.
    #[serde(
        rename = "filter[phone_numbers.phone_number]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_phone_number: Option<String>,
}
impl_page_params!(ListNumberReservationsParams);

/// Query for [`PhoneNumbers::list`](super::PhoneNumbers::list)
/// (`GET /phone_numbers`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ListPhoneNumbersParams {
    /// Page number (1-based).
    #[serde(rename = "page[number]", skip_serializing_if = "Option::is_none")]
    pub page_number: Option<u32>,
    /// Page size. Server default 20, maximum 250.
    #[serde(rename = "page[size]", skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// Filter by tag.
    #[serde(rename = "filter[tag]", skip_serializing_if = "Option::is_none")]
    pub filter_tag: Option<String>,
    /// Exact number match (E.164).
    #[serde(
        rename = "filter[phone_number]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_phone_number: Option<String>,
    /// Filter by lifecycle status.
    #[serde(rename = "filter[status]", skip_serializing_if = "Option::is_none")]
    pub filter_status: Option<PhoneNumberStatus>,
    /// Filter by connection id.
    #[serde(
        rename = "filter[connection_id]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_connection_id: Option<String>,
    /// Filter by country (ISO 3166-1 alpha-2).
    #[serde(
        rename = "filter[country_iso_alpha2]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_country_iso_alpha2: Option<String>,
    /// Filter by your reference string.
    #[serde(
        rename = "filter[customer_reference]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_customer_reference: Option<String>,
    /// Filter by billing group.
    #[serde(
        rename = "filter[billing_group_id]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_billing_group_id: Option<String>,
    /// Filter by emergency address.
    #[serde(
        rename = "filter[emergency_address_id]",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_emergency_address_id: Option<String>,
    /// Sort key, e.g. `purchased_at`, `phone_number`, `connection_name`,
    /// `usage_payment_method`; prefix with `-` for descending.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
}
impl_page_params!(ListPhoneNumbersParams);

/// Body for [`PhoneNumbers::update`](super::PhoneNumbers::update)
/// (`PATCH /phone_numbers/{id}`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct UpdatePhoneNumberParams {
    /// Attach to a different connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// Move to a different billing group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_group_id: Option<String>,
    /// Replace the user tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Set the port-out PIN.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_pin: Option<String>,
    /// Your reference string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_reference: Option<String>,
    /// Toggle HD voice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hd_voice_enabled: Option<bool>,
    /// Emergency address to associate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_id: Option<String>,
}

/// Body for
/// [`PhoneNumbers::update_voice_settings`](super::PhoneNumbers::update_voice_settings)
/// (`PATCH /phone_numbers/{id}/voice`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct UpdateVoiceSettingsParams {
    /// Call forwarding configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_forwarding: Option<super::models::CallForwardingSettings>,
    /// Inbound call recording configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_recording: Option<super::models::CallRecordingSettings>,
    /// CNAM listing configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cnam_listing: Option<super::models::CnamListingSettings>,
    /// RTP media tweaks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_features: Option<super::models::MediaFeatures>,
    /// Caller-id name presentation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caller_id_name_enabled: Option<bool>,
    /// Inbound call screening mode (`disabled`,
    /// `reject_calls`, `flag_calls`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_call_screening: Option<String>,
    /// Tech-prefix routing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tech_prefix_enabled: Option<bool>,
    /// Rewrite the destination number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub translated_number: Option<String>,
    /// `pay-per-minute` or `channel`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_payment_method: Option<String>,
}

/// Body for
/// [`PhoneNumbers::update_messaging_settings`](super::PhoneNumbers::update_messaging_settings)
/// (`PATCH /phone_numbers/{id}/messaging`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct UpdateMessagingSettingsParams {
    /// Move the number to a messaging profile (`""` detaches, `null` leaves
    /// unchanged).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_profile_id: Option<String>,
    /// Switch messaging product (see `eligible_messaging_products`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messaging_product: Option<String>,
    /// Replace the user tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}
