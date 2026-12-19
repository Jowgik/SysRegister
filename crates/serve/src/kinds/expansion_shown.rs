//! One step of an operation kind's expansion as words.

use super::answers::ExpansionAnswer;
use base::id::Uuid;
use unit::operations::{Bound, NodeName};

/// A step of an operation kind's expansion as words.
pub(super) fn expansion_of(step: &Bound) -> ExpansionAnswer {
    let facts = |facts: &[(Uuid, String)]| facts.iter().map(|(attribute, parameter)| format!("fact {attribute} is the parameter {parameter}")).collect::<Vec<_>>().join(", ");
    let (word, says) = match step {
        Bound::Start { unit, kind, facts: stated } => ("start", format!("makes the unit {unit:?} of the kind {kind:?} stating {}", facts(stated))),
        Bound::Join { node, kind, members, facts: stated } => {
            let named = match node {
                NodeName::Unnamed => String::from("a node"),
                NodeName::Named(name) => format!("the node {name:?}"),
            };
            ("join", format!("begins {named} of the kind {kind:?} with the members {members:?} stating {}", facts(stated)))
        }
        Bound::Path { measure, amount, from, to } => ("path", format!("moves the amount parameter {amount:?} of the measure {measure} from the unit {from:?} to the unit {to:?}")),
        Bound::State { unit, facts: stated } => ("state", format!("states of the unit {unit:?}: {}", facts(stated))),
        Bound::Retract { unit, facts: stated } => ("retract", format!("takes back of the unit {unit:?}: {}", facts(stated))),
        Bound::Leave { unit, node } => ("leave", format!("makes the unit {unit:?} leave the node {node:?}")),
    };
    ExpansionAnswer { step: String::from(word), says }
}
