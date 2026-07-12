//! Search available numbers (S0 — read-only, free).
//!
//! ```console
//! $ export TELNYX_API_KEY=KEY...
//! $ cargo run --example search_and_order_number -- US
//! ```
//!
//! Purchasing moved to the `buy_and_release_number` runbook, which prints a
//! plan and requires confirmation — this example never spends money.

use telnyx::numbers::{NumberFeatureName, SearchAvailablePhoneNumbersParams};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let country = std::env::args().nth(1).unwrap_or_else(|| "US".to_string());

    let client = telnyx::Client::from_env()?;

    let found = client
        .available_phone_numbers()
        .list(SearchAvailablePhoneNumbersParams {
            filter_limit: Some(5),
            filter_quickship: Some(true),
            ..SearchAvailablePhoneNumbersParams::in_country(
                &country,
                [NumberFeatureName::Sms, NumberFeatureName::Voice],
            )
        })
        .await?;

    if found.data.is_empty() {
        println!("no numbers found in {country}");
        return Ok(());
    }
    for number in &found.data {
        println!(
            "{}  monthly: {} {}",
            number.phone_number.as_deref().unwrap_or("?"),
            number
                .cost_information
                .as_ref()
                .and_then(|c| c.monthly_cost.as_deref())
                .unwrap_or("?"),
            number
                .cost_information
                .as_ref()
                .and_then(|c| c.currency.as_deref())
                .unwrap_or(""),
        );
    }
    println!(
        "\n(to purchase, use the confirmed runbook: cargo run --example buy_and_release_number)"
    );
    Ok(())
}
