//! Waiting for a batch to end or a command to come.

use super::in_flight::Pipe;
use super::woken::Woken;
use std::task::Poll;
use tokio::sync::mpsc;

impl Pipe {
    /// Wait for a batch to end, and when `commands` is given, for a command too: whichever comes first.
    pub(in crate::writer) async fn wake(&mut self, mut commands: Option<&mut mpsc::Receiver<crate::writer::Envelope>>) -> Woken {
        std::future::poll_fn(|cx| {
            if let Poll::Ready(done) = self.done.poll_recv(cx) {
                return Poll::Ready(Woken::Done(done));
            }
            if let Some(inbox) = commands.as_deref_mut()
                && let Poll::Ready(next) = inbox.poll_recv(cx)
            {
                return Poll::Ready(Woken::Command(next));
            }
            Poll::Pending
        })
        .await
    }
}
