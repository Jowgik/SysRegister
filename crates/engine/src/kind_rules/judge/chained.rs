//! Holds the calls of the operation kinds a wall holds to the kinds they call.

use crate::kind_rules::kinds::{Held, WallKinds};
use crate::kind_rules::refusal::Rule;
use crate::kind_rules::row::Declaration;

impl WallKinds {
    /// These kinds, once `row` is in force among them, when every operation kind here still has a chain (ADR 0018: "A cycle and a depth
    /// over the declared limit are refused at declaration with their own codes"): the kind `row` carries, and each kind that calls it,
    /// for a new version of a called kind may no longer take what a caller gives it, may close a cycle or may go deeper. The called
    /// kind comes first, on a project and on a wall alike, as an inner membership kind does (`inner_held`); the kinds a wall rebuilds
    /// from acts already judged are not judged again.
    ///
    /// # Errors
    /// `Rule::Unit` with the refusal of `Chain::of`, whole: `CalledNotHeld` (JG1355), `CallCycle` (JG1356), `CallDepthOver` (JG1357),
    /// the refusal of an argument the called kind does not take, or the ceiling's own code for an expansion no act could carry.
    pub(super) fn chained<M>(self, row: &Declaration<M>) -> Result<Self, Rule> {
        match row.held() {
            Held::Operation(carried) => {
                let _judged = self.chain_of(carried.body()).map_err(Rule::Unit)?;
                for held in self.each() {
                    match held {
                        Held::Operation(operation) => {
                            let _judged = self.chain_of(operation.body()).map_err(Rule::Unit)?;
                        }
                        Held::Agent(_) | Held::Entity(_) | Held::Membership(_) | Held::Transaction(_) | Held::Trigger(_) => {}
                    }
                }
            }
            Held::Agent(_) | Held::Entity(_) | Held::Membership(_) | Held::Transaction(_) | Held::Trigger(_) => {}
        }
        Ok(self)
    }
}
