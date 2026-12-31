//! The wall's founding act.

use crate::command::act_fact::ActFact;
use crate::command::automation::Automating;
use crate::command::origination::Origination;
use crate::command::starting::Starting;
use crate::declaration::fact::FactDeclaration;
use crate::grant::Clauses;
use action::operation::Operation;
use std::borrow::Borrow;
use std::collections::BTreeMap;

/// The wall's founding act (docs/design.md, 4.5 and E2: "no act is exempt"): its first agent's unit starts, and a grant node
/// begins for each operation the agent is granted, the agent its first member. The founding act calls one operation,
/// `Operation::Found`, and the gate reads the grant for it among the grant nodes this act begins; it is allowed only while the
/// wall holds no grant node. The agent is the unit the trigger names. The command has no call to do anything else (a founding
/// act that also declared or moved value would call more than one operation), and the agent holds the grant for founding
/// itself, which no later act can use.
#[derive(Debug, Clone)]
pub struct Founding {
    pub(super) origination: Origination,
    pub(super) reason: String,
    pub(super) agent: Starting,
    pub(super) kind: Vec<ActFact>,
    pub(super) grants: BTreeMap<Operation, Clauses>,
    pub(super) automation: Automating,
    /// The fact declarations the act makes: each attribute its agent kind names is declared here, in the act that carries the kind.
    pub(super) declarations: Vec<FactDeclaration>,
}

impl Founding {
    /// A founding act of the unit `agent`, granted founding and nothing else yet. The act carries `kind`, the version of the kind
    /// the first agent is started under, so the wall holds that kind from its first act (every unit has a kind, on every wall: the
    /// founding act is no exception). The generic kind of an agent is `Agent` (founder-rulings.md, 2026-11-18: "is Agent a generic
    /// unit kind in the crates", "yes"), which `crates/unit` gets from the lane feature/u-agent-rules; until it lands, the caller
    /// names the class it will add.
    ///
    /// The act names its first agent's start state: the state the carried kind starts its units in (`ActPlan::of` reads it, and the
    /// agent kind's start check judges it like any unit's). It is not stored as a fact: no attribute is declared in a wall before its
    /// founding act, and a fact of an undeclared attribute is refused (`AttributeNotDeclared`).
    ///
    /// # Errors
    /// The one check of a reason (`transaction::stated_reason`); the fact type's refusal of a text or a number of the kind.
    pub fn new(origination: impl Into<Origination>, reason: impl Borrow<str>, agent: Starting, kind: &crate::kind_rules::carried::Carried) -> Result<Self, crate::refusal::Refusal> {
        Ok(Self { origination: origination.into(), reason: transaction::stated_reason(reason.borrow())?, agent, kind: kind.facts()?, grants: BTreeMap::from([(Operation::Found, Clauses::open())]), automation: Automating::None, declarations: Vec::new() })
    }
}
