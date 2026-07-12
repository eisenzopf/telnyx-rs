//! Phone-number response models. Curated from the `Phone Number Search` /
//! `Phone Number Orders` / `Phone Number Reservations` /
//! `Phone Number Configurations` sections of the OpenAPI spec.

use crate::open_enum;

open_enum! {
    /// A number capability.
    pub enum NumberFeatureName {
        /// SMS capable.
        Sms => "sms",
        /// MMS capable.
        Mms => "mms",
        /// Voice capable.
        Voice => "voice",
        /// Fax capable.
        Fax => "fax",
        /// Emergency-services capable.
        Emergency => "emergency",
        /// HD voice capable.
        HdVoice => "hd_voice",
        /// International SMS capable.
        InternationalSms => "international_sms",
        /// Local calling capable.
        LocalCalling => "local_calling",
    }
}

open_enum! {
    /// The kind of phone number.
    pub enum PhoneNumberType {
        /// Local (geographic) number.
        Local => "local",
        /// Toll-free number.
        TollFree => "toll_free",
        /// Mobile number.
        Mobile => "mobile",
        /// National number.
        National => "national",
        /// Shared-cost number.
        SharedCost => "shared_cost",
        /// Landline number.
        Landline => "landline",
    }
}

open_enum! {
    /// Lifecycle state of a phone number on your account.
    pub enum PhoneNumberStatus {
        /// Purchase in progress.
        PurchasePending => "purchase-pending",
        /// Purchase failed.
        PurchaseFailed => "purchase-failed",
        /// Port-in in progress.
        PortPending => "port-pending",
        /// Port-in failed.
        PortFailed => "port-failed",
        /// Active and usable.
        Active => "active",
        /// Deleted from the account.
        Deleted => "deleted",
        /// Restricted to emergency calls.
        EmergencyOnly => "emergency-only",
        /// Ported out to another carrier.
        PortedOut => "ported-out",
        /// Port-out in progress.
        PortOutPending => "port-out-pending",
        /// Regulatory information required.
        RequirementInfoPending => "requirement-info-pending",
        /// Regulatory information under review.
        RequirementInfoUnderReview => "requirement-info-under-review",
        /// Regulatory information rejected.
        RequirementInfoException => "requirement-info-exception",
        /// Provisioning in progress.
        ProvisionPending => "provision-pending",
    }
}

open_enum! {
    /// State of a number order.
    pub enum NumberOrderStatus {
        /// Order received, not yet complete.
        Pending => "pending",
        /// All numbers provisioned.
        Success => "success",
        /// The order failed.
        Failure => "failure",
    }
}

/// A purchasable number returned by
/// [`AvailablePhoneNumbers::list`](super::AvailablePhoneNumbers::list).
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct AvailablePhoneNumber {
    /// E.164 number.
    pub phone_number: Option<String>,
    /// Always `"available_phone_number"`.
    pub record_type: Option<String>,
    /// Capabilities of this number.
    pub features: Option<Vec<NumberFeature>>,
    /// Purchase + recurring pricing.
    pub cost_information: Option<CostInformation>,
    /// Geographic details.
    pub region_information: Option<Vec<RegionInformation>>,
    /// Returned by a best-effort search that relaxed some filters.
    pub best_effort: Option<bool>,
    /// Eligible for immediate provisioning.
    pub quickship: Option<bool>,
    /// Can be put in a reservation.
    pub reservable: Option<bool>,
    /// Vanity spelling when the search asked for one.
    pub vanity_format: Option<String>,
}

/// One capability of a number.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct NumberFeature {
    /// The capability name.
    pub name: Option<NumberFeatureName>,
}

/// Purchase and recurring pricing for a number.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct CostInformation {
    /// One-time cost (decimal string).
    pub upfront_cost: Option<String>,
    /// Monthly cost (decimal string).
    pub monthly_cost: Option<String>,
    /// ISO 4217 currency.
    pub currency: Option<String>,
}

/// Geographic attribute of a number.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct RegionInformation {
    /// Attribute kind, e.g. `country_code`, `rate_center`, `state`.
    pub region_type: Option<String>,
    /// Attribute value.
    pub region_name: Option<String>,
}

