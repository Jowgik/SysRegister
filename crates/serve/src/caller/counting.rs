//! The counting of a caller's requests against its limit.

use super::proven::Caller;
use super::second::Second;
use crate::Front;
use crate::request_limit::RequestLimit;
use crate::telemetry::Used;
use contract::refusal::Refusal;

impl Second {
    /// One more request of `caller` in `second`, by its environment's limit `limit` (ADR 0005 section 6): under no limit, with the key's
    /// requests in the second, this one counted; within a limit, with the same count; or over it, when the key has made its limit in this
    /// second, which the proof door refuses `RequestsOverLimit`.
    ///
    /// # Errors
    /// `RequestsOverLimit` when the count cannot be raised.
    pub(crate) fn counted(&mut self, caller: &Caller, second: u64, limit: &RequestLimit) -> Result<Used, Refusal> {
        if second != self.now {
            self.now = second;
            self.asked.clear();
        }
        let used = self.asked.entry(caller.key).or_insert(0);
        let raised = used.checked_add(1).ok_or(Refusal::RequestsOverLimit)?;
        match limit {
            RequestLimit::Unlimited => {
                *used = raised;
                Ok(Used::Unlimited { count: raised })
            }
            RequestLimit::ASecond(limit) if raised > limit.get() => Ok(Used::Over { limit: limit.get() }),
            RequestLimit::ASecond(limit) => {
                *used = raised;
                Ok(Used::Within { count: raised, limit: limit.get() })
            }
        }
    }
}

impl Front {
    /// The caller counted: one more request of its key in this second, within its limit or over it.
    ///
    /// # Errors
    /// `ClockBeforeEpoch` for a clock before 1970; `RequestsOverLimit` when the count cannot be raised.
    pub(crate) async fn limited(&self, caller: &Caller) -> Result<Used, Refusal> {
        let second = crate::now()?.as_secs();
        self.windows.lock().await.counted(caller, second, self.requests.of(&caller.environment))
    }
}

#[cfg(test)]
mod tests {
    use super::{Caller, RequestLimit, Second, Used};
    use contract::wire::Environment;
    use std::num::NonZeroU32;
    use support::failure::Failure;

    /// The last of `asked` requests one key makes in one second under `limit`.
    fn last(asked: u32, limit: &RequestLimit) -> Result<Option<Used>, Failure> {
        let caller = Caller { key: base::id::issue(), agent: base::id::issue(), wall: base::id::issue(), environment: Environment::Sandbox };
        let mut second = Second::new();
        let mut used = None;
        for _each in 0..asked {
            used = Some(second.counted(&caller, 1, limit)?);
        }
        Ok(used)
    }

    #[test]
    fn correct_a_key_under_no_limit_is_counted_and_never_over() -> Result<(), Failure> {
        let used = last(1_000, &RequestLimit::Unlimited)?;
        if used == Some(Used::Unlimited { count: 1_000 }) { Ok(()) } else { Err(Failure::unequal("the thousandth request", &Used::Unlimited { count: 1_000 }, &used)) }
    }

    #[test]
    fn correct_a_stated_limit_lets_its_number_in_and_refuses_the_next() -> Result<(), Failure> {
        let limit = RequestLimit::ASecond(NonZeroU32::try_from(2)?);
        let ends = (last(2, &limit)?, last(3, &limit)?);
        let want = (Some(Used::Within { count: 2, limit: 2 }), Some(Used::Over { limit: 2 }));
        if ends == want { Ok(()) } else { Err(Failure::unequal("the second and the third request under a limit of two", &want, &ends)) }
    }
}
