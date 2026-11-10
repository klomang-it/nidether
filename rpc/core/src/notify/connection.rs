use crate::Notification;

pub type ChannelConnection = nidether_notify::connection::ChannelConnection<Notification>;
pub use nidether_notify::connection::ChannelType;
