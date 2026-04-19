use am_core::{MemoryId, SessionId, UserId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Role {
    User,
    Assistant,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationTurn {
    pub session_id: SessionId,
    pub turn_id: String,
    pub role: Role,
    pub text: String,
    pub ts_unix_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EpisodicMemory {
    pub memory_id: MemoryId,
    pub user_id: UserId,
    pub summary: String,
    pub tags: Vec<String>,
    pub source_turn_ids: Vec<String>,
    pub ts_unix_ms: i64,
}
