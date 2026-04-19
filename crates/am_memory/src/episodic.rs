use crate::model::EpisodicMemory;

pub fn is_recent(memory: &EpisodicMemory, now_ms: i64, max_age_ms: i64) -> bool {
    now_ms.saturating_sub(memory.ts_unix_ms) <= max_age_ms
}
