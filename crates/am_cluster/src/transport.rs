use async_trait::async_trait;

use am_core::{AmResult, NodeId};

use crate::replication::ReplicationEvent;

#[async_trait]
pub trait ClusterTransport: Send + Sync {
    async fn send_replication(&self, target: NodeId, event: ReplicationEvent) -> AmResult<()>;
}

#[derive(Debug, Default, Clone)]
pub struct LoopbackTransport;

#[async_trait]
impl ClusterTransport for LoopbackTransport {
    async fn send_replication(&self, _target: NodeId, _event: ReplicationEvent) -> AmResult<()> {
        Ok(())
    }
}
