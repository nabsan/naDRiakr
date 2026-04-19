use std::sync::Arc;

use am_core::{AmResult, UserId};

use crate::model::EpisodicMemory;
use crate::{ConversationTurn, MemoryRepository, MemorySummarizer};

pub struct MemoryService<R, S> {
    repo: Arc<R>,
    summarizer: Arc<S>,
}

impl<R, S> MemoryService<R, S>
where
    R: MemoryRepository + 'static,
    S: MemorySummarizer + 'static,
{
    pub fn new(repo: Arc<R>, summarizer: Arc<S>) -> Self {
        Self { repo, summarizer }
    }

    pub async fn materialize_episode(
        &self,
        user_id: UserId,
        memory_id: String,
        turns: &[ConversationTurn],
        tags: Vec<String>,
    ) -> AmResult<EpisodicMemory> {
        let summary = self.summarizer.summarize_episode(turns).await?;
        let memory = EpisodicMemory {
            memory_id,
            user_id,
            summary,
            tags,
            source_turn_ids: turns.iter().map(|turn| turn.turn_id.clone()).collect(),
            ts_unix_ms: turns.last().map(|turn| turn.ts_unix_ms).unwrap_or_default(),
        };
        self.repo.put_memory(memory.clone()).await?;
        Ok(memory)
    }
}
