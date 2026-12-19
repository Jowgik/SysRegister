//! Reads one act whole.

use super::table::Read;
use super::whole_act::{ActNode, ActWhole, Changed, Recorded, Sealing};
use crate::cause::Cause;
use crate::refusal::Refusal;
use crate::walls::Walls;
use crate::writer::Writer;
use base::id::Uuid;
use seal::leaves::Leaves;
use seal::tree::Tree;
use store::record::fact::FactColumn;
use store::record::state::VersionColumn;
use store::record::value::HoldingColumn;
use store::stored::Cell;
use store::transaction::Column as TransactionColumn;

/// The customer console's reads (founder, 2026-12-17: "all. we build all. put agents."): each read is a typed read of one unit's table
/// through the wall's predicate (`Walls::select`), and nothing is written.
impl Walls {
    /// The act of `transaction` in the wall `by` serves, whole as the record holds it (`ActWhole`), or `Recorded::Unknown` when the wall
    /// holds no transaction of that id.
    ///
    /// # Errors
    /// The seal's refusals of the leaves and the tree of the act's versions; the database's refusal and the refusal of a row whose tag
    /// fails.
    pub async fn act_whole(&self, by: &Writer, transaction: Uuid) -> Result<Recorded, Refusal> {
        let headers: Vec<transaction::Header<Cause, base::mark::Read>> =
            self.select(by, &Read::<transaction::Header<Cause, base::mark::Read>>::of()?.equals(TransactionColumn::Id, Cell::Id(transaction))).await?;
        let Some(header) = headers.into_iter().next() else { return Ok(Recorded::Unknown) };
        let nodes: Vec<action::node::Row<Cause, base::mark::Read>> =
            self.select(by, &Read::<action::node::Row<Cause, base::mark::Read>>::of()?.equals(store::action::node::Column::Transaction, Cell::Id(transaction))).await?;
        let node = match nodes.into_iter().next() {
            Some(row) => ActNode::Written(row),
            None => ActNode::Unwritten,
        };
        let blocks: Vec<crate::sealing::BlockRow<base::mark::Read>> =
            self.select(by, &Read::<crate::sealing::BlockRow<base::mark::Read>>::of()?.equals(crate::sealing::BlockColumn::Tx, Cell::Id(transaction))).await?;
        let sealing = match crate::sealing::BlockRow::stored(blocks)?.into_iter().next() {
            Some(block) => Sealing::Sealed(block),
            None => Sealing::Unsealed,
        };
        let mut written: Vec<record::state::VersionRow<base::mark::Read>> =
            self.select(by, &Read::<record::state::VersionRow<base::mark::Read>>::of()?.equals(VersionColumn::Tx, Cell::Id(transaction))).await?;
        record::state::VersionRow::in_sealed_order(&mut written);
        let mut changed = Vec::with_capacity(written.len());
        if !written.is_empty() {
            let tree = Tree::build(&Leaves::parse(written.iter().map(record::state::VersionRow::leaf).collect())?)?;
            for (index, version) in written.into_iter().enumerate() {
                changed.push(Changed { version, proof: tree.proof(index)? });
            }
        }
        let mut facts: Vec<record::fact::FactRow<base::mark::Read>> =
            self.select(by, &Read::<record::fact::FactRow<base::mark::Read>>::of()?.equals(FactColumn::Tx, Cell::Id(transaction))).await?;
        facts.sort_by_key(record::fact::FactRow::line);
        let mut memberships: Vec<node::change::Change<base::mark::Read>> =
            self.select(by, &Read::<node::change::Change<base::mark::Read>>::of()?.equals(store::node::change::Column::Transaction, Cell::Id(transaction))).await?;
        memberships.sort_by_key(node::change::Change::line);
        let mut holdings: Vec<record::value::HoldingRow<base::mark::Read>> =
            self.select(by, &Read::<record::value::HoldingRow<base::mark::Read>>::of()?.equals(HoldingColumn::Tx, Cell::Id(transaction))).await?;
        holdings.sort_by_key(record::value::HoldingRow::line);
        Ok(Recorded::Held(Box::new(ActWhole { header, node, sealing, changed, facts, memberships, holdings })))
    }
}
