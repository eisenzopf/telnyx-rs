//! `AutoRechargePreferences` — machine-generated from spec commit `cecd2aa44e14`.
//!
//! Generated-tier conventions apply (see [`crate::generated`]). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

/// Operations tagged `AutoRechargePreferences` (machine-generated).
#[derive(Clone, Copy, Debug)]
pub struct AutoRechargePreferencesApi<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> AutoRechargePreferencesApi<'a> {
    /// List auto recharge preferences
    ///
    /// `GET /payment/auto_recharge_prefs`
    pub fn get_auto_recharge_prefs(&self) -> crate::ApiRequest<'a, AutoRechargePref> {
        self.client
            .op_data(http::Method::GET, "/payment/auto_recharge_prefs")
    }

    /// Update auto recharge preferences
    ///
    /// `PATCH /payment/auto_recharge_prefs`
    pub fn update_auto_recharge_prefs(
        &self,
        body: AutoRechargePrefRequest,
    ) -> crate::ApiRequest<'a, AutoRechargePref> {
        self.client
            .op_data(http::Method::PATCH, "/payment/auto_recharge_prefs")
            .json(&body)
    }
}

/// Generated from the OpenAPI schema for `AutoRechargePref`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AutoRechargePref {
    /// Whether auto recharge is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// The unique identifier for the auto recharge preference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_enabled: Option<bool>,
    /// The payment preference for auto recharge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preference: Option<AutoRechargePrefPreference>,
    /// The amount to recharge the account, the actual recharge amount will be the amount necessary to reach the threshold amount plus the recharge amount.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recharge_amount: Option<String>,
    /// The record type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_type: Option<String>,
    /// The threshold amount at which the account will be recharged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threshold_amount: Option<String>,
}

crate::open_enum! {
    /// The payment preference for auto recharge.
    pub enum AutoRechargePrefPreference {
        /// `credit_paypal`.
        CreditPaypal => "credit_paypal",
        /// `ach`.
        Ach => "ach",
    }
}

/// Generated from the OpenAPI schema for `AutoRechargePrefRequest`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AutoRechargePrefRequest {
    /// Whether auto recharge is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Undocumented by the spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_enabled: Option<bool>,
    /// The payment preference for auto recharge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preference: Option<AutoRechargePrefRequestPreference>,
    /// The amount to recharge the account, the actual recharge amount will be the amount necessary to reach the threshold amount plus the recharge amount.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recharge_amount: Option<String>,
    /// The threshold amount at which the account will be recharged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threshold_amount: Option<String>,
}

crate::open_enum! {
    /// The payment preference for auto recharge.
    pub enum AutoRechargePrefRequestPreference {
        /// `credit_paypal`.
        CreditPaypal => "credit_paypal",
        /// `ach`.
        Ach => "ach",
    }
}
