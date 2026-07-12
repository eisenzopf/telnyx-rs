//! Runbook: buy the cheapest quickship number, then IMMEDIATELY release it
//! (S3 — spends real money; the release does not refund the upfront cost and
//! monthly charges may prorate).
//!
//! Exists to production-verify the order → purchased → release path exactly
//! once, deliberately, with human eyes on it.
//!
//! ```console
//! $ export TELNYX_API_KEY=KEY...
//! $ cargo run --example buy_and_release_number -- US    # add --yes to skip the prompt
//! ```

mod common;

use std::time::Duration;
use telnyx::numbers::{
    CreateNumberOrderParams, ListPhoneNumbersParams, NumberFeatureName,
    SearchAvailablePhoneNumbersParams,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let country = std::env::args()
        .skip(1)
        .find(|a| a != "--yes")
        .unwrap_or_else(|| "US".to_string());

    let client = telnyx::Client::from_env()?;

    // 1. Find the candidate and its real price BEFORE asking for consent.
    let found = client
        .available_phone_numbers()
        .list(SearchAvailablePhoneNumbersParams {
            filter_limit: Some(1),
            filter_quickship: Some(true),
            filter_best_effort: Some(false),
            ..SearchAvailablePhoneNumbersParams::in_country(
                &country,
                [NumberFeatureName::Sms, NumberFeatureName::Voice],
            )
        })
        .await?;
    let Some(candidate) = found.data.first() else {
        anyhow::bail!("no quickship numbers available in {country}");
    };
    let number = candidate
        .phone_number
        .clone()
        .ok_or_else(|| anyhow::anyhow!("search hit had no phone_number"))?;
    let (upfront, monthly, currency) = candidate
        .cost_information
        .as_ref()
        .map(|c| {
            (
                c.upfront_cost.clone().unwrap_or_else(|| "?".into()),
                c.monthly_cost.clone().unwrap_or_else(|| "?".into()),
                c.currency.clone().unwrap_or_else(|| "USD".into()),
            )
        })
        .unwrap_or_else(|| ("?".into(), "?".into(), "USD".into()));

    common::Plan {
        title: "buy one number and immediately release it",
        actions: vec![
            format!("POST /number_orders for {number} (smoke-tagged customer_reference)"),
            "poll the order until it completes".into(),
            format!("DELETE /phone_numbers/{{id}} to release {number} right away"),
        ],
        est_cost: Some(format!(
            "{upfront} {currency} upfront + up to {monthly} {currency} (possibly prorated) — the release does NOT refund"
        )),
    }
    .confirm()?;

    // 2. Order, smoke-tagged.
    let reference = common::smoke_name("number-order");
    let order = client
        .number_orders()
        .create(CreateNumberOrderParams {
            customer_reference: Some(reference.clone()),
            ..CreateNumberOrderParams::for_numbers([number.clone()])
        })
        .await?;
    println!(
        "order {} status {:?}",
        order.id.as_deref().unwrap_or("?"),
        order.status
    );

    // 3. Poll until the number shows up on the account (~seconds for quickship).
    let mut owned_id = None;
    for attempt in 1..=15 {
        tokio::time::sleep(Duration::from_secs(2)).await;
        let owned = client
            .phone_numbers()
            .list(ListPhoneNumbersParams {
                filter_phone_number: Some(number.clone()),
                ..Default::default()
            })
            .await?;
        if let Some(hit) = owned.data.first() {
            owned_id = hit.id.clone();
            break;
        }
        eprintln!("  waiting for {number} to appear on the account ({attempt}/15)…");
    }
    let Some(id) = owned_id else {
        anyhow::bail!(
            "{number} never appeared on the account — check the portal and release it manually \
             (order reference {reference})"
        );
    };

    // 4. Release immediately.
    let released = client.phone_numbers().delete(&id).await?;
    println!(
        "released {} ({}) — status {:?}",
        number, id, released.status
    );
    println!(
        "NOTE: the upfront charge stands and the monthly rate may prorate; \
         verify in the portal that no number named by reference {reference} remains"
    );
    Ok(())
}
