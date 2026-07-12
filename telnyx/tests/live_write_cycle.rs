//! Opt-in live **write** tests: create→verify→delete cycles on free,
//! reversible resources, proving POST/PATCH/DELETE against production.
//!
//! Requires BOTH `TELNYX_TEST_API_KEY` and `TELNYX_TEST_WRITE=1` — the extra
//! flag exists so nobody mutates an account by accident. Everything created
//! is named `telnyx-rs-smoke-…`; if a test dies between create and delete,
//! the leftover is identifiable and harmless (all resources here are free).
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
    format!("telnyx-rs-smoke-{kind}-{nanos}")
}

#[tokio::test]
#[ignore = "live API writes; requires TELNYX_TEST_API_KEY and TELNYX_TEST_WRITE=1"]
async fn messaging_profile_create_update_delete_cycle() {
    let client = skip_without_write_optin!();
    let name = smoke_name("msgprof");

    let created = client
        .messaging_profiles()
        .create(CreateMessagingProfileParams::new(&name, vec!["US".into()]))
        .await
        .expect("create messaging profile");
    let id = created.id.clone().expect("created profile has an id");
    assert_eq!(created.name.as_deref(), Some(name.as_str()));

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
        .await
        .expect("update messaging profile");
    assert_eq!(updated.name.as_deref(), Some(renamed.as_str()));

    let deleted = client
        .messaging_profiles()
        .delete(&id)
        .await
        .expect("delete messaging profile");
    assert_eq!(deleted.id.as_deref(), Some(id.as_str()));
    eprintln!("messaging profile cycle OK ({id})");
}

#[tokio::test]
#[ignore = "live API writes; requires TELNYX_TEST_API_KEY and TELNYX_TEST_WRITE=1"]
async fn outbound_voice_profile_create_delete_cycle() {
    let client = skip_without_write_optin!();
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
    let name = smoke_name("verify");

    // Production requires at least one channel configuration (error 10015
    // otherwise), even though the spec marks every field optional.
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
