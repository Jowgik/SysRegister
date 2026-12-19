//! The reading of a wall's signed history for a dump.

use super::whole::Export;
use crate::{Front, Opened};
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::export::{HistoryAnswer, SealedTransactionAnswer};
use contract::refusal::Refusal;
use engine::read::Read;
use seal::head::Anchored;
use std::collections::BTreeMap;
use store::stored::Cell;

impl Front {
    /// The wall's signed history through `export`'s act (format 2, `contract::export`): its blocks numbered 1 to the act as stored
    /// (`Walls::stored_chain`), every head the sealer signed at those numbers (`Walls::signed_head`, which checks each against the
    /// sealer's key), and each transaction those blocks seal with the command hash its trigger's claim signs (the triggers read by
    /// `Walls::select`) and its leaf. No command's bytes are read (docs/defects.md row 119).
    ///
    /// # Errors
    /// The engine's refusals of the chain, the heads and the triggers; `TransactionUnknown` for a sealed transaction whose trigger
    /// the wall holds no row of.
    pub(super) async fn history(&self, opened: &Opened, export: &Export) -> Result<HistoryAnswer, Refusal> {
        let walls = self.walls(&opened.environment);
        let chain = walls.stored_chain(&opened.writer).await?;
        let mut heads = Vec::new();
        for number in seal::sequence::FIRST..=export.through {
            match walls.signed_head(&opened.writer, number).await? {
                Anchored::Latest(head) => heads.push(head),
                Anchored::Nothing => {}
            }
        }
        let mut commands: BTreeMap<Uuid, [u8; 32]> = BTreeMap::new();
        if !export.sealed.is_empty() {
            let asked = Read::<trigger::Row<'static, Marked>>::of()?.among(store::trigger::Column::Id, export.sealed.iter().map(|sealing| Cell::Id(sealing.trigger)).collect());
            let rows: Vec<trigger::Row<'static, Marked>> = walls.select(&opened.writer, &asked).await?;
            for row in rows {
                let _earlier = commands.insert(row.id(), row.claim().payload());
            }
        }
        let mut transactions = Vec::with_capacity(export.sealed.len());
        for sealing in &export.sealed {
            let command = *commands.get(&sealing.trigger).ok_or(Refusal::TransactionUnknown)?;
            transactions.push(SealedTransactionAnswer::of(sealing.transaction, sealing.sequence, sealing.trigger, command, sealing.leaf));
        }
        Ok(HistoryAnswer::of(chain.blocks().iter().filter(|block| block.sequence() <= export.through), &heads, transactions))
    }
}
