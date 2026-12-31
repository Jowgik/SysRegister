//! Serves the engine as its key service from memory.

use crate::keys::identity::ValueId;
use crate::keys::identity::owner::Owner;
use crate::keys::in_memory::MemoryKeys;
use crate::keys::in_memory::making::made;
use crate::keys::in_memory::issued::walls;
use crate::keys::in_memory::reading::kept;
use crate::keys::opened::Opened;
use crate::keys::service::KeyService;
use crate::keys::wrap_key::WrapKey;
use crate::refusal::Refusal;
use ::store::tag::WallKey;
use base::id::Uuid;
use std::collections::BTreeSet;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::Ordering;

// In memory the answer is at hand: each future is ready when made.
#[cfg(feature = "memory-keys")]
impl KeyService for MemoryKeys {
    fn found(&self, wall: Uuid) -> Pin<Box<dyn Future<Output = Result<WallKey, Refusal>> + Send + '_>> {
        Box::pin(std::future::ready(made(&self.keys, wall)))
    }

    fn wall_key(&self, wall: Uuid) -> Pin<Box<dyn Future<Output = Result<WallKey, Refusal>> + Send + '_>> {
        Box::pin(std::future::ready(kept(&self.keys, wall)))
    }

    fn issued(&self) -> Pin<Box<dyn Future<Output = Result<BTreeSet<Uuid>, Refusal>> + Send + '_>> {
        Box::pin(std::future::ready(walls(&self.keys)))
    }

    fn wrap_key(&self, wall: Uuid) -> Pin<Box<dyn Future<Output = Result<WrapKey, Refusal>> + Send + '_>> {
        Box::pin(std::future::ready(self.wrapping(wall)))
    }

    fn persist<'a>(&'a self, wrap: &'a WrapKey) -> Pin<Box<dyn Future<Output = Result<(), Refusal>> + Send + 'a>> {
        // The map is the database: the drawn keys are already kept, and nothing is pending. The one-shot gate lets a test
        // drive the refusal the writer handles when the database cannot write a drawn key.
        if self.refuse_persist.swap(false, Ordering::SeqCst) {
            return Box::pin(std::future::ready(Err(Refusal::WallKeyUnavailable)));
        }
        Box::pin(std::future::ready(wrap.clear_pending()))
    }

    fn erase(&self, wall: Uuid, value: ValueId) -> Pin<Box<dyn Future<Output = Result<(), Refusal>> + Send + '_>> {
        // A wall with no key has no value to destroy.
        let done = self.wrapping(wall).and_then(|_key| {
            let mut held = self.values.lock().map_err(|_poisoned| Refusal::WallKeyUnavailable)?;
            let _gone = held.keys.remove(&value);
            let _pending = held.pending.remove(&value);
            Ok(())
        });
        Box::pin(std::future::ready(done))
    }

    fn owned(&self, wall: Uuid, holder: Uuid, attribute: Uuid) -> Pin<Box<dyn Future<Output = Result<Vec<ValueId>, Refusal>> + Send + '_>> {
        let done = self.values.lock().map_err(|_poisoned| Refusal::WallKeyUnavailable).map(|held| {
            held.keys.keys().filter(|value| value.wall() == wall && value.holder() == holder && value.attribute() == attribute).cloned().collect::<Vec<ValueId>>()
        });
        Box::pin(std::future::ready(done))
    }

    fn standing(&self, wall: Uuid) -> Pin<Box<dyn Future<Output = Result<BTreeSet<Owner>, Refusal>> + Send + '_>> {
        let done = self.values.lock().map_err(|_poisoned| Refusal::WallKeyUnavailable).map(|held| {
            held.keys.keys().filter(|value| value.wall() == wall).map(ValueId::owner).collect::<BTreeSet<Owner>>()
        });
        Box::pin(std::future::ready(done))
    }

    fn open_value(&self, wall: Uuid, value: ValueId, blob: Vec<u8>) -> Pin<Box<dyn Future<Output = Result<Opened, Refusal>> + Send + '_>> {
        Box::pin(std::future::ready(self.opened(wall, &value, &blob).map(|plain| Opened::of(value, plain))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::in_memory::empty;
    use support::failure::{Failure, same};

    /// Erasure destroys a value's key in the service: the value opens before the erasure and not after it, while the bytes it
    /// was sealed as stay as they were (design.md section 10).
    #[test]
    fn a_destroyed_value_no_longer_opens() -> Result<(), Failure> {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
        runtime.block_on(async {
            let keys = empty();
            let wall = base::id::issue();
            let _key = keys.found(wall).await?;
            let value = ValueId::fact(wall, base::id::issue(), base::id::issue(), base::id::issue());
            let wrap = keys.wrap_key(wall).await?;
            let sealed = wrap.seal(&value, b"secret")?;
            let _opened = keys.open_value(wall, value.clone(), sealed.clone()).await?;
            keys.erase(wall, value.clone()).await?;
            same("a destroyed value opens", &keys.open_value(wall, value, sealed).await.is_ok(), &false)
        })
    }

    /// The owned lookup names every key of one holder and attribute across transactions, and no other holder's key.
    #[test]
    fn owned_names_every_transaction_of_one_holder_and_attribute() -> Result<(), Failure> {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
        runtime.block_on(async {
            let keys = empty();
            let wall = base::id::issue();
            let _key = keys.found(wall).await?;
            let (holder, attribute, other) = (base::id::issue(), base::id::issue(), base::id::issue());
            let first = ValueId::fact(wall, base::id::issue(), holder, attribute);
            let second = ValueId::fact(wall, base::id::issue(), holder, attribute);
            let stranger = ValueId::fact(wall, base::id::issue(), other, attribute);
            let wrap = keys.wrap_key(wall).await?;
            let _one = wrap.seal(&first, b"one")?;
            let _two = wrap.seal(&second, b"two")?;
            let _three = wrap.seal(&stranger, b"three")?;
            let owned: BTreeSet<ValueId> = keys.owned(wall, holder, attribute).await?.into_iter().collect();
            let want: BTreeSet<ValueId> = [first, second].into_iter().collect();
            same("the keys owned", &owned, &want)
        })
    }
}
