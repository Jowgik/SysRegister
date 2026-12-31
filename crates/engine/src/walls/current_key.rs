//! The check that an origin's key is current.

use crate::refusal::Refusal;
use crate::walls::door::Walls;
use crate::writer::Writer;
use base::id::Uuid;
use trigger::key::HeldKey;
use trigger::refusal::Refusal as TriggerRefusal;

impl Walls {
    /// Whether key `key` of origin `origin` is current in the wall `by` serves at `at` (microseconds): the check of a signed read
    /// (ADR 0005, section 5), read from the wall's own key rows, those its `BeginKey` and `EndKey` acts wrote, each checked against its
    /// tag. The current key is given back, to verify the read's signature by.
    ///
    /// # Errors
    /// `KeyUnknown` for a key the wall never began, a key of another wall among them; `KeyOfAnotherOrigin` for a key of the wall
    /// that is not `origin`'s; `KeyNotYetValid` before its start; `KeyEnded` at or after its end; the database's refusal;
    /// `RowTagFailed` when a key row fails its tag.
    pub async fn current_key(&self, by: &Writer, origin: Uuid, key: Uuid, at: i64) -> Result<HeldKey, Refusal> {
        let mut work = self.begin(by).await?;
        let rows = work.origin_rows().await;
        let rows = work.ended(rows).await?;
        let keys = trigger::key::KeySet::of(by.wall(), &rows.begun, &rows.ended)?;
        let held = keys.named(key)?;
        if held.origin() != origin {
            return Err(TriggerRefusal::KeyOfAnotherOrigin.into());
        }
        held.valid_at(at)?;
        Ok(held.clone())
    }
}
