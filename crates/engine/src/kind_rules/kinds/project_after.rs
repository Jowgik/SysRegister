//! Holds a wall to the one project it takes its kinds of.

use crate::kind_rules::kinds::wall_kinds::WallKinds;
use crate::kind_rules::refusal::Rule;
use crate::kind_rules::row::{Declaration, Projected};

impl WallKinds {
    /// The project these kinds name once the act `row` carries its version: the one project a wall belongs to, named by its first
    /// carried version, and the one it takes the kinds of (design.md 8: "a project's walls share its kind definitions").
    ///
    /// # Errors
    /// `DeclaringActNotTheVersion` for a version of a project other than the wall's own.
    pub(super) fn project_after<M>(&self, row: &Declaration<M>) -> Result<Projected, Rule> {
        match (self.project.clone(), row.project()) {
            (Projected::By(own), Projected::By(named)) if own != named => Err(Rule::DeclaringActNotTheVersion),
            (Projected::By(own), Projected::By(_) | Projected::Unstated) => Ok(Projected::By(own)),
            (Projected::Unstated, named) => Ok(named),
        }
    }
}
