//! Helpers for Call Control `client_state`.
//!
//! Telnyx requires `client_state` to be base64 and echoes it back on every
//! event for the call — a free side-channel for your own per-call state.
//! These are explicit helpers (not an auto-encoding wrapper) because you must
//! be able to decode the very same field off inbound webhook events (see
//! [`crate::webhooks`]) symmetrically.
//!
//! ```
//! use telnyx::calls::client_state;
//!
//! #[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug)]
//! struct MyState {
//!     order_id: u64,
//! }
//!
//! let encoded = client_state::encode_json(&MyState { order_id: 42 }).unwrap();
//! let decoded: MyState = client_state::decode_json(&encoded).unwrap();
//! assert_eq!(decoded, MyState { order_id: 42 });
//! ```

use crate::error::Error;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;

/// Base64-encode raw bytes for use as `client_state`.
pub fn encode(bytes: impl AsRef<[u8]>) -> String {
    BASE64.encode(bytes.as_ref())
}

/// Decode a `client_state` value back into raw bytes.
pub fn decode(client_state: &str) -> Result<Vec<u8>, base64::DecodeError> {
    BASE64.decode(client_state.trim())
}

/// Serialize a value to JSON and base64-encode it for `client_state`.
pub fn encode_json<T: serde::Serialize>(value: &T) -> Result<String, Error> {
    let json = serde_json::to_vec(value)
        .map_err(|e| Error::Encode(format!("failed to serialize client_state: {e}")))?;
    Ok(encode(json))
}

/// Decode a `client_state` value produced by [`encode_json`].
pub fn decode_json<T: serde::de::DeserializeOwned>(client_state: &str) -> Result<T, Error> {
    let bytes = decode(client_state)
        .map_err(|e| Error::Encode(format!("client_state is not valid base64: {e}")))?;
    serde_json::from_slice(&bytes).map_err(|e| {
        Error::Encode(format!(
            "client_state did not contain the expected JSON: {e}"
        ))
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn round_trips() {
        let encoded = super::encode("have a nice day =]");
        assert_eq!(encoded, "aGF2ZSBhIG5pY2UgZGF5ID1d");
        assert_eq!(super::decode(&encoded).unwrap(), b"have a nice day =]");

        let json = super::encode_json(&serde_json::json!({"k": 1})).unwrap();
        let back: serde_json::Value = super::decode_json(&json).unwrap();
        assert_eq!(back, serde_json::json!({"k": 1}));

        assert!(super::decode_json::<serde_json::Value>("!!!").is_err());
    }
}
