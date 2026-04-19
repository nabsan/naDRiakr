use async_trait::async_trait;

use am_core::AmResult;
use am_memory::{ConversationTurn, MemorySummarizer};

use crate::chat::{ChatModel, ChatRequest, ChatResponse};
use crate::embed::EmbeddingModel;

#[derive(Debug, Clone)]
pub struct MockChatModel {
    prefix: String,
}

impl MockChatModel {
    pub fn new(prefix: impl Into<String>) -> Self {
        Self {
            prefix: prefix.into(),
        }
    }
}

#[async_trait]
impl ChatModel for MockChatModel {
    async fn complete(&self, req: ChatRequest) -> AmResult<ChatResponse> {
        Ok(ChatResponse {
            content: format!("{}{}", self.prefix, req.prompt),
        })
    }
}

#[derive(Debug, Clone, Default)]
pub struct MockEmbeddingModel;

#[async_trait]
impl EmbeddingModel for MockEmbeddingModel {
    async fn embed(&self, texts: &[String]) -> AmResult<Vec<Vec<f32>>> {
        Ok(texts
            .iter()
            .map(|text| vec![text.len() as f32, 1.0, 0.0])
            .collect())
    }
}

#[derive(Debug, Clone, Default)]
pub struct MockSummarizer;

#[async_trait]
impl MemorySummarizer for MockSummarizer {
    async fn summarize_episode(&self, turns: &[ConversationTurn]) -> AmResult<String> {
        Ok(turns
            .iter()
            .map(|turn| turn.text.as_str())
            .collect::<Vec<_>>()
            .join(" / "))
    }
}
