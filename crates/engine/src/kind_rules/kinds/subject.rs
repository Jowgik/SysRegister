//! Says what an act did that a kind judges.

use crate::kind_rules::act_plan::{Acting, Block};
use crate::kind_rules::kinds::began::Began;
use crate::kind_rules::kinds::stating::Stating;
use base::fact::FactValue;
use base::id::Uuid;
use std::collections::BTreeMap;

/// What an act did that a kind judges: one unit the act starts or changes, with the act it is part of, or the nodes of one
/// membership kind as they stand after the act. The one input of `Held::checks`.
#[derive(Debug, Clone)]
pub enum Subject<'a> {
    /// A unit the act starts or changes: its id, the facts it states after the act, whether the act starts it, and the act.
    Unit {
        /// The unit.
        unit: Uuid,
        /// The facts it states after the act, the engine's pin facts not among them.
        facts: &'a BTreeMap<Uuid, FactValue>,
        /// Whether the act starts the unit or changes one already started.
        began: Began,
        /// The act the unit is part of: its reason and its effects.
        acting: &'a Acting,
    },
    /// No unit: the operation an act calls when the act touches none, judged with no unit's id or facts.
    NoUnit,
    /// The nodes of one membership kind after the act.
    Nodes(&'a Block),
    /// The facts the act's action or its transaction states, held to the kind that action or transaction is realized under.
    Stated {
        /// Whose facts: the action's or the transaction's.
        stating: Stating,
        /// The attributes of the facts it states.
        attributes: &'a [Uuid],
    },
    /// The act itself, with no unit it starts or changes: its reason and the effects of its parts, held to the transaction kind
    /// the act names, whose one decision is `Transaction::decide`.
    Effects {
        /// The act the effects are part of: its reason and its effects.
        acting: &'a Acting,
    },
}
