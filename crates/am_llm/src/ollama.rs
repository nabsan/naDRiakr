use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use am_core::{AmError, AmResult};

use crate::chat::{ChatModel, ChatRequest, ChatResponse};

#[derive(Clone)]
pub struct OllamaChatModel {
    client: reqwest::Client,
    endpoint: String,
    model: String,
}

impl OllamaChatModel {
    pub fn new(endpoint: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            client: reqwest::Client::new(),
            endpoint: endpoint.into(),
            model: model.into(),
        }
    }
}

#[derive(Serialize)]
struct OllamaRequest<'a> {
    model: &'a str,
    prompt: &'a str,
    system: Option<&'a str>,
    stream: bool,
}

#[derive(Deserialize)]
struct OllamaResponse {
    response: String,
}

#[async_trait]
impl ChatModel for OllamaChatModel {
    async fn complete(&self, req: ChatRequest) -> AmResult<ChatResponse> {
        let response = self
            .client
            .post(format!("{}/api/generate", self.endpoint))
            .json(&OllamaRequest {
                model: &self.model,
                prompt: &req.prompt,
                system: req.system.as_deref(),
                stream: false,
            })
            .send()
            .await
            .map_err(|err| AmError::Llm(err.to_string()))?;

        let body: OllamaResponse = response
            .json()
            .await
            .map_err(|err| AmError::Llm(err.to_string()))?;

        Ok(ChatResponse {
            content: body.response,
        })
    }
}
