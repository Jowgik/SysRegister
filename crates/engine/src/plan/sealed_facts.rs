//! The sealing of the sensitive facts a plan writes.

use crate::cause::Cause;
use crate::command::{Changed, FactAsk};
use crate::declaration::Terms;
use crate::declaration::fact::CheckedFact;
use crate::halt::Halt;
use crate::keys::{Sealed, WrapKey};
use crate::plan::whole::Plan;
use base::id::Uuid;
use record::fact::{Stance, Statement};
use std::collections::BTreeSet;
use transaction::Header;

impl Plan {
    /// The statement as the facts table stores it: a fact whose attribute the kinds in force mark sensitive is sealed under its
    /// own key (design.md section 10), so the stored row holds ciphertext and the version leaf is over it. The fact was already
    /// held to its declaration as the plaintext, before it was sealed. The wall and the transaction are those of `header`.
    ///
    /// # Errors
    /// `Halt::Engine` when the value cannot be sealed.
    pub(super) fn sealed_fact<M>(statement: Statement, sensitive: &BTreeSet<Uuid>, wrap: &WrapKey, header: &Header<Cause, M>, holder: Uuid) -> Result<Statement, Halt> {
        if !sensitive.contains(&statement.attribute()) {
            return Ok(statement);
        }
        let value = Changed::Unit(holder).value_id(header.wall(), header.id(), statement.attribute());
        let sealed = Sealed::of(wrap, &value, statement.value())?;
        let fact = base::fact::Fact::of(statement.attribute(), sealed.fact_value()?);
        Ok(Statement::of(statement.stance(), fact))
    }

    /// The statement of a node's fact, sealed as `sealed_fact` seals a unit's, its attribute held to the declaration as the
    /// plaintext first.
    ///
    /// # Errors
    /// `Halt::Rule` when the fact breaks its declaration; `Halt::Engine` when it cannot be sealed.
    pub(super) fn sealed_node<M>(ask: &FactAsk, terms: &Terms, sensitive: &BTreeSet<Uuid>, wrap: &WrapKey, header: &Header<Cause, M>, node: Uuid) -> Result<node::fact::Statement<CheckedFact>, Halt> {
        let statement = ask.node_statement(terms)?;
        let checked = Self::sealed_node_fact(statement.fact().clone(), sensitive, wrap, header.wall(), header.id(), node)?;
        Ok(match statement.stance() {
            Stance::Assert => node::fact::Statement::assert(checked),
            Stance::Retract => node::fact::Statement::retract(checked),
        })
    }

    /// The one seal of a node's checked fact: a fact whose attribute the kinds in force mark sensitive is sealed under the
    /// node's own key (design.md section 10), so the stored row holds ciphertext and the version leaf is over it; every other
    /// fact is returned as the plaintext it was checked as. `Plan::sealed_node` and the beginning of a node both pass through
    /// it, so the begun path and the changed path hold one seal, never two.
    ///
    /// # Errors
    /// `Halt::Engine` when the value cannot be sealed.
    pub(super) fn sealed_node_fact(checked: CheckedFact, sensitive: &BTreeSet<Uuid>, wrap: &WrapKey, wall: Uuid, tx: Uuid, node: Uuid) -> Result<CheckedFact, Halt> {
        if !sensitive.contains(&checked.attribute()) {
            return Ok(checked);
        }
        let value = Changed::Node(node).value_id(wall, tx, checked.attribute());
        let sealed = Sealed::of(wrap, &value, checked.value())?;
        Ok(CheckedFact::sealed(checked.attribute(), sealed.fact_value()?))
    }
}

#[cfg(test)]
mod tests {
    use super::{BTreeSet, CheckedFact, Plan};
    use crate::keys::{ValueId, empty};
    use base::fact::FactValue;
    use base::id::issue;
    use support::failure::{Failure, same};

    /// The one seal of a node's fact: the checked fact of a marked attribute is stored as ciphertext under the node's own key
    /// (the bytes open back to the plaintext with that key), and the unmarked control's checked fact is left as the plaintext
    /// number it was checked as. What the beginning and the change of a node both pass through, proven without a database.
    #[test]
    fn a_marked_node_fact_is_sealed_and_the_unmarked_control_stays_plain() -> Result<(), Failure> {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
        runtime.block_on(async {
            let wall = issue();
            let (tx, node, marked, control) = (issue(), issue(), issue(), issue());
            let keys = empty();
            let _key = keys.found(wall).await?;
            let wrap = keys.wrap_key(wall).await?;
            let sensitive = BTreeSet::from([marked]);
            let value = FactValue::number(4242);
            let checked = CheckedFact::sealed(marked, value.clone());
            let sealed = Plan::sealed_node_fact(checked, &sensitive, &wrap, wall, tx, node)?;
            let cipher = sealed.value().bytes_or(Failure::missing("ciphertext of a marked node fact", sealed.value()))?;
            let opened = wrap.open(&ValueId::node(wall, tx, node, marked), cipher)?;
            same("the sealed node fact, opened under the node's key", opened.as_slice(), value.encode().as_slice())?;
            let control_fact = CheckedFact::sealed(control, value.clone());
            let kept = Plan::sealed_node_fact(control_fact, &sensitive, &wrap, wall, tx, node)?;
            same("the unmarked node fact, left as its plaintext", kept.value(), &value)
        })
    }
}
