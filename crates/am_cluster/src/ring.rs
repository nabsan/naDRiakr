use std::sync::Arc;

use am_core::PartitionId;

use crate::partitioner::{Blake3Partitioner, Partitioner};

#[derive(Clone)]
pub struct Ring {
    partitions: u16,
    partitioner: Arc<dyn Partitioner>,
}

impl Ring {
    pub fn new(partitions: u16) -> Self {
        Self {
            partitions,
            partitioner: Arc::new(Blake3Partitioner),
        }
    }

    pub fn with_partitioner(partitions: u16, partitioner: Arc<dyn Partitioner>) -> Self {
        Self {
            partitions,
            partitioner,
        }
    }

    pub fn locate(&self, key: &[u8]) -> PartitionId {
        self.partitioner.partition_for(key, self.partitions)
    }

    pub fn partitions(&self) -> u16 {
        self.partitions
    }
}

#[cfg(test)]
mod tests {
    use super::Ring;

    #[test]
    fn locate_is_stable_for_same_key() {
        let ring = Ring::new(8);
        let left = ring.locate(b"same-key");
        let right = ring.locate(b"same-key");
        assert_eq!(left, right);
    }
}
