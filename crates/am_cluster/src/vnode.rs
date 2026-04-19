use std::future::Future;
use std::sync::Arc;

use am_core::{AmError, AmResult, PartitionId};
use am_storage::KvEngine;
use ractor::{Actor, ActorProcessingErr, ActorRef};

use crate::message::VNodeMsg;
use crate::replication::ReplicationEvent;

pub struct VNodeActor;

pub struct VNodeArgs {
    pub partition: PartitionId,
    pub engine: Arc<dyn KvEngine>,
}

pub struct VNodeState {
    partition: PartitionId,
    engine: Arc<dyn KvEngine>,
}

impl Actor for VNodeActor {
    type Msg = VNodeMsg;
    type State = VNodeState;
    type Arguments = VNodeArgs;

    fn pre_start(
        &self,
        _myself: ActorRef<Self::Msg>,
        args: Self::Arguments,
    ) -> impl Future<Output = Result<Self::State, ActorProcessingErr>> + Send {
        async move {
            Ok(VNodeState {
                partition: args.partition,
                engine: args.engine,
            })
        }
    }

    fn handle(
        &self,
        _myself: ActorRef<Self::Msg>,
        message: Self::Msg,
        state: &mut Self::State,
    ) -> impl Future<Output = Result<(), ActorProcessingErr>> + Send {
        async move {
            match message {
                VNodeMsg::Put {
                    cf,
                    key,
                    value,
                    reply,
                } => {
                    let _ = reply.send(state.engine.put(&cf, &key, &value));
                }
                VNodeMsg::Get { cf, key, reply } => {
                    let _ = reply.send(state.engine.get(&cf, &key));
                }
                VNodeMsg::Delete { cf, key, reply } => {
                    let _ = reply.send(state.engine.delete(&cf, &key));
                }
                VNodeMsg::ScanPrefix { cf, prefix, reply } => {
                    let _ = reply.send(state.engine.scan_prefix(&cf, &prefix));
                }
                VNodeMsg::ApplyReplication(event) => {
                    apply_replication(state, event)?;
                }
                VNodeMsg::Snapshot { reply } => {
                    let prefix = state.partition.to_be_bytes();
                    let _ = reply.send(state.engine.scan_prefix("*", &prefix));
                }
                VNodeMsg::Repair { reply } => {
                    let _ = reply.send(Ok(()));
                }
            }
            Ok(())
        }
    }
}

fn apply_replication(state: &VNodeState, event: ReplicationEvent) -> AmResult<()> {
    match event {
        ReplicationEvent::PutMemory { cf, key, value, .. } => state.engine.put(&cf, &key, &value),
        ReplicationEvent::DeleteMemory { cf, key, .. } => state.engine.delete(&cf, &key),
        ReplicationEvent::UpsertSummary {
            memory_id,
            summary,
            ..
        } => state
            .engine
            .put("memory_summary", memory_id.as_bytes(), summary.as_bytes()),
    }
}

pub async fn ask<R>(
    handle: &ActorRef<VNodeMsg>,
    build: impl FnOnce(tokio::sync::oneshot::Sender<AmResult<R>>) -> VNodeMsg,
) -> AmResult<R>
where
    R: Send + 'static,
{
    let (tx, rx) = tokio::sync::oneshot::channel();
    handle
        .cast(build(tx))
        .map_err(|err| AmError::Cluster(err.to_string()))?;
    rx.await
        .map_err(|err| AmError::Cluster(err.to_string()))?
}
