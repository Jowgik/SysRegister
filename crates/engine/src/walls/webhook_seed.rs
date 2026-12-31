//! The read of a webhook key's seed with no writer (ADR 0014; founder, 2026-12-22: "ok.").

use crate::keys::ValueId;
use crate::read::Read;
use crate::refusal::Refusal;
use crate::seeds::{WEBHOOK_KEY_KIND, WEBHOOK_KEY_SEED, WebhookSeed};
use crate::walls::door::Walls;
use base::fact::FactType;
use base::id::Uuid;
use base::mark::Read as Marked;
use base::refusal::Refusal as UnitRefusal;
use record::fact::{FactRow, Stance};
use record::start::Start;
use store::record::fact::FactColumn;
use store::record::start::StartColumn;
use store::stored::Cell;
use zeroize::Zeroizing;

impl Walls {
    /// The seed of the webhook key `key` of `wall`, opened by the key service from the sealed fact of the key's own unit, or none when
    /// the wall holds no unit of that id: the one maker of a `WebhookSeed`. Every row is read under the wall's own setting and its tag
    /// checked under the wall's key (design.md E4). The seed taken is the one the act that started the unit stated, so no later act of the
    /// wall puts another key in its place.
    ///
    /// # Errors
    /// `StoredKindMismatch` for a unit of another kind, or one whose start stated no seed; `LeafNotThirtyTwoBytes` for a
    /// seed of another length; `ValueErased` for a seed whose key was destroyed; `ValueSealFailed` for one that does not open;
    /// `RowTagFailed`; the database library's refusal.
    pub async fn webhook_seed(&self, wall: Uuid, key: Uuid) -> Result<Option<WebhookSeed>, Refusal> {
        let started: Vec<Start<Marked>> = self.of_wall(wall, &Read::<Start<Marked>>::of()?.equals(StartColumn::Unit, Cell::Id(key))).await?;
        let Some(start) = started.into_iter().next() else { return Ok(None) };
        if start.under().name() != WEBHOOK_KEY_KIND {
            return Err(Refusal::Unit(UnitRefusal::StoredKindMismatch));
        }
        let asked = Read::<FactRow<Marked>>::of()?
            .equals(FactColumn::Unit, Cell::Id(key))
            .equals(FactColumn::Attribute, Cell::Id(WEBHOOK_KEY_SEED))
            .equals(FactColumn::Tx, Cell::Id(start.tx()));
        let seeds: Vec<FactRow<Marked>> = self.of_wall(wall, &asked).await?;
        let [row] = seeds.as_slice() else { return Err(Refusal::Unit(UnitRefusal::StoredKindMismatch)) };
        match row.stance() {
            Stance::Assert => {}
            Stance::Retract => return Err(Refusal::Unit(UnitRefusal::StoredKindMismatch)),
        }
        let sealed = row.value().bytes_or(Refusal::ValueSealFailed)?.to_vec();
        let opened = self.keys.open_value(wall, ValueId::fact(wall, row.tx(), key, WEBHOOK_KEY_SEED), sealed).await?;
        let plain = opened.fact(&FactType::Bytes)?;
        let bytes = <[u8; 32]>::try_from(plain.bytes_or(Refusal::ValueSealFailed)?).map_err(|_not_32| Refusal::Unit(UnitRefusal::LeafNotThirtyTwoBytes))?;
        Ok(Some(WebhookSeed::opened(key, Zeroizing::new(bytes))))
    }
}
