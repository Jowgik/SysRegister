//! The start and the steps of a unit of an entity kind (founder, 2026-11-17: "bulid the kinds first."): the kind's own rules are
//! the pure functions of the `unit` crate; the functions here hand them what an act carries and hand back what an act asks. A
//! unit realized under a kind holds the kind's name and the version of it as a property of its own, in its start row (design.md
//! 4.7: "An instance is pinned to its declaration version").
//!
//! A kind version is carried by an act as the six facts of its action (`kind_rules::carried`), the one home of the attributes a
//! version is stated by and of their limits; this module states no attribute and no limit of its own.

use crate::command::{Changing, FactAsk, Starting};
use base::fact::FactValue;
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use record::fact::Stance;
use std::collections::BTreeMap;
use unit::records::{Entity, Stateful};
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::Version;

/// Why a kind could not be built, declared or read back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// The kind refused.
    Kind(KindRefusal),
    /// The abstract unit refused.
    Unit(UnitRefusal),
    /// The record unit refused (a kind's name or version as a start names it).
    Record(record::refusal::Refusal),
}

impl From<KindRefusal> for Failure {
    fn from(refusal: KindRefusal) -> Self {
        Self::Kind(refusal)
    }
}

impl From<record::refusal::Refusal> for Failure {
    fn from(refusal: record::refusal::Refusal) -> Self {
        Self::Record(refusal)
    }
}

impl From<UnitRefusal> for Failure {
    fn from(refusal: UnitRefusal) -> Self {
        Self::Unit(refusal)
    }
}

impl Starting {
    /// The start of a unit of an entity kind: its facts judged by the kind (every attribute is the kind's, the state is the
    /// first state), its sides the kind's (both refused when the kind declares no measures), pinned to the kind's version. It
    /// states no attribute of its own: the attributes a kind version is carried by are `kind_rules::carried`'s alone.
    ///
    /// # Errors
    /// The kind's refusal of the facts.
    pub fn of_entity(kind: &Version<Entity>, facts: &BTreeMap<Uuid, FactValue>) -> Result<Self, Failure> {
        kind.body().begins(facts)?;
        let mut starting = Self::of_version(kind)?;
        for (attribute, value) in facts {
            starting = starting.stating(FactAsk::new(*attribute, value.clone(), Stance::Assert));
        }
        Ok(starting)
    }
}

impl Changing {
    /// The change that moves `unit` of an entity kind from the state `from` to the state `to`: a step the kind names.
    ///
    /// # Errors
    /// `TransitionRefused` of the kind.
    pub fn of_step(kind: &Version<Entity>, unit: Uuid, from: &str, to: &str) -> Result<Self, Failure> {
        kind.body().moves(from, to)?;
        Ok(Self::new(unit).stating(FactAsk::new(kind.body().state(), FactValue::text(to)?, Stance::Assert)))
    }
}
