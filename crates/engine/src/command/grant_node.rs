//! The grant nodes a command begins.

use crate::command::content::Content;
use crate::command::new_grant::NewGrant;
use crate::command::starting::Starting;
use crate::command::whole::Command;
use crate::grant::Clauses;
use action::operation::Operation;
use base::id::Uuid;
use node::link::Beginning;

impl Command {
    /// The command creates the grant `grant` after founding: its grant node begins with its holders, and the command calls
    /// `Operation::Grant` and nothing else. The gate holds the grant to what its agent holds (founder-rulings.md, the 2026-11-29
    /// line, his "yes to three" to "May an act create a grant after founding, and who may call it").
    ///
    /// # Errors
    /// The record unit's refusal of the grant kind's pin; the node unit's refusal of the grant node's id.
    pub fn creating_grant(mut self, grant: &NewGrant) -> Result<Self, crate::refusal::Refusal> {
        let wall = self.origination.wall();
        let tx = self.content.transaction;
        let position = self.content.links.begun().len();
        let under = record::start::Under::of(GRANT_KIND, GRANT_KIND_VERSION)?;
        let node = Beginning::restored(wall, tx, position, grant.first.clone(), &grant.others, Vec::new(), under)?;
        self.content = self.content.granting(node, grant.operation.clone(), grant.scope.clone());
        Ok(self)
    }
}

/// The kind of a grant node, which the founding act begins (docs/design.md, 4.5): every node has a kind, and the engine, which
/// alone makes a grant node, names it here once.
const GRANT_KIND: &str = "grant";

/// The version of the grant node kind.
const GRANT_KIND_VERSION: i64 = 1;

impl Content {
    /// The content with a grant node begun for each of `granted`, each by its agent's start, for its operation within its scope, at
    /// the positions of one run from the first: the founding act's grant nodes (`TryFrom<Founding>`).
    ///
    /// # Errors
    /// The record unit's refusal of the grant kind's pin; the node unit's refusal of a grant node's id (`Beginning::by`).
    pub(super) fn grant_nodes<'s>(mut self, wall: Uuid, granted: impl Iterator<Item = (&'s Starting, (Operation, Clauses))>) -> Result<Self, crate::refusal::Refusal> {
        let tx = self.transaction;
        for (position, (by, (operation, scope))) in granted.enumerate() {
            self = self.granting(Beginning::by(wall, tx, position, by, record::start::Under::of(GRANT_KIND, GRANT_KIND_VERSION)?)?, operation, scope);
        }
        Ok(self)
    }
}
