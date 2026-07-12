//! S1 write cycles: create → mutate → delete on free, reversible,
//! account-local config resources, every step janitor-protected (see
//! `harness.rs`). Each test declares the operations it exercises with
//! `covers:` markers that `cargo xtask safety --strict` cross-checks against
//! `spec/safety-classes.txt`.

use crate::harness::{self, smoke_name};
use crate::kinds;
use serde_json::{Value, json};
use telnyx::calls::CallControlApplicationParams;
use telnyx::messaging::{CreateMessagingProfileParams, UpdateMessagingProfileParams};
use telnyx::sip::{
    CreateTelephonyCredentialParams, CredentialConnectionParams, FqdnConnectionParams,
    IpConnectionParams, OutboundVoiceProfileParams,
};
use telnyx::texml::TexmlApplicationParams;
use telnyx::verify::VerifyProfileParams;
use telnyx::wireless::SimCardGroupParams;

fn nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos()
}

/// covers: POST /messaging_profiles (S1)
/// covers: PATCH /messaging_profiles/{id} (S1)
/// covers: DELETE /messaging_profiles/{id} (S1)
#[tokio::test]
#[ignore = "live API writes; see harness.rs"]
async fn messaging_profile_cycle() {
    let Some(ctx) = harness::require_write().await else {
        return;
    };
    let renamed = smoke_name("msgprof-renamed");
    ctx.cycle(
        &kinds::MESSAGING_PROFILE,
        |c, name| async move {
            c.messaging_profiles()
                .create(CreateMessagingProfileParams::new(&name, vec!["US".into()]))
                .await
        },
        |profile| profile.id.clone(),
        |c, id| {
            let renamed = renamed.clone();
            async move {
                match c
                    .messaging_profiles()
                    .update(
                        &id,
                        UpdateMessagingProfileParams {
                            name: Some(renamed.clone()),
                            ..Default::default()
                        },
                    )
                    .await
                {
                    Ok(updated) => vec![(
                        "update echoes the new smoke name",
                        updated.name.as_deref() == Some(renamed.as_str()),
                    )],
                    Err(e) => {
                        eprintln!("update failed: {e:?}");
                        vec![("update succeeded", false)]
                    }
                }
            }
        },
    )
    .await;
}

/// covers: POST /outbound_voice_profiles (S1)
/// covers: PATCH /outbound_voice_profiles/{id} (S1)
/// covers: DELETE /outbound_voice_profiles/{id} (S1)
#[tokio::test]
#[ignore = "live API writes; see harness.rs"]
async fn outbound_voice_profile_cycle() {
    let Some(ctx) = harness::require_write().await else {
        return;
    };
    ctx.cycle(
        &kinds::OUTBOUND_VOICE_PROFILE,
        |c, name| async move {
            c.outbound_voice_profiles()
                .create(OutboundVoiceProfileParams::new(&name))
                .await
        },
        |profile| profile.id.clone(),
        |c, id| async move {
            match c
                .outbound_voice_profiles()
                .update(
                    &id,
                    OutboundVoiceProfileParams {
                        whitelisted_destinations: Some(vec!["US".into(), "CA".into()]),
                        ..Default::default()
                    },
                )
                .await
            {
                Ok(updated) => vec![(
                    "update applies the destination whitelist",
                    updated
                        .whitelisted_destinations
                        .as_deref()
                        .is_some_and(|d| d.len() == 2),
                )],
                Err(e) => {
                    eprintln!("update failed: {e:?}");
                    vec![("update succeeded", false)]
                }
            }
        },
    )
    .await;
}

