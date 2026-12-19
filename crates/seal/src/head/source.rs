//! The read side of a head store.

use super::anchored::Anchored;
use crate::refusal::Refusal;
use base::id::Uuid;
use std::future::Future;
use std::pin::Pin;

/// The read side of a head store, which is all the engine holds of it. The write side is `sealer::store::HeadStore`, in a
/// crate the engine does not depend on.
pub trait HeadSource: std::fmt::Debug + Send + Sync {
    /// The latest signed head of `wall`.
    ///
    /// # Errors
    /// `PublishUnreachable` when the store cannot be reached.
    fn latest(&self, wall: Uuid) -> Pin<Box<dyn Future<Output = Result<Anchored, Refusal>> + Send + '_>>;

    /// The signed head of `wall` at `number`, the one first written there (a head is never replaced): `Anchored::Nothing` when the
    /// store holds none at that number. Every source answers it.
    ///
    /// # Errors
    /// `PublishUnreachable` when the store cannot be reached; the store's refusal of a head object that is not whole.
    fn at(&self, wall: Uuid, number: i64) -> Pin<Box<dyn Future<Output = Result<Anchored, Refusal>> + Send + '_>>;
}
