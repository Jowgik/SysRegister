//! The writing of a head.

use super::body::body;
use super::heads::S3Heads;
use super::held::Held;
use super::key_names::object_key;
use super::unwritten::Unwritten;
use crate::store::HeadWriter;
use base::id::Uuid;
use seal::head::{Placed, SignedHead, Stands};
use seal::refusal::Refusal;
use std::future::Future;
use std::pin::Pin;

impl S3Heads {
    /// The write of `head` settled against what the store holds at its number (`SignedHead::settled`, the one rule). Absent
    /// is another writer's put for the number that has not landed, and is refused as unsettled.
    async fn same_as_held(&self, head: SignedHead) -> Result<(), Refusal> {
        match self.at(head.head().wall(), head.head().sequence()).await? {
            Held::Present(written) => head.settled(&Stands::Present(&written)),
            Held::Absent => head.settled(&Stands::Absent),
        }
    }

    async fn create(&self, head: SignedHead) -> Result<(), Refusal> {
        match self.written_once(object_key(head.head().wall(), head.head().sequence())?, body(&head)).await {
            Ok(()) => Ok(()),
            Err(Unwritten::KeyTaken) => self.same_as_held(head).await,
            Err(Unwritten::Refused(refused)) => Err(refused),
        }
    }

    /// The head written after its signature is checked against the store's key and that key is published under the wall's key name
    /// (`crate::publish`): a reader who finds a head finds the key that signed it beside it, and a wall whose name holds another key
    /// takes no head from this store.
    async fn key_published(&self, wall: Uuid) -> Result<(), Refusal> {
        crate::publish::ensure(&self.published, self, wall, &self.key).await
    }

    async fn put(&self, head: SignedHead) -> Result<(), Refusal> {
        let _published = head.published(&self.key)?;
        // Read the store at the wall before writing the sealer key beside its heads: a bucket that is not there is refused with its
        // own answer (404) before anything is written, and a bucket there has its key published before the first head.
        let latest = self.latest_number(head.head().wall()).await?;
        self.key_published(head.head().wall()).await?;
        match head.placed(&latest)? {
            Placed::Written => self.same_as_held(head).await,
            Placed::Next => self.create(head).await,
        }
    }
}

impl HeadWriter for S3Heads {
    fn write_head(&mut self, head: SignedHead) -> Pin<Box<dyn Future<Output = Result<(), Refusal>> + Send + '_>> {
        Box::pin(self.put(head))
    }
}