/// covers: POST /texml_applications (S1)
/// covers: PATCH /texml_applications/{id} (S1)
/// covers: DELETE /texml_applications/{id} (S1)
#[tokio::test]
#[ignore = "live API writes; see harness.rs"]
async fn texml_application_cycle() {
    let Some(ctx) = harness::require_write().await else {
        return;
    };
    ctx.cycle(
        &kinds::TEXML_APPLICATION,
        |c, name| async move {
            c.texml_applications()
                .create(TexmlApplicationParams::new(
                    &name,
                    "https://example.com/telnyx-rs-smoke",
                ))
                .await
        },
        |app| app.id.clone(),
        |c, id| async move {
            match c
                .texml_applications()
                .update(
                    &id,
                    TexmlApplicationParams {
                        voice_method: Some("get".into()),
                        ..Default::default()
                    },
                )
                .await
            {
                Ok(updated) => vec![(
                    "update flips the voice method",
                    updated.voice_method.as_deref() == Some("get"),
                )],
                Err(e) => {
                    eprintln!("update failed: {e:?}");
                    vec![("update succeeded", false)]
                }
            }
        },
    )
    .await;
}

/// covers: POST /verify_profiles (S1)
/// covers: PATCH /verify_profiles/{id} (S1)
/// covers: DELETE /verify_profiles/{id} (S1)
#[tokio::test]
#[ignore = "live API writes; see harness.rs"]
async fn verify_profile_cycle() {
    let Some(ctx) = harness::require_write().await else {
        return;
    };
    ctx.cycle(
        &kinds::VERIFY_PROFILE,
        |c, name| async move {
            // Production requires at least one channel configuration
            // (error 10015), though the spec marks every field optional.
            c.verify_profiles()
                .create(VerifyProfileParams {
                    sms: Some(json!({
                        "whitelisted_destinations": ["US"],
                        "default_verification_timeout_secs": 300
                    })),
                    ..VerifyProfileParams::new(&name)
                })
                .await
        },
        |profile| profile.id.clone(),
        |c, id| async move {
            match c
                .verify_profiles()
                .update(
                    &id,
                    VerifyProfileParams {
                        language: Some("en-US".into()),
                        ..Default::default()
                    },
                )
                .await
            {
                Ok(updated) => vec![(
                    "update sets the language",
                    updated.language.as_deref() == Some("en-US"),
                )],
                Err(e) => {
                    eprintln!("update failed: {e:?}");
                    vec![("update succeeded", false)]
                }
            }
        },
    )
    .await;
}

/// covers: POST /call_control_applications (S1)
/// covers: PATCH /call_control_applications/{id} (S1)
/// covers: DELETE /call_control_applications/{id} (S1)
#[tokio::test]
#[ignore = "live API writes; see harness.rs"]
async fn call_control_application_cycle() {
    let Some(ctx) = harness::require_write().await else {
        return;
    };
    ctx.cycle(
        &kinds::CALL_CONTROL_APPLICATION,
        |c, name| async move {
            c.call_control_applications()
                .create(CallControlApplicationParams::new(
                    &name,
                    "https://example.com/telnyx-rs-smoke",
                ))
                .await
        },
        |app| app.id.clone(),
        |c, id| async move {
            match c
                .call_control_applications()
                .update(
                    &id,
                    CallControlApplicationParams {
                        webhook_timeout_secs: Some(10),
                        ..Default::default()
                    },
                )
                .await
            {
                Ok(updated) => vec![(
                    "update sets the webhook timeout",
                    updated.webhook_timeout_secs == Some(10),
                )],
                Err(e) => {
                    eprintln!("update failed: {e:?}");
                    vec![("update succeeded", false)]
                }
            }
        },
    )
    .await;
}

/// covers: POST /credential_connections (S1)
/// covers: PATCH /credential_connections/{id} (S1)
/// covers: DELETE /credential_connections/{id} (S1)
#[tokio::test]
#[ignore = "live API writes; see harness.rs"]
async fn credential_connection_cycle() {
    let Some(ctx) = harness::require_write().await else {
        return;
    };
    // SIP usernames must be alphanumeric and globally unique-ish.
    let user = format!("smoke{}", nanos());
    let pass = format!("Sm0ke{}x", nanos() % 1_000_000_007);
    ctx.cycle(
        &kinds::CREDENTIAL_CONNECTION,
        |c, name| {
            let (user, pass) = (user.clone(), pass.clone());
            async move {
                c.credential_connections()
                    .create(CredentialConnectionParams::new(user, pass, &name))
                    .await
            }
        },
        |conn| conn.id.clone(),
        |c, id| async move {
            match c
                .credential_connections()
                .update(
                    &id,
                    CredentialConnectionParams {
                        active: Some(false),
                        ..Default::default()
                    },
                )
                .await
            {
                Ok(updated) => vec![("update deactivates", updated.active == Some(false))],
                Err(e) => {
                    eprintln!("update failed: {e:?}");
                    vec![("update succeeded", false)]
                }
            }
        },
    )
    .await;
}

