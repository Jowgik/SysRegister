//! The write side of a head store.

use seal::head::{HeadSource, SignedHead};
use seal::refusal::Refusal;
use std::future::Future;
use std::pin::Pin;

/// Where signed heads are written: the write is a future, so a store that answers at once and a store over a network are both
/// written through this one trait. A wall's heads are written in order, from 1 with no gap; writing a number twice with the
/// same head is allowed and changes nothing; with another head it is refused, so a written head is never replaced.
pub trait HeadWriter: HeadSource {
    /// Write `head`.
    ///
    /// # Errors
    /// `HeadSignatureRefused` when the head is not signed by the key the store takes; `PublishConflict` when the store holds another head for that wall and number; `PublishRefused` when the number is past the
    /// one after the wall's latest (or 1 for the first); `PublishUnsettled` when it holds no head at a number at or below its
    /// latest; `PublishUnreachable` when the store cannot be reached. The rule is `SignedHead::placed` and `SignedHead::settled`.
    fn write_head(&mut self, head: SignedHead) -> Pin<Box<dyn Future<Output = Result<(), Refusal>> + Send + '_>>;
}
