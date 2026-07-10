//! Stream every phone number on the account (auto-pagination demo).
//!
//! ```console
//! $ export TELNYX_API_KEY=KEY...
//! $ cargo run --example list_all_numbers
//! ```

use futures_util::TryStreamExt;
use telnyx::numbers::ListPhoneNumbersParams;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let client = telnyx::Client::from_env()?;

    let mut stream = std::pin::pin!(client.phone_numbers().list_stream(ListPhoneNumbersParams {
        page_size: Some(100),
        ..Default::default()
    }));

    let mut count = 0usize;
    while let Some(number) = stream.try_next().await? {
        count += 1;
        println!(
            "{}  {}  {}",
            number.phone_number.as_deref().unwrap_or("?"),
            number.status.map(|s| s.to_string()).unwrap_or_default(),
            number.connection_name.as_deref().unwrap_or("-"),
        );
    }
    println!("\n{count} number(s) total");
    Ok(())
}
