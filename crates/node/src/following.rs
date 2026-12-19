//! The making of a node's next version.

use crate::fact::{Checked, Statement};
use crate::header::Header;
use crate::last::Last;
use crate::refusal::Refusal;
use crate::state::State;
use crate::version_row::VersionRow;
use base::id::Uuid;
use base::leaf::Field;
use record::fact::Stance;
use std::marker::PhantomData;

impl<F: Checked> State<F> {
    /// The version the transaction `tx` of `wall` makes of the node at its time `time` (the ids and time of the transaction's
    /// own header, which the act holds), after `last` as the engine read it,
    /// asserting or taking back `facts`. The first version may state none and takes nothing back; a later one states at least one, since nothing
    /// changes without a change. Whether a taken-back fact is held now is the engine's check, from the stored rows.
    ///
    /// # Errors
    /// `VersionOfAnotherWall`; `VersionWithoutChange`; `FactRetractedAtStart`; `VersionOfAnotherNode`; the time unit's `ClockWentBack`;
    /// `FactAttributeRepeated`; the record unit's `VersionOverflow`; `CountOverflow`; the abstract unit's refusal of a leaf.
    pub fn following<N>(header: &Header<N>, last: &Last, wall: Uuid, tx: Uuid, time: i64, facts: Vec<Statement<F>>) -> Result<Self, Refusal> {
        if wall != header.wall {
            return Err(Refusal::VersionOfAnotherWall);
        }
        match last {
            Last::Never if facts.iter().any(|stated| stated.stance() == Stance::Retract) => return Err(Refusal::FactRetractedAtStart),
            Last::Was(_) if facts.is_empty() => return Err(Refusal::VersionWithoutChange),
            Last::Never | Last::Was(_) => {}
        }
        let (version, previous) = header.after(last, time)?;
        let facts = Statement::in_order(facts, |statement| statement.fact().attribute())?;
        let fields: Vec<[Field<'static>; 4]> = facts.iter().map(Statement::fields).collect();
        let leaf = header.leaf_of(previous, version, tx, time, &fields)?;
        Ok(Self { version: VersionRow { wall: header.wall, node: header.id, version, tx, time, leaf, mark: PhantomData }, facts })
    }
}
