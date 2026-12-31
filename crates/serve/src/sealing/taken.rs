//! The heads the head store took, held until the host is told of them.

use base::id::Uuid;
use seal::head::{Anchored, HeadSource, SignedHead};
use seal::refusal::Refusal;
use sealer::store::HeadWriter;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use tokio::sync::Mutex;

/// A head store that holds each head the store it is over took, in order, in the list its maker shares with it: a head whose write was
/// refused is never held, so the host is told of no head the head store does not hold.
#[derive(Debug)]
pub struct Taking<S> {
    store: S,
    taken: Arc<Mutex<Vec<SignedHead>>>,
}

impl<S: HeadWriter> Taking<S> {
    /// The heads of `store`, each it takes held in `taken` until its maker drains them (`drained`).
    #[must_use]
    pub const fn over(store: S, taken: Arc<Mutex<Vec<SignedHead>>>) -> Self {
        Self { store, taken }
    }

    /// The write of `head`, then its hold.
    async fn written(&mut self, head: SignedHead) -> Result<(), Refusal> {
        self.store.write_head(head.clone()).await?;
        self.taken.lock().await.push(head);
        Ok(())
    }
}

/// The heads `taken` holds since the last drain, in order, and none held after.
pub async fn drained(taken: &Mutex<Vec<SignedHead>>) -> Vec<SignedHead> {
    std::mem::take(&mut *taken.lock().await)
}

impl<S: HeadWriter> HeadSource for Taking<S> {
    fn latest(&self, wall: Uuid) -> Pin<Box<dyn Future<Output = Result<Anchored, Refusal>> + Send + '_>> {
        self.store.latest(wall)
    }

    fn at(&self, wall: Uuid, number: i64) -> Pin<Box<dyn Future<Output = Result<Anchored, Refusal>> + Send + '_>> {
        self.store.at(wall, number)
    }
}

impl<S: HeadWriter> HeadWriter for Taking<S> {
    fn write_head(&mut self, head: SignedHead) -> Pin<Box<dyn Future<Output = Result<(), Refusal>> + Send + '_>> {
        Box::pin(self.written(head))
    }
}
