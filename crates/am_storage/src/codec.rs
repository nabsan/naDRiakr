use am_core::{AmError, AmResult};
use serde::{Serialize, de::DeserializeOwned};

pub fn encode_json<T: Serialize>(value: &T) -> AmResult<Vec<u8>> {
    serde_json::to_vec(value).map_err(|err| AmError::Serialization(err.to_string()))
}

pub fn decode_json<T: DeserializeOwned>(bytes: &[u8]) -> AmResult<T> {
    serde_json::from_slice(bytes).map_err(|err| AmError::Serialization(err.to_string()))
}
