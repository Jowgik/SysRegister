//! States what the engine asks of a key service.

use crate::keys::identity::ValueId;
use crate::keys::identity::owner::Owner;
use crate::keys::opened::Opened;
use crate::keys::wrap_key::WrapKey;
use crate::refusal::Refusal;
use ::store::tag::WallKey;
use base::id::Uuid;
use std::collections::BTreeSet;
use std::fmt::Debug;
use std::future::Future;
use std::pin::Pin;

/// Where the engine gets a wall's key for its rows' tags.
pub trait KeyService: Debug + Send + Sync {
    /// The key of a wall being founded: the service makes it and holds it.
    ///
    /// # Errors
    /// `WallKeyUnavailable` when the service cannot make or hold the key.
    fn found(&self, wall: Uuid) -> Pin<Box<dyn Future<Output = Result<WallKey, Refusal>> + Send + '_>>;

    /// The key of a wall the service holds.
    ///
    /// # Errors
    /// `WallKeyUnavailable` when the service holds no key for the wall or cannot be reached.
    fn wall_key(&self, wall: Uuid) -> Pin<Box<dyn Future<Output = Result<WallKey, Refusal>> + Send + '_>>;

    /// Every wall the service issued a key for, a destroyed key's among them: the one list of the walls (founder, 2026-12-17: "Do A. we
    /// will eventually run load tests"). No read of the record spans walls, so the walls a restart and the sealer read are these, each
    /// read on its own. A wall here is issued, not founded: a founding refused leaves its key and no founding act, and one service
    /// holds the keys of the walls of more than one database (a product's sandbox and live walls).
    ///
    /// # Errors
    /// `WallKeyUnavailable` when the service cannot be reached; `StoredIdNotSixteenBytes` or `IdNotVersion7` for a stored wall that is
    /// no id; the database library's refusal, typed.
    fn issued(&self) -> Pin<Box<dyn Future<Output = Result<BTreeSet<Uuid>, Refusal>> + Send + '_>>;

    /// The wall's wrapping key for its personal values (design.md section 10): addressed by the isolation unit's id, the wall
    /// today, and held by the service, so the record's database never holds it. The service also loads the values' data keys it
    /// holds for the wall into `wrap`, so a seal reads the key it stored rather than drawing another.
    ///
    /// # Errors
    /// `WallKeyUnavailable` when the service holds no key for the wall or cannot be reached; the database's refusal of the load.
    fn wrap_key(&self, wall: Uuid) -> Pin<Box<dyn Future<Output = Result<WrapKey, Refusal>> + Send + '_>>;

    /// Write the data keys `wrap` drew into the service's own database, before the value's row is committed. A key drawn and
    /// not written would leave a ciphertext no one can open after a restart.
    ///
    /// # Errors
    /// The database library's refusal, typed; `WallKeyUnavailable` when the service cannot be reached.
    fn persist<'a>(&'a self, wrap: &'a WrapKey) -> Pin<Box<dyn Future<Output = Result<(), Refusal>> + Send + 'a>>;

    /// Delete the key of the personal value `value` of `wall`: erasure (design.md section 10, brief.md promise 11). The record's
    /// rows and their history stay whole; the key then exists nowhere else, and `open_value` refuses with `ValueErased`. A key the
    /// service no longer holds is no refusal: a destruction is retried from the record and repeats what it did (ADR 0012, Atomicity).
    ///
    /// # Errors
    /// `WallKeyUnavailable` for a wall the service holds no key of; the database library's refusal, typed.
    fn erase(&self, wall: Uuid, value: ValueId) -> Pin<Box<dyn Future<Output = Result<(), Refusal>> + Send + '_>>;

    /// Every personal value of `holder` and `attribute` in `wall`, across its transactions: erasure names all keys owned by the
    /// erased unit or node and facts, refused acts included.
    ///
    /// # Errors
    /// The database library's refusal, typed; `WallKeyUnavailable` when the service cannot be reached.
    fn owned(&self, wall: Uuid, holder: Uuid, attribute: Uuid) -> Pin<Box<dyn Future<Output = Result<Vec<ValueId>, Refusal>> + Send + '_>>;

    /// The owner of every personal value of `wall` whose key the service holds: the one source of which erasures of the record are not
    /// yet destroyed (`Applying::destroy_committed`), read once for all of them.
    ///
    /// # Errors
    /// As `owned`.
    fn standing(&self, wall: Uuid) -> Pin<Box<dyn Future<Output = Result<BTreeSet<Owner>, Refusal>> + Send + '_>>;

    /// The plaintext of the personal value `value` sealed as `blob`, or a refusal: no sealed value, a tag that does not hold, or a
    /// value whose key is missing (`ValueErased`): never drawn, or destroyed.
    ///
    /// # Errors
    /// `ValueErased`, `WallKeyUnavailable`, `ValueKeyUnusable` or `ValueSealFailed`.
    fn open_value(&self, wall: Uuid, value: ValueId, blob: Vec<u8>) -> Pin<Box<dyn Future<Output = Result<Opened, Refusal>> + Send + '_>>;
}