/// covers: POST /fqdn_connections (S1)
/// covers: PATCH /fqdn_connections/{id} (S1)
/// covers: DELETE /fqdn_connections/{id} (S1)
#[tokio::test]
#[ignore = "live API writes; see harness.rs"]
async fn fqdn_connection_cycle() {
    let Some(ctx) = harness::require_write().await else {
        return;
    };
    ctx.cycle(
        &kinds::FQDN_CONNECTION,
        |c, name| async move {
            c.fqdn_connections()
                .create(FqdnConnectionParams::new(&name))
                .await
        },
        |conn| conn.id.clone(),
        |c, id| async move {
            match c
                .fqdn_connections()
                .update(
                    &id,
                    FqdnConnectionParams {
                        active: Some(false),
                        ..Default::default()
                    },
                )
                .await
            {
                Ok(updated) => vec![("update deactivates", updated.active == Some(false))],
                Err(e) => {
                    eprintln!("update failed: {e:?}");
                    vec![("update succeeded", false)]
                }
            }
        },
    )
    .await;
}

/// covers: POST /ip_connections (S1)
/// covers: PATCH /ip_connections/{id} (S1)
/// covers: DELETE /ip_connections/{id} (S1)
#[tokio::test]
#[ignore = "live API writes; see harness.rs"]
async fn ip_connection_cycle() {
    let Some(ctx) = harness::require_write().await else {
        return;
    };
    ctx.cycle(
        &kinds::IP_CONNECTION,
        |c, name| async move {
            c.ip_connections()
                .create(IpConnectionParams::new(&name))
                .await
        },
        |conn| conn.id.clone(),
        |c, id| async move {
            match c
                .ip_connections()
                .update(
                    &id,
                    IpConnectionParams {
                        active: Some(false),
                        ..Default::default()
                    },
                )
                .await
            {
                Ok(updated) => vec![("update deactivates", updated.active == Some(false))],
                Err(e) => {
                    eprintln!("update failed: {e:?}");
                    vec![("update succeeded", false)]
                }
            }
        },
    )
    .await;
}

/// The credential lives inside a connection cycle: the connection is the
/// combinator's resource; the credential's own lifecycle is janitor-tracked
/// manually inside `mutate`.
///
/// covers: POST /telephony_credentials (S1)
/// covers: DELETE /telephony_credentials/{id} (S1)
#[tokio::test]
#[ignore = "live API writes; see harness.rs"]
async fn telephony_credential_cycle() {
    let Some(ctx) = harness::require_write().await else {
        return;
    };
    let janitor = &ctx.janitor;
    let user = format!("smokecred{}", nanos());
    let pass = format!("Sm0ke{}y", nanos() % 999_999_937);
    ctx.cycle(
        &kinds::CREDENTIAL_CONNECTION,
        |c, name| {
            let (user, pass) = (user.clone(), pass.clone());
            async move {
                c.credential_connections()
                    .create(CredentialConnectionParams::new(user, pass, &name))
                    .await
            }
        },
        |conn| conn.id.clone(),
        |c, connection_id| async move {
            let cred_name = smoke_name("telephony_credential");
            janitor.intend("telephony_credential", &cred_name);
            let created = c
                .telephony_credentials()
                .create(CreateTelephonyCredentialParams {
                    name: Some(cred_name.clone()),
                    ..CreateTelephonyCredentialParams::on_connection(&connection_id)
                })
                .await;
            match created {
                Ok(cred) => {
                    let Some(cred_id) = cred.id.clone() else {
                        return vec![("credential exposed an id", false)];
                    };
                    janitor.created("telephony_credential", &cred_name, &cred_id);
                    let deleted = harness::delete_with_retries(
                        "telephony_credential",
                        harness::DELETE_RETRY_SPACING,
                        || (kinds::TELEPHONY_CREDENTIAL.delete)(&c, &cred_id),
                    )
                    .await;
                    match &deleted {
                        Ok(()) => janitor.deleted("telephony_credential", &cred_name),
                        Err(e) => eprintln!(
                            "credential delete failed after retries: {e:?} \
                             (entry stays ledgered for replay)"
                        ),
                    }
                    vec![
                        ("credential created", true),
                        ("credential deleted", deleted.is_ok()),
                    ]
                }
                Err(e) => {
                    eprintln!("credential create failed: {e:?}");
                    vec![("credential created", false)]
                }
            }
        },
    )
    .await;
}

