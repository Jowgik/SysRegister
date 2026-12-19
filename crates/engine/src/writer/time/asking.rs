//! Asking for a reading.

use super::shared::Time;
use crate::refusal::Refusal;
use std::sync::atomic::Ordering;

impl Time {
    /// Ask for a reading: the one that covers the ask is read after this call. The ticket is the place of the ask in the order of
    /// asks: the reading that covers it is the first one sent after it was made.
    ///
    /// # Errors
    /// `WriterCrashed` when the count of asks is past range, as for the pipe's batch ids.
    pub(in crate::writer) fn ask(&self) -> Result<u64, Refusal> {
        let place = self.asked.fetch_add(1, Ordering::SeqCst).checked_add(1).ok_or(Refusal::WriterCrashed)?;
        self.wake.notify_one();
        Ok(place)
    }
}
