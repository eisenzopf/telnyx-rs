//! Search available numbers and (optionally) buy the first hit.
//!
//! ```console
//! $ export TELNYX_API_KEY=KEY...
//! $ cargo run --example search_and_order_number -- US            # search only
//! $ cargo run --example search_and_order_number -- US --order    # BUYS the first hit
//! ```

use telnyx::numbers::{
    CreateNumberOrderParams, NumberFeatureName, SearchAvailablePhoneNumbersParams,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let country = args.next().unwrap_or_else(|| "US".to_string());
    let place_order = args.next().as_deref() == Some("--order");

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

    if !place_order {
        println!("\n(pass --order to purchase the first hit — this costs money)");
        return Ok(());
    }

    let first = found.data[0].phone_number.clone().unwrap();
    let order = client
        .number_orders()
        .create(CreateNumberOrderParams::for_numbers([first.clone()]))
        .await?;
    println!(
        "\nordered {first}: order {} is {:?}",
        order.id.as_deref().unwrap_or("?"),
        order.status
    );
    Ok(())
}
