//! The tries of one thing counted.

use super::exhausted::Exhausted;
use super::retryable::Retryable;
use std::marker::PhantomData;
use std::time::Duration;

/// The tries left to one thing, under the policy of its failures `F`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tries<F> {
    left: u32,
    failures: PhantomData<F>,
}

impl<F: Retryable> Tries<F> {
    /// Every try of the policy left.
    #[must_use]
    pub const fn begun() -> Self {
        Self { left: F::POLICY.tries(), failures: PhantomData }
    }

    /// A try failed by `last`: how long to wait before the next one.
    ///
    /// # Errors
    /// `Exhausted`, holding `last`, when that was the last try.
    pub fn failed(&mut self, last: F) -> Result<Duration, Exhausted<F>> {
        match self.left.checked_sub(1) {
            Some(left) if left > 0 => {
                self.left = left;
                Ok(F::POLICY.wait())
            }
            Some(_) | None => Err(Exhausted { tries: F::POLICY.tries(), last }),
        }
    }
}
