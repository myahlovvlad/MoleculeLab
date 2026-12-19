use crate::{CoreError, ErrorCode, Result};
use serde::Serialize;
use sha2::{Digest, Sha256};

pub fn bytes_sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

// Only stable, explicitly ordered typed data is passed here; not a general canonical JSON standard.
pub fn typed_sha256<T: Serialize>(value: &T) -> Result<String> {
    serde_json::to_vec(value).map(|bytes| bytes_sha256(&bytes))
        .map_err(|e| CoreError::new(ErrorCode::ProviderError, e.to_string()))
}
