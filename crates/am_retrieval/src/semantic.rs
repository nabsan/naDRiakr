use async_trait::async_trait;

use am_core::AmResult;

#[async_trait]
pub trait SemanticIndex: Send + Sync {
    async fn upsert(&self, memory_id: &str, vector: Vec<f32>) -> AmResult<()>;
    async fn search(&self, query: Vec<f32>, top_k: usize) -> AmResult<Vec<(String, f32)>>;
}
