//! The check of a stored version against its leaf.

use crate::fact::Statement;
use crate::fact_row::FactRow;
use crate::header::Header;
use crate::last::Last;
use crate::node_unit::Node;
use crate::refusal::Refusal;
use crate::state::State;
use crate::version_row::VersionRow;
use base::fact::Fact;
use base::leaf::Field;

impl<M> State<Fact, M> {
    /// A stored version assembled with its fact rows, in any order, after `last`, held to the rules of a new one. What it
    /// states is the stored fact: a version read back is held to its chain by its leaf, and no version the writer makes
    /// states it.
    ///
    /// # Errors
    /// `VersionOfAnotherNode` when the version is not the one after `last` of the node; `FactOfAnotherNode` for a row of
    /// another wall, node or version; `FactAttributeRepeated`; `NodeLeafMismatch` when the stored leaf is not the leaf of
    /// the version's fields and facts after `last`.
    pub fn assemble<N, R>(header: &Header<N>, last: &Last, version: VersionRow<M>, rows: Vec<FactRow<R>>) -> Result<Self, Refusal> {
        let (number, previous) = header.after(last, version.time)?;
        if version.wall != header.wall || version.node != header.id || version.version != number {
            return Err(Refusal::VersionOfAnotherNode);
        }
        let mut facts = Vec::with_capacity(rows.len());
        for row in rows {
            if row.wall != version.wall || row.node != version.node || row.version != version.version {
                return Err(Refusal::FactOfAnotherNode);
            }
            facts.push(Statement::stored(row.fact, row.stance));
        }
        let facts = Statement::in_order(facts, |statement| statement.fact().attribute())?;
        let fields: Vec<[Field<'static>; 4]> = facts.iter().map(Statement::stored_fields).collect();
        // Every field named, with no rest pattern: a field added to the version does not compile until the leaf it is held
        // to names it, as `cells` does.
        let VersionRow { wall: _, node: _, version: number, tx, time, leaf, mark: _ } = version;
        // A stored leaf is read in the node domain, or in the record-tagged form a leaf already written holds; any other
        // leaf is no version's (docs/defects.md row 70). The record-tagged reading goes at the contract step.
        let leaf_node = header.leaf_of(previous.clone(), number, tx, time, &fields)?;
        let leaf_record_tagged = header.leaf_of_record_tagged(previous, number, tx, time, &fields)?;
        if leaf_node == leaf || leaf_record_tagged == leaf {
            Ok(Self { version, facts })
        } else {
            Err(Refusal::NodeLeafMismatch)
        }
    }
}

impl<M> Node<Fact, M> {
    /// A stored node assembled from its row, its first version and that version's fact rows.
    ///
    /// # Errors
    /// As `State::assemble` after no version.
    pub fn assemble<R>(header: Header<M>, version: VersionRow<M>, rows: Vec<FactRow<R>>) -> Result<Self, Refusal> {
        let state = State::assemble(&header, &Last::Never, version, rows)?;
        Ok(Self { header, state })
    }
}
