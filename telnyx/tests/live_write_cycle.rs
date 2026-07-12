//! Opt-in live **write** tests: create→verify→delete cycles on free,
//! reversible resources, proving POST/PATCH/DELETE against production.
//!
//! Requires BOTH `TELNYX_TEST_API_KEY` and `TELNYX_TEST_WRITE=1` — the extra
//! flag exists so nobody mutates an account by accident. Everything created
//! is named `telnyx-rs-smoke-…`, and every test starts by sweeping leftovers
//! from earlier failed runs (a truncated create *response* can orphan a
//! resource whose id we never learned — the sweep is the recovery path).
//!
//! ```console
//! TELNYX_TEST_API_KEY=KEY… TELNYX_TEST_WRITE=1 \
//!     cargo test -p telnyx --test live_write_cycle -- --ignored
//! ```

use std::time::{SystemTime, UNIX_EPOCH};
use telnyx::messaging::{CreateMessagingProfileParams, UpdateMessagingProfileParams};
use telnyx::sip::OutboundVoiceProfileParams;
use telnyx::texml::TexmlApplicationParams;
use telnyx::verify::VerifyProfileParams;

const SMOKE_PREFIX: &str = "telnyx-rs-smoke-";

fn write_client() -> Option<telnyx::Client> {
    let key = std::env::var("TELNYX_TEST_API_KEY").ok()?;
    if key.is_empty() {
        return None;
    }
    if std::env::var("TELNYX_TEST_WRITE").as_deref() != Ok("1") {
        eprintln!("skipping: TELNYX_TEST_WRITE=1 not set (write tests are opt-in)");
        return None;
    }
    Some(telnyx::Client::new(key))
}

macro_rules! skip_without_write_optin {
    () => {
        match write_client() {
            Some(client) => client,
            None => {
                eprintln!("skipping: needs TELNYX_TEST_API_KEY and TELNYX_TEST_WRITE=1");
                return;
            }
        }
    };
}

fn smoke_name(kind: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{SMOKE_PREFIX}{kind}-{nanos}")
}

#[tokio::test]
#[ignore = "live API writes; requires TELNYX_TEST_API_KEY and TELNYX_TEST_WRITE=1"]
async fn messaging_profile_create_update_delete_cycle() {
    let client = skip_without_write_optin!();

    // Sweep leftovers from earlier failed runs.
    let existing = client
        .messaging_profiles()
        .list(Default::default())
        .await
        .expect("list messaging profiles for sweep");
    for profile in &existing.data {
        if let (Some(id), Some(name)) = (&profile.id, &profile.name) {
            if name.starts_with(SMOKE_PREFIX) {
                eprintln!("sweeping leftover messaging profile {name} ({id})");
                let _ = client.messaging_profiles().delete(id).await;
            }
        }
    }

    let name = smoke_name("msgprof");
    let created = client
        .messaging_profiles()
        .create(CreateMessagingProfileParams::new(&name, vec!["US".into()]))
        .await
        .expect("create messaging profile");
    let id = created.id.clone().expect("created profile has an id");

    let renamed = format!("{name}-renamed");
    let updated = client
        .messaging_profiles()
        .update(
            &id,
            UpdateMessagingProfileParams {
                name: Some(renamed.clone()),
                ..Default::default()
            },
        )
        .await;

    // Delete BEFORE asserting so a failed expectation can't orphan the
    // resource.
    let deleted = client
        .messaging_profiles()
        .delete(&id)
        .await
        .expect("delete messaging profile");

    assert_eq!(created.name.as_deref(), Some(name.as_str()));
    let updated = updated.expect("update messaging profile");
    assert_eq!(updated.name.as_deref(), Some(renamed.as_str()));
    assert_eq!(deleted.id.as_deref(), Some(id.as_str()));
    eprintln!("messaging profile cycle OK ({id})");
}

