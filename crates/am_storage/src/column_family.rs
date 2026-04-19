pub const CONVERSATION_RAW: &str = "conversation_raw";
pub const MEMORY_SUMMARY: &str = "memory_summary";
pub const MEMORY_TAG_INDEX: &str = "memory_tag_index";
pub const MEMORY_EMBEDDING_META: &str = "memory_embedding_meta";
pub const AGENT_STATE: &str = "agent_state";
pub const REPLICATION_LOG: &str = "replication_log";

pub fn default_column_families() -> Vec<&'static str> {
    vec![
        CONVERSATION_RAW,
        MEMORY_SUMMARY,
        MEMORY_TAG_INDEX,
        MEMORY_EMBEDDING_META,
        AGENT_STATE,
        REPLICATION_LOG,
    ]
}
