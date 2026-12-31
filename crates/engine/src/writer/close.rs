//! Stops a wall's writer.

use super::door::Writer;
use super::message::Envelope;
use crate::refusal::Refusal;
use std::sync::atomic::Ordering;

impl Writer {
    /// Stop the wall's writer after the commands already sent to it, and read how its run ended: how many answers had
    /// nobody waiting for them. The task's end is held, never dropped.
    ///
    /// # Errors
    /// `WriterClosed` when the writer was closed already; `WriterCrashed` when its task did not end by itself;
    /// `UnheardBeyondCount` when the count of answers nobody waited for passed its largest value.
    pub async fn close(&self) -> Result<u64, Refusal> {
        let mut held = self.running.handle.lock().await;
        let Some(handle) = held.take() else {
            return Err(Refusal::WriterClosed);
        };
        self.running.closed.store(true, Ordering::SeqCst);
        let sent = self.running.inbox.send(Envelope::Stop).await;
        let ended = handle.await.map_err(|_crashed| Refusal::WriterCrashed)?;
        match sent {
            Ok(()) => ended,
            Err(_closed) => Err(self.running.gone()),
        }
    }
}
