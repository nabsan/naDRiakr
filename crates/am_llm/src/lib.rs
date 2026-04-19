pub mod chat;
pub mod embed;
pub mod local_policy;
pub mod mock;
pub mod ollama;
pub mod openai_compat;

pub use chat::{ChatModel, ChatRequest, ChatResponse};
pub use embed::EmbeddingModel;
pub use mock::{MockChatModel, MockEmbeddingModel, MockSummarizer};
pub use ollama::OllamaChatModel;
