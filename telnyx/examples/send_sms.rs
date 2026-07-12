//! Runbook: send one real SMS (S3 — costs money, leaves the account).
//!
//! Destinations come from validated env vars, never positional args — a
//! mistyped positional number texts a stranger.
//!
//! ```console
//! $ export TELNYX_API_KEY=KEY...
//! $ export TELNYX_SMS_TO=+13125550101      # a number you control
//! $ export TELNYX_SMS_FROM=+13125550102    # an SMS-enabled number on your account
//! $ cargo run --example send_sms -- "hello from telnyx-rs"     # add --yes to skip the prompt
//! ```

mod common;

use telnyx::messaging::SendMessageParams;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let to = common::env_e164("TELNYX_SMS_TO")?;
    let from = common::env_e164("TELNYX_SMS_FROM")?;
    let text = std::env::args()
        .skip(1)
        .find(|a| a != "--yes")
        .unwrap_or_else(|| "hello from telnyx-rs".to_string());

    common::Plan {
        title: "send one SMS",
        actions: vec![
            format!("POST /messages: {from} → {to}"),
            format!("text: {text:?}"),
        ],
        est_cost: Some("~1–2¢ (per-message rate for the from-number's country)".into()),
    }
    .confirm()?;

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
    println!("nothing was created that needs cleanup");
    Ok(())
}