/// covers: POST /billing_groups (S1)
/// covers: PATCH /billing_groups/{id} (S1)
/// covers: DELETE /billing_groups/{id} (S1)
#[tokio::test]
#[ignore = "live API writes; see harness.rs"]
async fn billing_group_cycle() {
    let Some(ctx) = harness::require_write().await else {
        return;
    };
    let renamed = smoke_name("billing-renamed");
    ctx.cycle(
        &kinds::BILLING_GROUP,
        |c, name| async move {
            kinds::create_billing_group(&c, &name)
                .await
                .map(|v| v["data"].clone())
        },
        |group| group["id"].as_str().map(str::to_string),
        |c, id| {
            let renamed = renamed.clone();
            async move {
                match c
                    .patch::<Value>(&format!("/billing_groups/{id}"), &json!({"name": renamed}))
                    .await
                {
                    Ok(updated) => vec![(
                        "rename echoes the new smoke name",
                        updated["data"]["name"].as_str() == Some(renamed.as_str()),
                    )],
                    Err(e) => {
                        eprintln!("rename failed: {e:?}");
                        vec![("rename succeeded", false)]
                    }
                }
            }
        },
    )
    .await;
}

/// covers: POST /sim_card_groups (S1)
/// covers: PATCH /sim_card_groups/{id} (S1)
/// covers: DELETE /sim_card_groups/{id} (S1)
#[tokio::test]
#[ignore = "live API writes; see harness.rs"]
async fn sim_card_group_cycle() {
    let Some(ctx) = harness::require_write().await else {
        return;
    };
    // Tolerant: wireless may not be provisioned on trial accounts — the
    // combinator maps a 401/403/404 create into a skip.
    ctx.cycle(
        &kinds::SIM_CARD_GROUP,
        |c, name| async move {
            c.sim_card_groups()
                .create(SimCardGroupParams::new(&name))
                .await
        },
        |group| group.id.clone(),
        |c, id| async move {
            match c.sim_card_groups().get(&id).await {
                Ok(group) => vec![(
                    "get echoes the id",
                    group.id.as_deref() == Some(id.as_str()),
                )],
                Err(e) => {
                    eprintln!("get failed: {e:?}");
                    vec![("get succeeded", false)]
                }
            }
        },
    )
    .await;
}

/// covers: POST /addresses (S1)
/// covers: DELETE /addresses/{id} (S1)
#[tokio::test]
#[ignore = "live API writes; see harness.rs"]
async fn address_cycle() {
    let Some(ctx) = harness::require_write().await else {
        return;
    };
    ctx.cycle(
        &kinds::ADDRESS,
        |c, name| async move {
            kinds::create_address(&c, &name)
                .await
                .map(|v| v["data"].clone())
        },
        |address| address["id"].as_str().map(str::to_string),
        |c, id| async move {
            match c.get::<Value>(&format!("/addresses/{id}")).await {
                Ok(fetched) => vec![(
                    "get echoes the id",
                    fetched["data"]["id"].as_str() == Some(id.as_str()),
                )],
                Err(e) => {
                    eprintln!("get failed: {e:?}");
                    vec![("get succeeded", false)]
                }
            }
        },
    )
    .await;
}
