use std::sync::Arc;

use am_cluster::{ClusterHandle, ClusterSupervisor};
use am_core::{AmResult, ClusterConfig};
use am_llm::{MockChatModel, MockEmbeddingModel, MockSummarizer};
use am_storage::MemKvEngine;

pub async fn spawn_test_cluster() -> AmResult<Arc<ClusterHandle>> {
    let engine = Arc::new(MemKvEngine::default());
    let cluster = ClusterSupervisor::start(engine, ClusterConfig::default()).await?;
    Ok(Arc::new(cluster))
}

pub fn mock_chat_model() -> MockChatModel {
    MockChatModel::new("[mock] ")
}

pub fn mock_embedding_model() -> MockEmbeddingModel {
    MockEmbeddingModel
}

pub fn mock_summarizer() -> MockSummarizer {
    MockSummarizer
}
