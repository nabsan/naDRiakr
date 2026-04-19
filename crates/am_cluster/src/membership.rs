use am_core::{NodeId, PartitionId};

pub trait Membership: Send + Sync {
    fn local_node(&self) -> NodeId;
    fn owners(&self, partition: PartitionId) -> Vec<NodeId>;
}

#[derive(Clone)]
pub struct SingleNodeMembership {
    node_id: NodeId,
}

impl SingleNodeMembership {
    pub fn new(node_id: NodeId) -> Self {
        Self { node_id }
    }
}

impl Membership for SingleNodeMembership {
    fn local_node(&self) -> NodeId {
        self.node_id.clone()
    }

    fn owners(&self, _partition: PartitionId) -> Vec<NodeId> {
        vec![self.node_id.clone()]
    }
}
