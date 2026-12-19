//! Is the production key service, its keys kept in a database of their own.

mod destroying;
mod drawing;
mod issued;
mod making;
mod migrating;
mod reading;
mod serving;
mod value_reading;
mod wrapper;

use crate::keys::value_keys::ValueKeys;
use crate::refusal::Refusal;
use base::id::Uuid;
use sqlx::postgres::{PgPool, PgPoolOptions};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
use std::sync::Arc;
use zeroize::Zeroizing;

/// The production key service (design.md section 8, E4; ADR 0005, Asked 2): the wall keys and the personal values' wrapped data
/// keys in a database of their own, beside the record's and reached by its own URL. It sends only the store's statements, an
/// insert, a select or a delete (`Prepared`): a wall key is written once and destroyed by a new row; a value's data key is written
/// at its first seal and deleted by erasure. A key is read from the database the first time the engine asks for it (a wall's
/// open, or a value's) and held in memory after, wiped when dropped.
pub struct KeyStore {
    pool: PgPool,
    held: tokio::sync::Mutex<BTreeMap<Uuid, Zeroizing<[u8; 32]>>>,
    values: Arc<std::sync::Mutex<ValueKeys>>,
    loaded: tokio::sync::Mutex<BTreeSet<Uuid>>,
}

impl Debug for KeyStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyStore").field("pool", &self.pool).field("held", &"redacted").finish()
    }
}

impl KeyStore {
    /// The key service over the database at `url`, with at most `connections` connections, holding no key in memory yet.
    ///
    /// # Errors
    /// The database library's refusal, typed.
    pub async fn connect(url: &str, connections: u32) -> Result<Self, Refusal> {
        let pool = PgPoolOptions::new().max_connections(connections).connect(url).await?;
        Ok(Self {
            pool,
            held: tokio::sync::Mutex::new(BTreeMap::new()),
            values: Arc::new(std::sync::Mutex::new(ValueKeys::none())),
            loaded: tokio::sync::Mutex::new(BTreeSet::new()),
        })
    }
}
