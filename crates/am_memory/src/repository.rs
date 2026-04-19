use std::sync::Arc;

use am_cluster::ClusterHandle;
use am_core::{AmResult, SessionId, UserId};
use am_storage::codec::{decode_json, encode_json};
use am_storage::column_family::{CONVERSATION_RAW, MEMORY_SUMMARY, MEMORY_TAG_INDEX};
use async_trait::async_trait;

use crate::model::{ConversationTurn, EpisodicMemory};

#[async_trait]
pub trait MemoryRepository: Send + Sync {
    async fn append_turn(&self, turn: ConversationTurn) -> AmResult<()>;
    async fn get_recent_turns(
        &self,
        session_id: &SessionId,
        limit: usize,
    ) -> AmResult<Vec<ConversationTurn>>;
    async fn put_memory(&self, memory: EpisodicMemory) -> AmResult<()>;
    async fn search_by_tag(&self, user_id: &UserId, tag: &str) -> AmResult<Vec<EpisodicMemory>>;
}

#[derive(Clone)]
pub struct ClusterMemoryRepository {
    cluster: Arc<ClusterHandle>,
}

impl ClusterMemoryRepository {
    pub fn new(cluster: Arc<ClusterHandle>) -> Self {
        Self { cluster }
    }
}

#[async_trait]
impl MemoryRepository for ClusterMemoryRepository {
    async fn append_turn(&self, turn: ConversationTurn) -> AmResult<()> {
        let routing_key = turn.session_id.clone();
        let key = format!(
            "turn/{}/{:020}/{}",
            turn.session_id, turn.ts_unix_ms, turn.turn_id
        )
        .into_bytes();
        let value = encode_json(&turn)?;
        self.cluster
            .put_routed(routing_key.as_bytes(), CONVERSATION_RAW, key, value)
            .await
    }

    async fn get_recent_turns(
        &self,
        session_id: &SessionId,
        limit: usize,
    ) -> AmResult<Vec<ConversationTurn>> {
        let prefix = format!("turn/{session_id}/").into_bytes();
        let mut rows = self
            .cluster
            .scan_prefix_routed(session_id.as_bytes(), CONVERSATION_RAW, prefix)
            .await?;
        rows.sort_by(|left, right| right.0.cmp(&left.0));
        rows.into_iter()
            .take(limit)
            .map(|(_, value)| decode_json(&value))
            .collect()
    }

    async fn put_memory(&self, memory: EpisodicMemory) -> AmResult<()> {
        let user_routing_key = memory.user_id.0.clone();
        let memory_key = format!("memory/{}/{}", memory.user_id.0, memory.memory_id).into_bytes();
        self.cluster
            .put_routed(
                user_routing_key.as_bytes(),
                MEMORY_SUMMARY,
                memory_key,
                encode_json(&memory)?,
            )
            .await?;

        for tag in &memory.tags {
            let tag_key = format!("tag/{}/{}/{}", memory.user_id.0, tag, memory.memory_id).into_bytes();
            self.cluster
                .put_routed(
                    format!("{}/{}", memory.user_id.0, tag).as_bytes(),
                    MEMORY_TAG_INDEX,
                    tag_key,
                    memory.memory_id.as_bytes().to_vec(),
                )
                .await?;
        }
        Ok(())
    }

    async fn search_by_tag(&self, user_id: &UserId, tag: &str) -> AmResult<Vec<EpisodicMemory>> {
        let prefix = format!("tag/{}/{tag}/", user_id.0).into_bytes();
        let matches = self
            .cluster
            .scan_prefix_routed(format!("{}/{}", user_id.0, tag).as_bytes(), MEMORY_TAG_INDEX, prefix)
            .await?;
        let mut memories = Vec::with_capacity(matches.len());
        for (_, memory_id) in matches {
            let memory_key =
                format!("memory/{}/{}", user_id.0, String::from_utf8_lossy(&memory_id)).into_bytes();
            if let Some(bytes) = self
                .cluster
                .get_routed(user_id.0.as_bytes(), MEMORY_SUMMARY, memory_key)
                .await?
            {
                memories.push(decode_json(&bytes)?);
            }
        }
        Ok(memories)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use am_cluster::ClusterSupervisor;
    use am_core::{ClusterConfig, UserId};
    use am_storage::MemKvEngine;

    use super::{ClusterMemoryRepository, MemoryRepository};
    use crate::model::{ConversationTurn, EpisodicMemory, Role};

    #[tokio::test]
    async fn append_turn_and_read_recent() {
        let cluster = Arc::new(
            ClusterSupervisor::start(Arc::new(MemKvEngine::default()), ClusterConfig::default())
                .await
                .unwrap(),
        );
        let repo = ClusterMemoryRepository::new(cluster);
        repo.append_turn(ConversationTurn {
            session_id: "s1".to_string(),
            turn_id: "t1".to_string(),
            role: Role::User,
            text: "hello".to_string(),
            ts_unix_ms: 10,
        })
        .await
        .unwrap();

        let turns = repo.get_recent_turns(&"s1".to_string(), 10).await.unwrap();
        assert_eq!(turns.len(), 1);
        assert_eq!(turns[0].text, "hello");
    }

    #[tokio::test]
    async fn put_memory_and_search_by_tag() {
        let cluster = Arc::new(
            ClusterSupervisor::start(Arc::new(MemKvEngine::default()), ClusterConfig::default())
                .await
                .unwrap(),
        );
        let repo = ClusterMemoryRepository::new(cluster);
        repo.put_memory(EpisodicMemory {
            memory_id: "m1".to_string(),
            user_id: UserId("u1".to_string()),
            summary: "riak-like note".to_string(),
            tags: vec!["riak".to_string()],
            source_turn_ids: vec!["t1".to_string()],
            ts_unix_ms: 11,
        })
        .await
        .unwrap();

        let memories = repo
            .search_by_tag(&UserId("u1".to_string()), "riak")
            .await
            .unwrap();
        assert_eq!(memories.len(), 1);
        assert_eq!(memories[0].summary, "riak-like note");
    }
}
