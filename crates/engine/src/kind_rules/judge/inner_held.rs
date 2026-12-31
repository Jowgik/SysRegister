//! Holds a nested kind to the inner kind it names.

use crate::kind_rules::kinds::{Held, WallKinds};
use crate::kind_rules::refusal::Rule;
use crate::kind_rules::row::Declaration;
use unit::membership::Direction;
use unit::refusal::Refusal;

impl WallKinds {
    /// The kind `row` carries, when it is a membership kind nested in another, names as its inner node's kind a membership kind these
    /// kinds hold (design.md section 3: "the rest in a node nested inside it"; design.md principle 6: the engine enforces what is
    /// declared). A project's declaring act is judged against the project's kinds and a wall's move against the wall's, each when its
    /// act is carried, so the inner kind comes first on both; the kinds a wall rebuilds from acts already judged are not judged again.
    ///
    /// # Errors
    /// `InnerKindNotDeclared` (JG1354) for an inner kind these kinds do not hold, or hold as another class than a membership kind.
    pub(super) fn inner_held<M>(&self, row: &Declaration<M>) -> Result<(), Rule> {
        match row.held() {
            Held::Membership(version) => match version.body().direction() {
                Direction::Flat => Ok(()),
                Direction::Nested(inner) => match self.in_force(&inner) {
                    Some(Held::Membership(_)) => Ok(()),
                    Some(Held::Agent(_) | Held::Entity(_) | Held::Operation(_) | Held::Transaction(_) | Held::Trigger(_)) | None => Err(Rule::Unit(Refusal::InnerKindNotDeclared)),
                },
            },
            Held::Agent(_) | Held::Entity(_) | Held::Operation(_) | Held::Transaction(_) | Held::Trigger(_) => Ok(()),
        }
    }
}
