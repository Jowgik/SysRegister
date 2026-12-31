//! The gate for an act.

use crate::cause::Cause;
use crate::grant::decision::Decision;
use crate::grant::grant_nodes::GrantNodes;
use crate::grant::request::Request;
use crate::grant::row::Row;
use action::operation::{Called, Operation};
use base::id::Uuid;
use node::refusal::Refusal as NodeRefusal;
use std::collections::{BTreeMap, BTreeSet};
use trigger::key::Role;

impl Decision {
    /// The gate: who may call an operation. The decision for an act that calls `called` (or the extra operations `needed` its
    /// data step requires), from the grant nodes the writer holds, each keyed by its node: `held`, the grant nodes the agent is a
    /// current member of (read in the writer's turn, none of them a node the act itself begins); `own`, the grant nodes the act
    /// itself begins with the agent as a member; `founded`, whether the wall holds any grant node.
    ///
    /// - An act that calls no operation is withheld (`OperationNotOne`).
    /// - A founding act is withheld on a wall that holds a grant node (`FoundingOnUsedWall`); on a wall that holds none it needs
    ///   the grant for founding among `own`, the grants it begins itself (`NotGranted` otherwise).
    /// - Every other act needs the grant for every operation it calls among `held` (`NotGranted` otherwise); `own` is not read.
    ///   No grant stands in for another: a mixed act needs the grant of each primitive operation it calls.
    /// - An act that joins a member to a grant node gives that node's grant; a grant is not implied by another (docs/design.md
    ///   4.5), so `given`, the grants of the nodes the act joins a member to, each with its scope, must each be within what its
    ///   agent holds (`Created::within`; `GrantGivenNotHeld` otherwise): no act gives a grant its agent does not hold. A key the act
    ///   begins naming another agent gives every grant that agent holds, and is among `given` the same way.
    /// - An act that creates a grant (`Operation::Grant`) needs the grant for creating grants, and each grant it creates must be
    ///   within what its agent holds, by the same one rule (`Created::within`; `GrantCreatedNotHeld` otherwise).
    /// - A founding act gives and creates none: the wall holds no grant node before it, and the grants it begins, its first agent's
    ///   and its automation agent's, are the wall's first.
    /// - A node's fact is stated by State however the act states it: `begun`, the facts of the nodes the act begins (a node
    ///   begins with no fact taken back, `FactRetractedAtStart`), need the grant for State among the grants the act is decided
    ///   from (`NotGranted` otherwise), as a change of a node's fact after its start does (`Content::called`).
    /// - The acting key's role is a ceiling on every operation the act calls (`role`, none for a key of an earlier build or a
    ///   caused trigger): an operation outside the key's role is withheld (`OperationNotInRole`). The grant is still needed:
    ///   the role permits, the grant decides.
    #[must_use]
    pub fn decide<H, O>(called: Called<Cause>, needed: &BTreeSet<Operation>, held: &BTreeMap<Uuid, &Row<H>>, own: &BTreeMap<Uuid, Row<O>>, founded: GrantNodes, role: Option<&Role>, request: &Request<'_>) -> Self {
        let Request { given, begun, created, reads } = *request;
        // The operations the act calls and the grants they may draw on: its own for a founding act, the grants its agent holds otherwise.
        let (required, from): (BTreeSet<Operation>, BTreeMap<Operation, Uuid>) = match (called, founded) {
            (Called::NoSingleOne | Called::Unheld(_), GrantNodes::Absent | GrantNodes::Present) => return Self::Withheld(NodeRefusal::OperationNotOne),
            (Called::One(Operation::Found), GrantNodes::Present) => return Self::Withheld(NodeRefusal::FoundingOnUsedWall),
            (Called::One(Operation::Found), GrantNodes::Absent) => (BTreeSet::from([Operation::Found]), Self::by_operation(own.values())),
            (Called::One(operation), GrantNodes::Absent | GrantNodes::Present) => {
                let mut required = needed.clone();
                let _new = required.insert(operation);
                (required, Self::by_operation(held.values().copied()))
            }
            (Called::Many(operations), GrantNodes::Absent | GrantNodes::Present) => {
                let mut required = operations;
                required.extend(needed.iter().cloned());
                (required, Self::by_operation(held.values().copied()))
            }
        };
        // The acting key's role permits the operations the act calls before any grant is read: a key never widens its actor's
        // role (design.md section 8; founder, 2026-12-29: "each key get scoped access, starting from the first one").
        if let Some(role) = role {
            for operation in &required {
                if !crate::grant::role_operations::permits(role, operation) {
                    return Self::Withheld(NodeRefusal::OperationNotInRole);
                }
            }
            if !begun.is_empty() && !crate::grant::role_operations::permits(role, &Operation::State) {
                return Self::Withheld(NodeRefusal::OperationNotInRole);
            }
        }
        // Every operation the act calls needs its own grant; a missing grant refuses the whole act before any grant given or
        // created is checked, as one operation's gate did.
        let mut grants = BTreeMap::new();
        for operation in &required {
            match from.get(operation) {
                Some(node) => {
                    let _earlier = grants.insert(operation.clone(), *node);
                }
                None => return Self::Withheld(NodeRefusal::NotGranted),
            }
        }
        // A node's facts are stated by State, so a node the act begins stating facts needs the State grant beside the act's own.
        if !begun.is_empty() {
            match from.get(&Operation::State) {
                Some(node) => {
                    let _earlier = grants.entry(Operation::State).or_insert(*node);
                }
                None => return Self::Withheld(NodeRefusal::NotGranted),
            }
        }
        if given.iter().any(|giving| !giving.within(reads, held)) {
            return Self::Withheld(NodeRefusal::GrantGivenNotHeld);
        }
        if created.iter().any(|new| !new.within(reads, held)) {
            return Self::Withheld(NodeRefusal::GrantCreatedNotHeld);
        }
        Self::Held { grants }
    }

    /// The grant nodes `rows` holds, keyed by the operation each grants: of two nodes granting one operation, the first by its id.
    fn by_operation<'a, M: 'a>(rows: impl Iterator<Item = &'a Row<M>>) -> BTreeMap<Operation, Uuid> {
        // Walked from the lowest id: the first node granting an operation is kept, and a later one granting it again is passed.
        let mut granting = BTreeMap::new();
        for row in rows {
            let _first = granting.entry(row.operation.clone()).or_insert(row.node);
        }
        granting
    }
}
