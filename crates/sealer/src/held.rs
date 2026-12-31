//! The sealer's own hold of the head it signed last (design.md E5). A store over a network is paid for and waited for by the request,
//! and a wall with nothing new has nothing to ask it: the store's answer is the head the sealer wrote there itself, which no one
//! replaces. `HeldHeads` is a store that remembers each wall's latest head once the store it is over gave it or took it, so a pass
//! over a wall with no new block makes no request. The chain is still checked against that head on every pass (`Sealer::seal_log`).
//!
//! The store it is over stays the one home of the heads: nothing is held that it did not answer or take, and the first failed write
//! of a wall ends that wall's hold, so the next pass asks the store what it has.

use crate::store::HeadWriter;
use base::id::Uuid;
use ed25519_dalek::VerifyingKey;
use seal::head::{Anchored, HeadSource, SignedHead};
use seal::refusal::Refusal;
use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use tokio::sync::Mutex;

/// A head store that holds the latest head of each wall after the store it is over gave it, checked against the sealer's key, or took it.
#[derive(Debug)]
pub struct HeldHeads<S> {
    store: S,
    key: VerifyingKey,
    held: Mutex<BTreeMap<Uuid, SignedHead>>,
}

impl<S: HeadWriter> HeldHeads<S> {
    /// The heads of `store`, none held yet: the first read of each wall asks `store`. `key` is the sealer's public key, which a head
    /// must be signed by to be held.
    #[must_use]
    pub const fn over(store: S, key: VerifyingKey) -> Self {
        Self { store, key, held: Mutex::const_new(BTreeMap::new()) }
    }

    /// Whether a head of `chain`, a wall's id or its log's, is held: what a caller asks to spend no request on a chain with no block yet.
    pub async fn holds(&self, chain: Uuid) -> bool {
        self.held.lock().await.contains_key(&chain)
    }

    /// The wall's latest head: the one held, or the store's answer, held once its signature is checked. A wall the store has no head
    /// of is asked for again: only a head is held.
    async fn latest_of(&self, wall: Uuid) -> Result<Anchored, Refusal> {
        let kept = self.held.lock().await.get(&wall).cloned();
        match kept {
            Some(head) => Ok(Anchored::Latest(head)),
            None => match self.store.latest(wall).await? {
                Anchored::Nothing => Ok(Anchored::Nothing),
                Anchored::Latest(head) => {
                    let _published = head.published(&self.key)?;
                    let _none = self.held.lock().await.insert(wall, head.clone());
                    Ok(Anchored::Latest(head))
                }
            },
        }
    }

    /// The write of `head`. The wall's hold ends before the store is asked and begins again when the store took it: a write that is
    /// refused, not answered, or dropped while it waits leaves the wall with no head held. The hold moves forward only: the store takes
    /// a head it has already, at or below the one held, and the one held stays. With none held, a taken head is not known to be the
    /// latest, so the next read asks the store.
    async fn written(&mut self, head: SignedHead) -> Result<(), Refusal> {
        let wall = head.head().wall();
        let before = self.held.get_mut().remove(&wall);
        self.store.write_head(head.clone()).await?;
        if let Some(last) = before {
            let latest = if head.head().sequence() > last.head().sequence() { head } else { last };
            let _none = self.held.get_mut().insert(wall, latest);
        }
        Ok(())
    }
}

impl<S: HeadWriter> HeadSource for HeldHeads<S> {
    fn latest(&self, wall: Uuid) -> Pin<Box<dyn Future<Output = Result<Anchored, Refusal>> + Send + '_>> {
        Box::pin(self.latest_of(wall))
    }

    fn at(&self, wall: Uuid, number: i64) -> Pin<Box<dyn Future<Output = Result<Anchored, Refusal>> + Send + '_>> {
        self.store.at(wall, number)
    }
}

impl<S: HeadWriter> HeadWriter for HeldHeads<S> {
    fn write_head(&mut self, head: SignedHead) -> Pin<Box<dyn Future<Output = Result<(), Refusal>> + Send + '_>> {
        Box::pin(self.written(head))
    }
}
