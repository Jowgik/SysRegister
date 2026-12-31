//! A command's content under the ceilings of one act.

use crate::command::{Content, Starting};
use crate::halt::Halt;
use crate::memory::Memory;
use crate::plan::admitted::Admitted;
use base::id::Uuid;
use transaction::changes::{Asked, Counted};
use transaction::refusal::Refusal as TransactionRefusal;

/// A command's content with the changes of its act (`transaction::changes::Changes`, Decided 2026-11-15d, 1): made only by
/// `Bounded::of`, and the one thing a plan is built from (`Plan::build`), so no plan of an act over a ceiling, or of one that
/// changes nothing, can be built. The counting is done here once; the ceilings and rule 1 are held by the transaction unit's
/// constructor, never again by the engine.
#[derive(Debug, Clone)]
pub struct Bounded<'c> {
    pub(super) content: &'c Content,
    pub(super) changes: transaction::changes::Changes,
}

impl<'c> Bounded<'c> {
    /// `content` with the changes its act makes: its transaction's facts held to the wall's declarations, what the rest of the act does
    /// (its starts, declarations, keys, memberships, node and unit facts, kinds) and what it asks beyond its transaction. The facts beyond
    /// its transaction's are those of its starts but the state of each start made from its kind version, which counts with its start
    /// (design.md section 6: 501 starts are refused as starts, JG522, not as facts), of its changes of units and nodes, of the nodes it
    /// begins and of its action; its memberships are its joins, its leaves and the members of the nodes it begins.
    ///
    /// # Errors
    /// First, before any fact is admitted, the transaction unit's `PathsOverCeiling`, `FactsOverCeiling`, `MembershipsOverCeiling` or
    /// `StartsOverCeiling` (a count past `usize` is refused with its own ceiling's code); then `Halt::Rule` with the cause of a
    /// transaction fact that breaks its declaration; then the paths' refusals and `ChangesNothing`.
    pub(crate) fn of(memory: &Memory, wall: Uuid, content: &'c Content) -> Result<Self, Halt> {
        let beyond = content
            .starts()
            .iter()
            .map(Starting::counted_facts)
            .chain(content.changes().iter().map(|change| change.facts().len()))
            .chain(content.links().begun().iter().map(|node| node.facts().len()))
            .chain([content.action_facts().stated().count()])
            .try_fold(0_usize, usize::checked_add)
            .ok_or(TransactionRefusal::FactsOverCeiling)?;
        let memberships = content
            .links()
            .begun()
            .iter()
            .map(|node| node.members().len())
            .try_fold(content.links().steps().len(), usize::checked_add)
            .ok_or(TransactionRefusal::MembershipsOverCeiling)?;
        let asked = Asked::of(memberships, content.starts().len(), beyond);
        // The ceilings first, before the transaction's facts are admitted or anything else is checked.
        let counted = Counted::of(content.moves().to_vec(), content.transaction_facts().stated().count(), &asked)?;
        let facts = match memory.admitted(wall, content.transaction_facts()) {
            Admitted::Checked(checked) => checked,
            Admitted::Refused(cause) => return Err(Halt::Rule(cause)),
        };
        Ok(Self { content, changes: counted.changes(facts.into(), Self::effect_of(content))? })
    }

    /// The counts the ceilings held.
    #[must_use]
    pub fn within(&self) -> transaction::ceiling::Within {
        self.changes.within()
    }
}
