use am_core::PartitionId;

#[derive(Debug, Clone)]
pub enum ReplicationEvent {
    PutMemory {
        partition: PartitionId,
        cf: String,
        key: Vec<u8>,
        value: Vec<u8>,
        seq: u64,
    },
    DeleteMemory {
        partition: PartitionId,
        cf: String,
        key: Vec<u8>,
        seq: u64,
    },
    UpsertSummary {
        partition: PartitionId,
        memory_id: String,
        summary: String,
        seq: u64,
    },
}
