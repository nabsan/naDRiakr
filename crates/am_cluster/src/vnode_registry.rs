use std::collections::HashMap;

use am_core::PartitionId;
use parking_lot::RwLock;
use ractor::ActorRef;

use crate::message::VNodeMsg;

pub type VNodeHandle = ActorRef<VNodeMsg>;

pub trait VNodeRegistry: Send + Sync {
    fn resolve(&self, partition: PartitionId) -> Option<VNodeHandle>;
}

#[derive(Default)]
pub struct LocalVNodeRegistry {
    inner: RwLock<HashMap<PartitionId, VNodeHandle>>,
}

impl LocalVNodeRegistry {
    pub fn insert(&self, partition: PartitionId, handle: VNodeHandle) {
        self.inner.write().insert(partition, handle);
    }
}

impl VNodeRegistry for LocalVNodeRegistry {
    fn resolve(&self, partition: PartitionId) -> Option<VNodeHandle> {
        self.inner.read().get(&partition).cloned()
    }
}