#[tokio::test]
#[ignore = "live API writes; requires TELNYX_TEST_API_KEY and TELNYX_TEST_WRITE=1"]
async fn outbound_voice_profile_create_delete_cycle() {
    let client = skip_without_write_optin!();

    let existing = client
        .outbound_voice_profiles()
        .list(Default::default())
        .await
        .expect("list outbound voice profiles for sweep");
    for profile in &existing.data {
        if let (Some(id), Some(name)) = (&profile.id, &profile.name) {
            if name.starts_with(SMOKE_PREFIX) {
                eprintln!("sweeping leftover outbound voice profile {name} ({id})");
                let _ = client.outbound_voice_profiles().delete(id).await;
            }
        }
    }

    let name = smoke_name("ovp");
    let created = client
        .outbound_voice_profiles()
        .create(OutboundVoiceProfileParams::new(&name))
        .await
        .expect("create outbound voice profile");
    let id = created.id.clone().expect("created profile has an id");

    let deleted = client
        .outbound_voice_profiles()
        .delete(&id)
        .await
        .expect("delete outbound voice profile");

    assert_eq!(deleted.id.as_deref(), Some(id.as_str()));
    eprintln!("outbound voice profile cycle OK ({id})");
}

#[tokio::test]
#[ignore = "live API writes; requires TELNYX_TEST_API_KEY and TELNYX_TEST_WRITE=1"]
async fn texml_application_create_delete_cycle() {
    let client = skip_without_write_optin!();

    let existing = client
        .texml_applications()
        .list(telnyx::texml::ListTexmlApplicationsParams {
            filter_friendly_name_contains: Some(SMOKE_PREFIX.into()),
            ..Default::default()
        })
        .await
        .expect("list texml applications for sweep");
    for app in &existing.data {
        if let Some(id) = &app.id {
            eprintln!(
                "sweeping leftover texml application {} ({id})",
                app.friendly_name.as_deref().unwrap_or("?")
            );
            let _ = client.texml_applications().delete(id).await;
        }
    }

    let name = smoke_name("texml");
    let created = client
        .texml_applications()
        .create(TexmlApplicationParams::new(
            &name,
            "https://example.com/telnyx-rs-smoke",
        ))
        .await
        .expect("create texml application");
    let id = created.id.clone().expect("created application has an id");

    let deleted = client
        .texml_applications()
        .delete(&id)
        .await
        .expect("delete texml application");

    assert_eq!(deleted.id.as_deref(), Some(id.as_str()));
    eprintln!("TeXML application cycle OK ({id})");
}

#[tokio::test]
#[ignore = "live API writes; requires TELNYX_TEST_API_KEY and TELNYX_TEST_WRITE=1"]
async fn verify_profile_create_delete_cycle() {
    let client = skip_without_write_optin!();

    let existing = client
        .verify_profiles()
        .list(Default::default())
        .await
        .expect("list verify profiles for sweep");
    for profile in &existing.data {
        if let (Some(id), Some(name)) = (&profile.id, &profile.name) {
            if name.starts_with(SMOKE_PREFIX) {
                eprintln!("sweeping leftover verify profile {name} ({id})");
                let _ = client.verify_profiles().delete(id).await;
            }
        }
    }

    let name = smoke_name("verify");
    // Production requires at least one channel configuration (error 10015
    // otherwise), even though the spec marks every create field optional.
    let created = client
        .verify_profiles()
        .create(VerifyProfileParams {
            sms: Some(serde_json::json!({
                "whitelisted_destinations": ["US"],
                "default_verification_timeout_secs": 300
            })),
            ..VerifyProfileParams::new(&name)
        })
        .await
        .expect("create verify profile");
    let id = created.id.clone().expect("created profile has an id");

    let deleted = client
        .verify_profiles()
        .delete(&id)
        .await
        .expect("delete verify profile");

    assert_eq!(deleted.id.as_deref(), Some(id.as_str()));
    eprintln!("verify profile cycle OK ({id})");
}
