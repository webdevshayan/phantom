//! Frame codecs for the request and response envelopes. Size limits
//! apply before any parse, so a hostile payload cannot force a decode.

use serde::{de::DeserializeOwned, Serialize};
use thiserror::Error;

use super::{UiRequest, UiResponse, MAX_FRAME_BYTES};

#[derive(Debug, Error)]
pub enum IpcError {
    #[error("frame exceeds the {limit} byte budget")]
    TooLarge { limit: usize },
    #[error("frame is not valid bincode for a known message")]
    Malformed,
    #[error("the render layer must send raw bincode frames")]
    NotRawFrame,
    #[error("the frame carrier is not valid base64")]
    Carrier,
}

/// Decode a request frame. Anything oversized or unknown is refused
/// before it can reach the domain modules.
pub fn decode_request(bytes: &[u8]) -> Result<UiRequest, IpcError> {
    if bytes.len() > MAX_FRAME_BYTES {
        return Err(IpcError::TooLarge {
            limit: MAX_FRAME_BYTES,
        });
    }
    bincode::deserialize(bytes).map_err(|_| IpcError::Malformed)
}

/// Decode any owned payload with the same size guard; used by tests.
pub fn decode_payload<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, IpcError> {
    if bytes.len() > MAX_FRAME_BYTES {
        return Err(IpcError::TooLarge {
            limit: MAX_FRAME_BYTES,
        });
    }
    bincode::deserialize(bytes).map_err(|_| IpcError::Malformed)
}

/// The android postMessage bridge is a string-only channel: a raw
/// octet-stream body cannot reach the core there, so the render layer
/// wraps the same bincode frame in one base64 string. This unwraps
/// the carrier; the budget gate and the decode stay upstream (see
/// `decode_request`). Any other JSON shape is refused at the door.
pub fn decode_carrier(value: &serde_json::Value) -> Result<Vec<u8>, IpcError> {
    let encoded = match value {
        serde_json::Value::String(encoded) => encoded,
        _ => return Err(IpcError::NotRawFrame),
    };
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD
        .decode(encoded.as_bytes())
        .map_err(|_| IpcError::Carrier)
}

/// Encode a response frame, guarding the budget on the way out.
pub fn encode_response(value: &UiResponse) -> Result<Vec<u8>, IpcError> {
    let bytes = bincode::serialize(value).map_err(|_| IpcError::Malformed)?;
    if bytes.len() > MAX_FRAME_BYTES {
        return Err(IpcError::TooLarge {
            limit: MAX_FRAME_BYTES,
        });
    }
    Ok(bytes)
}

/// Serialize helper for shell glue that only needs the bytes.
pub fn serialize<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, IpcError> {
    bincode::serialize(value).map_err(|_| IpcError::Malformed)
}
