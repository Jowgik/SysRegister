//! The head store of a replay's database.

use base::id::Uuid;
use seal::head::{Anchored, HeadSource};

/// The head store of a replay's database: it holds no head of any wall and is never written, so every answer is `Anchored::Nothing`.
/// It is an enum of one public case, as `base::mark` makes its marks: the compile-proof corpus names every type of the crate, and
/// a value of it carries nothing, so whoever makes one gets only a head store that anchors nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoHeads {
    /// The one case: no head of any wall.
    OfAReplay,
}

impl HeadSource for NoHeads {
    fn latest(&self, _wall: Uuid) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Anchored, seal::refusal::Refusal>> + Send + '_>> {
        Box::pin(std::future::ready(Ok(Anchored::Nothing)))
    }

    fn at(&self, _wall: Uuid, _number: i64) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Anchored, seal::refusal::Refusal>> + Send + '_>> {
        Box::pin(std::future::ready(Ok(Anchored::Nothing)))
    }
}
