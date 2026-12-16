use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DatasetSource {
    pub provider: String,
    pub source_id: String,
    pub sha256: String,
    pub byte_length: u64,
    pub request_start: Option<String>,
    pub request_end: Option<String>,
}
