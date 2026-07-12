//! Runbook: 10DLC brand + campaign DRY RUN (S3 family — but this runbook has
//! **no submit path at all**). It assembles the payloads from env vars,
//! validates them locally, and prints exactly what WOULD be registered with
//! The Campaign Registry plus the fee schedule, then exits.
//!
//! Actual submission is deliberately portal-only: TCR registrations create
//! contractual records with third parties and carry non-refundable fees.
//!
//! ```console
//! $ export TENDLC_COMPANY_NAME="Acme Corporation"
//! $ export TENDLC_DISPLAY_NAME="Acme"
//! $ export TENDLC_EMAIL=compliance@acme.example
//! $ export TENDLC_EIN=111111111
//! $ export TENDLC_VERTICAL=TECHNOLOGY
//! $ cargo run --example tendlc_dry_run
//! ```

mod common;

use telnyx::messaging::{CreateTendlcCampaignParams, TendlcBrandParams};

fn main() -> anyhow::Result<()> {
    let company = common::env_id("TENDLC_COMPANY_NAME")?;
    let display = common::env_id("TENDLC_DISPLAY_NAME")?;
    let email = common::env_id("TENDLC_EMAIL")?;
    let ein = common::env_id("TENDLC_EIN")?;
    let vertical = common::env_id("TENDLC_VERTICAL")?;

    if !email.contains('@') {
        anyhow::bail!("TENDLC_EMAIL={email:?} is not an email address");
    }
    if ein.len() != 9 || !ein.chars().all(|c| c.is_ascii_digit()) {
        anyhow::bail!("TENDLC_EIN={ein:?} is not a 9-digit EIN");
    }

    let brand = TendlcBrandParams {
        company_name: Some(company.clone()),
        ein: Some(ein),
        ..TendlcBrandParams::new("PRIVATE_PROFIT", &display, "US", &email, &vertical)
    };
    let campaign = CreateTendlcCampaignParams {
        message_flow: Some(
            "End users opt in on our website by checking a consent box; STOP to opt out.".into(),
        ),
        subscriber_optin: Some(true),
        subscriber_optout: Some(true),
        subscriber_help: Some(true),
        ..CreateTendlcCampaignParams::new(
            "<brand-id-after-brand-registration>".to_string(),
            "2FA",
            "Login verification codes for Acme accounts",
            "Your Acme verification code is 123456",
        )
    };

    println!("=== 10DLC DRY RUN — nothing will be submitted ===\n");
    println!("would submit brand (POST /10dlc/brand):");
    println!("{}\n", serde_json::to_string_pretty(&brand)?);
    println!("would submit campaign (POST /10dlc/campaignBuilder), after the brand verifies:");
    println!("{}\n", serde_json::to_string_pretty(&campaign)?);
    println!("fee schedule (see https://telnyx.com/pricing and TCR):");
    println!("  - brand registration: one-time TCR fee (non-refundable)");
    println!("  - standard campaign: recurring monthly TCR fee per campaign");
    println!("  - carrier pass-through fees vary by carrier and use case");
    println!(
        "\nThis runbook never submits. Register through the portal when the payloads look right: \
         https://portal.telnyx.com → Messaging → 10DLC."
    );
    Ok(())
}
