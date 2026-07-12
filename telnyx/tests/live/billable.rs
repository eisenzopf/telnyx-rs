//! S2 billable-benign tests: small, spend-metered costs whose only external
//! effect targets the account's own verified number (never a parameter — the
//! destination comes exclusively from `SpendCtx::own_number`). Every test
//! reserves its estimated cost from the meter BEFORE calling, and skips if
//! the `TELNYX_TEST_SPEND_CENTS` cap would be exceeded.

use crate::harness::{self, meter, smoke_name};
use crate::kinds;
use serde_json::json;
use telnyx::ai::{ChatCompletionParams, ChatMessage};
use telnyx::lookup::LookupType;
use telnyx::verify::{CreateVerificationParams, VerifyProfileParams};

/// covers: POST /verifications/sms (S2)
#[tokio::test]
#[ignore = "live API spend; see harness.rs"]
async fn verify_sms_to_own_verified_number() {
    let Some(ctx) = harness::require_spend().await else {
        return;
    };
    if !meter().try_charge("verify.sms") {
        return;
    }

    // The verify profile itself is S1 (free); the trigger is the S2 part.
    let name = smoke_name("verify_profile");
    ctx.janitor.intend("verify_profile", &name);
    let profile = ctx
        .client
        .verify_profiles()
        .create(VerifyProfileParams {
            sms: Some(json!({
                "whitelisted_destinations": ["*"],
                "default_verification_timeout_secs": 300
            })),
            ..VerifyProfileParams::new(&name)
        })
        .await
        .expect("create ephemeral verify profile");
    let profile_id = profile.id.clone().expect("profile id");
    ctx.janitor.created("verify_profile", &name, &profile_id);

    let triggered = ctx
        .client
        .verifications()
        .trigger_sms(CreateVerificationParams::new(
            &ctx.own_number, // the ONLY legal S2 destination
            &profile_id,
        ))
        .await;

    // Delete the profile BEFORE asserting on the trigger.
    let deleted = ctx.client.verify_profiles().delete(&profile_id).await;
    if deleted.is_ok() {
        ctx.janitor.deleted("verify_profile", &name);
    }

    let verification = triggered.expect("trigger verification SMS to own number");
    assert!(verification.id.is_some(), "verification has an id");
    eprintln!(
        "verification {} → {} is {:?}",
        verification.id.as_deref().unwrap_or("?"),
        ctx.own_number,
        verification.status
    );
    deleted.expect("delete ephemeral verify profile");
    meter().report();
}

/// covers: GET /number_lookup/{phone_number} (S2)
#[tokio::test]
#[ignore = "live API spend; see harness.rs"]
async fn billed_lookup_of_own_number_parses() {
    let Some(ctx) = harness::require_spend().await else {
        return;
    };
    if !meter().try_charge("lookup.carrier") {
        return;
    }
    let info = ctx
        .client
        .number_lookup()
        .lookup(&ctx.own_number, [LookupType::Carrier])
        .await
        .expect("billed carrier lookup of own number");
    eprintln!(
        "lookup of {}: carrier {:?}",
        ctx.own_number,
        info.carrier.as_ref().and_then(|c| c.name.as_deref())
    );
    meter().report();
}

/// covers: POST /ai/chat/completions (S2)
#[tokio::test]
#[ignore = "live API spend; see harness.rs"]
async fn ai_completion_minimal() {
    let Some(ctx) = harness::require_spend().await else {
        return;
    };
    if !meter().try_charge("ai.completion") {
        return;
    }
    // Pick a model from the (free) catalog, then run a hard-capped completion.
    let models = ctx.client.ai().models().await.expect("list models");
    let model = models
        .data
        .first()
        .and_then(|m| m.id.clone())
        .expect("at least one model in the catalog");
    let completion = ctx
        .client
        .ai()
        .chat_completion(ChatCompletionParams {
            max_tokens: Some(16), // the cap the COSTS estimate assumes
            ..ChatCompletionParams::new(model, [ChatMessage::user("Reply with one word.")])
        })
        .await
        .expect("capped chat completion");
    eprintln!("completion: {:?}", completion.first_content());
    meter().report();
}

// Ensure kinds referenced here stay registered with the sweeper.
#[test]
fn billable_ephemeral_kinds_are_sweepable() {
    assert!(kinds::by_name("verify_profile").is_some());
}
