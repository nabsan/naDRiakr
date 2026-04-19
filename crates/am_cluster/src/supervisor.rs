use std::sync::Arc;

use am_core::{AmError, AmResult, ClusterConfig};
use am_storage::KvEngine;
use ractor::Actor;

use crate::membership::{Membership, SingleNodeMembership};
use crate::message::VNodeMsg;
use crate::ring::Ring;
use crate::transport::{ClusterTransport, LoopbackTransport};
use crate::vnode::{VNodeActor, VNodeArgs, ask};
use crate::vnode_registry::{LocalVNodeRegistry, VNodeRegistry};

#[derive(Clone)]
pub struct ClusterHandle {
    ring: Ring,
    registry: Arc<LocalVNodeRegistry>,
    membership: Arc<dyn Membership>,
    transport: Arc<dyn ClusterTransport>,
}

impl ClusterHandle {
    pub fn ring(&self) -> &Ring {
        &self.ring
    }

    pub fn membership(&self) -> Arc<dyn Membership> {
        self.membership.clone()
    }

    pub async fn put(&self, cf: &str, key: Vec<u8>, value: Vec<u8>) -> AmResult<()> {
        let routing_key = key.clone();
        self.put_routed(&routing_key, cf, key, value).await
    }

    pub async fn put_routed(
        &self,
        routing_key: &[u8],
        cf: &str,
        key: Vec<u8>,
        value: Vec<u8>,
    ) -> AmResult<()> {
        let partition = self.ring.locate(routing_key);
        let vnode = self
            .registry
            .resolve(partition)
            .ok_or_else(|| AmError::Cluster(format!("partition {partition} not available")))?;
        ask(&vnode, |reply| VNodeMsg::Put {
            cf: cf.to_string(),
            key,
            value,
            reply,
        })
        .await
    }

    pub async fn get(&self, cf: &str, key: Vec<u8>) -> AmResult<Option<Vec<u8>>> {
        let routing_key = key.clone();
        self.get_routed(&routing_key, cf, key).await
    }

    pub async fn get_routed(
        &self,
        routing_key: &[u8],
        cf: &str,
        key: Vec<u8>,
    ) -> AmResult<Option<Vec<u8>>> {
        let partition = self.ring.locate(routing_key);
        let vnode = self
            .registry
            .resolve(partition)
            .ok_or_else(|| AmError::Cluster(format!("partition {partition} not available")))?;
        ask(&vnode, |reply| VNodeMsg::Get {
            cf: cf.to_string(),
            key,
            reply,
        })
        .await
    }

    pub async fn delete(&self, cf: &str, key: Vec<u8>) -> AmResult<()> {
        let routing_key = key.clone();
        self.delete_routed(&routing_key, cf, key).await
    }

    pub async fn delete_routed(&self, routing_key: &[u8], cf: &str, key: Vec<u8>) -> AmResult<()> {
        let partition = self.ring.locate(routing_key);
        let vnode = self
            .registry
            .resolve(partition)
            .ok_or_else(|| AmError::Cluster(format!("partition {partition} not available")))?;
        ask(&vnode, |reply| VNodeMsg::Delete {
            cf: cf.to_string(),
            key,
            reply,
        })
        .await
    }

    pub async fn scan_prefix(
        &self,
        cf: &str,
        prefix: Vec<u8>,
    ) -> AmResult<Vec<(Vec<u8>, Vec<u8>)>> {
        let routing_key = prefix.clone();
        self.scan_prefix_routed(&routing_key, cf, prefix).await
    }

    pub async fn scan_prefix_routed(
        &self,
        routing_key: &[u8],
        cf: &str,
        prefix: Vec<u8>,
    ) -> AmResult<Vec<(Vec<u8>, Vec<u8>)>> {
        let partition = self.ring.locate(routing_key);
        let vnode = self
            .registry
            .resolve(partition)
            .ok_or_else(|| AmError::Cluster(format!("partition {partition} not available")))?;
        ask(&vnode, |reply| VNodeMsg::ScanPrefix {
            cf: cf.to_string(),
            prefix,
            reply,
        })
        .await
    }

    pub fn transport(&self) -> Arc<dyn ClusterTransport> {
        self.transport.clone()
    }
}

pub struct ClusterSupervisor;

impl ClusterSupervisor {
    pub async fn start(engine: Arc<dyn KvEngine>, config: ClusterConfig) -> AmResult<ClusterHandle> {
        let ring = Ring::new(config.partitions);
        let registry = Arc::new(LocalVNodeRegistry::default());
        for partition in 0..config.partitions {
            let (handle, _join) = Actor::spawn(
                None,
                VNodeActor,
                VNodeArgs {
                    partition,
                    engine: engine.clone(),
                },
            )
            .await
            .map_err(|err| AmError::Cluster(err.to_string()))?;
            registry.insert(partition, handle);
        }

        Ok(ClusterHandle {
            ring,
            registry,
            membership: Arc::new(SingleNodeMembership::new(config.node_id)),
            transport: Arc::new(LoopbackTransport),
        })
    }
}
