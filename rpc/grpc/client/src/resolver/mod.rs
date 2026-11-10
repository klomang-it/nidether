use super::error::Result;
use core::fmt::Debug;
use nidether_grpc_core::{
    ops::NidetherdPayloadOps,
    protowire::{NidetherdRequest, NidetherdResponse},
};
use std::{sync::Arc, time::Duration};
use tokio::sync::oneshot;

pub(crate) mod id;
pub(crate) mod matcher;
pub(crate) mod queue;

pub(crate) trait Resolver: Send + Sync + Debug {
    fn register_request(&self, op: NidetherdPayloadOps, request: &NidetherdRequest) -> NidetherdResponseReceiver;
    fn handle_response(&self, response: NidetherdResponse);
    fn remove_expired_requests(&self, timeout: Duration);
}

pub(crate) type DynResolver = Arc<dyn Resolver>;

pub(crate) type NidetherdResponseSender = oneshot::Sender<Result<NidetherdResponse>>;
pub(crate) type NidetherdResponseReceiver = oneshot::Receiver<Result<NidetherdResponse>>;
