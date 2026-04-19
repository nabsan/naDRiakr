pub trait RepairPolicy: Send + Sync {
    fn should_repair(&self, local_seq: u64, remote_seq: u64) -> bool;
}

#[derive(Debug, Default)]
pub struct BasicRepairPolicy;

impl RepairPolicy for BasicRepairPolicy {
    fn should_repair(&self, local_seq: u64, remote_seq: u64) -> bool {
        remote_seq > local_seq
    }
}
