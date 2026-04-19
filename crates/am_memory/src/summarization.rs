use async_trait::async_trait;

use am_core::AmResult;

use crate::model::ConversationTurn;

#[async_trait]
pub trait MemorySummarizer: Send + Sync {
    async fn summarize_episode(&self, turns: &[ConversationTurn]) -> AmResult<String>;
}
