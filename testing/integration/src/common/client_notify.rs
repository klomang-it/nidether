use async_channel::Sender;
use nidether_notify::notifier::Notify;
use nidether_rpc_core::Notification;

#[derive(Debug)]
pub struct ChannelNotify {
    sender: Sender<Notification>,
}

impl ChannelNotify {
    pub fn new(sender: Sender<Notification>) -> Self {
        Self { sender }
    }
}

impl Notify<Notification> for ChannelNotify {
    fn notify(&self, notification: Notification) -> nidether_notify::error::Result<()> {
        self.sender.try_send(notification)?;
        Ok(())
    }
}
