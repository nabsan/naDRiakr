use std::sync::Arc;

use am_core::AmResult;
use am_memory::MemoryRepository;
use am_retrieval::{LexicalRetriever, RetrievalQuery};

pub struct MemoryActor<R> {
    retriever: LexicalRetriever<R>,
}

impl<R> MemoryActor<R>
where
    R: MemoryRepository + 'static,
{
    pub fn new(repo: Arc<R>) -> Self {
        Self {
            retriever: LexicalRetriever::new(repo),
        }
    }

    pub async fn recall_by_tag(
        &self,
        user_id: impl Into<String>,
        tag: impl Into<String>,
        top_k: usize,
    ) -> AmResult<Vec<String>> {
        let rows = self
            .retriever
            .search(RetrievalQuery {
                user_id: user_id.into(),
                tag: tag.into(),
                top_k,
            })
            .await?;
        Ok(rows.into_iter().map(|memory| memory.summary).collect())
    }
}