/// An order for one or more phone numbers.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct NumberOrder {
    /// Identifies the order.
    pub id: Option<String>,
    /// Always `"number_order"`.
    pub record_type: Option<String>,
    /// Order state.
    pub status: Option<NumberOrderStatus>,
    /// The numbers in the order with per-number state.
    pub phone_numbers: Option<Vec<NumberOrderPhoneNumber>>,
    /// How many numbers the order contains.
    pub phone_numbers_count: Option<i64>,
    /// Connection the numbers attach to on success.
    pub connection_id: Option<String>,
    /// Messaging profile the numbers attach to on success.
    pub messaging_profile_id: Option<String>,
    /// Billing group for the numbers.
    pub billing_group_id: Option<String>,
    /// Your reference string.
    pub customer_reference: Option<String>,
    /// Whether all regulatory requirements are satisfied.
    pub requirements_met: Option<bool>,
    /// Ids of per-country sub-orders.
    pub sub_number_orders_ids: Option<Vec<String>>,
    /// Creation time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// One number inside a [`NumberOrder`].
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct NumberOrderPhoneNumber {
    /// Identifies this order line.
    pub id: Option<String>,
    /// E.164 number.
    pub phone_number: Option<String>,
    /// Always `"number_order_phone_number"`.
    pub record_type: Option<String>,
    /// Provisioning state of this number.
    pub status: Option<String>,
    /// Regulatory requirement satisfaction for this number.
    pub requirements_met: Option<bool>,
    /// Regulatory requirement state.
    pub requirements_status: Option<String>,
    /// Regulatory bundle satisfying requirements.
    pub bundle_id: Option<String>,
    /// Requirement group satisfying requirements.
    pub requirement_group_id: Option<String>,
    /// The number's country (ISO 3166-1 alpha-2).
    pub country_iso_alpha2: Option<String>,
    /// The number's type.
    pub phone_number_type: Option<PhoneNumberType>,
}

/// A hold on numbers while you complete a purchase flow.
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct NumberReservation {
    /// Identifies the reservation.
    pub id: Option<String>,
    /// Always `"number_reservation"`.
    pub record_type: Option<String>,
    /// Reservation state (`pending`, `success`, `failure`).
    pub status: Option<String>,
    /// The reserved numbers with per-number state and expiry.
    pub phone_numbers: Option<Vec<ReservedPhoneNumber>>,
    /// Your reference string.
    pub customer_reference: Option<String>,
    /// Errors encountered while reserving.
    pub errors: Option<serde_json::Value>,
    /// Creation time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// One number inside a [`NumberReservation`].
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct ReservedPhoneNumber {
    /// Identifies this reservation line.
    pub id: Option<String>,
    /// E.164 number.
    pub phone_number: Option<String>,
    /// Always `"reserved_phone_number"`.
    pub record_type: Option<String>,
    /// Reservation state for this number.
    pub status: Option<String>,
    /// When the hold lapses (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub expired_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Errors encountered while reserving.
    pub errors: Option<serde_json::Value>,
    /// Creation time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// A phone number on your account
/// ([`PhoneNumbers::list`](super::PhoneNumbers::list) /
/// [`get`](super::PhoneNumbers::get)).
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct PhoneNumber {
    /// Identifies the number resource.
    pub id: Option<String>,
    /// Always `"phone_number"`.
    pub record_type: Option<String>,
    /// E.164 number.
    pub phone_number: Option<String>,
    /// Lifecycle state.
    pub status: Option<PhoneNumberStatus>,
    /// The number's type.
    pub phone_number_type: Option<PhoneNumberType>,
    /// Country (ISO 3166-1 alpha-2).
    pub country_iso_alpha2: Option<String>,
    /// Connection the number routes calls through.
    pub connection_id: Option<String>,
    /// Name of that connection.
    pub connection_name: Option<String>,
    /// Messaging profile for SMS/MMS on this number.
    pub messaging_profile_id: Option<String>,
    /// Name of that messaging profile.
    pub messaging_profile_name: Option<String>,
    /// Billing group.
    pub billing_group_id: Option<String>,
    /// Emergency services enabled.
    pub emergency_enabled: Option<bool>,
    /// Emergency address on file.
    pub emergency_address_id: Option<String>,
    /// Emergency provisioning state.
    pub emergency_status: Option<String>,
    /// Call forwarding enabled.
    pub call_forwarding_enabled: Option<bool>,
    /// Inbound call recording enabled.
    pub call_recording_enabled: Option<bool>,
    /// Caller-id name (CNAM) presentation enabled.
    pub caller_id_name_enabled: Option<bool>,
    /// CNAM directory listing enabled.
    pub cnam_listing_enabled: Option<bool>,
    /// Inbound call screening mode.
    pub inbound_call_screening: Option<String>,
    /// HD voice enabled.
    pub hd_voice_enabled: Option<bool>,
    /// T.38 fax gateway enabled.
    pub t38_fax_gateway_enabled: Option<bool>,
    /// Protects against accidental deletion.
    pub deletion_lock_enabled: Option<bool>,
    /// PIN required for porting out.
    pub external_pin: Option<String>,
    /// Your reference string.
    pub customer_reference: Option<String>,
    /// How the number joined the account (`number_order`, `port_request`, …).
    pub source_type: Option<String>,
    /// User tags.
    pub tags: Option<Vec<String>>,
    /// When the number was purchased (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub purchased_at: Option<chrono::DateTime<chrono::Utc>>,
    /// When the number activated (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub activated_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Creation time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Voice configuration of a number
/// ([`PhoneNumbers::voice_settings`](super::PhoneNumbers::voice_settings)).
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct PhoneNumberVoiceSettings {
    /// Identifies the number resource.
    pub id: Option<String>,
    /// Always `"voice_settings"`.
    pub record_type: Option<String>,
    /// E.164 number.
    pub phone_number: Option<String>,
    /// Connection the number routes calls through.
    pub connection_id: Option<String>,
    /// Your reference string.
    pub customer_reference: Option<String>,
    /// Call forwarding configuration.
    pub call_forwarding: Option<CallForwardingSettings>,
    /// Inbound call recording configuration.
    pub call_recording: Option<CallRecordingSettings>,
    /// CNAM listing configuration.
    pub cnam_listing: Option<CnamListingSettings>,
    /// Emergency services configuration.
    pub emergency: Option<EmergencySettings>,
    /// RTP media tweaks.
    pub media_features: Option<MediaFeatures>,
    /// Inbound call screening mode.
    pub inbound_call_screening: Option<String>,
    /// Tech-prefix routing enabled.
    pub tech_prefix_enabled: Option<bool>,
    /// Translated (rewritten) destination number.
    pub translated_number: Option<String>,
    /// `pay-per-minute` or `channel`.
    pub usage_payment_method: Option<String>,
}

/// Call-forwarding configuration.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CallForwardingSettings {
    /// Master switch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_forwarding_enabled: Option<bool>,
    /// E.164 number calls forward to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forwards_to: Option<String>,
    /// `always` or `on-failure`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forwarding_type: Option<String>,
}

/// Inbound call-recording configuration.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CallRecordingSettings {
    /// Master switch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_call_recording_enabled: Option<bool>,
    /// `wav` or `mp3`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_call_recording_format: Option<String>,
    /// `single` or `dual`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_call_recording_channels: Option<String>,
}

/// CNAM listing configuration.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CnamListingSettings {
    /// Master switch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cnam_listing_enabled: Option<bool>,
    /// The listed name (up to 15 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cnam_listing_details: Option<String>,
}

