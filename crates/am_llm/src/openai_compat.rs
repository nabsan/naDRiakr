use async_trait::async_trait;

use am_core::{AmError, AmResult};

use crate::chat::{ChatModel, ChatRequest, ChatResponse};

#[derive(Debug, Default, Clone)]
pub struct OpenAiCompatChatModel;

#[async_trait]
impl ChatModel for OpenAiCompatChatModel {
    async fn complete(&self, _req: ChatRequest) -> AmResult<ChatResponse> {
        Err(AmError::Llm(
            "OpenAI-compatible backend is not implemented yet".to_string(),
        ))
    }
}
