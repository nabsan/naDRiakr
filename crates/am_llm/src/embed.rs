use async_trait::async_trait;

use am_core::AmResult;

#[async_trait]
pub trait EmbeddingModel: Send + Sync {
    async fn embed(&self, texts: &[String]) -> AmResult<Vec<Vec<f32>>>;
}
