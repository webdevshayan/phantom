//! Frame codecs for the request and response envelopes. Size limits
//! apply before any parse, so a hostile payload cannot force a decode.

use serde::{de::DeserializeOwned, Serialize};
use thiserror::Error;

use super::{UiRequest, UiResponse};

pub const MAX_FRAME_BYTES: usize = 256 * 1024;

#[derive(Debug, Error)]
pub enum IpcError {
    #[error("frame exceeds the {limit} byte budget")]
    TooLarge { limit: usize },
    #[error("frame is not valid bincode for a known message")]
    Malformed,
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
