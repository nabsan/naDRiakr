use crate::replication::ReplicationEvent;

pub trait HandoffManager: Send + Sync {
    fn enqueue_hint(&self, event: ReplicationEvent);
}

#[derive(Debug, Default)]
pub struct NoopHandoffManager;

impl HandoffManager for NoopHandoffManager {
    fn enqueue_hint(&self, _event: ReplicationEvent) {}
}
