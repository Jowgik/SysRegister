//! Reads the state a held kind version names.

use crate::kind_rules::kinds::held::Held;
use crate::kind_rules::kinds::state_of::StateOf;
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use record::value::Sides;
use std::collections::BTreeSet;
use unit::records::Stateful;
use unit::shelf::Startable;

/// The state a held kind version names, in its own trait so a caller that reads no state does not take these methods.
pub trait HeldState {
    /// Whether the kind's units or nodes have a state, and the attribute it is stated by: the record kinds have one. The one place
    /// that names the record kinds for a state, so the founder's one record kind (2026-11-17: "one record makes more sense") is a
    /// change of this file alone.
    #[must_use]
    fn state(&self) -> StateOf;

    /// The attribute the kind's state is stated by and the state a unit of the kind starts in, for a kind of units that have a state at
    /// their start: an entity or an agent. The one place a start's first state is read from (the founding act's, an operation's).
    ///
    /// # Errors
    /// `UnitOfNoKindInForce` for a kind of another class, whose units are not started: a subject the class does not fit.
    fn start(&self) -> Result<(Uuid, &str), Rule>;

    /// The two sides a unit of the kind declares at its start, as the unit crate's own kind gives them (`Startable::start_sides`):
    /// an entity's or an agent's.
    ///
    /// # Errors
    /// `UnitOfNoKindInForce` for a kind of another class, whose units are not started.
    fn start_sides(&self) -> Result<Sides, Rule>;

    /// Whether a unit of the kind may be in the state `state` under this version: a kind with no state names none.
    #[must_use]
    fn names_state(&self, state: &str) -> bool;

    /// Every state the kind names, in order: the state a unit starts in and each state a step leaves or reaches; a membership kind's are
    /// the states of its nodes; a kind with no state names none. What a refusal of a move offers a unit to change its state to.
    #[must_use]
    fn named_states(&self) -> Vec<String>;
}

/// Every state a record-like kind names, in order: the state its units start in and each state a step leaves or reaches.
fn stated_by<K: Stateful>(kind: &K) -> Vec<String> {
    let mut named: BTreeSet<String> = BTreeSet::from([kind.first().to_owned()]);
    for (from, to) in kind.steps() {
        let _from = named.insert(from.to_owned());
        let _to = named.insert(to.to_owned());
    }
    named.into_iter().collect()
}

impl HeldState for Held {
    fn state(&self) -> StateOf {
        match self {
            Self::Entity(kind) => StateOf::By(kind.body().state()),
            Self::Agent(kind) => StateOf::By(kind.body().state()),
            Self::Membership(kind) => StateOf::By(kind.body().state()),
            Self::Operation(_) | Self::Transaction(_) | Self::Trigger(_) => StateOf::Stateless,
        }
    }

    fn start(&self) -> Result<(Uuid, &str), Rule> {
        match self {
            Self::Entity(kind) => Ok((kind.body().state(), kind.body().first())),
            Self::Agent(kind) => Ok((kind.body().state(), kind.body().first())),
            Self::Membership(_) | Self::Operation(_) | Self::Transaction(_) | Self::Trigger(_) => Err(Rule::UnitOfNoKindInForce),
        }
    }

    fn start_sides(&self) -> Result<Sides, Rule> {
        match self {
            Self::Entity(kind) => Ok(kind.body().start_sides()),
            Self::Agent(kind) => Ok(kind.body().start_sides()),
            Self::Membership(_) | Self::Operation(_) | Self::Transaction(_) | Self::Trigger(_) => Err(Rule::UnitOfNoKindInForce),
        }
    }

    fn names_state(&self, state: &str) -> bool {
        match self {
            Self::Entity(kind) => kind.body().names_state(state),
            Self::Agent(kind) => kind.body().names_state(state),
            Self::Membership(kind) => kind.body().names_node_state(state),
            Self::Operation(_) | Self::Transaction(_) | Self::Trigger(_) => false,
        }
    }

    fn named_states(&self) -> Vec<String> {
        match self {
            Self::Entity(kind) => stated_by(kind.body()),
            Self::Agent(kind) => stated_by(kind.body()),
            Self::Membership(kind) => kind.body().node_states().iter().cloned().collect(),
            Self::Operation(_) | Self::Transaction(_) | Self::Trigger(_) => Vec::new(),
        }
    }
}
