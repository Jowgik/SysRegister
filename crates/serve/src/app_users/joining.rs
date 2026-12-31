//! The joining of a user's agent to the token key's roles.

use super::usher::Usher;
use crate::token::SignedIn;
use crate::{Front, Opened};
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use engine::read::Read;
use node::change::Change;
use node::member::Atom;
use std::collections::BTreeSet;
use store::node::change::Column as ChangeColumn;
use store::stored::Cell;

impl Front {
    /// The user's `agent` joined by `usher`, for the sign-in `signed`, to each role of the token key it never joined. A role it joined and
    /// left is not joined again: a developer who took a role back from a user took it back, and a sign-in does not give it again.
    ///
    /// # Errors
    /// The refusal of a join: the engine refuses one whose grant the usher's agent does not hold itself (ADR 0009).
    pub(super) async fn user_joined(&self, opened: &Opened, usher: &Usher, agent: Uuid, signed: &SignedIn) -> Result<(), Refusal> {
        let met = self.ever_joined(opened, agent).await?;
        for role in &usher.terms.roles {
            if met.contains(role) {
                continue;
            }
            match Refusal::applied(&opened.writer.apply(usher.joins(agent,*role, signed)?).await?) {
                Ok(_transaction) => {}
                // A second sign-in of the same user joined it between the read and this act.
                Err(refused) => {
                    if !self.ever_joined(opened, agent).await?.contains(role) {
                        return Err(refused);
                    }
                }
            }
        }
        Ok(())
    }

    /// Every node of the wall `opened` that `user` ever joined.
    async fn ever_joined(&self, opened: &Opened, user: Uuid) -> Result<BTreeSet<Uuid>, Refusal> {
        let asked = Read::<Change<Marked>>::of()?.equals(ChangeColumn::Reference(Atom::Record), Cell::Id(user));
        let changes: Vec<Change<Marked>> = self.walls(&opened.environment).select(&opened.writer, &asked).await?;
        Ok(changes.iter().map(Change::node).collect())
    }
}
