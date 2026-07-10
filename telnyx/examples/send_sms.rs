//! Send an SMS.
//!
//! ```console
//! $ export TELNYX_API_KEY=KEY...
//! $ cargo run --example send_sms -- +13125550101 +13125550102 "hello from telnyx-rs"
//! ```
//!
//! (`from` must be an SMS-enabled number on your account; sending costs money.)

use telnyx::messaging::SendMessageParams;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let (Some(to), Some(from)) = (args.next(), args.next()) else {
        anyhow::bail!("usage: send_sms <to E.164> <from E.164> [text]");
    };
    let text = args
        .next()
        .unwrap_or_else(|| "hello from telnyx-rs".to_string());

    let client = telnyx::Client::from_env()?;
    let message = client
        .messages()
        .send(SendMessageParams::sms(to, from, text))
        .await?;

    println!(
        "queued message {} ({} part{})",
        message.id.as_deref().unwrap_or("?"),
        message.parts.unwrap_or(1),
        if message.parts.unwrap_or(1) == 1 {
            ""
        } else {
            "s"
        },
    );
    for recipient in message.to.unwrap_or_default() {
        println!(
            "  → {}: {}",
            recipient.phone_number.as_deref().unwrap_or("?"),
            recipient.status.map(|s| s.to_string()).unwrap_or_default(),
        );
    }
    Ok(())
}
