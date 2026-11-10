use nidether_notify::{collector::CollectorFrom, converter::ConverterFrom};
use nidether_rpc_core::Notification;

pub type WrpcServiceConverter = ConverterFrom<Notification, Notification>;
pub type WrpcServiceCollector = CollectorFrom<WrpcServiceConverter>;
