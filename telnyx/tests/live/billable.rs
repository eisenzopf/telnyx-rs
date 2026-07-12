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
    let created = ctx
        .client
        .verify_profiles()
        .create(VerifyProfileParams {
            sms: Some(json!({
                "whitelisted_destinations": ["*"],
                "default_verification_timeout_secs": 300
            })),
            ..VerifyProfileParams::new(&name)
        })
        .await;
    let profile = match created {
        Ok(p) => p,
        Err(e) if harness::is_unprovisioned(&e) => {
            eprintln!("verify profiles: not available on this account ({e}) — skipping");
            ctx.janitor.deleted("verify_profile", &name); // nothing was created
            meter().report();
            return;
        }
        Err(e) => panic!(
            "create ephemeral verify profile: {e:?} \
             (intent ledgered; the janitor will sweep `{name}` by name)"
        ),
    };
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
    let deleted =
        harness::delete_with_retries("verify_profile", harness::DELETE_RETRY_SPACING, || {
            (kinds::VERIFY_PROFILE.delete)(&ctx.client, &profile_id)
        })
        .await;
    if deleted.is_ok() {
        ctx.janitor.deleted("verify_profile", &name);
    }

    // Account-tier gates on the trigger skip; the 5¢ reservation
    // deliberately stays counted — the meter over-estimates, never under.
    let Some(verification) =
        harness::ok_or_unprovisioned("trigger verification SMS to own number", triggered)
    else {
        deleted.expect("delete ephemeral verify profile");
        meter().report();
        return;
    };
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
    let looked_up = ctx
        .client
        .number_lookup()
        .lookup(&ctx.own_number, [LookupType::Carrier])
        .await;
    // Telnyx tier-gates billed lookup data sets (403 code 10038, observed on
    // a trial account that had allowed the identical call a day earlier).
    // The 2¢ reservation deliberately stays counted.
    let Some(info) = harness::ok_or_unprovisioned("billed carrier lookup of own number", looked_up)
    else {
        meter().report();
        return;
    };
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
    let completed = ctx
        .client
        .ai()
        .chat_completion(ChatCompletionParams {
            max_tokens: Some(16), // the cap the COSTS estimate assumes
            ..ChatCompletionParams::new(model, [ChatMessage::user("Reply with one word.")])
        })
        .await;
    // Same tier-gate tolerance as the other billables; reservation stays.
    let Some(completion) = harness::ok_or_unprovisioned("capped chat completion", completed) else {
        meter().report();
        return;
    };
    eprintln!("completion: {:?}", completion.first_content());
    meter().report();
}

// Ensure kinds referenced here stay registered with the sweeper.
#[test]
fn billable_ephemeral_kinds_are_sweepable() {
    assert!(kinds::by_name("verify_profile").is_some());
}
