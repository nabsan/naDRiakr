use serde::{Deserialize, Serialize};
use thiserror::Error;

pub type NodeId = String;
pub type PartitionId = u16;
pub type AgentId = String;
pub type SessionId = String;
pub type MemoryId = String;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct UserId(pub String);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterConfig {
    pub node_id: NodeId,
    pub partitions: u16,
    pub replicas: u16,
}

impl Default for ClusterConfig {
    fn default() -> Self {
        Self {
            node_id: "node-0".to_string(),
            partitions: 8,
            replicas: 1,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageConfig {
    pub data_dir: String,
}

impl Default for StorageConfig {
    fn default() -> Self {
        Self {
            data_dir: "./data".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppConfig {
    pub cluster: ClusterConfig,
    pub storage: StorageConfig,
}

pub type AmResult<T> = Result<T, AmError>;

#[derive(Debug, Error)]
pub enum AmError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("storage error: {0}")]
    Storage(String),
    #[error("cluster error: {0}")]
    Cluster(String),
    #[error("llm error: {0}")]
    Llm(String),
    #[error("serialization error: {0}")]
    Serialization(String),
    #[error("fatal invariant violation: {0}")]
    Fatal(String),
}
