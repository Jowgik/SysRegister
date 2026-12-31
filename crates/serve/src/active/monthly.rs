//! The reading of a product's monthly active users from its walls.

use super::counted::Active;
use crate::Front;
use crate::error_stream::named;
use base::id::Uuid;
use base::mark::Read as Marked;
use base::time::{Clock as _, System};
use contract::refusal::Refusal;
use contract::wire::{Environment, count::summed};
use engine::cause::Cause;
use engine::read::Read;
use std::collections::BTreeSet;
use store::stored::Cell;
use store::transaction::Column as TransactionColumn;
use store::trigger::Column as TriggerColumn;
use transaction::Header;

impl Front {
    /// The monthly active users of the product the platform wall states `wall` of, in `[start, end)` (microseconds since
    /// 1970-01-01T00:00:00Z): the distinct agents that signed an applied act on its live walls. `None` when `wall` is of no product, so
    /// its meter stays unknown, never a zero. The read's cost is written to the front's log, one line a read.
    ///
    /// # Errors
    /// The refusals of reading the platform wall and of the engine's reads; `WallUnknown` when a wall the product states is not open in
    /// this front; `TimeBeyondRange` when `start` has no instant before it; `CountBeyondRange` for a cost past a size.
    pub(crate) async fn monthly_active(&self, wall: Uuid, start: i64, end: i64) -> Result<Option<Active>, Refusal> {
        let began = System::of().instant();
        let products = self.products_of_wall(wall).await?;
        if products.is_empty() {
            return Ok(None);
        }
        let stated: BTreeSet<Uuid> = products.values().flatten().copied().collect();
        let after = start.checked_sub(1).ok_or(Refusal::TimeBeyondRange)?;
        let mut active = Active { agents: BTreeSet::new(), walls: 0, rows: 0 };
        for each in stated {
            let opened = self.opened(each).await?;
            match opened.environment {
                Environment::Sandbox => continue,
                Environment::Live => {}
            }
            let signed = Read::<trigger::Row<'static, Marked>>::of()?
                .present(TriggerColumn::ProofKey)
                .above(TriggerColumn::Time, Cell::Time(after))
                .below(TriggerColumn::Time, Cell::Time(end));
            let triggers: Vec<trigger::Row<'static, Marked>> = self.live.select(&opened.writer, &signed).await?;
            active.walls = summed(active.walls, 1)?;
            active.rows = summed(active.rows, triggers.len())?;
            if triggers.is_empty() {
                continue;
            }
            let applied = Read::<Header<Cause, Marked>>::of()?
                .absent(TransactionColumn::Refusal)
                .among(TransactionColumn::Id, triggers.iter().map(|row| Cell::Id(row.transaction())).collect());
            let headers: Vec<Header<Cause, Marked>> = self.live.select(&opened.writer, &applied).await?;
            active.rows = summed(active.rows, headers.len())?;
            let kept: BTreeSet<Uuid> = headers.iter().map(Header::id).collect();
            for row in &triggers {
                if kept.contains(&row.transaction()) {
                    let _new = active.agents.insert(row.claim().agent());
                }
            }
        }
        named(format_args!(
            "usage: monthly active users of wall {wall}: {} agent(s) from {} row(s) of {} live wall(s) in {} us",
            active.agents.len(),
            active.rows,
            active.walls,
            System::of().instant().duration_since(began).as_micros()
        ));
        Ok(Some(active))
    }
}
