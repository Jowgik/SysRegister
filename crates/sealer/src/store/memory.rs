//! A head store in memory.

use super::writer::HeadWriter;
use base::id::Uuid;
use seal::head::{Anchored, HeadSource, Latest, Placed, SignedHead, Stands};
use seal::refusal::Refusal;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::future::Future;
use std::pin::Pin;

/// A head store in memory: each wall's signed heads by number.
#[derive(Debug, Clone)]
pub struct MemoryHeads {
    key: ed25519_dalek::VerifyingKey,
    walls: BTreeMap<Uuid, BTreeMap<i64, SignedHead>>,
}

impl MemoryHeads {
    /// A store holding no head, which takes only heads signed by `key`, the sealer's public key.
    #[must_use]
    pub const fn signed_by(key: ed25519_dalek::VerifyingKey) -> Self {
        Self { key, walls: BTreeMap::new() }
    }

    /// The wall's heads, opened by the first head written for it.
    fn wall_mut(&mut self, wall: Uuid) -> &mut BTreeMap<i64, SignedHead> {
        match self.walls.entry(wall) {
            Entry::Occupied(held) => held.into_mut(),
            Entry::Vacant(first) => first.insert(BTreeMap::new()),
        }
    }
}

impl HeadSource for MemoryHeads {
    // In memory the answer is at hand: the future is ready when made.
    fn latest(&self, wall: Uuid) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<seal::head::Anchored, seal::refusal::Refusal>> + Send + '_>> {
        let anchored = match self.walls.get(&wall).and_then(|held| held.last_key_value()) {
            None => Anchored::Nothing,
            Some((_number, head)) => Anchored::Latest(head.clone()),
        };
        Box::pin(std::future::ready(Ok(anchored)))
    }

    fn at(&self, wall: Uuid, number: i64) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<seal::head::Anchored, seal::refusal::Refusal>> + Send + '_>> {
        let anchored = match self.walls.get(&wall).and_then(|held| held.get(&number)) {
            None => Anchored::Nothing,
            Some(head) => Anchored::Latest(head.clone()),
        };
        Box::pin(std::future::ready(Ok(anchored)))
    }
}

impl MemoryHeads {
    /// Write `head`, in memory.
    ///
    /// # Errors
    /// As `HeadWriter::write_head`.
    pub fn write(&mut self, head: SignedHead) -> Result<(), Refusal> {
        let _published = head.published(&self.key)?;
        let number = head.head().sequence();
        let held = self.wall_mut(head.head().wall());
        let latest = match held.last_key_value() {
            Some((last, _head)) => Latest::At(*last),
            None => Latest::Nothing,
        };
        match head.placed(latest)? {
            Placed::Written => match held.get(&number) {
                Some(written) => head.settled(Stands::Present(written)),
                None => head.settled(Stands::Absent),
            },
            Placed::Next => {
                let _new = held.insert(number, head);
                Ok(())
            }
        }
    }
}

impl HeadWriter for MemoryHeads {
    fn write_head(&mut self, head: SignedHead) -> Pin<Box<dyn Future<Output = Result<(), Refusal>> + Send + '_>> {
        Box::pin(std::future::ready(self.write(head)))
    }
}
