//! The gate for an act.

use crate::cause::Cause;
use crate::grant::decision::Decision;
use crate::grant::grant_nodes::GrantNodes;
use crate::grant::held::Held;
use crate::grant::request::Request;
use crate::grant::row::Row;
use action::operation::{Called, Operation};
use base::id::Uuid;
use node::refusal::Refusal as NodeRefusal;
use std::collections::BTreeMap;

impl Decision {
    /// The gate: who may call an operation. The decision for an act that calls `called`, from the grant nodes the writer holds,
    /// each keyed by its node: `held`, the grant nodes the agent is a current member of (read in the writer's turn, none of them a
    /// node the act itself begins); `own`, the grant nodes the act itself begins with the agent as a member; `founded`, whether the wall holds any
    /// grant node.
    ///
    /// - An act that calls no single operation is withheld (`OperationNotOne`).
    /// - A founding act is withheld on a wall that holds a grant node (`FoundingOnUsedWall`); on a wall that holds none it needs
    ///   the grant for founding among `own`, the grants it begins itself (`NotGranted` otherwise).
    /// - Every other act needs the grant for its operation among `held` (`NotGranted` otherwise); `own` is not read.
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
    #[must_use]
    pub fn decide<H, O>(called: Called<Cause>, held: &BTreeMap<Uuid, &Row<H>>, own: &BTreeMap<Uuid, Row<O>>, founded: GrantNodes, request: &Request) -> Self {
        let Request { given, begun, created, reads } = *request;
        // What the act may draw on, keyed by operation: its own grants for a founding act, the grants its agent holds otherwise.
        let (operation, from) = match (called, founded) {
            (Called::NoSingleOne | Called::Unheld(_), GrantNodes::Absent | GrantNodes::Present) => return Self::Withheld(NodeRefusal::OperationNotOne),
            (Called::One(Operation::Found), GrantNodes::Present) => return Self::Withheld(NodeRefusal::FoundingOnUsedWall),
            (Called::One(Operation::Found), GrantNodes::Absent) => (Operation::Found, Self::by_operation(own.values())),
            (
                Called::One(
                    operation @ (Operation::Start
                    | Operation::State
                    | Operation::Retract
                    | Operation::Join
                    | Operation::Leave
                    | Operation::Move
                    | Operation::Declare
                    | Operation::End
                    | Operation::BeginKey
                    | Operation::EndKey
                    | Operation::Grant
                    | Operation::Read
                    | Operation::Erase),
                ),
                GrantNodes::Absent | GrantNodes::Present,
            ) => (operation, Self::by_operation(held.values().copied())),
        };
        match from.get(&operation) {
            Some(_node) if given.iter().any(|giving| !giving.within(reads, held)) => Self::Withheld(NodeRefusal::GrantGivenNotHeld),
            Some(_node) if created.iter().any(|new| !new.within(reads, held)) => Self::Withheld(NodeRefusal::GrantCreatedNotHeld),
            Some(_node) if !begun.is_empty() && !from.contains_key(&Operation::State) => Self::Withheld(NodeRefusal::NotGranted),
            Some(node) => Self::Held(Held { node: *node, operation }),
            None => Self::Withheld(NodeRefusal::NotGranted),
        }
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
