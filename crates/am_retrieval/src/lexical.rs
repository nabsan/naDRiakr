use std::sync::Arc;

use am_core::{AmResult, UserId};
use am_memory::{EpisodicMemory, MemoryRepository};

use crate::query::RetrievalQuery;

pub struct LexicalRetriever<R> {
    repo: Arc<R>,
}

impl<R> LexicalRetriever<R>
where
    R: MemoryRepository + 'static,
{
    pub fn new(repo: Arc<R>) -> Self {
        Self { repo }
    }

    pub async fn search(&self, query: RetrievalQuery) -> AmResult<Vec<EpisodicMemory>> {
        let mut rows = self
            .repo
            .search_by_tag(&UserId(query.user_id), &query.tag)
            .await?;
        rows.sort_by(|left, right| right.ts_unix_ms.cmp(&left.ts_unix_ms));
        rows.truncate(query.top_k);
        Ok(rows)
    }
}