/// Emergency-services configuration.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EmergencySettings {
    /// Master switch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emergency_enabled: Option<bool>,
    /// Address on file for emergency dispatch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emergency_address_id: Option<String>,
    /// Provisioning state (read-only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emergency_status: Option<String>,
}

/// RTP media tweaks.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MediaFeatures {
    /// Adjust RTP timing on the fly.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtp_auto_adjust_enabled: Option<bool>,
    /// Accept RTP from any source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accept_any_rtp_packets_enabled: Option<bool>,
    /// T.38 fax gateway.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub t38_fax_gateway_enabled: Option<bool>,
}

/// Messaging configuration of a number
/// ([`PhoneNumbers::messaging_settings`](super::PhoneNumbers::messaging_settings)).
#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct PhoneNumberMessagingSettings {
    /// Identifies the number resource.
    pub id: Option<String>,
    /// Always `"messaging_phone_number"` (or similar).
    pub record_type: Option<String>,
    /// E.164 number.
    pub phone_number: Option<String>,
    /// Country code, e.g. `US`.
    pub country_code: Option<String>,
    /// `long-code`, `toll-free`, `short-code`, …
    #[serde(rename = "type")]
    pub number_type: Option<String>,
    /// Messaging profile the number belongs to.
    pub messaging_profile_id: Option<String>,
    /// Current messaging product, e.g. `P2P`, `A2P`.
    pub messaging_product: Option<String>,
    /// Products this number could switch to.
    pub eligible_messaging_products: Option<Vec<String>>,
    /// Messaging capabilities.
    pub features: Option<serde_json::Value>,
    /// Deliverability health metrics.
    pub health: Option<serde_json::Value>,
    /// `A2P` or `P2P`.
    pub traffic_type: Option<String>,
    /// User tags.
    pub tags: Option<Vec<String>>,
    /// Your organization id.
    pub organization_id: Option<String>,
    /// Creation time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Last update time (RFC 3339).
    #[serde(default, deserialize_with = "crate::types::de_opt_datetime")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}
