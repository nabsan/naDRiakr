use am_core::PartitionId;

pub trait Partitioner: Send + Sync {
    fn partition_for(&self, key: &[u8], partitions: u16) -> PartitionId;
}

#[derive(Debug, Default, Clone)]
pub struct Blake3Partitioner;

impl Partitioner for Blake3Partitioner {
    fn partition_for(&self, key: &[u8], partitions: u16) -> PartitionId {
        let hash = blake3::hash(key);
        let bytes = hash.as_bytes();
        let value = u16::from_le_bytes([bytes[0], bytes[1]]);
        value % partitions
    }
}
