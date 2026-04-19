use am_core::AmResult;
use tokio::sync::oneshot;

use crate::replication::ReplicationEvent;

pub enum VNodeMsg {
    Put {
        cf: String,
        key: Vec<u8>,
        value: Vec<u8>,
        reply: oneshot::Sender<AmResult<()>>,
    },
    Get {
        cf: String,
        key: Vec<u8>,
        reply: oneshot::Sender<AmResult<Option<Vec<u8>>>>,
    },
    Delete {
        cf: String,
        key: Vec<u8>,
        reply: oneshot::Sender<AmResult<()>>,
    },
    ScanPrefix {
        cf: String,
        prefix: Vec<u8>,
        reply: oneshot::Sender<AmResult<Vec<(Vec<u8>, Vec<u8>)>>>,
    },
    ApplyReplication(ReplicationEvent),
    Snapshot {
        reply: oneshot::Sender<AmResult<Vec<(Vec<u8>, Vec<u8>)>>>,
    },
    Repair {
        reply: oneshot::Sender<AmResult<()>>,
    },
}
