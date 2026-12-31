//! What the scene shared from `sealed_read` takes from the fixtures, with a lane whose key service can refuse the destruction of a
//! wall's keys (`refusing`), as the sealed tests share the scene by path.

use base::id::Uuid;
use engine::keys::{KeyService, Opened, Owner, ValueId, WrapKey, empty};
use engine::refusal::Refusal;
use std::collections::BTreeSet;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use store::tag::WallKey;
use support::failure::Failure;

pub(crate) use fixture::lane::{Lane, connect, recorded};
pub(crate) use fixture::outcome::{applied, ok, run};
pub(crate) use fixture::world::World;
pub(crate) use support::project::sealer_of;

/// The walls whose keys the service refuses to destroy now, each named by its own test.
static REFUSING: Mutex<BTreeSet<Uuid>> = Mutex::new(BTreeSet::new());

/// The key service of the tests, which refuses a destruction for each wall `refusing` names: a service that cannot be reached.
#[derive(Debug)]
struct Refusing {
    keys: Arc<dyn KeyService>,
}

/// Make the service refuse to destroy a key of `wall` from now on.
pub(crate) fn refusing(wall: Uuid) -> Result<(), Failure> {
    let _new = REFUSING.lock()?.insert(wall);
    Ok(())
}

/// Make the service destroy the keys of `wall` again.
pub(crate) fn answering(wall: Uuid) -> Result<(), Failure> {
    let _was = REFUSING.lock()?.remove(&wall);
    Ok(())
}

/// Whether the service is reached to destroy a key of `wall`.
fn reached(wall: Uuid) -> Result<(), Refusal> {
    let walls = REFUSING.lock().map_err(|_poisoned| Refusal::WallKeyUnavailable)?;
    if walls.contains(&wall) { Err(Refusal::WallKeyUnavailable) } else { Ok(()) }
}

/// A lane under the refusing key service: the `lane` the shared scene is made on.
pub(crate) async fn lane() -> Result<Lane, Failure> {
    fixture::lane::lane_under(16, Arc::new(Refusing { keys: empty() })).await
}

impl KeyService for Refusing {
    fn found(&self, wall: Uuid) -> Pin<Box<dyn Future<Output = Result<WallKey, Refusal>> + Send + '_>> {
        self.keys.found(wall)
    }

    fn wall_key(&self, wall: Uuid) -> Pin<Box<dyn Future<Output = Result<WallKey, Refusal>> + Send + '_>> {
        self.keys.wall_key(wall)
    }

    fn issued(&self) -> Pin<Box<dyn Future<Output = Result<BTreeSet<Uuid>, Refusal>> + Send + '_>> {
        self.keys.issued()
    }

    fn wrap_key(&self, wall: Uuid) -> Pin<Box<dyn Future<Output = Result<WrapKey, Refusal>> + Send + '_>> {
        self.keys.wrap_key(wall)
    }

    fn persist<'a>(&'a self, wrap: &'a WrapKey) -> Pin<Box<dyn Future<Output = Result<(), Refusal>> + Send + 'a>> {
        self.keys.persist(wrap)
    }

    fn erase(&self, wall: Uuid, value: ValueId) -> Pin<Box<dyn Future<Output = Result<(), Refusal>> + Send + '_>> {
        match reached(wall) {
            Ok(()) => self.keys.erase(wall, value),
            Err(refused) => Box::pin(std::future::ready(Err(refused))),
        }
    }

    fn owned(&self, wall: Uuid, holder: Uuid, attribute: Uuid) -> Pin<Box<dyn Future<Output = Result<Vec<ValueId>, Refusal>> + Send + '_>> {
        self.keys.owned(wall, holder, attribute)
    }

    fn standing(&self, wall: Uuid) -> Pin<Box<dyn Future<Output = Result<BTreeSet<Owner>, Refusal>> + Send + '_>> {
        self.keys.standing(wall)
    }

    fn open_value(&self, wall: Uuid, value: ValueId, blob: Vec<u8>) -> Pin<Box<dyn Future<Output = Result<Opened, Refusal>> + Send + '_>> {
        self.keys.open_value(wall, value, blob)
    }
}
