//! The counting of a caller's requests against its limit.

use super::proven::Caller;
use super::second::Second;
use crate::Front;
use crate::telemetry::Used;
use contract::refusal::Refusal;

impl Second {
    /// One more request of `caller` in `second`, by its environment's limit (ADR 0005 section 6): within it, with the key's requests in
    /// the second, this one counted; or over it, when the key has made its limit in this second, which the proof door refuses
    /// `RequestsOverLimit`.
    ///
    /// # Errors
    /// `RequestsOverLimit` when the count cannot be raised.
    pub(crate) fn counted(&mut self, caller: &Caller, second: u64) -> Result<Used, Refusal> {
        if second != self.now {
            self.now = second;
            self.asked.clear();
        }
        let limit = caller.environment.requests_a_second();
        let used = self.asked.entry(caller.key).or_insert(0);
        if *used >= limit {
            return Ok(Used::Over { limit });
        }
        *used = used.checked_add(1).ok_or(Refusal::RequestsOverLimit)?;
        Ok(Used::Within { count: *used, limit })
    }
}

impl Front {
    /// The caller counted: one more request of its key in this second, within its limit or over it.
    ///
    /// # Errors
    /// `ClockBeforeEpoch` for a clock before 1970; `RequestsOverLimit` when the count cannot be raised.
    pub(crate) async fn limited(&self, caller: &Caller) -> Result<Used, Refusal> {
        let second = crate::now()?.as_secs();
        self.windows.lock().await.counted(caller, second)
    }
}
