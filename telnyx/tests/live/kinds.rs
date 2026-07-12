//! The registry of S1 resource kinds: how to LIST smoke-named instances and
//! how to DELETE one. Every write cycle references a `KindSpec` from here,
//! which guarantees the sweeper can recover anything a cycle can create —
//! the registry entry IS the kind.

use crate::harness::SMOKE_PREFIX;
use futures_util::future::BoxFuture;
use serde_json::{Value, json};

/// `(id, name)` pairs of smoke-named instances.
type ListFuture<'a> = BoxFuture<'a, Result<Vec<(String, String)>, telnyx::Error>>;

pub struct KindSpec {
    pub kind: &'static str,
    /// Smoke-named instances on page 1: `(id, name)`.
    pub list_smoke_named: for<'a> fn(&'a telnyx::Client) -> ListFuture<'a>,
    pub delete: for<'a> fn(&'a telnyx::Client, &'a str) -> BoxFuture<'a, Result<(), telnyx::Error>>,
}

pub fn by_name(kind: &str) -> Option<&'static KindSpec> {
    ALL.iter().copied().find(|k| k.kind == kind)
}

/// Typed kinds: curated accessor + a name field on the model.
macro_rules! typed_kind {
    ($const_name:ident, $kind:literal, $accessor:ident, $name_field:ident) => {
        pub static $const_name: KindSpec = KindSpec {
            kind: $kind,
            list_smoke_named: |client| {
                Box::pin(async move {
                    let page = client.$accessor().list(Default::default()).await?;
                    Ok(page
                        .data
                        .into_iter()
                        .filter_map(|item| match (item.id, item.$name_field) {
                            (Some(id), Some(name)) if name.starts_with(SMOKE_PREFIX) => {
                                Some((id, name))
                            }
                            _ => None,
                        })
                        .collect())
                })
            },
            delete: |client, id| {
                Box::pin(async move { client.$accessor().delete(id).await.map(|_| ()) })
            },
        };
    };
}

typed_kind!(
    MESSAGING_PROFILE,
    "messaging_profile",
    messaging_profiles,
    name
);
typed_kind!(
    OUTBOUND_VOICE_PROFILE,
    "outbound_voice_profile",
    outbound_voice_profiles,
    name
);
typed_kind!(
    TEXML_APPLICATION,
    "texml_application",
    texml_applications,
    friendly_name
);
typed_kind!(VERIFY_PROFILE, "verify_profile", verify_profiles, name);
typed_kind!(
    CALL_CONTROL_APPLICATION,
    "call_control_application",
    call_control_applications,
    application_name
);
typed_kind!(
    CREDENTIAL_CONNECTION,
    "credential_connection",
    credential_connections,
    connection_name
);
typed_kind!(
    FQDN_CONNECTION,
    "fqdn_connection",
    fqdn_connections,
    connection_name
);
typed_kind!(
    IP_CONNECTION,
    "ip_connection",
    ip_connections,
    connection_name
);
typed_kind!(
    TELEPHONY_CREDENTIAL,
    "telephony_credential",
    telephony_credentials,
    name
);
typed_kind!(SIM_CARD_GROUP, "sim_card_group", sim_card_groups, name);

/// Escape-hatch kinds (no curated module): raw JSON via the shared transport.
fn value_list_smoke_named<'a>(
    client: &'a telnyx::Client,
    path: &'static str,
    name_key: &'static str,
) -> ListFuture<'a> {
    Box::pin(async move {
        let page: Value = client.get::<Value>(path).await?;
        Ok(page["data"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|item| {
                let id = item["id"].as_str()?.to_string();
                let name = item[name_key].as_str()?.to_string();
                name.starts_with(SMOKE_PREFIX).then_some((id, name))
            })
            .collect())
    })
}

pub static BILLING_GROUP: KindSpec = KindSpec {
    kind: "billing_group",
    list_smoke_named: |client| value_list_smoke_named(client, "/billing_groups", "name"),
    delete: |client, id| {
        Box::pin(async move {
            client
                .delete::<Value>(&format!("/billing_groups/{id}"))
                .await
                .map(|_| ())
        })
    },
};

pub static ADDRESS: KindSpec = KindSpec {
    kind: "address",
    list_smoke_named: |client| value_list_smoke_named(client, "/addresses", "customer_reference"),
    delete: |client, id| {
        Box::pin(async move {
            client
                .delete::<Value>(&format!("/addresses/{id}"))
                .await
                .map(|_| ())
        })
    },
};

/// Every kind the sweeper knows how to recover.
pub static ALL: &[&KindSpec] = &[
    &MESSAGING_PROFILE,
    &OUTBOUND_VOICE_PROFILE,
    &TEXML_APPLICATION,
    &VERIFY_PROFILE,
    &CALL_CONTROL_APPLICATION,
    &CREDENTIAL_CONNECTION,
    &FQDN_CONNECTION,
    &IP_CONNECTION,
    &TELEPHONY_CREDENTIAL,
    &SIM_CARD_GROUP,
    &BILLING_GROUP,
    &ADDRESS,
];

/// Escape-hatch create helpers shared by write_cycles.rs.
pub async fn create_billing_group(
    client: &telnyx::Client,
    name: &str,
) -> Result<Value, telnyx::Error> {
    client
        .post::<Value>("/billing_groups", &json!({ "name": name }))
        .await
}

pub async fn create_address(
    client: &telnyx::Client,
    customer_reference: &str,
) -> Result<Value, telnyx::Error> {
    client
        .post::<Value>(
            "/addresses",
            &json!({
                "first_name": "Smoke",
                "last_name": "Test",
                "business_name": "telnyx-rs live tests",
                "street_address": "311 W Superior St",
                "locality": "Chicago",
                "administrative_area": "IL",
                "postal_code": "60654",
                "country_code": "US",
                "customer_reference": customer_reference,
            }),
        )
        .await
}
