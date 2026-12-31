//! Tells an act that carries a version by its facts.

use crate::command::ActFacts;
use crate::kind_rules::carried::attributes::{ACT, BODY, CLASS, DECLARING, NAME, PROJECT, RESTORES, VERSION};
use crate::kind_rules::carried::version::Carried;
use base::id::Uuid;

impl Carried {
    /// Whether `attribute` is one the engine states for an act that carries a version: the facts of the carried version, which no kind
    /// describes.
    #[must_use]
    pub const fn owns(attribute: Uuid) -> bool {
        matches!(attribute, ACT | PROJECT | NAME | VERSION | CLASS | BODY | DECLARING | RESTORES)
    }

    /// Whether the action's `facts` mark the act as carrying a version: they state the act number.
    #[must_use]
    pub fn marked(facts: &ActFacts) -> bool {
        facts.states(ACT)
    }
}
