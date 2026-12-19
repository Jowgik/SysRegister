//! Lists the walls the key database holds a row of.

use crate::keys::columns::WallKeyColumn;
use crate::keys::key_store::KeyStore;
use crate::refusal::Refusal;
use crate::store::wall_ids;
use base::id::Uuid;
use std::collections::BTreeSet;

impl KeyStore {
    /// Every wall the keys table holds a row of. A destroyed key keeps its row (`destroy` adds a row of its own), so its wall is listed.
    pub(super) async fn walls(&self) -> Result<BTreeSet<Uuid>, Refusal> {
        wall_ids(&self.pool, WallKeyColumn::Table, WallKeyColumn::Wall).await
    }
}
